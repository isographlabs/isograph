use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, SelectableName, ValueKeyName,
    VariableName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{ARRAY, EntityType, IsoType, TypeParameterName, match_parent};
use isograph_parser::{
    IsoLiteralItem, IsographFieldDirectiveList, SelectableDeclaration, complete,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::WithSpan;

use crate::declaration::{
    TypeParameterNames, check_type, every_parameter_parsed, invalid_type, names_that_parsed,
    type_parameter_list, type_parameter_names, unchecked_type, unparsed_type,
};
use crate::declaration_index::definitions_of_name;
use crate::directive_set::{
    Directive, DisposableDirectiveSet, EmptyDirectiveSet, SelectableDeclarationDirectiveSet,
    directive_parameters, written_description,
};
use crate::entity_definition::{Member, declared_key, named_type_parameters};
use crate::field_declaration::{
    ParameterSignature, field_declaration_diagnostic, parameter_source,
    unparsed_argument_definition,
};
use crate::plugin::{
    ExportOfPlugin, Field, PluginFieldId, PluginFile, PluginKeyId, PluginName, plugin_field,
    plugin_field_with_files,
};
use crate::resolve_selection::definition_with_key;
use crate::schema::{SelectableKind, literal_item};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, FieldOwner, IsographDb, LiteralId,
    ParameterSource, SelectableKey, written_field_name,
};

/// Where a selectable is defined. The order is the order of the definitions:
/// the first one of a name counts, and each later one is an error. A plugin is
/// first, so the error is at the literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SelectableDefinitionId {
    /// A key of a struct that a plugin defines.
    PluginKey(PluginKeyId),
    Plugin(PluginFieldId),
    Literal(LiteralId),
}

impl SelectableDefinitionId {
    pub(crate) fn plugin(self) -> Option<PluginName> {
        match self {
            Self::PluginKey(PluginKeyId { plugin, .. })
            | Self::Plugin(PluginFieldId { plugin, .. }) => plugin.wrap_some(),
            Self::Literal(_) => None,
        }
    }

    pub(crate) fn literal(self) -> Option<LiteralId> {
        match self {
            Self::PluginKey(_) | Self::Plugin(_) => None,
            Self::Literal(literal) => literal.wrap_some(),
        }
    }
}

/// A definition of a selectable, the same for every source. It has no
/// positions, and nobody has checked that the entities in its types exist.
#[derive(Debug, PartialEq, Eq)]
struct SelectableDefinition {
    /// The type of the parent. Its type parameters stay parameters. `Err` when
    /// a part of it did not parse, as in each type below.
    parent: Result<IsoType, ()>,
    parent_type_parameters: TypeParameterNames,
    /// The type parameters after the name.
    type_parameters: TypeParameterNames,
    /// `false` when text that did not parse can declare another type parameter
    /// after the name, as in `<T U>`.
    every_type_parameter_parsed: bool,
    /// `Err` is a parameter that did not parse.
    parameters: Vec<Result<SelectableParameter, ()>>,
    /// The type after `to`, or the type of the member.
    target: Option<Result<IsoType, ()>>,
    directive_set: DiagnosticResult<SelectableDeclarationDirectiveSet>,
    description: Option<DescriptionValue>,
    function: SelectableFunction,
}

#[derive(Debug, PartialEq, Eq)]
struct SelectableParameter {
    name: VariableName,
    type_: Result<IsoType, ()>,
    /// `Err` when text that did not parse follows the name, because it can be
    /// `@global`.
    source: Result<ParameterSource, ()>,
    description: Option<DescriptionValue>,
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
    /// The function of the plugin that defines the selectable.
    Plugin(ExportOfPlugin),
}

