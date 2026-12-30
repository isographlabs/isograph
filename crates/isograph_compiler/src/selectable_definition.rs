use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, SelectableName, VariableName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{ARRAY, EntityType, IsoType, TypeParameterName, match_parent};
use isograph_parser::{
    EntityDeclaration, IsoLiteralItem, IsographFieldDirectiveList, RecordKeyDeclaration,
    SelectableDeclaration, TypeAnnotation, TypeParameterList, canonical_entity_name,
    canonical_header, canonical_type, canonical_type_parameters, complete, every_item,
    items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::declaration::{
    check_type, invalid_type, type_parameter_names, unchecked_type, unparsed_type,
};
use crate::declaration_index::definitions_of_name;
use crate::directive_set::{
    Directive, DisposableDirectiveSet, EmptyDirectiveSet, SelectableDeclarationDirectiveSet,
    directive_parameters, written_description,
};
use crate::entity_definition::declared_type_parameters;
use crate::field_declaration::{
    ParameterSignature, declared_parent, field_declaration_diagnostic, parameter_source,
    unparsed_argument_definition,
};
use crate::plugin::{FieldParameter, PluginFieldId, plugin_field};
use crate::resolve_selection::{definition_with_key, record_type};
use crate::schema::{Selectable, SelectableKind, declared_keys, literal_item};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, FieldOwner, IsographDb, LiteralId,
    ParameterSource, SelectableKey, written_field_name,
};

/// Where a selectable is defined. The order is the order of the definitions:
/// the first one of a name counts, and each later one is an error. A plugin is
/// first, so the error is at the literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SelectableDefinitionId {
    Plugin(PluginFieldId),
    Literal(LiteralId),
}

/// A definition of a selectable. Its text is the parent and the name as they
/// are written, like `Edge<T>.node`.
#[derive(Clone, Copy, Debug, derive_more::Display)]
#[display("{}.{}", self.parent_text(), self.name())]
pub enum SelectableDefinition<'db> {
    /// A `field` literal.
    Field(&'db SelectableDeclaration),
    /// A member of a `struct`.
    Member((&'db EntityDeclaration, &'db RecordKeyDeclaration)),
    Plugin(PluginField<'db>),
}

/// A `Field` of a plugin without its function.
#[derive(Clone, Copy, Debug)]
pub struct PluginField<'db> {
    pub name: SelectableName,
    pub parent: &'db IsoType,
    pub parameters: &'db [FieldParameter],
    pub target: Option<&'db IsoType>,
    pub directive_set: SelectableDeclarationDirectiveSet,
}

/// A parameter of a selectable. Nobody has checked its type.
#[derive(Clone, Debug)]
pub(crate) struct SelectableParameter {
    pub name: VariableName,
    /// `Err` when a part of the type did not parse.
    pub type_: Result<IsoType, ()>,
    /// `Err` when text that did not parse follows the name, because it can be
    /// `@global`.
    pub source: Result<ParameterSource, ()>,
    pub description: Option<DescriptionValue>,
}

/// The function that constructs the value of a selectable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableFunction {
    /// The function that the project passes to the `field` literal.
    Attached,
    /// Reads the member. Its value is the record of a nested selection.
    SelectMember,
    /// Reads the member. Each item of its value is a record.
    SelectListMember,
    /// A function of the plugin.
    Plugin,
}

/// The definition of `name` with the ID `id`.
pub(crate) fn definition_with_id<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    id: SelectableDefinitionId,
    name: SelectableName,
) -> Option<SelectableDefinition<'_>> {
    match id {
        SelectableDefinitionId::Plugin(id) => {
            let field = plugin_field(db, client, id.plugin, id.owner, name).as_ref()?;
            SelectableDefinition::Plugin(PluginField {
                name,
                parent: field.parent.reference(),
                parameters: field.parameters.as_slice(),
                target: field.target.as_ref(),
                directive_set: field.directive_set,
            })
            .wrap_some()
        }
        SelectableDefinitionId::Literal(literal) => {
            let source = literal_item(db, literal)?.selectable(name)?;
            source.item.item.wrap_some()
        }
    }
}

