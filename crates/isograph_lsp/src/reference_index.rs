use crate::entity_or_selectable::NavigationTarget;
use common_lang_types::{EntityName, RelativePathToSourceFile};
use isograph_parser::{
    ArgumentList, ConstructorPayload, EntityBody, EntityDeclaration, EntityNameWrapper,
    EntrypointDeclaration, IsoLiteralItem, IsographFieldDirectiveList, NonConstantValue,
    SelectableDeclaration, SelectionItem, SelectionSet, TypeAnnotation, TypeArgumentList,
    TypeParameterNameWrapper, VariableNameWrapper, WrappedType, WrappedValue, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use isograph_compiler::{
    ClientId, CompilationProfile, EntityMember, IsographDb, LiteralSpan, MemberName, SelectableKey,
    SelectionParent, WithFileSpan, WithLiteralSpan, entity_type_parameter, field_type_parameter,
    field_variable, parent_type_parameter, parsed_iso_literals_in_file,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum ReferenceTarget {
    Entity(EntityName),
    Selectable(SelectableKey),
    Member(EntityMember),
}

#[memo]
pub(crate) fn references_in_file<TProfile: CompilationProfile>(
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

type ReferenceIter<'a> = Box<dyn Iterator<Item = WithSpan<NavigationTarget>> + 'a>;

fn schema_reference(reference: WithSpan<NavigationTarget>) -> Option<WithSpan<ReferenceTarget>> {
    match reference.item {
        NavigationTarget::Parameter(_) => None,
        NavigationTarget::Schema(target) => target.with_span(reference.location).wrap_some(),
    }
}

fn item_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    item: &'a IsoLiteralItem,
) -> impl Iterator<Item = WithLiteralSpan<ReferenceTarget>> + 'a {
    let references: ReferenceIter<'a> = match item {
        IsoLiteralItem::Entity(declaration) => entity_declaration_references(declaration),
        IsoLiteralItem::Entrypoint(declaration) => {
            entrypoint_references(db, client, declaration).boxed()
        }
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_references(db, client, declaration)
        }
    };
    references
        .filter_map(schema_reference)
        .map(|reference| reference.map_location(LiteralSpan))
}

pub(crate) fn parameter_uses(
    item: &IsoLiteralItem,
    declaration: LiteralSpan,
) -> impl Iterator<Item = LiteralSpan> {
    let references: ReferenceIter<'_> = match item {
        IsoLiteralItem::Entity(entity) => payload_references(entity).boxed(),
        IsoLiteralItem::Selectable(field) => {
            let variable = field
                .variable_definitions
                .iter()
                .flat_map(|list| items_that_parsed(list.item.0.reference()))
                .map(|variable| variable.item.name)
                .find(|name| name.location == declaration.0)
                .and_then(|name| field_variable(field, name.item.0))
                .map(|first| first.name);
            field_header_references(field, variable)
                .chain(field.selection_set.iter().flat_map(move |set| {
                    selection_set_type_references(field, set.item.reference(), variable)
                }))
                .boxed()
        }
        IsoLiteralItem::Entrypoint(_) => std::iter::empty().boxed(),
    };
    references
        .filter(move |reference| reference.item == NavigationTarget::Parameter(declaration))
        .map(|reference| LiteralSpan(reference.location))
}

fn payload_references(
    entity: &EntityDeclaration,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> {
    payload_type_names(entity).map(move |name| {
        let parameter = entity_type_parameter(entity, name.item.0.unchecked_conversion());
        annotation_reference(name, parameter)
    })
}

fn entity_declaration_references(declaration: &EntityDeclaration) -> ReferenceIter<'_> {
    payload_references(declaration)
        .chain(
            declaration
                .directive_set
                .iter()
                .flat_map(|directives| directive_references(directives, entity_reference, None)),
        )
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
    std::iter::once(annotation.name)
        .chain(argument_type_names(annotation))
        .boxed()
}

fn argument_type_names(
    annotation: &TypeAnnotation,
) -> impl Iterator<Item = WithSpan<EntityNameWrapper>> {
    annotation
        .arguments
        .iter()
        .flatten()
        .flat_map(|list| type_argument_references(list.item.reference()))
}

