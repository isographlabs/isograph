use std::collections::BTreeSet;
use std::fmt::Display;

use common_lang_types::{
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, SelectableName, ValueKeyName,
    VariableName,
};
use indexmap::{IndexSet, set::Slice};
use iso_types::{ARRAY, EntityType, FieldType, IsoType, TypeParameterName};
use isograph_parser::{
    IsoLiteralItem, IsographFieldDirectiveList, SelectableDeclaration, VariableDeclarationList,
    complete,
};
use pico_macros::memo;
use prelude::{DuplicateKey, ErrClone, Postfix, insert_into_set_if_unique};
use span::WithSpan;

use crate::declaration::{
    TypeParameterNames, check_type, every_parameter_parsed, invalid_type, names_that_parsed,
    type_parameter_list, type_parameter_names, unchecked_target_type, unchecked_type,
    unparsed_type,
};
use crate::declaration_index::definitions_of_name;
use crate::directive_set::{
    Directive, SelectableDeclarationDirectiveSet, find_directive, written_description,
};
use crate::entity_definition::{Member, declared_key, named_type_parameters};
use crate::field_declaration::{
    ParameterSignature, field_declaration_diagnostic, parameter_source,
    unparsed_argument_definition,
};
use crate::plugin::{
    ExportOfPlugin, Field, PluginFieldId, PluginFile, PluginKeyId, PluginName, plugin_field,
};
use crate::resolve_selection::definition_with_key;
use crate::schema::{SelectableKind, literal_item};
use crate::validation::variable_name_error;
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, FieldOwner, IsographDb, LiteralId,
    ParameterSource, SelectableKey, written_field_name,
};

/// The first definition of a name counts, and the order of the variants decides
/// which one is first. A plugin is first, so the error is at the literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SelectableDefinitionId {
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