/// The definitions in a literal, in its order, each at the location of its
/// name. A struct with an error can define a name twice.
pub(crate) fn definitions_in_item(
    item: &IsoLiteralItem,
) -> impl Iterator<Item = WithSpan<SelectableDefinition<'_>>> {
    let (field, entity) = match item {
        IsoLiteralItem::Selectable(field) => {
            let definition = SelectableDefinition::Field(field);
            (definition.with_span(field.name.location).wrap_some(), None)
        }
        IsoLiteralItem::Entity(entity) => (None, entity.wrap_some()),
        IsoLiteralItem::Loadable(_) => (None, None),
    };
    let members = entity.into_iter().flat_map(|entity| {
        declared_keys(entity)
            .map(move |key| SelectableDefinition::Member((entity, key)).with_span(key.key.location))
    });
    field.into_iter().chain(members)
}

impl<'db> SelectableDefinition<'db> {
    pub(crate) fn name(self) -> SelectableName {
        match self {
            Self::Field(field) => field.name.item.0,
            Self::Member((_, member)) => member.key.item.0.unchecked_conversion(),
            Self::Plugin(field) => field.name,
        }
    }

    pub fn parent_name(self) -> EntityName {
        match self {
            Self::Field(field) => field.parent_name().item.0,
            Self::Member((entity, _)) => entity.name.item.0,
            Self::Plugin(field) => written_name(field.parent),
        }
    }

    /// The type of the parent. Its type parameters stay parameters.
    pub(crate) fn parent<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<IsoType> {
        match self {
            Self::Field(field) => declared_parent(db, client, field),
            Self::Member((entity, _)) => {
                let parameters = declared_type_parameters(entity).map_err(|()| unparsed_type())?;
                IsoType::Entity(EntityType::declared(
                    entity.name.item.0,
                    parameters.reference(),
                ))
                .wrap_ok()
            }
            Self::Plugin(field) => field.parent.clone().wrap_ok(),
        }
    }

    /// The parent as it is written, like `Edge<T>`.
    fn parent_text(self) -> String {
        match self {
            Self::Field(field) => canonical_type(field.parent_type.item.reference()),
            Self::Member((entity, _)) => canonical_entity_name(entity),
            Self::Plugin(field) => field.parent.to_string(),
        }
    }

    /// The type parameters of the parent, the parent and the name, like
    /// `field<T> Edge<T>.node`.
    pub(crate) fn header(self) -> String {
        match self {
            Self::Field(field) => canonical_header(field),
            Self::Member((entity, _)) => {
                let list = entity.type_parameters.as_ref();
                let parameters = list
                    .and_then(|list| list.as_ref().ok())
                    .map_or_else(String::new, |list| {
                        canonical_type_parameters(list.item.reference())
                    });
                format!("field{parameters} {self}")
            }
            Self::Plugin(_) => {
                let names = self
                    .parent_type_parameters()
                    .unwrap_or_default()
                    .iter()
                    .map(TypeParameterName::to_string)
                    .collect::<Vec<_>>();
                if names.is_empty() {
                    format!("field {self}")
                } else {
                    format!("field<{}> {self}", names.join(", "))
                }
            }
        }
    }

    /// The names of the type parameters of the parent. `Err` has the names that
    /// parsed when a part of the list did not.
    pub(crate) fn parent_type_parameters(
        self,
    ) -> Result<IndexSet<TypeParameterName>, IndexSet<TypeParameterName>> {
        let list = match self {
            Self::Field(field) => boxed_type_parameters(field.parent_type_parameters.as_ref()),
            Self::Member((entity, _)) => entity.type_parameters.as_ref().map(|list| {
                list.as_ref()
                    .ok()
                    .map(|list| list.item.reference())
                    .ok_or(())
            }),
            Self::Plugin(field) => {
                // A type matches itself with each of its type parameters bound.
                let bindings = match_parent(field.parent, field.parent);
                return bindings
                    .into_iter()
                    .flat_map(BTreeMap::into_keys)
                    .collect::<IndexSet<_>>()
                    .wrap_ok();
            }
        };
        type_parameter_names(list).map_err(|()| parameter_names(list).collect())
    }