fn constructor_references<'a>(
    annotation: &'a TypeAnnotation,
    resolve: impl Fn(WithSpan<EntityNameWrapper>) -> WithSpan<NavigationTarget> + Copy + 'a,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> + 'a {
    std::iter::once(entity_reference(annotation.name))
        .chain(argument_type_names(annotation).map(resolve))
}

fn type_argument_references(
    list: &TypeArgumentList,
) -> impl Iterator<Item = WithSpan<EntityNameWrapper>> {
    items_that_parsed(list.0.reference())
        .flat_map(|argument| type_references(argument.item.reference()))
}

fn entrypoint_references<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a EntrypointDeclaration,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> + use<'a, TProfile> {
    let parent = SelectionParent::of_entrypoint(db, client, declaration);
    let field = parent
        .key(db, client, declaration.name.item.0)
        .ok()
        .map(|key| {
            NavigationTarget::Schema(ReferenceTarget::Selectable(key))
                .with_span(declaration.name.location)
        });
    type_references(declaration.parent_type.item.reference())
        .map(entity_reference)
        .chain(field)
        .chain(
            declaration
                .type_arguments
                .iter()
                .flatten()
                .flat_map(|list| type_argument_references(list.item.reference()))
                .map(entity_reference),
        )
        .chain(
            declaration
                .directive_set
                .iter()
                .flat_map(|directives| directive_references(directives, entity_reference, None)),
        )
}

fn entity_reference(name: WithSpan<EntityNameWrapper>) -> WithSpan<NavigationTarget> {
    NavigationTarget::Schema(ReferenceTarget::Entity(name.item.0)).with_span(name.location)
}

fn selectable_declaration_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    declaration: &'a SelectableDeclaration,
) -> ReferenceIter<'a> {
    let selections = declaration.selection_set.iter().flat_map(move |set| {
        selection_set_references(
            db,
            client,
            declaration,
            SelectionParent::of_declaration(db, client, declaration).wrap_some(),
            set.item.reference(),
        )
    });
    field_header_references(declaration, None)
        .chain(selections)
        .boxed()
}

fn annotation_reference(
    name: WithSpan<EntityNameWrapper>,
    parameter: Option<&WithSpan<TypeParameterNameWrapper>>,
) -> WithSpan<NavigationTarget> {
    match parameter {
        Some(parameter) => {
            NavigationTarget::Parameter(LiteralSpan(parameter.location)).with_span(name.location)
        }
        None => entity_reference(name),
    }
}

fn field_reference(
    field: &SelectableDeclaration,
) -> impl Fn(WithSpan<EntityNameWrapper>) -> WithSpan<NavigationTarget> + Copy {
    move |name| {
        annotation_reference(
            name,
            field_type_parameter(field, name.item.0.unchecked_conversion()),
        )
    }
}

fn field_header_references(
    declaration: &SelectableDeclaration,
    variable: Option<WithSpan<VariableNameWrapper>>,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> {
    let parent = type_references(declaration.parent_type.item.reference()).map(move |name| {
        annotation_reference(
            name,
            parent_type_parameter(declaration, name.item.0.unchecked_conversion()),
        )
    });
    let variables = declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .flat_map(|variable| type_references(variable.item.type_.item.reference()))
        .map(field_reference(declaration));
    let target = declaration
        .target_type
        .iter()
        .flatten()
        .flat_map(|target| type_references(target.item.reference()))
        .map(field_reference(declaration));
    parent
        .chain(variables)
        .chain(target)
        .chain(
            declaration
                .directive_set
                .iter()
                .flat_map(move |directives| {
                    directive_references(directives, field_reference(declaration), variable)
                }),
        )
}

fn selection_set_type_references<'a>(
    field: &'a SelectableDeclaration,
    set: &'a SelectionSet,
    variable: Option<WithSpan<VariableNameWrapper>>,
) -> ReferenceIter<'a> {
    items_that_parsed(set.0.reference())
        .flat_map(move |selection| {
            let selection = selection.item.reference();
            selection_argument_references(field, selection, variable).chain(
                selection.selection_set().into_iter().flat_map(move |set| {
                    selection_set_type_references(field, set.item.reference(), variable)
                }),
            )
        })
        .boxed()
}

