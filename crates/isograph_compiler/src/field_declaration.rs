use crate::type_parameter_for_path::parameters;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, NumberLiteralText, RelativePathToSourceFile,
    SelectableName, SelectionName, StringLiteralValue, ValueKeyName, VariableName, VariantName,
};
use iso_types::{EntityType, IsoType, TypeParameterName};
use isograph_parser::{
    Boolean, IsoLiteralItem, ParseError, SelectableDeclaration, Selection, SelectionSet, Slot,
    TypeAnnotation, TypeParameterList, UnparsedChunkItems, VariableDeclaration,
    VariableDeclarationList, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::check_value::{Scope, check_arguments, field_scope};
use crate::declaration::{
    TypeResolutionError, annotation_is_unparsed, check_parsed_annotations, parse_error_in,
    resolve_type,
};
use crate::schema::{
    LiteralContextOf, SourceIsoLiteralItem, named_type_head, selection_set_target,
    source_iso_literal_items,
};
use crate::validation::{SelectableKey, UnknownSelectableError, UnparsedSelectionError};
use crate::{
    ClientId, CompilationProfile, HostLanguage, IsoLiteralStartIndex, IsoSyntax, IsographDb,
    ValidationError, entity_validity,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration<TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub context: TLiteralContext,
    pub declaration: SelectableDeclaration,
}

#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>> {
    field_literal(db, client, field).map(|source| FieldDeclaration {
        path: source.path,
        literal_start: source.extraction.iso_literal_start_index,
        context: source.extraction.context.clone(),
        declaration: source.item.clone(),
    })
}

pub(crate) fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>> {
    source_iso_literal_items(db, client).find_map(|source| {
        let IsoLiteralItem::Selectable(declaration) = source.item else {
            return None;
        };
        (declaration.parent_name().item.0 == field.entity
            && declaration.name.item.0 == field.selectable)
            .to_option()
            .map(|()| SourceIsoLiteralItem {
                item: declaration,
                path: source.path,
                extraction: source.extraction,
                parsed: source.parsed,
            })
    })
}

pub fn field_declaration_diagnostic(field: SelectableKey) -> Diagnostic {
    Diagnostic::new(UnknownSelectableError(field).to_string(), None)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTypeParameters {
    pub parent: Vec<TypeParameterName>,
    pub own: Vec<TypeParameterName>,
}

type ParameterList = Result<WithSpan<Box<TypeParameterList>>, ()>;

pub(crate) fn parameters_parsed(
    list: Option<&ParameterList>,
    errors: &[WithSpan<ParseError>],
) -> Option<()> {
    let Some(list) = list else {
        return ().wrap_some();
    };
    let list = list.as_ref().ok()?;
    parse_error_in(list.location, errors).is_none().to_option()
}

#[memo]
pub fn field_header<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<String> {
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    isograph_parser::canonical_header(literal.item).wrap_ok()
}

#[memo]
pub fn field_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<FieldTypeParameters> {
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    let names = |list: Option<&ParameterList>| {
        parameters_parsed(list, literal.parsed.errors.as_slice())
            .map(|()| parameters(list).map(|p| p.item.0).collect())
            .ok_or_else(|| {
                Diagnostic::new(
                    format!("A type parameter list of `{key}` did not parse."),
                    None,
                )
            })
    };
    FieldTypeParameters {
        parent: names(literal.item.parent_type_parameters.as_ref())?,
        own: names(literal.item.type_parameters.as_ref())?,
    }
    .wrap_ok()
}

/// A map from the alias of each selection to the selection. The alias is the
/// name under which the reader reads the value: the alias that the selection
/// writes, or else its name. The names of the selections have not been checked
/// against the schema.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelectionSet<TVariable>(pub BTreeMap<SelectionName, ReaderSelection<TVariable>>);

/// Two selection sets are compared pair by pair, alias first, and two
/// selections are compared field by field, in the order in which the fields are
/// declared here. A change of that order changes the order of the selection
/// sets under a field with `to`, and so the generated files.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelection<TVariable> {
    pub name: SelectableName,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub selection_set: Option<ReaderSelectionSet<TVariable>>,
}