    /// The type parameters after the name. `Err` when the list did not parse.
    pub(crate) fn type_parameters(self) -> Option<Result<&'db TypeParameterList, ()>> {
        match self {
            Self::Field(field) => boxed_type_parameters(field.type_parameters.as_ref()),
            Self::Member(_) | Self::Plugin(_) => None,
        }
    }

    /// `Err` is a parameter that did not parse.
    pub(crate) fn parameters(self) -> Vec<Result<SelectableParameter, ()>> {
        match self {
            Self::Field(field) => {
                let type_parameters = field_parameters(self);
                let list = field.variable_definitions.iter();
                list.flat_map(|list| list.item.0.iter())
                    .map(|slot| {
                        let parameter = slot.item.as_ref().map_err(|_| ())?;
                        let parameter = parameter.item.item.reference();
                        let annotation = parameter.type_.item.reference();
                        SelectableParameter {
                            name: parameter.name.item.0,
                            type_: unchecked_type(type_parameters.as_slice(), annotation),
                            source: complete([slot])
                                .ok_or(())
                                .and_then(|()| parameter_source(parameter).map_err(|_| ())),
                            description: written_description(parameter.directive_set.as_ref()),
                        }
                        .wrap_ok()
                    })
                    .collect()
            }
            Self::Member(_) => Vec::new(),
            Self::Plugin(field) => {
                let parameters = field.parameters.iter();
                parameters
                    .map(|parameter| {
                        SelectableParameter {
                            name: parameter.name,
                            type_: parameter.type_.clone().wrap_ok(),
                            source: parameter.source.wrap_ok(),
                            description: None,
                        }
                        .wrap_ok()
                    })
                    .collect()
            }
        }
    }

    /// The type after `to`, or the type of the member.
    pub(crate) fn type_<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Option<IsoType>> {
        let annotation = match self {
            Self::Field(field) => match field.target_type.as_ref() {
                None => return None.wrap_ok(),
                Some(target) => target.as_ref().map_err(|()| unparsed_type())?,
            },
            Self::Member((_, member)) => member.type_.reference(),
            Self::Plugin(field) => {
                let parameters = field_parameters(self);
                return field
                    .target
                    .map(|target| check_type(db, client, parameters.as_slice(), target))
                    .transpose()
                    .map_err(|_| invalid_type());
            }
        };
        record_type(db, client, field_parameters(self).as_slice(), annotation).map(Some)
    }

    /// The type of the records that a nested selection reads.
    pub(crate) fn target_type<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<Option<IsoType>> {
        match self {
            Self::Member((_, member))
                if self.function() == SelectableFunction::SelectListMember =>
            {
                let item = only_type_argument(member.type_.reference());
                let item = item.ok_or_else(unparsed_type)?;
                record_type(db, client, field_parameters(self).as_slice(), item).map(Some)
            }
            Self::Field(_) | Self::Member(_) | Self::Plugin(_) => self.type_(db, client),
        }
    }

    pub(crate) fn function(self) -> SelectableFunction {
        match self {
            Self::Field(_) => SelectableFunction::Attached,
            Self::Member((_, member)) if member.type_.item.name.item.0 == *ARRAY => {
                SelectableFunction::SelectListMember
            }
            Self::Member(_) => SelectableFunction::SelectMember,
            Self::Plugin(_) => SelectableFunction::Plugin,
        }
    }

    pub(crate) fn directive_set(self) -> Option<&'db WithSpan<IsographFieldDirectiveList>> {
        match self {
            Self::Field(field) => field.directive_set.as_ref(),
            Self::Member((_, member)) => member.directive_set.as_ref(),
            Self::Plugin(_) => None,
        }
    }

    pub(crate) fn description(self) -> Option<DescriptionValue> {
        written_description(self.directive_set())
    }
}

/// The name in front of the type arguments, also if it is a type parameter.
pub(crate) fn written_name(type_: &IsoType) -> EntityName {
    match type_ {
        IsoType::Entity(entity) => entity.name(),
        IsoType::Parameter(name) => name.unchecked_conversion(),
    }
}

