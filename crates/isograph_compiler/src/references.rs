use common_lang_types::{EntityName, RelativePathToSourceFile};
use isograph_parser::{
    EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem, SelectableDeclaration,
    TypeAnnotation, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::iso_types::{
    declaration_selection_checks, entrypoint_resolution, for_each_resolved_selection,
};
use crate::{
    ClientId, CompilationProfile, IsographDb, LiteralSpan, SelectableKey, WithFileSpan,
    WithLiteralSpan, parsed_iso_literals_in_file,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceTarget {
    Entity(EntityName),
    Selectable(SelectableKey),
}

/// The name in a declaration is not a reference to the declared item.
#[memo]
pub fn references_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ReferenceTarget>>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .flat_map(|(extraction, parsed)| {
            let start = extraction.iso_literal_start_index;
            parsed
                .item
                .as_ref()
                .into_iter()
                .flat_map(|parse| item_references(db, client, parse.item.item.item.reference()))
                .map(move |reference| reference.map_location(|location| location.in_file(start)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

type ReferenceIter<'a> = Box<dyn Iterator<Item = WithSpan<ReferenceTarget>> + 'a>;

fn item_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    item: &'a IsoLiteralItem,
) -> impl Iterator<Item = WithLiteralSpan<ReferenceTarget>> + 'a {
    let references: ReferenceIter<'a> = match item {
        IsoLiteralItem::Entity(_) => std::iter::empty().boxed(),
        IsoLiteralItem::Entrypoint(declaration) => entrypoint_references(db, client, declaration),
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_references(db, client, declaration)
        }
    };
    references.map(|reference| reference.map_location(LiteralSpan))
}

/// In `entrypoint E<A>.x<B>`, returns `E`, `A`, `B`, and then the field
/// that `x` resolves to.
fn entrypoint_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a EntrypointDeclaration,
) -> ReferenceIter<'a> {
    let field = entrypoint_resolution(db, client, declaration)
        .and_then(Result::ok)
        .map(|key| ReferenceTarget::Selectable(key.field).with_span(declaration.name.location));
    type_references(declaration.parent_type.item.reference())
        .chain(
            declaration
                .type_arguments
                .iter()
                .flat_map(|arguments| arguments.item.slots.iter())
                .filter_map(|slot| slot.item.as_ref().ok())
                .flat_map(|argument| type_references(argument.item.item.reference())),
        )
        .chain(field)
        .boxed()
}

fn entity_reference(name: WithSpan<EntityNameWrapper>) -> WithSpan<ReferenceTarget> {
    ReferenceTarget::Entity(name.item.0).with_span(name.location)
}

/// In `field E<A>.x(v: T<B>) to U { .. }`, returns `E`, `A`, `T`, `B`, `U`,
/// and then the field of each selection that resolves, at any depth.
fn selectable_declaration_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a SelectableDeclaration,
) -> ReferenceIter<'a> {
    let variables = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.slots.reference()))
        .flat_map(|variable| type_references(variable.item.type_.item.reference()));
    let target = declaration
        .target_type
        .iter()
        .flat_map(|target| type_references(target.item.reference()));
    let mut selections = Vec::new();
    if let (Some(selection_set), Some(checks)) = (
        declaration.selection_set.as_ref(),
        declaration_selection_checks(db, client, declaration),
    ) {
        for_each_resolved_selection(
            checks.reference(),
            selection_set.item.reference(),
            &mut |selection, resolution| {
                selections.push(
                    ReferenceTarget::Selectable(resolution.field)
                        .with_span(selection.name.location),
                )
            },
        );
    }
    type_references(declaration.parent_type.item.reference())
        .chain(variables)
        .chain(target)
        .chain(selections)
        .boxed()
}

