use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use iso_types::IsoType;
use isograph_parser::{SelectionItem, SelectionSet, items_that_parsed};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::field_declaration::field_literal;
use crate::resolve_selection::{field_of_key, selected_field};
use crate::{ClientId, CompilationProfile, IsographDb, SelectableKey};

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{field}` selects itself on the same record: `{field}`{}.",
    route_text(.route)
)]
pub struct SelfSelectionError {
    pub field: SelectableKey,
    /// The fields after `field` on the way back to `field`, which is the last
    /// one.
    pub route: Vec<SelectableKey>,
}

fn route_text(route: &[SelectableKey]) -> impl std::fmt::Display {
    std::fmt::from_fn(move |formatter| {
        std::iter::once(" selects")
            .chain(std::iter::repeat(", which selects"))
            .zip(route)
            .try_for_each(|(verb, selected)| write!(formatter, "{verb} `{selected}`"))
    })
}

/// `report` receives an error at each selection in `selection_set`, the set of
/// the declaration of `field`, that leads back to `field` on the same record.
pub(crate) fn self_selection_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    record: &IsoType,
    selection_set: &SelectionSet,
    report: &mut impl FnMut(WithSpan<SelfSelectionError>),
) {
    let routes = self_selection_routes(db, client, field);
    if routes.is_empty() {
        return;
    }
    for_each_field_on_record(db, client, record, selection_set, &mut |selected| {
        if let Some(route) = routes.get(selected.item.reference()) {
            let route = route.clone();
            report(SelfSelectionError { field, route }.with_span(selected.location));
        }
    });
}

/// Maps each field that `field` selects on its own record, and that leads back
/// to `field` there, to the fields on a shortest way back. A way starts with
/// the selected field and ends with `field`.
#[memo]
fn self_selection_routes<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> BTreeMap<SelectableKey, Vec<SelectableKey>> {
    let selected_by = |field| fields_selected_on_record(db, client, field).iter().copied();
    let next = next_on_the_way_back(field, selected_by);
    selected_by(field)
        .filter(|selected| next.contains_key(selected))
        .map(|selected| {
            let before =
                std::iter::successors(selected.wrap_some(), |selected| next.get(selected).copied())
                    .take_while(|selected| *selected != field);
            (selected, before.chain(std::iter::once(field)).collect())
        })
        .collect()
}

/// The fields that the declaration of `field` selects on the record that
/// `field` is on.
#[memo]
fn fields_selected_on_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> BTreeSet<SelectableKey> {
    let mut selected = BTreeSet::new();
    if let Some(literal) = field_literal(db, client, field)
        && let Some(selection_set) = literal.item.selection_set.as_ref()
        && let Some(declared) = field_of_key(db, client, field)
    {
        for_each_field_on_record(
            db,
            client,
            declared.parent.reference(),
            selection_set.item.reference(),
            &mut |field| {
                selected.insert(field.item);
            },
        );
    }
    selected
}

/// `visit` receives each field that `selection_set` selects on `record`
/// itself, at the name of the selection.
fn for_each_field_on_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    selection_set: &SelectionSet,
    visit: &mut impl FnMut(WithSpan<SelectableKey>),
) {
    items_that_parsed(selection_set.0.reference()).for_each(|selection| {
        match selection.item.item.item.reference() {
            SelectionItem::Field(selection) => {
                let name = selection.name.item.0.unchecked_conversion();
                if let Some((field, _)) = selected_field(db, client, record, name) {
                    visit(field.with_span(selection.name.location));
                }
            }
            SelectionItem::SelectionSet(set) => {
                for_each_field_on_record(db, client, record, set, visit);
            }
            // The payload of a variant is another record. A `fn` runs later,
            // when somebody calls the function.
            SelectionItem::Variant(_) | SelectionItem::Loadable(_) => {}
        }
    });
}

/// Maps each node that `start` reaches, and that leads back to `start`, to the
/// next node on a shortest way back. The map is empty when no way leads back.
fn next_on_the_way_back<T: Copy + Ord, TNext: Iterator<Item = T>>(
    start: T,
    next: impl Fn(T) -> TNext,
) -> BTreeMap<T, T> {
    let mut reached = BTreeSet::from([start]);
    let mut leads_to = BTreeMap::<T, Vec<T>>::new();
    let mut stack = start.wrap_vec();
    while let Some(node) = stack.pop() {
        next(node).for_each(|next| {
            leads_to.entry(next).or_default().push(node);
            if reached.insert(next) {
                stack.push(next);
            }
        });
    }
    let mut way_back = BTreeMap::new();
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        leads_to
            .remove(node.reference())
            .into_iter()
            .flatten()
            .for_each(|before| {
                if let Entry::Vacant(vacant) = way_back.entry(before) {
                    vacant.insert(node);
                    queue.push_back(before);
                }
            });
    }
    way_back
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use pico_macros::memo;
    use prelude::Postfix;
    use span::Span;

    use super::fields_selected_on_record;
    use crate::test_profile::{CLIENT, TestProfile, db_with, key};
    use crate::{
        ClientId, CompilationProfile, CompilerError, FileSpan, IsographDb, SelectableKey,
        ValidationError, compiler_errors_in_file,
    };

    /// Splits `marked` into the text without `^` and the span of each text
    /// between two `^`.
    fn unmarked(marked: &str) -> (String, Vec<FileSpan>) {
        let mut text = String::new();
        let mut spans = Vec::new();
        marked.split('^').enumerate().for_each(|(index, part)| {
            let start = text.len();
            text.push_str(part);
            if index % 2 == 1 {
                spans.push(FileSpan(Span::from_usize(start, text.len())));
            }
        });
        (text, spans)
    }

    /// Each literal in a call of `iso`, one on each line.
    fn file(literals: &[&str]) -> String {
        literals.iter().fold(String::new(), |text, literal| {
            text + "iso(`" + literal + "`)\n"
        })
    }

    fn self_selections(db: &IsographDb<TestProfile>, path: &str) -> Vec<(FileSpan, String)> {
        compiler_errors_in_file(db, CLIENT, path.intern().to())
            .as_ref()
            .expect("the test writes the file")
            .iter()
            .filter_map(|error| match error.message.reference() {
                CompilerError::Validation(ValidationError::SelfSelection(self_selection)) => {
                    (error.location, self_selection.to_string()).wrap_some()
                }
                _ => None,
            })
            .collect()
    }

    fn spans(db: &IsographDb<TestProfile>, path: &str) -> Vec<FileSpan> {
        self_selections(db, path)
            .into_iter()
            .map(|(span, _)| span)
            .collect()
    }

    const USER: &str = "entity User";
    const FRIEND: &str = "field User.friend to User";
    const NEXT: &str = "field Root.next to Option<Root>";

    #[test]
    fn each_selection_of_a_cycle_on_one_record_is_an_error() {
        for literals in [
            ["field Root.a { ^a^ }"].as_slice(),
            &["field Root.a { x: ^a^, y: ^a^ }"],
            &["field Root.a { ^b^ }", "field Root.b { ^a^ }"],
            &[
                "field Root.a { ^b^, ^c^ }",
                "field Root.b { ^a^ }",
                "field Root.c { ^a^ }",
            ],
            &["field Root.a { x: { y: { ^a^ } } }"],
            &["field Root.a(size: Number) { ^a^(1) }"],
            &["field Root.a<T>(value: T) { ^a^<Array<T>>([value]) }"],
            &[USER, "field User.friend to User { ^friend^ { friend {} } }"],
            &["field Root.next to Option<Root> { ^next^ { as Some { next } } }"],
            &["field<T> T.a { ^b^ }", "field<T> T.b { ^a^ }"],
            &[
                "field<T> Option<T>.a { ^b^ }",
                "field<T> Option<T>.b { ^a^ }",
            ],
        ] {
            let (contents, expected) = unmarked(file(literals).as_str());
            let db = db_with(&[("src/a.ts", contents.as_str())]);
            assert_eq!(spans(db.reference(), "src/a.ts"), expected, "{contents}");
        }
    }

    #[test]
    fn a_field_can_select_itself_on_another_record_or_after_fn() {
        for literals in [
            [USER, FRIEND, "field User.a { friend { a } }"].as_slice(),
            &["field Root.root to Root", "field Root.a { root { a } }"],
            &[NEXT, "field Root.a { next { as Some { a } } }"],
            &[
                NEXT,
                "field Root.a { match next { Some => { a }, None => {} } }",
            ],
            &["field Root.a { fn() => a }"],
            &["field Root.a { b }", "field Root.b { x: fn() => { a } }"],
            &[
                "field Root.a { b, c }",
                "field Root.b { c }",
                "field Root.c",
            ],
            &["field<T> T.a { b }", "field<T> T.b"],
        ] {
            let contents = file(literals);
            let db = db_with(&[("src/a.ts", contents.as_str())]);
            assert_eq!(
                compiler_errors_in_file(db.reference(), CLIENT, "src/a.ts".intern().to()),
                &Vec::new().wrap_some(),
                "{contents}"
            );
        }
    }

    #[test]
    fn a_field_that_leads_to_a_cycle_has_no_error() {
        let (contents, expected) =
            unmarked(file(&["field Root.a { b, fn() => b }", "field Root.b { ^b^ }"]).as_str());
        let db = db_with(&[("src/a.ts", contents.as_str())]);
        assert_eq!(spans(db.reference(), "src/a.ts"), expected);
    }

    #[test]
    fn another_mistake_does_not_hide_a_cycle() {
        for literals in [
            ["field Root.a { ^a^, missing }"].as_slice(),
            &["field Root.a { ^a^(1) }"],
            &["field Root.a { ^a^<Missing> }"],
            &["field Root.a { ^a^ @ }"],
            &["field Root.a { ^a^, 5 }"],
            &["field Root.a { ^a^, fn(id: Number) => }"],
            &["field Root.a { ^a^, x: fn(n: Number, n: Number) => a }"],
            &["field Root.a { ^a^ { } }"],
            &["field Root.a(size: Missing) { ^a^(size) }"],
            &["field Root.a(5) { ^a^ }"],
            &["field Root.a to Missing { ^a^ }"],
            &["field Root.a<T> { ^b^ }", "field Root.b { ^a^ @unknown }"],
        ] {
            let (contents, expected) = unmarked(file(literals).as_str());
            let db = db_with(&[("src/a.ts", contents.as_str())]);
            assert_eq!(spans(db.reference(), "src/a.ts"), expected, "{contents}");
            assert!(
                compiler_errors_in_file(db.reference(), CLIENT, "src/a.ts".intern().to())
                    .as_ref()
                    .is_some_and(|errors| errors.len() > expected.len()),
                "{contents}"
            );
        }
    }

    #[test]
    fn each_file_shows_its_part_of_a_cycle_until_an_edit_of_one_file_ends_it() {
        let [a, b, c] = [
            ["field Root.a { ^b^ }"],
            ["field Root.b { ^c^ }"],
            ["field Root.c { ^a^ }"],
        ]
        .map(|literals| unmarked(file(&literals).as_str()));
        let mut db = db_with(&[
            ("src/a.ts", a.0.as_str()),
            ("src/b.ts", b.0.as_str()),
            ("src/c.ts", c.0.as_str()),
        ]);
        let errors = |db: &IsographDb<TestProfile>| {
            ["src/a.ts", "src/b.ts", "src/c.ts"].map(|path| self_selections(db, path))
        };
        let cyclic = [
            (a.1[0], "`Root.a` selects itself on the same record: `Root.a` selects `Root.b`, which selects `Root.c`, which selects `Root.a`.".to_owned()).wrap_vec(),
            (b.1[0], "`Root.b` selects itself on the same record: `Root.b` selects `Root.c`, which selects `Root.a`, which selects `Root.b`.".to_owned()).wrap_vec(),
            (c.1[0], "`Root.c` selects itself on the same record: `Root.c` selects `Root.a`, which selects `Root.b`, which selects `Root.c`.".to_owned()).wrap_vec(),
        ];
        assert_eq!(errors(db.reference()), cyclic);
        let path = "src/c.ts".intern().to::<RelativePathToSourceFile>();
        db.insert_disk_file(path, file(&["field Root.c"]));
        assert_eq!(errors(db.reference()), [vec![], vec![], vec![]]);
        db.insert_disk_file(path, c.0);
        assert_eq!(errors(db.reference()), cyclic);
    }

    static SELECTED_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn selected_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
    ) -> usize {
        SELECTED_READS.fetch_add(1, Ordering::SeqCst);
        fields_selected_on_record(db, client, field).len()
    }

    #[test]
    fn a_reader_of_the_selected_fields_runs_again_only_when_they_change() {
        let mut db = db_with(&[
            ("src/a.ts", "iso(`field Root.a { b(1), c }`)"),
            (
                "src/b.ts",
                "iso(`field Root.b(n: Number) to Root`) iso(`field Root.c`)",
            ),
        ]);
        let field = key("Root", "a");
        selected_count(db.reference(), CLIENT, field);
        for (contents, reads) in [
            ("\niso(`field Root.a { b(1), c }`)", 1),
            ("iso(`field Root.a { x: { c }, y: b(2) { a } }`)", 1),
            ("iso(`field Root.a { b(1), c, fn() => a }`)", 1),
            ("iso(`field Root.a { b(1) }`)", 2),
        ] {
            db.insert_disk_file("src/a.ts".intern().to(), contents.to_owned());
            selected_count(db.reference(), CLIENT, field);
            assert_eq!(SELECTED_READS.load(Ordering::SeqCst), reads, "{contents}");
        }
    }
}