fn boxed_type_parameters(
    list: Option<&Result<WithSpan<Box<TypeParameterList>>, ()>>,
) -> Option<Result<&TypeParameterList, ()>> {
    list.map(|list| list.as_ref().ok().map(|list| list.item.as_ref()).ok_or(()))
}

/// `X` of `Array<X>`.
fn only_type_argument(annotation: &WithSpan<TypeAnnotation>) -> Option<&WithSpan<TypeAnnotation>> {
    let list = annotation.item.arguments.as_ref()?.as_ref().ok()?;
    let arguments = every_item(list.item.0.iter())?;
    let [argument] = arguments.as_slice() else {
        return None;
    };
    argument.dereference().wrap_some()
}

/// The first definition with the key `field`.
pub(crate) fn field_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableDefinition<'_>> {
    definition_with_key(db, client, field)
        .and_then(|id| definition_with_id(db, client, id, field.selectable))
        .ok_or_else(|| field_declaration_diagnostic(field))
}

/// The parent type of each definition of `name` on `owner` or on a type
/// parameter, in path order. `None` when the parent has an error.
#[memo]
pub(crate) fn field_parents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> Vec<Option<IsoType>> {
    definitions_of_name(db, client, owner, name)
        .iter()
        .map(|id| {
            let definition = definition_with_id(db, client, id.dereference(), name)?;
            definition.parent(db, client).ok()
        })
        .collect()
}

#[memo]
pub fn field_header<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<String> {
    let definition = field_definition(db, client, key)?;
    definition.header().wrap_ok()
}

/// A name that both lists of a field declare is only in `parent`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldTypeParameters {
    pub parent: Box<Slice<TypeParameterName>>,
    pub own: Box<Slice<TypeParameterName>>,
}

#[memo]
pub fn field_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<FieldTypeParameters> {
    let definition = field_definition(db, client, key)?;
    let unparsed = || {
        Diagnostic::new(
            format!("A type parameter list of `{definition}` did not parse."),
            None,
        )
    };
    let parent = definition.parent_type_parameters();
    let parent = parent.map_err(|_| unparsed())?;
    let own = type_parameter_names(definition.type_parameters());
    let mut own = own.map_err(|()| unparsed())?;
    own.retain(|name| !parent.contains(name));
    FieldTypeParameters {
        parent: parent.into_boxed_slice(),
        own: own.into_boxed_slice(),
    }
    .wrap_ok()
}

/// The parameters of `field`, in order. `Err` when one did not parse.
#[memo]
pub fn field_parameter_signatures<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Vec<Result<ParameterSignature, ()>> {
    let Ok(definition) = field_definition(db, client, field) else {
        return Vec::new();
    };
    let parameters = definition.parameters().into_iter();
    parameters
        .map(|parameter| {
            parameter.map(|parameter| ParameterSignature {
                name: parameter.name,
                type_: parameter
                    .type_
                    .map_or_else(|()| "?".to_owned(), |type_| type_.to_string()),
                source: parameter.source,
                description: parameter.description,
            })
        })
        .collect()
}

/// The parameters of `field` whose position in a selection is known, in order.
/// A parameter that can be a global but is not known to be one has no known
/// position, and neither has any parameter after it. `Err` when the field is
/// not defined. Each is the parameter at the same index in
/// `field_parameter_signatures`, which can have more items.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>> {
    let definition = field_definition(db, client, field)?;
    let type_parameters = field_parameters(definition);
    let parameters = definition.parameters().into_iter();
    parameters
        .map_while(|parameter| {
            let parameter = parameter.ok()?;
            ArgumentDefinition {
                name: parameter.name,
                source: parameter.source.ok()?.wrap_ok(),
                type_: checked_type(db, client, type_parameters.as_slice(), parameter.type_),
            }
            .wrap_some()
        })
        .collect::<Vec<_>>()
        .wrap_ok()
}

#[memo]
pub fn field_argument_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<(VariableName, ParameterSource)>> {
    let parameters = field_definition(db, client, field)?.parameters();
    parameters
        .into_iter()
        .map(|parameter| {
            let parameter = parameter?;
            (parameter.name, parameter.source?).wrap_ok()
        })
        .collect::<Result<_, ()>>()
        .map_err(|()| unparsed_argument_definition(written_field_name(db, client, field)))
}