/// A value that a selection passes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Number(NumberLiteralText),
    Boolean(Boolean),
    Object(ObjectArgumentValue<TVariable>),
    List(Vec<ArgumentValue<TVariable>>),
    Wrapper(Box<WrapperArgumentValue<TVariable>>),
    Variant(Box<VariantArgumentValue<TVariable>>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ObjectArgumentValue<TVariable> {
    pub entity: EntityName,
    pub entries: BTreeMap<ValueKeyName, ArgumentValue<TVariable>>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WrapperArgumentValue<TVariable> {
    pub entity: EntityName,
    /// The declared type before substitution distinguishes `Box<T>(T)`
    /// applied to `String` from a wrapper declared with `String`.
    pub declared_payload: IsoType,
    pub payload: ArgumentValue<TVariable>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct VariantArgumentValue<TVariable> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub payload: Option<ArgumentValue<TVariable>>,
}

/// A position in the arguments of the entrypoint whose plan holds the
/// variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariable(pub usize);

/// One argument definition of a field, in the position of its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<IsoType, ParameterTypeError>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParameterTypeError {
    #[error("The parameter type did not parse.")]
    Unparsed,
    #[error("The parameter type has an error.")]
    Invalid,
}

impl From<ParameterTypeError> for Diagnostic {
    fn from(error: ParameterTypeError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

fn parameter_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    slot: &Slot<VariableDeclaration, UnparsedChunkItems>,
    errors: &[WithSpan<ParseError>],
) -> Result<IsoType, ParameterTypeError> {
    let annotation = slot.item.item.type_.reference();
    if slot.extra.is_some() || annotation_is_unparsed(annotation, errors).is_some() {
        return ParameterTypeError::Unparsed.wrap_err();
    }
    resolve_type(db, client, annotation, &mut |_| {})
        .map(IsoType::Entity)
        .map_err(|error| match error {
            TypeResolutionError::Unparsed => ParameterTypeError::Unparsed,
            TypeResolutionError::Invalid => ParameterTypeError::Invalid,
        })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TargetTypeError {
    #[error("The type after `to` did not parse.")]
    Unparsed,
    #[error("The type after `to` has an error.")]
    Invalid,
}

impl From<TargetTypeError> for Diagnostic {
    fn from(error: TargetTypeError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

pub(crate) fn target_detail_of_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
) -> Option<String> {
    let target = declaration.target_type.as_ref()?.as_ref().ok()?;
    if let Some(Ok(_)) = target.item.arguments.as_ref()
        && let Ok(resolved) = target_type(db, client, target, errors)
    {
        return resolved.to_string().wrap_some();
    }
    target.item.name.item.0.to_string().wrap_some()
}

fn target_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    annotation: &WithSpan<TypeAnnotation>,
    errors: &[WithSpan<ParseError>],
) -> Result<EntityType, TargetTypeError> {
    if annotation_is_unparsed(annotation, errors).is_some() {
        return TargetTypeError::Unparsed.wrap_err();
    }
    resolve_type(db, client, annotation, &mut |_| {}).map_err(|error| match error {
        TypeResolutionError::Unparsed => TargetTypeError::Unparsed,
        TypeResolutionError::Invalid => TargetTypeError::Invalid,
    })
}

#[memo]
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<EntityType>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(target) = literal.item.target_type.as_ref() else {
        return None.wrap_ok();
    };
    let annotation = target.as_ref().map_err(|()| TargetTypeError::Unparsed)?;
    target_type(db, client, annotation, literal.parsed.errors.as_slice())
        .map(Some)
        .map_err(Diagnostic::from)
}

pub(crate) fn field_header_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Option<EntityType> {
    let annotation = declaration.parent_type.reference();
    let parent = if annotation_is_unparsed(annotation, errors).is_some() {
        let name = declaration.parent_name();
        if let Err(problem) = entity_validity(db, client, name.item.0) {
            report(problem.validation_error().with_span(name.location));
        }
        check_parsed_annotations(annotation, errors, &mut |parsed| {
            let _ = resolve_type(db, client, parsed, report);
        });
        None
    } else {
        let resolved = resolve_type(db, client, annotation, report).ok();
        if let Some(Ok(arguments)) = annotation.item.arguments.as_ref() {
            report(
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::ParentTypeArguments)
                    .with_span(arguments.location),
            );
            None
        } else {
            resolved
        }
    };
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| list.item.0.iter())
        .filter_map(|slot| slot.item.as_ref().ok())
        .filter(|slot| slot.extra.is_none())
        .map(|slot| slot.item.item.type_.reference())
        .chain(declaration.target_type.iter().flatten())
        .for_each(|annotation| {
            check_parsed_annotations(annotation, errors, &mut |parsed| {
                let _ = resolve_type(db, client, parsed, report);
            });
        });
    parent
}