/// It has no positions, and nobody has checked that the entities in its types
/// exist.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SelectableDefinition {
    parent: Result<IsoType, ()>,
    parent_type_parameters: TypeParameterNames,
    type_parameters: TypeParameterNames,
    every_type_parameter_parsed: bool,
    parameters: Vec<Result<SelectableParameter, ()>>,
    target: Option<Result<FieldType<()>, ()>>,
    directive_set: DiagnosticResult<SelectableDeclarationDirectiveSet>,
    description: Option<DescriptionValue>,
    function: SelectableFunction,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SelectableParameter {
    name: VariableName,
    type_: Result<IsoType, ()>,
    /// `Err` when text that did not parse follows the name, because it can be
    /// `@global`.
    source: Result<ParameterSource, ()>,
    description: Option<DescriptionValue>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableFunction {
    Attached,
    SelectMember,
    SelectListMember,
    Plugin(ExportOfPlugin),
}

pub(crate) fn selectable_parameters(
    scope: &Slice<TypeParameterName>,
    list: Option<&WithSpan<VariableDeclarationList>>,
) -> Vec<Result<SelectableParameter, ()>> {
    list.into_iter()
        .flat_map(|list| list.item.0.iter())
        .map(|slot| {
            let parameter = slot.item.as_ref().map_err(|_| ())?;
            let parameter = parameter.item.item.reference();
            SelectableParameter {
                name: parameter.name.item.0,
                type_: unchecked_type(scope, parameter.type_.item.reference()),
                source: complete([slot])
                    .ok_or(())
                    .and_then(|()| parameter_source(parameter).map_err(|_| ())),
                description: written_description(parameter.directive_set.as_ref()),
            }
            .wrap_ok()
        })
        .collect()
}

pub(crate) fn definition_of_literal(declaration: &SelectableDeclaration) -> SelectableDefinition {
    let parent_list = type_parameter_list(declaration.parent_type_parameters.as_ref());
    let parent_type_parameters = type_parameter_names(parent_list);
    let own_list = type_parameter_list(declaration.type_parameters.as_ref());
    let type_parameters = type_parameter_names(own_list);
    let scope = scope(&parent_type_parameters, &type_parameters);
    let parameters = declaration.variable_definitions.as_ref();
    let parameters = selectable_parameters(scope.as_slice(), parameters);
    let parent = unchecked_type(
        names_that_parsed(parent_type_parameters.reference()),
        declaration.parent_type.item.reference(),
    );
    let target = declaration.target_type.as_ref().map(|target| {
        let target = target.as_ref().map_err(Postfix::dereference)?;
        unchecked_target_type(scope.as_slice(), target.item.reference())
    });
    SelectableDefinition {
        parent,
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
        target: type_.clone().map(FieldType::from).wrap_some(),
        directive_set: SelectableDeclarationDirectiveSet::None.wrap_ok(),
        description: description.dereference(),
        function: if is_list {
            SelectableFunction::SelectListMember
        } else {
            SelectableFunction::SelectMember
        },
    }
    .wrap_some()
}

pub(crate) fn definition_of_plugin_field(
    plugin: PluginName,
    field: &Field,
) -> SelectableDefinition {
    let parameters = field.parameters.iter();
    let parameters = parameters
        .map(|parameter| {
            SelectableParameter {
                name: parameter.name,
                type_: parameter.type_.clone().wrap_ok(),
                source: parameter.source.wrap_ok(),
                description: parameter.description,
            }
            .wrap_ok()
        })
        .collect();
    SelectableDefinition {
        parent: field.parent.clone().wrap_ok(),
        parent_type_parameters: type_parameters_in(
            field.parent.clone().to::<FieldType<()>>().reference(),
        )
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

pub(crate) fn type_parameters_in(type_: &FieldType<()>) -> IndexSet<TypeParameterName> {
    let mut names = match type_ {
        FieldType::Parameter(name) => IndexSet::from([name.dereference()]),
        FieldType::Entity(entity) => entity
            .arguments()
            .iter()
            .flat_map(type_parameters_in)
            .collect(),
        FieldType::Opaque(()) => IndexSet::new(),
    };
    names.sort();
    names
}

fn declared_directive_set(
    list: Option<&WithSpan<IsographFieldDirectiveList>>,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let Some(list) = list else {
        return SelectableDeclarationDirectiveSet::None.wrap_ok();
    };
    match find_directive(list.item.reference(), Directive::Disposable.name())? {
        Some(_) => SelectableDeclarationDirectiveSet::Disposable,
        None => SelectableDeclarationDirectiveSet::None,
    }
    .wrap_ok()
}

fn scope(parent: &TypeParameterNames, own: &TypeParameterNames) -> IndexSet<TypeParameterName> {
    let own = names_that_parsed(own);
    names_that_parsed(parent)
        .iter()
        .chain(own)
        .copied()
        .collect()
}

impl SelectableDefinition {
    fn checked<TProfile: CompilationProfile, TType: Clone + Into<FieldType<()>>>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        type_: Result<&TType, &()>,
    ) -> DiagnosticResult<TType> {
        let scope = scope(&self.parent_type_parameters, &self.type_parameters);
        checked_type(db, client, scope.as_slice(), type_)
    }

    fn checked_target<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Option<DiagnosticResult<FieldType<()>>> {
        let target = self.target.as_ref()?.as_ref();
        self.checked(db, client, target).wrap_some()
    }

    pub(crate) fn header_errors(&self, owner: &impl Display) -> Vec<(HeaderPart, String)> {
        let of_parent = names_that_parsed(self.parent_type_parameters.reference())
            .iter()
            .copied()
            .filter(|name| {
                leaves_out(self.parent.clone().map(FieldType::from), name.dereference())
            })
            .map(|name| {
                let message = format!(
                    "The type parameter `{name}` is declared after `field` and is not in the parent."
                );
                (HeaderPart::ParentTypeParameter(name), message)
            });
        let own = names_that_parsed(self.type_parameters.reference())
            .iter()
            .copied()
            .filter(|name| self.uses_nowhere(name.dereference()))
            .map(|name| {
                let message = format!(
                    "The type parameter `{name}` is declared after the name and is in no parameter type and not after `to`."
                );
                (HeaderPart::TypeParameter(name), message)
            });
        let scope = scope(&self.parent_type_parameters, &self.type_parameters);
        let parameters = self.parameters.as_slice();
        let of_parameters =
            parameter_errors(owner, std::iter::empty(), scope.as_slice(), parameters);
        let of_parameters = of_parameters
            .into_iter()
            .map(|(part, message)| (HeaderPart::Parameter(part), message));
        of_parent.chain(own).chain(of_parameters).collect()
    }

    fn uses_nowhere(&self, name: TypeParameterName) -> bool {
        self.parameters.iter().all(|parameter| {
            parameter.as_ref().is_ok_and(|parameter| {
                let type_ = parameter.type_.clone().map(FieldType::from);
                parameter.source.is_ok() && leaves_out(type_, name)
            })
        }) && self
            .target
            .clone()
            .is_none_or(|target| leaves_out(target, name))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HeaderPart {
    ParentTypeParameter(TypeParameterName),
    TypeParameter(TypeParameterName),
    Parameter(ParameterPart),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ParameterPart {
    Name(usize),
    Type(usize),
}

/// `false` for a type that did not parse, because it can have `name`.
fn leaves_out(type_: Result<FieldType<()>, ()>, name: TypeParameterName) -> bool {
    type_.is_ok_and(|type_| !type_parameters_in(type_.reference()).contains(name.reference()))
}

pub(crate) fn parameter_errors(
    owner: &impl Display,
    enclosing: impl Iterator<Item = VariableName>,
    type_parameters: &Slice<TypeParameterName>,
    parameters: &[Result<SelectableParameter, ()>],
) -> Vec<(ParameterPart, String)> {
    let mut seen = enclosing.collect::<BTreeSet<_>>();
    parameters
        .iter()
        .enumerate()
        .filter_map(|(index, parameter)| (index, parameter.as_ref().ok()?).wrap_some())
        .flat_map(|(index, parameter)| {
            let name = parameter.name;
            let repeated = insert_into_set_if_unique(&mut seen, name).err();
            let repeated = repeated
                .map(|DuplicateKey(name)| format!("`{owner}` declares `{name}` more than once."));
            let invalid = variable_name_error(name).map(str::to_owned);
            let of_name = repeated.into_iter().chain(invalid);
            let of_type = generic_global_error(parameter, type_parameters);
            of_name
                .map(move |message| (ParameterPart::Name(index), message))
                .chain(of_type.map(|message| (ParameterPart::Type(index), message)))
        })
        .collect()
}

/// A page has one value for each global, so the type of a global cannot depend
/// on a selection or a call.
fn generic_global_error(
    parameter: &SelectableParameter,
    type_parameters: &Slice<TypeParameterName>,
) -> Option<String> {
    let (Ok(ParameterSource::Global), Ok(type_)) = (parameter.source, parameter.type_.as_ref())
    else {
        return None;
    };
    let in_type = type_parameters_in(type_.clone().to::<FieldType<()>>().reference());
    let type_parameter = type_parameters
        .iter()
        .find(|name| in_type.contains(*name))?;
    format!(
        "`{}` has the directive `@global`, so its type cannot contain the type parameter `{type_parameter}`.",
        parameter.name
    )
    .wrap_some()
}

pub fn written_name(type_: &IsoType) -> EntityName {
    match type_ {
        IsoType::Entity(entity) => entity.name(),
        IsoType::Parameter(name) => name.unchecked_conversion(),
    }
}

fn only_type_argument(type_: &FieldType) -> Option<&FieldType> {
    let FieldType::Entity(entity) = type_ else {
        return None;
    };
    let [argument] = entity.arguments() else {
        return None;
    };
    argument.wrap_some()
}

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
            .ok()?
            .map(|field| definition_of_plugin_field(id.plugin, field.value.reference())),
        SelectableDefinitionId::Literal(literal) => match literal_item(db, literal)?.item {
            IsoLiteralItem::Selectable(field) => definition_of_literal(field).wrap_some(),
            IsoLiteralItem::Entity(entity) => {
                definition_of_key(db, client, entity.name.item.0, name.unchecked_conversion())
            }
            IsoLiteralItem::Loadable(_) => None,
        },
    }
}

fn field_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<&SelectableDefinition> {
    definition_with_key(db, client, field)
        .and_then(|id| definition_with_id(db, client, id, field.selectable).as_ref())
        .ok_or_else(|| field_declaration_diagnostic(field))
}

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

#[memo]
pub(crate) fn every_field_type_parameter_parsed<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> bool {
    let definition = field_definition(db, client, field);
    definition.is_ok_and(|definition| definition.every_type_parameter_parsed)
}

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

/// A parameter with text that did not parse can be a global, so this list ends
/// before it and can be shorter than `field_parameter_signatures`.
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
            let type_ = parameter.type_.as_ref();
            let type_ = checked_type(db, client, Slice::new(), type_).ok()?;
            (parameter.name, type_).wrap_some()
        })
        .collect::<BTreeSet<_>>()
        .wrap_ok()
}