/// The parameters of `field` with `@global`, and their types. One whose type
/// has an error is left out.
#[memo]
pub(crate) fn global_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<BTreeSet<(VariableName, IsoType)>> {
    let parameters = field_definition(db, client, field)?.parameters();
    parameters
        .into_iter()
        .flatten()
        .filter(|parameter| parameter.source == Ok(ParameterSource::Global))
        .filter_map(|parameter| {
            // The type of a global cannot contain a type parameter.
            let type_ = checked_type(db, client, Slice::new(), parameter.type_).ok()?;
            (parameter.name, type_).wrap_some()
        })
        .collect::<BTreeSet<_>>()
        .wrap_ok()
}

/// The type after `to`, or the type of the member, as it is declared. `None`
/// and `Some(Err(_))` are as in `field_target`.
#[memo]
pub fn field_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<DiagnosticResult<IsoType>> {
    field_definition(db, client, field)
        .and_then(|definition| definition.type_(db, client))
        .transpose()
}

/// The record that a selection set on `field` reads. `None` when the field has
/// no `to`. `Some(Err(_))` when the type has an error, and when no definition
/// has this key. For a member of the type `Array<X>` this is `X`.
#[memo]
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<DiagnosticResult<IsoType>> {
    field_definition(db, client, field)
        .and_then(|definition| definition.target_type(db, client))
        .transpose()
}

#[memo]
pub fn field_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableFunction> {
    field_definition(db, client, field)?.function().wrap_ok()
}

#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let definition = field_definition(db, client, field)?;
    if let SelectableDefinition::Plugin(field) = definition {
        return field.directive_set.wrap_ok();
    }
    let Some(list) = definition.directive_set() else {
        return SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}).wrap_ok();
    };
    let disposable = directive_parameters(list.item.reference(), Directive::Disposable.name())?;
    match disposable {
        Some(disposable) => {
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet { disposable })
        }
        None => SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
    }
    .wrap_ok()
}

#[memo]
pub fn selectable_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Selectable> {
    field_definition(db, client, key).map(|definition| selectable_of_declaration(key, definition))
}

fn selectable_of_declaration(
    key: SelectableKey,
    definition: SelectableDefinition<'_>,
) -> Selectable {
    Selectable {
        key,
        parent_entity: definition.parent_name(),
        description: definition.description(),
        kind: selectable_kind_of_declaration(definition),
    }
}

fn selectable_kind_of_declaration(definition: SelectableDefinition<'_>) -> SelectableKind {
    match definition {
        SelectableDefinition::Field(field) => match field.target_type.as_ref() {
            None => SelectableKind::Opaque,
            Some(target) => {
                SelectableKind::To(target.as_ref().ok().map(|target| target.item.name.item.0))
            }
        },
        SelectableDefinition::Member((_, member)) => {
            SelectableKind::To(member.type_.item.name.item.0.wrap_some())
        }
        SelectableDefinition::Plugin(field) => match field.target {
            None => SelectableKind::Opaque,
            Some(target) => SelectableKind::To(written_name(target).wrap_some()),
        },
    }
}

pub(crate) fn parameter_names(
    list: Option<Result<&TypeParameterList, ()>>,
) -> impl Iterator<Item = TypeParameterName> {
    list.into_iter()
        .flatten()
        .flat_map(|list| items_that_parsed(list.0.reference()))
        .map(|parameter| parameter.item.0)
}

pub(crate) fn parent_parameters(
    definition: SelectableDefinition<'_>,
) -> IndexSet<TypeParameterName> {
    let (Ok(names) | Err(names)) = definition.parent_type_parameters();
    names
}

pub(crate) fn field_parameters(
    definition: SelectableDefinition<'_>,
) -> IndexSet<TypeParameterName> {
    let mut names = parent_parameters(definition);
    names.extend(parameter_names(definition.type_parameters()));
    names
}

fn checked_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    type_: Result<IsoType, ()>,
) -> DiagnosticResult<IsoType> {
    let type_ = type_.map_err(|()| unparsed_type())?;
    check_type(db, client, type_parameters, type_.reference()).map_err(|_| invalid_type())
}