/// Returns the first argument definition of each name of
/// `field entity.selectable`, in the order of the declaration. `Err` when the
/// field is not defined or when a definition did not parse.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let definitions = argument_list(literal.reference())?;
    first_arguments(field, definitions)
        .map(|definition| {
            let definition = definition?;
            ArgumentDefinition {
                name: definition.item.item.name.item.0,
                type_: parameter_type(db, client, definition, literal.parsed.errors.as_slice()),
            }
            .wrap_ok()
        })
        .collect()
}

#[memo]
pub fn field_argument_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<VariableName>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let definitions = argument_list(literal.reference())?;
    first_arguments(field, definitions)
        .map(|definition| definition.map(|slot| slot.item.item.name.item.0))
        .collect()
}

fn argument_list<'a>(
    literal: &SourceIsoLiteralItem<'a, impl HostLanguage, SelectableDeclaration>,
) -> DiagnosticResult<Option<&'a VariableDeclarationList>> {
    let Some(list) = literal.item.variable_definitions.as_ref() else {
        return None.wrap_ok();
    };
    if let Some(error) = literal.bracket_errors_in(list.location).find(|error| {
        !items_that_parsed(list.item.0.reference())
            .any(|definition| definition.item.type_.location.contains(error.location))
    }) {
        return Diagnostic::new(error.item.to_string(), None).wrap_err();
    }
    list.item.reference().wrap_some().wrap_ok()
}

fn first_arguments(
    key: SelectableKey,
    definitions: Option<&VariableDeclarationList>,
) -> impl Iterator<Item = DiagnosticResult<&Slot<VariableDeclaration, UnparsedChunkItems>>> {
    let mut seen = BTreeSet::new();
    definitions
        .into_iter()
        .flat_map(|list| list.0.iter())
        .map(move |slot| {
            slot.item.as_ref().map_err(|_| {
                Diagnostic::new(
                    format!("An argument definition of `{key}` did not parse."),
                    None,
                )
            })
        })
        .filter(move |definition| match definition {
            Ok(slot) => seen.insert(slot.item.item.name.item.0),
            Err(_) => true,
        })
}

fn unsupported(syntax: IsoSyntax) -> Diagnostic {
    Diagnostic::new(
        ValidationError::UnsupportedIsoSyntax(syntax).to_string(),
        None,
    )
}

#[memo]
pub fn field_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<EntityType> {
    let literal =
        field_literal(db, client, key).ok_or_else(|| field_declaration_diagnostic(key))?;
    let name = bare_parent(literal.item)?;
    let head = named_type_head(db, client, name)
        .dereference()
        .and_then(|head| entity_validity(db, client, name).map(|()| head))
        .map_err(|error| Diagnostic::new(error.validation_error().to_string(), None))?;
    head.apply(Vec::new())
        .map_err(|error| Diagnostic::new(error.to_string(), None))
}