fn selection_set_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: &'a SelectableDeclaration,
    parent: Option<SelectionParent>,
    selection_set: &'a SelectionSet,
) -> ReferenceIter<'a> {
    items_that_parsed(selection_set.0.reference())
        .flat_map(move |selection| {
            selection_references(
                db,
                client,
                field,
                parent.as_ref(),
                selection.item.reference(),
            )
        })
        .boxed()
}

fn selection_references<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: &'a SelectableDeclaration,
    parent: Option<&SelectionParent>,
    selection: &'a SelectionItem,
) -> ReferenceIter<'a> {
    let (reference, nested) = match selection {
        SelectionItem::Field(selected) => {
            let lookup = parent.and_then(|parent| {
                parent
                    .lookup(db, client, selected.name.item.0.unchecked_conversion())
                    .ok()
            });
            let reference = lookup.as_ref().map(|matched| {
                NavigationTarget::Schema(ReferenceTarget::Selectable(matched.key()))
                    .with_span(selected.name.location)
            });
            let nested = selected.selection_set.as_ref().map(|set| {
                let target =
                    lookup.and_then(|matched| matched.nested(db, client, field, selected).ok());
                selection_set_references(db, client, field, target, set.item.reference())
            });
            (reference, nested)
        }
        SelectionItem::Variant(variant) => {
            let name = variant.name;
            let reference = parent.and_then(SelectionParent::entity_name).map(|entity| {
                NavigationTarget::variant(entity, name.item.0).with_span(name.location)
            });
            let nested = variant.selection_set.as_ref().ok().map(|set| {
                let target =
                    parent.and_then(|parent| parent.variant_payload(db, client, name.item.0));
                selection_set_references(db, client, field, target, set.item.reference())
            });
            (reference, nested)
        }
    };
    reference
        .into_iter()
        .chain(selection_argument_references(field, selection, None))
        .chain(nested.into_iter().flatten())
        .boxed()
}

fn selection_argument_references<'a>(
    field: &'a SelectableDeclaration,
    selection: &'a SelectionItem,
    variable: Option<WithSpan<VariableNameWrapper>>,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> {
    let (types, arguments) = match selection {
        SelectionItem::Field(selected) => (
            selected
                .type_arguments
                .as_ref()
                .and_then(|list| list.as_ref().ok()),
            selected.arguments.as_ref(),
        ),
        SelectionItem::Variant(_) => (None, None),
    };
    types
        .into_iter()
        .flat_map(|list| type_argument_references(list.item.reference()))
        .map(field_reference(field))
        .chain(
            arguments
                .into_iter()
                .flat_map(move |args| argument_references(args, field_reference(field), variable)),
        )
        .chain(
            selection
                .directive_set()
                .into_iter()
                .flat_map(move |directives| {
                    directive_references(directives, field_reference(field), variable)
                }),
        )
}

fn directive_references<'a>(
    directives: &'a WithSpan<IsographFieldDirectiveList>,
    resolve: impl Fn(WithSpan<EntityNameWrapper>) -> WithSpan<NavigationTarget> + Copy + 'a,
    variable: Option<WithSpan<VariableNameWrapper>>,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> {
    directives
        .item
        .0
        .iter()
        .flatten()
        .flat_map(|directive| directive.item.arguments.iter())
        .flat_map(move |args| argument_references(args, resolve, variable))
}

fn argument_references<'a>(
    arguments: &'a WithSpan<ArgumentList>,
    resolve: impl Fn(WithSpan<EntityNameWrapper>) -> WithSpan<NavigationTarget> + Copy + 'a,
    variable: Option<WithSpan<VariableNameWrapper>>,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> {
    items_that_parsed(arguments.item.0.reference())
        .flat_map(move |argument| value_references(argument.item.0.reference(), resolve, variable))
}