/// The name of `annotation`, then each name in its type arguments, in
/// source order.
fn type_references(annotation: &TypeAnnotation) -> ReferenceIter<'_> {
    std::iter::once(entity_reference(annotation.name))
        .chain(
            annotation
                .arguments
                .iter()
                .flat_map(|arguments| arguments.item.slots.iter())
                .filter_map(|slot| slot.item.as_ref().ok())
                .flat_map(|argument| type_references(argument.item.item.reference())),
        )
        .boxed()
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::{Span, WithSpanPostfix};

    use super::{ReferenceTarget, references_in_file};
    use crate::test_profile::{CLIENT, TestProfile, db_with, key};
    use crate::{FileSpan, IsographDb};

    const PET: &str = "iso(`entity Pet`)";
    const OWNER: &str = "iso(`field Pet.owner to Pet { id }`)";
    const SCALARS: &str = "iso(`field Pet.id`) iso(`field Pet.fullName`) iso(`field Pet.a`)";

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn entity(name: &str) -> ReferenceTarget {
        ReferenceTarget::Entity(name.intern().to())
    }

    fn selectable(entity: &str, name: &str) -> ReferenceTarget {
        ReferenceTarget::Selectable(key(entity, name))
    }

    /// Returns each reference in `src/x.ts`, whose text is `contents`, and the
    /// text that its span covers.
    fn references_in_x<'a>(
        db: &'a IsographDb<TestProfile>,
        contents: &'a str,
    ) -> impl Iterator<Item = (ReferenceTarget, &'a str)> {
        references_in_file(db, CLIENT, path("src/x.ts"))
            .as_ref()
            .expect("the fixture writes src/x.ts")
            .iter()
            .map(|reference| {
                (
                    reference.item,
                    &contents[reference.location.0.as_usize_range()],
                )
            })
    }

    /// Returns the references in `contents`, stored as `src/x.ts` in a database
    /// that also holds `files`.
    fn references_beside(files: &[(&str, &str)], contents: &str) -> Vec<(ReferenceTarget, String)> {
        let db = db_with(&[files, &[("src/x.ts", contents)]].concat());
        references_in_x(db.reference(), contents)
            .map(|(target, text)| (target, text.to_owned()))
            .collect()
    }

    fn named(target: ReferenceTarget, text: &str) -> (ReferenceTarget, String) {
        (target, text.to_owned())
    }

    #[test]
    fn entity_names_outside_declarations_are_entity_references() {
        let contents = "iso(`entity Pet`) iso(`entrypoint Query.Home`) \
                        iso(`field Pet.x(id: ID, ids: Key) to Owner`) \
                        iso(`field Pet.y to Pet`) iso(`field Pet.z to Pet`)";
        assert_eq!(
            references_beside(&[], contents),
            vec![
                named(entity("Query"), "Query"),
                named(entity("Pet"), "Pet"),
                named(entity("ID"), "ID"),
                named(entity("Key"), "Key"),
                named(entity("Owner"), "Owner"),
                named(entity("Pet"), "Pet"),
                named(entity("Pet"), "Pet"),
                named(entity("Pet"), "Pet"),
                named(entity("Pet"), "Pet"),
            ]
        );
    }

    #[test]
    fn each_name_in_the_type_arguments_of_a_field_header_is_an_entity_reference() {
        let contents = "iso(`field Pet.x(after: Option<Cursor>) to Page<Array<Pet>>`)";
        assert_eq!(
            references_beside(&[], contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(entity("Option"), "Option"),
                named(entity("Cursor"), "Cursor"),
                named(entity("Page"), "Page"),
                named(entity("Array"), "Array"),
                named(entity("Pet"), "Pet"),
            ]
        );
    }

    #[test]
    fn spans_are_file_absolute_in_each_literal() {
        let contents = "iso(`entity Pet`)\niso(`field Pet.x { id }`)";
        let db = db_with(&[("src/scalars.ts", SCALARS), ("src/x.ts", contents)]);
        let start_of = |needle: &str| {
            contents
                .find(needle)
                .expect("the fixture contains the needle")
        };
        assert_eq!(
            references_in_file(db.reference(), CLIENT, path("src/x.ts")).clone(),
            vec![
                entity("Pet")
                    .with_span(Span::from_usize(start_of("Pet.x"), start_of("Pet.x") + 3))
                    .map_location(FileSpan),
                selectable("Pet", "id")
                    .with_span(Span::from_usize(start_of("id"), start_of("id") + 2))
                    .map_location(FileSpan),
            ]
            .wrap_some()
        );
    }

    #[test]
    fn each_selection_that_resolves_references_its_field_at_any_depth() {
        let contents = "iso(`field Pet.x { owner { n: fullName, bogus } }`)";
        assert_eq!(
            references_beside(
                &[
                    ("src/Pet.ts", PET),
                    ("src/owner.ts", OWNER),
                    ("src/scalars.ts", SCALARS)
                ],
                contents
            ),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "owner"), "owner"),
                named(selectable("Pet", "fullName"), "fullName"),
            ]
        );
    }

    #[test]
    fn a_selection_that_does_not_resolve_stops_its_branch_and_not_its_siblings() {
        let contents = "iso(`field Pet.x { plain { a }, lost { b }, missing { c }, id }`) \
                        iso(`field Gone.y { z }`)";
        let files = [
            ("src/Pet.ts", PET),
            ("src/scalars.ts", SCALARS),
            ("src/plain.ts", "iso(`field Pet.plain { id }`)"),
            ("src/lost.ts", "iso(`field Pet.lost to Gone { id }`)"),
        ];
        assert_eq!(
            references_beside(files.reference(), contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "plain"), "plain"),
                named(selectable("Pet", "id"), "id"),
                named(entity("Gone"), "Gone"),
            ]
        );
    }

    #[test]
    fn a_duplicated_parent_entity_does_not_stop_the_selection_walk() {
        let contents = "iso(`field Pet.x { id }`)";
        assert_eq!(
            references_beside(
                &[
                    ("src/Pet.ts", PET),
                    ("src/Pet2.ts", PET),
                    ("src/scalars.ts", SCALARS)
                ],
                contents
            ),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "id"), "id"),
            ]
        );
    }

    #[test]
    fn a_literal_with_parse_errors_contributes_what_it_parsed() {
        let contents = "iso(`field Pet.x { a, ) }`)";
        assert_eq!(
            references_beside(
                &[("src/Pet.ts", PET), ("src/scalars.ts", SCALARS)],
                contents
            ),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "a"), "a"),
            ]
        );
    }

    #[test]
    fn a_declaration_that_does_not_parse_has_no_references() {
        for contents in ["iso(`fieldd Pet.x { id }`)", "iso(`field Pet.x to`)"] {
            assert_eq!(
                references_beside(&[("src/Pet.ts", PET)], contents),
                Vec::new(),
                "{contents:?}"
            );
        }
    }

    #[test]
    fn a_file_without_text_has_no_references() {
        let db = db_with(&[]);
        assert_eq!(
            references_in_file(db.reference(), CLIENT, path("src/x.ts")).clone(),
            None
        );
    }

    #[test]
    fn a_file_without_literals_or_with_an_empty_literal_has_none() {
        for contents in ["const x = 1;", "iso(``)", "iso(`  `)"] {
            assert_eq!(references_beside(&[], contents), Vec::new(), "{contents:?}");
        }
    }
}
