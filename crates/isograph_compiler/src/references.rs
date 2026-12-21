use common_lang_types::{EntityName, RelativePathToSourceFile, TypeParameterName};
use isograph_parser::{
    EntityBody, EntityDeclaration, EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem,
    SelectableDeclaration, Selection, SelectionSet, TypeAnnotation, TypeParameterNameWrapper,
    WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::{
    ClientId, CompilationProfile, DefinitionLocation, IsoLiteralStartIndex, IsographDb,
    LiteralSpan, SelectableKey, WithFileSpan, WithLiteralSpan, entity_named,
    parsed_iso_literals_in_file, selectable_named, selectable_target,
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
        IsoLiteralItem::Entity(declaration) => entity_declaration_references(declaration),
        IsoLiteralItem::Entrypoint(declaration) => entrypoint_references(declaration).boxed(),
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_references(db, client, declaration)
        }
    };
    references.map(|reference| reference.map_location(LiteralSpan))
}

pub struct DeclaredTypeParameter<'a> {
    declaration: &'a EntityDeclaration,
    parameter: &'a WithSpan<TypeParameterNameWrapper>,
}

impl<'a> DeclaredTypeParameter<'a> {
    pub fn named(declaration: &'a EntityDeclaration, name: TypeParameterName) -> Option<Self> {
        declaration
            .type_parameters
            .iter()
            .flatten()
            .flat_map(|list| items_that_parsed(list.item.0.reference()))
            .find(|parameter| parameter.item.0 == name)
            .map(|parameter| Self {
                declaration,
                parameter,
            })
    }

    pub fn definition(
        &self,
        path: RelativePathToSourceFile,
        start: IsoLiteralStartIndex,
    ) -> DefinitionLocation {
        DefinitionLocation::of_name(path, start, self.parameter.location)
    }

    pub fn references(&self) -> impl Iterator<Item = LiteralSpan> {
        let name = self.parameter.item.0.unchecked_conversion::<EntityName>();
        payload_type_names(self.declaration)
            .filter(move |candidate| candidate.item.0 == name)
            .map(|candidate| LiteralSpan(candidate.location))
    }
}

fn entity_declaration_references(declaration: &EntityDeclaration) -> ReferenceIter<'_> {
    payload_type_names(declaration)
        .filter(|name| {
            DeclaredTypeParameter::named(declaration, name.item.0.unchecked_conversion()).is_none()
        })
        .map(entity_reference)
        .boxed()
}

type TypeNameIter<'a> = Box<dyn Iterator<Item = WithSpan<EntityNameWrapper>> + 'a>;

fn payload_type_names(declaration: &EntityDeclaration) -> TypeNameIter<'_> {
    let Some(Ok(body)) = declaration.body.as_ref() else {
        return std::iter::empty().boxed();
    };
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => wrapped_type_references(wrapped).boxed(),
        EntityBody::Record(record) => items_that_parsed(record.0.reference())
            .flat_map(|member| type_references(member.item.type_.item.reference()))
            .boxed(),
        EntityBody::Enum(variants) => items_that_parsed(variants.0.reference())
            .filter_map(|variant| variant.item.payload.as_ref())
            .flat_map(|payload| wrapped_type_references(payload.item.reference()))
            .boxed(),
    }
}

fn wrapped_type_references(
    wrapped: &WrappedType,
) -> impl Iterator<Item = WithSpan<EntityNameWrapper>> {
    items_that_parsed(wrapped.0.reference())
        .flat_map(|item| type_references(item.item.0.item.reference()))
}

fn type_references(annotation: &TypeAnnotation) -> TypeNameIter<'_> {
    let arguments = annotation
        .arguments
        .iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .flat_map(|argument| type_references(argument.item.reference()));
    std::iter::once(annotation.name).chain(arguments).boxed()
}

/// In `entrypoint E.x`, returns `E` and then `E.x`.
fn entrypoint_references(
    declaration: &EntrypointDeclaration,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>> {
    [
        entity_reference(declaration.parent_type),
        ReferenceTarget::Selectable(SelectableKey {
            entity: declaration.parent_type.item.0,
            selectable: declaration.name.item.0,
        })
        .with_span(declaration.name.location),
    ]
    .into_iter()
}

fn entity_reference(name: WithSpan<EntityNameWrapper>) -> WithSpan<ReferenceTarget> {
    ReferenceTarget::Entity(name.item.0).with_span(name.location)
}

/// In `field E.x(v: T) to U { .. }`, returns `E`, `T`, `U`, and then the
/// references in the selections. The selections are walked only when `E`
/// resolves.
fn selectable_declaration_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a SelectableDeclaration,
) -> ReferenceIter<'a> {
    let variables = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .flat_map(|variable| type_references(variable.item.type_.item.reference()))
        .map(entity_reference);
    let target = declaration
        .target_type
        .iter()
        .flatten()
        .flat_map(|target| type_references(target.item.reference()))
        .map(entity_reference);
    let selections = declaration
        .selection_set
        .iter()
        .filter_map(move |selection_set| {
            let entity = entity_named(db, client, declaration.parent_type.item.0)
                .as_ref()
                .ok()?;
            selection_set_references(db, client, entity.name, selection_set.item.reference())
                .wrap_some()
        })
        .flatten();
    std::iter::once(entity_reference(declaration.parent_type))
        .chain(variables)
        .chain(target)
        .chain(selections)
        .boxed()
}

