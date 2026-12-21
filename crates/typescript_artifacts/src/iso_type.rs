use std::collections::BTreeMap;

use common_lang_types::DiagnosticResult;
use intern::Lookup;
use iso_types::{
    EntityName, EntityType, IsoType, NamedEntity, Payload, Shape, ValueKeyName, VariantName,
    built_in,
};
use prelude::Postfix;

use crate::built_in::{TypeScriptForm, typescript_form};
use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{LocalName, ModuleImports, TypeOwner};
use crate::module::{
    FunctionType, MemberKey, RenamedTypeAlias, TupleMember, TypeAlias, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptType, TypedName,
};

fn form(name: EntityName) -> TypeScriptForm {
    built_in(name).map_or(TypeScriptForm::Alias, typescript_form)
}

fn typescript_type(
    ty: &IsoType,
    owner: TypeOwner,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    match ty {
        IsoType::Parameter(name) => imports
            .identifier(LocalName::TypeParameter((owner, name.dereference())))
            .map(TypeScriptType::reference),
        IsoType::Entity(entity) => typescript_entity_type(entity, owner, imports),
    }
}

pub(crate) fn typescript_entity_type(
    entity: &EntityType,
    owner: TypeOwner,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let name = match form(entity.name()) {
        TypeScriptForm::Primitive(primitive) => {
            return TypeScriptType::Keyword(primitive.keyword()).wrap_ok();
        }
        TypeScriptForm::ReadonlyArray => {
            imports.identifier(LocalName::Generated("ReadonlyArray"))?
        }
        TypeScriptForm::Alias => match owner {
            TypeOwner::Entity(_) => imports.identifier(LocalName::Alias(entity.name()))?,
            TypeOwner::Field => imports.iso_type_alias(entity.name())?,
        },
    };
    let arguments = entity
        .arguments()
        .iter()
        .map(|argument| typescript_type(argument, owner, imports))
        .collect::<Result<_, _>>()?;
    TypeScriptType::generic(name, arguments).wrap_ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WrapperForm {
    BrandedPrimitive,
    KindAndValue,
}

pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm {
    match payload {
        IsoType::Entity(entity) => match form(entity.name()) {
            TypeScriptForm::Primitive(_) => WrapperForm::BrandedPrimitive,
            TypeScriptForm::Alias | TypeScriptForm::ReadonlyArray => WrapperForm::KindAndValue,
        },
        IsoType::Parameter(_) => WrapperForm::KindAndValue,
    }
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "types.ts emits aliases in step 15")
)]
pub(crate) fn iso_type_alias(
    name: EntityName,
    entity: &NamedEntity,
    imports: &mut ModuleImports,
) -> Result<TypeScriptItem, IdentifierError> {
    let owner = TypeOwner::Entity(name);
    let local = imports.identifier(LocalName::Alias(name))?;
    let type_params = entity
        .type_parameters
        .iter()
        .map(|parameter| {
            imports
                .identifier(LocalName::TypeParameter((owner, parameter.dereference())))
                .map(TypeParam::unconstrained)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let aliased = match entity.shape.reference() {
        Shape::Opaque => {
            let arguments = type_params
                .iter()
                .map(|param| TypeScriptType::reference(param.name))
                .collect();
            let export = imports.entity_type(name, arguments)?;
            if type_params.is_empty() {
                export
            } else {
                TypeScriptType::generic(
                    imports.identifier(LocalName::Generated("ReturnType"))?,
                    export.wrap_vec(),
                )
            }
        }
        Shape::Struct(payload) => {
            let body = match payload {
                Payload::Wrapper(ty) => match wrapper_form(ty) {
                    WrapperForm::BrandedPrimitive => typescript_type(ty, owner, imports)?,
                    WrapperForm::KindAndValue => {
                        tagged_value(name.to_string(), typescript_type(ty, owner, imports)?)?
                    }
                },
                Payload::Record(fields) => record(name, fields, imports)?,
            };
            branded(name, type_params.as_slice(), body, imports)?
        }
        Shape::Enum(variants) => {
            let body = enum_type(name, variants, imports)?;
            if type_params.is_empty() {
                body
            } else {
                branded(name, type_params.as_slice(), body, imports)?
            }
        }
    };
    let alias = TypeAlias {
        name: local,
        type_params,
        aliased,
    };
    if alias.name.as_str() == name.lookup() {
        TypeScriptItem::ExportedTypeAlias(alias)
    } else {
        TypeScriptItem::RenamedTypeAlias(RenamedTypeAlias {
            alias,
            exported: PropertyName::try_from(name.lookup())?,
        })
    }
    .wrap_ok()
}

fn kind(tag: String) -> (MemberKey, TypeScriptType) {
    (MemberKey::Kind, TypeScriptType::StringLiteral(tag))
}

fn tagged_value(
    tag: String,
    value: TypeScriptType,
) -> Result<TypeScriptType, NotIdentifierNameError> {
    TypeScriptType::Object(BTreeMap::from([
        kind(tag),
        (MemberKey::Named(PropertyName::try_from("value")?), value),
    ]))
    .wrap_ok()
}

fn record(
    name: EntityName,
    fields: &BTreeMap<ValueKeyName, IsoType>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let owner = TypeOwner::Entity(name);
    let mut members = BTreeMap::from([kind(name.to_string())]);
    fields.iter().try_for_each(|(key, ty)| {
        let key = MemberKey::Named(PropertyName::try_from(key.lookup())?);
        members.insert(key, typescript_type(ty, owner, imports)?);
        ().wrap_ok::<IdentifierError>()
    })?;
    TypeScriptType::Object(members).wrap_ok()
}

fn enum_type(
    name: EntityName,
    variants: &BTreeMap<VariantName, Option<IsoType>>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let owner = TypeOwner::Entity(name);
    let types = variants.iter().map(|(variant, payload)| {
        let tag = format!("{name}.{variant}");
        match payload {
            None => TypeScriptType::Object(BTreeMap::from([kind(tag)])).wrap_ok(),
            Some(ty) => tagged_value(tag, typescript_type(ty, owner, imports)?)
                .map_err(IdentifierError::from),
        }
    });
    let mut types = types.peekable();
    match types.next().transpose()? {
        None => tagged_value(
            name.to_string(),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        )
        .map_err(IdentifierError::from),
        Some(first) if types.peek().is_none() => first.wrap_ok(),
        Some(first) => std::iter::once(first.wrap_ok())
            .chain(types)
            .collect::<Result<_, _>>()
            .map(TypeScriptType::Union),
    }
}

fn branded(
    name: EntityName,
    params: &[TypeParam],
    body: TypeScriptType,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let mut tuple = TypeScriptType::StringLiteral(name.to_string()).wrap_vec();
    params.iter().try_for_each(|param| {
        let type_ = TypeScriptType::reference(param.name);
        tuple.push(TypeScriptType::Function(
            FunctionType {
                type_params: Vec::new(),
                params: TypedName {
                    name: imports.identifier(LocalName::Generated("value"))?,
                    type_: type_.clone(),
                }
                .wrap_vec(),
                return_type: type_,
            }
            .boxed(),
        ));
        ().wrap_ok::<IdentifierError>()
    })?;
    let brand = TypeScriptType::Object(BTreeMap::from([(
        MemberKey::Computed(imports.nominal()?),
        TypeScriptType::UnlabelledTuple(tuple),
    )]));
    TypeScriptType::Intersection(vec![body, brand]).wrap_ok()
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "parameter tuples use resolved types in step 19")
)]
pub(crate) fn typescript_parameters<'a>(
    parameters: impl Iterator<Item = DiagnosticResult<(Identifier, &'a IsoType)>>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    parameters
        .map(|parameter| {
            let (label, type_) = parameter?;
            TupleMember {
                label,
                type_: typescript_type(type_, TypeOwner::Field, imports)?,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Tuple)
}

#[cfg(test)]
mod tests;
