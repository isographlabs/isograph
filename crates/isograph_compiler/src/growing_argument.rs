use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, VariableName};
use isograph_parser::{
    ArgumentPath, IsographResolutionNode as Node, NonConstantValueParent, ParsedIsoLiteral,
    VariableNameWrapperParent, WrappedValueParent,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::field_declaration::field_literal;
use crate::field_key::field_name_in_definition;
use crate::selectable_definition::SelectableDefinition;
use crate::selectable_for_path::parameter_for_argument;
use crate::self_selection::ways_back;
use crate::type_parameter_for_path::field_variable_for_path;
use crate::{
    ClientId, CompilationProfile, IsographDb, LiteralSpan, SelectableKey, WrittenFieldName,
    parsed_iso_literal,
};

/// `route` lists the parameters that an argument passes through, in order. The
/// text leaves out the first one, which receives the argument.
fn route_text(
    route: &[FieldParameter],
    name: impl Fn(SelectableKey) -> WrittenFieldName,
) -> impl std::fmt::Display {
    std::fmt::from_fn(move |formatter| {
        route.iter().skip(1).try_for_each(|parameter| {
            let selected = name(parameter.field);
            write!(formatter, ", which selects `{selected}`")
        })
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct FieldParameter {
    field: SelectableKey,
    name: VariableName,
}

/// `report` receives an error at each variable in `parsed`, the declaration of
/// `field`, that is only a part of an argument and that comes back to itself.
/// Its value would grow without an end.
pub(crate) fn growing_argument_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    definition: SelectableDefinition<'_>,
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(Diagnostic<LiteralSpan>),
) {
    for_each_field_variable(parsed, |variable, value| {
        if let NonConstantValueParent::Argument(_) = value {
            return;
        }
        let Some(receiver) = receiver(db, client, enclosing_argument(value)) else {
            return;
        };
        let name = variable.item;
        let routes = parameter_routes(db, client, FieldParameter { field, name });
        if let Some(route) = routes.get(receiver.reference()) {
            let field_name =
                |selected| field_name_in_definition(db, client, field, definition, selected);
            report(Diagnostic::new(
                format!(
                    "`{definition}` reaches itself with a larger argument: `{definition}` selects `{}` with `{name}` inside a list, a record or a payload{}.",
                    field_name(receiver.field),
                    route_text(route, field_name)
                ),
                LiteralSpan(variable.location),
            ));
        }
    });
}

/// Maps each parameter that receives the value of `parameter`, and that passes
/// it back, to the parameters on a shortest way back.
#[memo]
fn parameter_routes<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parameter: FieldParameter,
) -> BTreeMap<FieldParameter, Vec<FieldParameter>> {
    ways_back(parameter, |parameter| {
        receivers_of_parameters(db, client, parameter.field)
            .get(parameter.name.reference())
            .into_iter()
            .flatten()
            .copied()
    })
}

/// Maps each parameter of `field` to the parameters of the selected fields
/// that receive its value, alone or as a part of an argument.
#[memo]
fn receivers_of_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> BTreeMap<VariableName, BTreeSet<FieldParameter>> {
    let mut receivers = BTreeMap::<_, BTreeSet<_>>::new();
    if let Some(source) = field_literal(db, client, field) {
        let parsed = parsed_iso_literal(db, source.literal.iso_literal_text.clone());
        for_each_field_variable(parsed, |variable, value| {
            if let Some(receiver) = receiver(db, client, enclosing_argument(value)) {
                receivers.entry(variable.item).or_default().insert(receiver);
            }
        });
    }
    receivers
}

/// `visit` receives each use in `parsed` of a parameter of the declared field,
/// and the value or the argument that contains the use.
fn for_each_field_variable(
    parsed: &ParsedIsoLiteral,
    mut visit: impl FnMut(WithSpan<VariableName>, &NonConstantValueParent<'_>),
) {
    parsed.for_each_path(|path| {
        if let Node::VariableNameWrapper(name) = path.item.reference()
            && let VariableNameWrapperParent::Usage(value) = name.parent.reference()
            && field_variable_for_path(name).is_some()
        {
            visit(name.inner.0.with_span(path.location), value);
        }
    });
}

pub(crate) fn enclosing_argument<'p, 'a>(
    value: &'p NonConstantValueParent<'a>,
) -> &'p ArgumentPath<'a> {
    match value {
        NonConstantValueParent::Argument(argument) => argument,
        NonConstantValueParent::List(item) => {
            enclosing_argument(item.parent.parent.parent.reference())
        }
        NonConstantValueParent::ObjectEntry(entry) => {
            enclosing_argument(entry.parent.parent.parent.parent.reference())
        }
        NonConstantValueParent::Payload(item) => match item.parent.parent.parent.reference() {
            WrappedValueParent::Entity(value) => enclosing_argument(value.parent.reference()),
            WrappedValueParent::Variant(value) => enclosing_argument(value.parent.reference()),
        },
    }
}

fn receiver<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    argument: &ArgumentPath<'_>,
) -> Option<FieldParameter> {
    let (field, _, parameter) = parameter_for_argument(db, client, argument)?;
    let name = parameter.name.item.0;
    FieldParameter { field, name }.wrap_some()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use pico_macros::memo;
    use prelude::Postfix;

    use super::receivers_of_parameters;
    use crate::test_profile::{CLIENT, TestProfile, db_with, file, key, source_path, unmarked};
    use crate::{
        ClientId, CompilationProfile, FileSpan, IsographDb, SelectableKey, compiler_errors_in_file,
    };

    fn growing_arguments(db: &IsographDb<TestProfile>, path: &str) -> Vec<(FileSpan, String)> {
        compiler_errors_in_file(db, CLIENT, source_path(path))
            .as_ref()
            .expect("the test writes the file")
            .as_ref()
            .expect("the file has a text")
            .iter()
            .map(|error| (error.location, error.message.to_string()))
            .filter(|(_, message)| message.contains("reaches itself with a larger argument"))
            .collect()
    }

    const ROOT: &str = "field Root.root to Root";
    const NEXT: &str = "field Root.next to Option<Root>";

    #[test]
    fn each_variable_that_comes_back_inside_a_larger_argument_is_an_error() {
        for literals in [
            [
                ROOT,
                "field Root.a<T>(v: T) { root { a<Array<T>>([^v^]) } }",
            ]
            .as_slice(),
            &[
                ROOT,
                "field Root.a<T>(v: T) { root { a<Array<T>>([^v^]), x: a<Array<T>>([^v^]) } }",
            ],
            &[
                ROOT,
                "field Root.a<T>(v: T) { x: { root { y: { a<Array<T>>([^v^]) } } } }",
            ],
            &[
                NEXT,
                "field Root.a<T>(v: T) { next { x: when Some { a<Array<T>>([^v^]) } } }",
            ],
            &[
                "field<T> T.next to Option<T>",
                "field<T> T.a<U>(v: U) { match next { None => {}, _ => { a<Array<U>>([^v^]) } } }",
            ],
            &["field Root.a<T>(v: T) { fn(next: T) => a<Array<T>>([next, ^v^]) }"],
            &[
                ROOT,
                "field Root.a<T>(v: T) { fn(next: T) => root { a<Array<T>>([next, ^v^]) } }",
            ],
            &[
                ROOT,
                "struct Chain { next: Option<Chain> }",
                "field Root.a(v: Chain) { root { b(v) } }",
                "field Root.b(v: Chain) { root { a(Chain { next: Option<Chain>.Some(^v^) }) } }",
            ],
            &[
                "struct Node { next: Node }",
                "field Node.a<T>(v: T) { next { a<Array<T>>([^v^]) } }",
            ],
        ] {
            let (contents, expected) = unmarked(file(literals).as_str());
            let db = db_with(&[("src/a.ts", contents.as_str())]);
            let spans = growing_arguments(db.reference(), "src/a.ts")
                .into_iter()
                .map(|(span, _)| span)
                .collect::<Vec<_>>();
            assert_eq!(spans, expected, "{contents}");
        }
    }

    #[test]
    fn an_argument_can_contain_a_variable_that_does_not_come_back() {
        for literals in [
            [ROOT, "field Root.a(v: Number) { root { a(v) } }"].as_slice(),
            &[
                ROOT,
                "field Root.a(v: Number) { root { b([v]) } }",
                "field Root.b(v: Array<Number>)",
            ],
            &[
                ROOT,
                "field Root.a(all: Array<Number>, v: Number) { root { a([v], v) } }",
            ],
            &["field Root.a(v: Array<Number>) { fn(next: Number) => a([next]) }"],
            &[
                "field Root.a(v: Array<Number>, n: Number) { fn(next: Number) => b(next, n) }",
                "field Root.b(v: Number, n: Number) { a([v], n) }",
            ],
        ] {
            let contents = file(literals);
            let db = db_with(&[("src/a.ts", contents.as_str())]);
            assert_eq!(
                growing_arguments(db.reference(), "src/a.ts"),
                [],
                "{contents}"
            );
        }
    }

    #[test]
    fn another_mistake_does_not_hide_an_argument_that_grows() {
        for selection in ["missing", "5", "root @", "root(1)", "a", "x: a(missing)"] {
            let source = format!(
                "field Root.a<T>(v: T) {{ root {{ a<Array<T>>([^v^]) }}, y: {{ {selection} }} }}"
            );
            let (contents, expected) = unmarked(file(&[ROOT, source.as_str()]).as_str());
            let db = db_with(&[("src/a.ts", contents.as_str())]);
            let spans = growing_arguments(db.reference(), "src/a.ts")
                .into_iter()
                .map(|(span, _)| span)
                .collect::<Vec<_>>();
            assert_eq!(spans, expected, "{contents}");
        }
    }

    #[test]
    fn the_error_names_the_way_back_and_is_in_the_file_that_makes_the_argument_larger() {
        let a = file(&[ROOT, "field Root.a<T>(v: T) { root { b<T>(v) } }"]);
        let (b, spans) =
            unmarked(file(&["field Root.b<T>(w: T) { root { a<Array<T>>([^w^]) } }"]).as_str());
        let db = db_with(&[("src/a.ts", a.as_str()), ("src/b.ts", b.as_str())]);
        assert_eq!(growing_arguments(db.reference(), "src/a.ts"), []);
        assert_eq!(
            growing_arguments(db.reference(), "src/b.ts"),
            [(
                spans[0],
                "`Root.b` reaches itself with a larger argument: `Root.b` selects `Root.a` with `w` inside a list, a record or a payload, which selects `Root.b`.".to_owned()
            )]
        );
    }

    static RECEIVER_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn receiver_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
    ) -> usize {
        RECEIVER_READS.fetch_add(1, Ordering::SeqCst);
        receivers_of_parameters(db, client, field).len()
    }

    #[test]
    fn a_reader_of_the_receivers_runs_again_only_when_they_change() {
        let mut db = db_with(&[
            ("src/a.ts", "iso(`field Root.a(v: Number) { b(v) }`)"),
            (
                "src/b.ts",
                "iso(`field Root.b(v: Number)`) iso(`field Root.c`)",
            ),
        ]);
        let field = key("Root", "a");
        receiver_count(db.reference(), CLIENT, field);
        for (contents, reads) in [
            ("\niso(`field Root.a(v: Number) { c, x: { b(v) } }`)", 1),
            ("iso(`field Root.a(v: Number) { b(1) }`)", 2),
        ] {
            db.insert_disk_file(source_path("src/a.ts"), contents.to_owned());
            receiver_count(db.reference(), CLIENT, field);
            assert_eq!(RECEIVER_READS.load(Ordering::SeqCst), reads, "{contents}");
        }
    }
}