fn definition_of_literal(declaration: &SelectableDeclaration) -> SelectableDefinition {
    let parent_list = type_parameter_list(declaration.parent_type_parameters.as_ref());
    let parent_type_parameters = type_parameter_names(parent_list);
    let own_list = type_parameter_list(declaration.type_parameters.as_ref());
    let type_parameters = type_parameter_names(own_list);
    let scope = scope(&parent_type_parameters, &type_parameters);
    let parameters = declaration.variable_definitions.iter();
    let parameters = parameters
        .flat_map(|list| list.item.0.iter())
        .map(|slot| {
            let parameter = slot.item.as_ref().map_err(|_| ())?;
            let parameter = parameter.item.item.reference();
            SelectableParameter {
                name: parameter.name.item.0,
                type_: unchecked_type(scope.as_slice(), parameter.type_.item.reference()),
                source: complete([slot])
                    .ok_or(())
                    .and_then(|()| parameter_source(parameter).map_err(|_| ())),
                description: written_description(parameter.directive_set.as_ref()),
            }
            .wrap_ok()
        })
        .collect();
    let target = declaration.target_type.as_ref().map(|target| {
        let target = target.as_ref().map_err(Postfix::dereference)?;
        unchecked_type(scope.as_slice(), target.item.reference())
    });
    SelectableDefinition {
        parent: unchecked_type(
            names_that_parsed(parent_type_parameters.reference()),
            declaration.parent_type.item.reference(),
        ),
        parent_type_parameters,
        type_parameters,
        every_type_parameter_parsed: every_parameter_parsed(own_list),
        parameters,
        target,
        directive_set: declared_directive_set(declaration.directive_set.as_ref()),
        description: written_description(declaration.directive_set.as_ref()),
        function: SelectableFunction::Attached,
    }
}

fn definition_of_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    key: ValueKeyName,
) -> Option<SelectableDefinition> {
    let Member { type_, description } = declared_key(db, client, entity, key).as_ref()?;
    let parent_type_parameters = named_type_parameters(db, client, entity)?;
    let parent = EntityType::declared(entity, parent_type_parameters);
    let is_list = matches!(type_, Ok(IsoType::Entity(type_)) if type_.name() == *ARRAY);
    SelectableDefinition {
        parent: IsoType::Entity(parent).wrap_ok(),
        parent_type_parameters: parent_type_parameters
            .to::<Box<Slice<TypeParameterName>>>()
            .wrap_ok(),
        type_parameters: IndexSet::new().into_boxed_slice().wrap_ok(),
        every_type_parameter_parsed: true,
        parameters: Vec::new(),
        target: type_.clone().wrap_some(),
        // Only a `field` accepts `@disposable`.
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}).wrap_ok(),
        description: description.dereference(),
        function: if is_list {
            SelectableFunction::SelectListMember
        } else {
            SelectableFunction::SelectMember
        },
    }
    .wrap_some()
}

fn definition_of_plugin_field(plugin: PluginName, field: &Field) -> SelectableDefinition {
    let parameters = field.parameters.iter();
    let parameters = parameters
        .map(|parameter| {
            SelectableParameter {
                name: parameter.name,
                type_: parameter.type_.clone().wrap_ok(),
                source: parameter.source.wrap_ok(),
                description: None,
            }
            .wrap_ok()
        })
        .collect();
    SelectableDefinition {
        parent: field.parent.clone().wrap_ok(),
        parent_type_parameters: type_parameters_in(field.parent.reference())
            .into_boxed_slice()
            .wrap_ok(),
        type_parameters: field
            .type_parameters
            .iter()
            .copied()
            .collect::<IndexSet<_>>()
            .into_boxed_slice()
            .wrap_ok(),
        every_type_parameter_parsed: true,
        parameters,
        target: field.target.clone().map(Ok),
        directive_set: field.directive_set.wrap_ok(),
        description: field.description,
        function: SelectableFunction::Plugin(ExportOfPlugin {
            plugin,
            export: field.function,
        }),
    }
}

pub(crate) fn type_parameters_in(parent: &IsoType) -> IndexSet<TypeParameterName> {
    // A type matches itself with each of its type parameters bound.
    match_parent(parent, parent)
        .into_iter()
        .flat_map(BTreeMap::into_keys)
        .collect()
}