/// The type after `to`, or the type of the member, as it is declared. The type
/// of a field without `to` is `_`. `Err` when the type has an error, and when
/// no definition has this key.
#[memo]
pub fn field_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<FieldType> {
    let definition = field_definition(db, client, field)?;
    let target = definition.checked_target(db, client);
    let scope = scope(
        &definition.parent_type_parameters,
        &definition.type_parameters,
    );
    target
        .unwrap_or_else(|| FieldType::Opaque(()).wrap_ok())
        .map(|target| target.of_field(field, scope.as_slice()))
}

#[memo]
pub fn field_cells_at_outside<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<usize> {
    field_type(db, client, field)
        .clone_err()?
        .cells_at_outside()
        .wrap_ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TargetClause {
    Omitted,
    Written,
}

#[memo]
pub(crate) fn target_clause<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<TargetClause> {
    match field_definition(db, client, field)?.target {
        None => TargetClause::Omitted,
        Some(_) => TargetClause::Written,
    }
    .wrap_ok()
}

/// The record that a selection set on `field` reads. `None` when the type of
/// the field is `_`. `Some(Err(_))` when the type has an error, and when no
/// definition has this key. For a member of the type `Array<X>` this is `X`.
#[memo]
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<DiagnosticResult<FieldType>> {
    let target = match field_type(db, client, field) {
        Ok(FieldType::Opaque(_)) => return None,
        Ok(target) => target,
        Err(error) => return error.clone().wrap_err().wrap_some(),
    };
    let record = match field_function(db, client, field) {
        Ok(SelectableFunction::SelectListMember) => {
            only_type_argument(target).ok_or_else(invalid_type)
        }
        Ok(SelectableFunction::SelectMember) => target.wrap_ok(),
        Ok(SelectableFunction::Attached | SelectableFunction::Plugin(_)) => {
            target.inside_cells().wrap_ok()
        }
        Err(error) => error.clone().wrap_err(),
    };
    record.cloned().wrap_some()
}

#[memo]
pub fn field_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<SelectableFunction> {
    field_definition(db, client, field)?.function.wrap_ok()
}

pub fn field_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(PluginName, Vec<PluginFile<TProfile::HostLanguage>>)> {
    let Some(SelectableDefinitionId::Plugin(PluginFieldId { plugin, owner })) =
        definition_with_key(db, client, field)
    else {
        return None;
    };
    let field = plugin_field(db, client, plugin, owner, field.selectable).ok()??;
    (plugin, field.files).wrap_some()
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
        None | Some(Ok(FieldType::Opaque(()))) => SelectableKind::Opaque,
        Some(Err(())) => SelectableKind::To(None),
        Some(Ok(FieldType::Entity(entity))) => SelectableKind::To(entity.name().wrap_some()),
        Some(Ok(FieldType::Parameter(name))) => {
            SelectableKind::To(name.unchecked_conversion::<EntityName>().wrap_some())
        }
    }
    .wrap_ok()
}

fn checked_type<TProfile: CompilationProfile, TType: Clone + Into<FieldType<()>>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    type_: Result<&TType, &()>,
) -> DiagnosticResult<TType> {
    let type_ = type_.map_err(|()| unparsed_type())?;
    check_type(
        db,
        client,
        type_parameters,
        type_.clone().into().reference(),
    )
    .map(|()| type_.clone())
    .map_err(|_| invalid_type())
}