fn bare_parent(declaration: &SelectableDeclaration) -> DiagnosticResult<EntityName> {
    if declaration.parent_type_parameters.is_some() {
        return unsupported(IsoSyntax::ParentTypeParameters).wrap_err();
    }
    if declaration.parent_type.item.arguments.is_some() {
        return unsupported(IsoSyntax::ParentTypeArguments).wrap_err();
    }
    if declaration.type_parameters.is_some() {
        return unsupported(IsoSyntax::FieldTypeParameters).wrap_err();
    }
    declaration.parent_name().item.0.wrap_ok()
}

#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let entity = bare_parent(literal.item)?;
    let Some(selection_set) = literal.item.selection_set.as_ref() else {
        return None.wrap_ok();
    };
    if let Some(error) = literal.bracket_errors_in(selection_set.location).next() {
        return Diagnostic::new(error.item.to_string(), None).wrap_err();
    }
    let scope = field_scope(db, client, field, literal.parsed.errors.as_slice());
    reader_selection_set(
        db,
        client,
        scope,
        entity.wrap_some(),
        selection_set.item.reference(),
    )
    .map(Some)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A selection in the declaration of `{0}` passes arguments that have an error.")]
pub(crate) struct UncheckedArgumentsError(pub SelectableKey);

fn reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: Option<EntityName>,
    selection_set: &SelectionSet,
) -> DiagnosticResult<ReaderSelectionSet<VariableName>> {
    let unparsed = || Diagnostic::new(UnparsedSelectionError(scope.field).to_string(), None);
    selection_set
        .0
        .iter()
        .try_fold(BTreeMap::new(), |mut selections, slot| {
            let selection = slot
                .item
                .as_ref()
                .map_err(|_| unparsed())?
                .item
                .item
                .reference();
            if selection
                .directive_set
                .as_ref()
                .is_some_and(|list| list.item.0.iter().any(Result::is_err))
            {
                return unparsed().wrap_err();
            }
            let alias = selection
                .reader_alias
                .as_ref()
                .map_or(selection.name.item.0, |alias| alias.item.0);
            if let Entry::Vacant(entry) = selections.entry(alias) {
                entry.insert(reader_selection(db, client, scope, parent, selection)?);
            }
            selections.wrap_ok()
        })
        .map(ReaderSelectionSet)
}