fn declared_directive_set(
    list: Option<&WithSpan<IsographFieldDirectiveList>>,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let Some(list) = list else {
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

/// The type parameters that the types of a definition can use.
fn scope(parent: &TypeParameterNames, own: &TypeParameterNames) -> IndexSet<TypeParameterName> {
    let own = names_that_parsed(own);
    names_that_parsed(parent)
        .iter()
        .chain(own)
        .copied()
        .collect()
}

impl SelectableDefinition {
    /// `type_`, which is a part of the definition, or an error when an entity
    /// in it does not exist or does not take these type arguments.
    fn checked<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        type_: Result<&IsoType, &()>,
    ) -> DiagnosticResult<IsoType> {
        let scope = scope(&self.parent_type_parameters, &self.type_parameters);
        checked_type(db, client, scope.as_slice(), type_)
    }
}

/// The name in front of the type arguments, also if it is a type parameter.
pub fn written_name(type_: &IsoType) -> EntityName {
    match type_ {
        IsoType::Entity(entity) => entity.name(),
        IsoType::Parameter(name) => name.unchecked_conversion(),
    }
}

/// `X` of `Array<X>`.
fn only_type_argument(type_: &IsoType) -> Option<&IsoType> {
    let IsoType::Entity(entity) = type_ else {
        return None;
    };
    let [argument] = entity.arguments() else {
        return None;
    };
    argument.wrap_some()
}

/// The definition of `name` with the ID `id`.
#[memo]
fn definition_with_id<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    id: SelectableDefinitionId,
    name: SelectableName,
) -> Option<SelectableDefinition> {
    match id {
        SelectableDefinitionId::PluginKey(PluginKeyId { entity, .. }) => {
            definition_of_key(db, client, entity, name.unchecked_conversion())
        }
        SelectableDefinitionId::Plugin(id) => plugin_field(db, client, id.plugin, id.owner, name)
            .as_ref()
            .ok()?
            .as_ref()
            .map(|field| definition_of_plugin_field(id.plugin, field)),
        SelectableDefinitionId::Literal(literal) => match literal_item(db, literal)?.item {
            IsoLiteralItem::Selectable(field) => definition_of_literal(field).wrap_some(),
            IsoLiteralItem::Entity(entity) => {
                definition_of_key(db, client, entity.name.item.0, name.unchecked_conversion())
            }
            IsoLiteralItem::Loadable(_) => None,
        },
    }
}

/// The first definition with the key `field`.
fn field_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<&SelectableDefinition> {
    definition_with_key(db, client, field)
        .and_then(|id| definition_with_id(db, client, id, field.selectable).as_ref())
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
            let definition = definition_with_id(db, client, id.dereference(), name).as_ref()?;
            let parent = definition.parent.as_ref();
            definition.checked(db, client, parent).ok()
        })
        .collect()
}

/// The type parameters of the parent, the parent and the name, like
/// `field<T> Edge<T>.node`.
#[memo]
pub fn field_header<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<String> {
    let definition = field_definition(db, client, key)?;
    let parameters = names_that_parsed(definition.parent_type_parameters.reference())
        .iter()
        .map(TypeParameterName::to_string)
        .collect::<Vec<_>>();
    let field = written_field_name(db, client, key);
    if parameters.is_empty() {
        format!("field {field}")
    } else {
        format!("field<{}> {field}", parameters.join(", "))
    }
    .wrap_ok()
}

/// The type parameters of the parent of `field`.
#[memo]
pub fn parent_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Box<Slice<TypeParameterName>>> {
    let definition = field_definition(db, client, field)?;
    let names = definition.parent_type_parameters.clone();
    names.map_err(|_| unparsed_type_parameters(db, client, field))
}

/// The type parameters after the name of `field`. One that the parent also has
/// is left out.
#[memo]
pub fn field_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Box<Slice<TypeParameterName>>> {
    let definition = field_definition(db, client, field)?;
    let own = definition.type_parameters.as_ref();
    let own = own.map_err(|_| unparsed_type_parameters(db, client, field))?;
    let parent = names_that_parsed(definition.parent_type_parameters.reference());
    own.iter()
        .filter(|name| parent.iter().all(|other| other != *name))
        .copied()
        .collect::<IndexSet<_>>()
        .into_boxed_slice()
        .wrap_ok()
}

fn unparsed_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Diagnostic {
    let field = written_field_name(db, client, field);
    Diagnostic::new(
        format!("A type parameter list of `{field}` did not parse."),
        None,
    )
}

/// `false` when text that did not parse can declare another type parameter
/// after the name of `field`.
#[memo]
pub(crate) fn every_field_type_parameter_parsed<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> bool {
    let definition = field_definition(db, client, field);
    definition.is_ok_and(|definition| definition.every_type_parameter_parsed)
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
    let parameters = definition.parameters.iter();
    parameters
        .map(|parameter| {
            let parameter = parameter.as_ref().map_err(Postfix::dereference)?;
            ParameterSignature {
                name: parameter.name,
                type_: match parameter.type_.as_ref() {
                    Ok(type_) => type_.to_string(),
                    Err(()) => "?".to_owned(),
                },
                source: parameter.source,
                description: parameter.description,
            }
            .wrap_ok()
        })
        .collect()
}

/// The parameter at `index` in `field_parameter_signatures`.
#[memo]
pub fn field_parameter_signature<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    index: usize,
) -> Option<ParameterSignature> {
    let signatures = field_parameter_signatures(db, client, field);
    signatures.get(index)?.clone().ok()
}