fn value_references<'a>(
    value: &'a WithSpan<NonConstantValue>,
    resolve: impl Fn(WithSpan<EntityNameWrapper>) -> WithSpan<NavigationTarget> + Copy + 'a,
    variable: Option<WithSpan<VariableNameWrapper>>,
) -> ReferenceIter<'a> {
    match value.item.reference() {
        NonConstantValue::Entity(entity) => {
            let names = constructor_references(entity.entity.item.reference(), resolve);
            let Ok(payload) = entity.payload.as_ref() else {
                return names.boxed();
            };
            match payload.item.reference() {
                ConstructorPayload::Wrapped(wrapped) => names
                    .chain(wrapped_value_references(wrapped, resolve, variable))
                    .boxed(),
                ConstructorPayload::Record(record) => names
                    .chain(
                        items_that_parsed(record.0.reference()).flat_map(move |entry| {
                            let key = entry.item.name;
                            let target =
                                NavigationTarget::Schema(ReferenceTarget::Member(EntityMember {
                                    entity: entity.entity.item.name.item.0,
                                    member: MemberName::Key(key.item.0),
                                }));
                            std::iter::once(target.with_span(key.location)).chain(value_references(
                                entry.item.value.reference(),
                                resolve,
                                variable,
                            ))
                        }),
                    )
                    .boxed(),
            }
        }
        NonConstantValue::Variant(variant) => {
            let member = variant.variant.iter().map(|name| {
                NavigationTarget::variant(variant.entity.item.name.item.0, name.item.0)
                    .with_span(name.location)
            });
            constructor_references(variant.entity.item.reference(), resolve)
                .chain(member)
                .chain(variant.payload.iter().flat_map(move |payload| {
                    wrapped_value_references(payload.item.reference(), resolve, variable)
                }))
                .boxed()
        }
        NonConstantValue::List(list) => items_that_parsed(list.0.reference())
            .flat_map(move |element| {
                value_references(element.item.value.reference(), resolve, variable)
            })
            .boxed(),
        NonConstantValue::Variable(name) => {
            let Some(parameter) = variable.filter(|parameter| parameter.item == name.dereference())
            else {
                return std::iter::empty().boxed();
            };
            std::iter::once(
                NavigationTarget::Parameter(LiteralSpan(parameter.location))
                    .with_span(value.location),
            )
            .boxed()
        }
        NonConstantValue::Number(_)
        | NonConstantValue::String(_)
        | NonConstantValue::Boolean(_) => std::iter::empty().boxed(),
    }
}

fn wrapped_value_references<'a>(
    wrapped: &'a WrappedValue,
    resolve: impl Fn(WithSpan<EntityNameWrapper>) -> WithSpan<NavigationTarget> + Copy + 'a,
    variable: Option<WithSpan<VariableNameWrapper>>,
) -> impl Iterator<Item = WithSpan<NavigationTarget>> {
    items_that_parsed(wrapped.0.reference())
        .flat_map(move |payload| value_references(payload.item.0.reference(), resolve, variable))
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::{Span, WithSpanPostfix};

    use super::{ReferenceTarget, references_in_file};
    use crate::test_profile::{TestProfile, db_with};
    use isograph_compiler::{ClientId, FileSpan, IsographDb, SelectableKey};

    const PET: &str = "iso(`entity Pet`)";
    const OWNER: &str = "iso(`field Pet.owner to Pet { id }`)";

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn entity(name: &str) -> ReferenceTarget {
        ReferenceTarget::Entity(name.intern().to())
    }

    fn selectable(entity: &str, name: &str) -> ReferenceTarget {
        ReferenceTarget::Selectable(SelectableKey::bare(
            entity.intern().to(),
            name.intern().to(),
        ))
    }

    fn references_in_x<'a>(
        db: &'a IsographDb<TestProfile>,
        contents: &'a str,
    ) -> impl Iterator<Item = (ReferenceTarget, &'a str)> {
        references_in_file(db, ClientId(1), path("src/x.ts"))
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
            references_in_file(db.reference(), ClientId(1), path("src/x.ts")).clone(),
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
                named(selectable("Gone", "b"), "b"),
                named(selectable("Pet", "missing"), "missing"),
                named(selectable("Pet", "id"), "id"),
                named(entity("Gone"), "Gone"),
                named(selectable("Gone", "z"), "z"),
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
            references_in_file(db.reference(), ClientId(1), path("src/x.ts")).clone(),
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