fn reader_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: Option<EntityName>,
    selection: &Selection,
) -> DiagnosticResult<ReaderSelection<VariableName>> {
    if selection.type_arguments.is_some() {
        return unsupported(IsoSyntax::SelectionTypeArguments).wrap_err();
    }
    let name = selection.name.item.0.unchecked_conversion();
    let selected = parent.map(|entity| SelectableKey::bare(entity, name));
    let declared = selected.and_then(|selected| {
        field_argument_definitions(db, client, selected)
            .as_deref()
            .ok()
            .map(|definitions| (selected, definitions))
    });
    let arguments = match declared {
        Some((selected, definitions)) => check_arguments(
            db,
            client,
            scope,
            selected,
            definitions,
            selection,
            &mut |_| {},
        ),
        None if selection.arguments.as_ref().is_none_or(|list| {
            list.item.0.is_empty() && parse_error_in(list.location, scope.parse_errors).is_none()
        }) =>
        {
            Vec::new().wrap_some()
        }
        None => None,
    }
    .ok_or_else(|| Diagnostic::new(UncheckedArgumentsError(scope.field).to_string(), None))?;
    ReaderSelection {
        name,
        arguments,
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| {
                let target = selected.and_then(|selected| {
                    selection_set_target(db, client, selected)
                        .as_ref()
                        .ok()
                        .copied()
                });
                reader_selection_set(db, client, scope, target, nested.item.reference())
            })
            .transpose()?,
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use common_lang_types::{
        Diagnostic, DiagnosticResult, EntityName, SelectableName, VariableName,
    };
    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::{EntityHead, IsoType};
    use prelude::Postfix;

    use super::{
        ArgumentDefinition, ArgumentValue, ReaderSelection, ReaderSelectionSet,
        field_argument_definitions, selectable_reader_selection_set,
    };
    use crate::test_profile::{DEMO, TestProfile};
    use crate::validation::SelectableKey;
    use crate::{ClientId, FileMembership, IncludeFile, IsographDb};

    const CLIENT: ClientId = ClientId(1);

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (path, contents) in files {
            db.insert_disk_file(
                path.intern().to(),
                SOURCE_FILE,
                contents.dereference().to_owned(),
            );
        }
        db
    }

    fn key(entity: &str, selectable: &str) -> SelectableKey {
        SelectableKey {
            entity: entity.intern().to::<EntityName>(),
            selectable: selectable.intern().to::<SelectableName>(),
        }
    }

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
        selectable_reader_selection_set(db, CLIENT, field).clone()
    }

    fn argument_definitions_of(sources: &str) -> DiagnosticResult<Vec<ArgumentDefinition>> {
        let db = db_with(&[("src/a.ts", sources)]);
        let field = key("Query", "a");
        field_argument_definitions(db.reference(), CLIENT, field).clone()
    }

    fn primitive(name: &str) -> IsoType {
        IsoType::Entity(
            EntityHead::resolve(name.intern().to(), || None)
                .expect("the fixture names a built-in entity")
                .apply(Vec::new())
                .expect("the fixture names a primitive without parameters"),
        )
    }

    #[test]
    fn the_argument_definitions_of_a_field_are_in_the_order_of_its_declaration() {
        assert_eq!(
            argument_definitions_of("iso(`field Query.a(size: Number, ids: String)`)"),
            vec![
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: primitive("Number").wrap_ok(),
                },
                ArgumentDefinition {
                    name: "ids".intern().to(),
                    type_: primitive("String").wrap_ok(),
                },
            ]
            .wrap_ok()
        );
        assert_eq!(argument_definitions_of("iso(`field Query.a`)"), Ok(vec![]));
    }

    #[test]
    fn the_first_argument_definition_of_a_name_is_used() {
        assert_eq!(
            argument_definitions_of("iso(`field Query.a(size: Number, size: String)`)"),
            ArgumentDefinition {
                name: "size".intern().to(),
                type_: primitive("Number").wrap_ok(),
            }
            .wrap_vec()
            .wrap_ok()
        );
    }

    #[test]
    fn a_field_declared_without_a_selection_set_has_none() {
        let db = db_with(&[("src/HomePage.tsx", DEMO)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("President", "name")),
            None.wrap_ok()
        );
    }

    #[test]
    fn a_field_with_an_empty_selection_set_has_an_empty_reader_selection_set() {
        let sources = "iso(`entity Query`) iso(`field Query.Page {}`) iso(`entrypoint Query.Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "Page")),
            ReaderSelectionSet(BTreeMap::new()).wrap_some().wrap_ok()
        );
    }

    #[test]
    fn equal_selection_sets_at_two_positions_are_equal_reader_selection_sets() {
        let db = db_with(&[
            (
                "src/a.ts",
                "iso(`entity Query`) iso(`field Query.A { user { name }, other }`)",
            ),
            (
                "src/b.ts",
                "\n\n   iso(`field   Query.B   {\n  user { name },\n  other\n}`)",
            ),
        ]);
        let a = declaration_selection_set_of(db.reference(), key("Query", "A"));
        assert_eq!(
            a.as_ref().map(|selection_set| selection_set.is_some()),
            true.wrap_ok()
        );
        assert_eq!(
            a,
            declaration_selection_set_of(db.reference(), key("Query", "B"))
        );
    }

    #[test]
    fn a_selection_that_did_not_parse_at_any_depth_is_an_error() {
        for selection_set in [
            "{ 42 }",
            "{ user, 42 }",
            "{ user { 42 } }",
            "{ user { name { first, 42 } }, other }",
        ] {
            let sources = format!("iso(`entity Query`) iso(`field Query.A {selection_set}`)");
            let db = db_with(&[("src/a.ts", sources.as_str())]);
            assert_eq!(
                declaration_selection_set_of(db.reference(), key("Query", "A")),
                Diagnostic::new(
                    "A selection in the selection set of `Query.A` did not parse.".to_owned(),
                    None
                )
                .wrap_err(),
                "{selection_set}"
            );
        }
    }

    #[test]
    fn an_argument_that_did_not_parse_fails_the_selection_set_and_leftover_keeps_the_selection() {
        let sources = "iso(`entity Query`) iso(`field Query.user(id: Number)`) iso(`field Query.A { user(: 1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "A")),
            Diagnostic::new(
                "A selection in the declaration of `Query.A` passes arguments that have an error."
                    .to_owned(),
                None,
            )
            .wrap_err()
        );
        let sources = "iso(`entity Query`) iso(`field Query.user(id: Number)`) iso(`field Query.A { user(1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "A")),
            ReaderSelectionSet(BTreeMap::from([
                (
                    "user".intern().to(),
                    ReaderSelection {
                        name: "user".intern().to(),
                        arguments: ArgumentValue::Number("1".intern().to()).wrap_vec(),
                        selection_set: None,
                    },
                ),
                (
                    "other".intern().to(),
                    ReaderSelection {
                        name: "other".intern().to(),
                        arguments: Vec::new(),
                        selection_set: None,
                    },
                ),
            ]))
            .wrap_some()
            .wrap_ok()
        );
    }

    fn aliases_and_names(selection_set: &str) -> Vec<(&'static str, &'static str)> {
        let sources = format!("iso(`field Query.A {selection_set}`)");
        let db = db_with(&[("src/a.ts", sources.as_str())]);
        declaration_selection_set_of(db.reference(), key("Query", "A"))
            .expect("the fixture's selection set parses")
            .expect("the fixture's field has a selection set")
            .0
            .iter()
            .map(|(alias, selection)| (alias.lookup(), selection.name.lookup()))
            .collect::<Vec<_>>()
    }

    #[test]
    fn selections_written_in_another_order_are_equal_reader_selection_sets() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`field Query.A { b, a { d, c } }`) iso(`field Query.B { a { c, d }, b }`)",
        )]);
        let a = declaration_selection_set_of(db.reference(), key("Query", "A"));
        assert_eq!(
            a.as_ref().map(|selection_set| selection_set.is_some()),
            true.wrap_ok()
        );
        assert_eq!(
            a,
            declaration_selection_set_of(db.reference(), key("Query", "B"))
        );
    }

    #[test]
    fn selections_are_sorted_by_alias_before_name() {
        assert_eq!(
            aliases_and_names("{ z: a, y: b }"),
            [("y", "b"), ("z", "a")]
        );
    }

    #[test]
    fn two_selections_of_one_field_that_differ_only_in_alias_are_two_selections() {
        assert_eq!(aliases_and_names("{ x: a, a }"), [("a", "a"), ("x", "a")]);
    }

    #[test]
    fn the_first_selection_of_an_alias_is_used() {
        assert_eq!(aliases_and_names("{ a: b, a: c }"), [("a", "b")]);
    }

    #[test]
    fn a_later_selection_of_an_alias_is_not_read() {
        let sources = "iso(`field Query.A { a, a { 42 } }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "A")),
            ReaderSelectionSet(BTreeMap::from([(
                "a".intern().to(),
                ReaderSelection {
                    name: "a".intern().to(),
                    arguments: vec![],
                    selection_set: None,
                },
            )]))
            .wrap_some()
            .wrap_ok()
        );
    }
}