/// The description of each parameter of `field` that parsed, in order.
#[memo]
pub fn field_parameter_descriptions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<Option<DescriptionValue>>> {
    let parameters = field_definition(db, client, field)?.parameters.iter();
    let descriptions = parameters.flatten().map(|parameter| parameter.description);
    descriptions.collect::<Vec<_>>().wrap_ok()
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
    let parameters = definition.parameters.iter();
    parameters
        .map_while(|parameter| {
            let parameter = parameter.as_ref().ok()?;
            ArgumentDefinition {
                name: parameter.name,
                source: parameter.source.ok()?.wrap_ok(),
                type_: definition.checked(db, client, parameter.type_.as_ref()),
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
    let parameters = field_definition(db, client, field)?.parameters.iter();
    parameters
        .map(|parameter| {
            let parameter = parameter.as_ref().map_err(Postfix::dereference)?;
            (parameter.name, parameter.source?).wrap_ok()
        })
        .collect::<Result<_, ()>>()
        .map_err(|()| unparsed_argument_definition(written_field_name(db, client, field)))
}

#[memo]
pub fn field_has_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<bool> {
    let names = field_argument_names(db, client, field).clone_err()?;
    (!names.is_empty()).wrap_ok()
}

/// `true` when a selection of `field` has to pass a value.
#[memo]
pub(crate) fn field_takes_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<bool> {
    let names = field_argument_names(db, client, field).clone_err()?;
    let mut sources = names.iter().map(|(_, source)| source.dereference());
    sources
        .any(|source| source == ParameterSource::Caller)
        .wrap_ok()
}

/// The parameters of `field` with `@global`, and their types. One whose type
/// has an error is left out.
#[memo]
pub(crate) fn global_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<BTreeSet<(VariableName, IsoType)>> {
    let parameters = field_definition(db, client, field)?.parameters.iter();
    parameters
        .flatten()
        .filter(|parameter| parameter.source == Ok(ParameterSource::Global))
        .filter_map(|parameter| {
            // The type of a global cannot contain a type parameter.
            let type_ = parameter.type_.as_ref();
            let type_ = checked_type(db, client, Slice::new(), type_).ok()?;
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
    let definition = match field_definition(db, client, field) {
        Ok(definition) => definition,
        Err(error) => return error.wrap_err().wrap_some(),
    };
    let target = definition.target.as_ref()?.as_ref();
    definition.checked(db, client, target).wrap_some()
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
    let definition = match field_definition(db, client, field) {
        Ok(definition) => definition,
        Err(error) => return error.wrap_err().wrap_some(),
    };
    let target = definition.target.as_ref()?.as_ref();
    let record = match definition.function {
        SelectableFunction::SelectListMember => {
            target.and_then(|list| only_type_argument(list).ok_or(&()))
        }
        SelectableFunction::Attached
        | SelectableFunction::SelectMember
        | SelectableFunction::Plugin(_) => target,
    };
    definition.checked(db, client, record).wrap_some()
}

#[memo]
pub fn field_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableFunction> {
    field_definition(db, client, field)?.function.wrap_ok()
}

/// The files that a plugin returns with `field`.
pub fn field_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(PluginName, &[PluginFile<TProfile::HostLanguage>])> {
    let Some(SelectableDefinitionId::Plugin(PluginFieldId { plugin, owner })) =
        definition_with_key(db, client, field)
    else {
        return None;
    };
    let field = plugin_field_with_files(db, client, plugin, owner, field.selectable);
    let field = field.as_ref().ok()?.as_ref()?;
    (plugin, field.files.as_slice()).wrap_some()
}

#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    field_definition(db, client, field)?.directive_set.clone()
}

#[memo]
pub fn field_description<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<DescriptionValue>> {
    field_definition(db, client, field)?.description.wrap_ok()
}

#[memo]
pub fn selectable_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<SelectableKind> {
    match field_definition(db, client, key)?.target.as_ref() {
        None => SelectableKind::Opaque,
        Some(target) => SelectableKind::To(target.as_ref().ok().map(written_name)),
    }
    .wrap_ok()
}

fn checked_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    type_: Result<&IsoType, &()>,
) -> DiagnosticResult<IsoType> {
    let type_ = type_.map_err(|()| unparsed_type())?;
    check_type(db, client, type_parameters, type_).map_err(|_| invalid_type())
}