fn selection_set_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &'a SelectionSet,
) -> ReferenceIter<'a> {
    items_that_parsed(selection_set.0.reference())
        .flat_map(move |selection| {
            selection_references(db, client, parent, selection.item.reference())
        })
        .boxed()
}

/// Returns `P.f` at the name of `selection`, and then the references in its
/// selection set when the entity of that selection set resolves.
fn selection_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &'a Selection,
) -> ReferenceIter<'a> {
    let key = SelectableKey {
        entity: parent,
        selectable: selection.name.item.0.unchecked_conversion(),
    };
    let nested = selection
        .selection_set
        .iter()
        .filter_map(move |nested| {
            selection_set_references(
                db,
                client,
                nested_selection_set_entity(db, client, key)?,
                nested.item.reference(),
            )
            .wrap_some()
        })
        .flatten();
    std::iter::once(ReferenceTarget::Selectable(key).with_span(selection.name.location))
        .chain(nested)
        .boxed()
}

fn nested_selection_set_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<EntityName> {
    let selectable = selectable_named(db, client, key.entity, key.selectable)
        .as_ref()
        .ok()?;
    let target = selectable_target(selectable).ok()?;
    entity_named(db, client, target)
        .as_ref()
        .ok()
        .map(|entity| entity.name)
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::{Span, WithSpanPostfix};

    use super::{ReferenceTarget, references_in_file};
    use crate::test_profile::{CLIENT, TestProfile, db_with};
    use crate::{FileSpan, IsographDb, SelectableKey};

    const PET: &str = "iso(`entity Pet`)";
    const OWNER: &str = "iso(`field Pet.owner to Pet { id }`)";

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn entity(name: &str) -> ReferenceTarget {
        ReferenceTarget::Entity(name.intern().to())
    }

    fn selectable(entity: &str, name: &str) -> ReferenceTarget {
        ReferenceTarget::Selectable(SelectableKey {
            entity: entity.intern().to(),
            selectable: name.intern().to(),
        })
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
                named(selectable("Query", "Home"), "Home"),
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
    fn spans_are_file_absolute_in_each_literal() {
        let contents = "iso(`entity Pet`)\niso(`field Pet.x { id }`)";
        let db = db_with(&[("src/x.ts", contents)]);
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
    fn selections_resolve_top_down_through_pointers() {
        let contents = "iso(`field Pet.x { owner { n: fullName, bogus } }`)";
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET), ("src/owner.ts", OWNER)], contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "owner"), "owner"),
                named(selectable("Pet", "fullName"), "fullName"),
                named(selectable("Pet", "bogus"), "bogus"),
            ]
        );
    }

    #[test]
    fn a_failed_lookup_stops_its_branch_and_not_its_siblings() {
        let contents = "iso(`field Pet.x { plain { a }, lost { b }, missing { c }, id }`) \
                        iso(`field Gone.y { z }`)";
        let files = [
            ("src/Pet.ts", PET),
            ("src/plain.ts", "iso(`field Pet.plain { id }`)"),
            ("src/lost.ts", "iso(`field Pet.lost to Gone { id }`)"),
        ];
        assert_eq!(
            references_beside(files.reference(), contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "plain"), "plain"),
                named(selectable("Pet", "lost"), "lost"),
                named(selectable("Pet", "missing"), "missing"),
                named(selectable("Pet", "id"), "id"),
                named(entity("Gone"), "Gone"),
            ]
        );
    }

    #[test]
    fn a_duplicated_parent_entity_does_not_stop_the_selection_walk() {
        let contents = "iso(`field Pet.x { id }`)";
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET), ("src/Pet2.ts", PET)], contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "id"), "id"),
            ]
        );
    }

    #[test]
    fn a_literal_with_parse_errors_contributes_what_it_parsed() {
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET)], "iso(`field Pet.x to`)"),
            named(entity("Pet"), "Pet").wrap_vec()
        );
        let contents = "iso(`field Pet.x { a, ) }`)";
        assert_eq!(
            references_beside(&[("src/Pet.ts", PET)], contents),
            vec![
                named(entity("Pet"), "Pet"),
                named(selectable("Pet", "a"), "a"),
            ]
        );
    }

    #[test]
    fn a_declaration_that_does_not_parse_has_no_references() {
        for contents in ["iso(`fieldd Pet.x { id }`)", "iso(`field Pet.`)"] {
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

    #[test]
    fn the_type_of_a_wrapper_that_parsed_is_an_entity_reference() {
        let contents = "iso(`struct W(Cursor)`) iso(`struct E(5)`)";
        assert_eq!(
            references_beside(&[], contents),
            named(entity("Cursor"), "Cursor").wrap_vec()
        );
    }

    #[test]
    fn a_record_references_its_member_types_in_source_order() {
        assert_eq!(
            references_beside(&[], "iso(`struct Page { next: Cursor, count: Number }`)"),
            vec![
                named(entity("Cursor"), "Cursor"),
                named(entity("Number"), "Number")
            ]
        );
    }

    #[test]
    fn an_enum_references_the_parsed_payload_types_in_source_order() {
        let source = "iso(`enum Position { At(Cursor), First, Bad(5), After(Number) }`)";
        assert_eq!(
            references_beside(&[], source),
            vec![
                named(entity("Cursor"), "Cursor"),
                named(entity("Number"), "Number")
            ]
        );
    }
}
