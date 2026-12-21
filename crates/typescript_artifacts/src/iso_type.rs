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
use crate::imports::ModuleImports;
use crate::module::{
    FunctionType, MemberKey, TupleMember, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptType, TypedName,
};

fn form(name: EntityName) -> TypeScriptForm {
    built_in(name).map_or(TypeScriptForm::Alias, typescript_form)
}

pub(crate) fn type_identifier(name: &str) -> Result<Identifier, IdentifierError> {
    match Identifier::try_from(name) {
        Ok(identifier)
            if !matches!(
                name,
                "any"
                    | "unknown"
                    | "never"
                    | "number"
                    | "bigint"
                    | "boolean"
                    | "string"
                    | "symbol"
                    | "object"
                    | "undefined"
                    | "infer"
                    | "keyof"
                    | "readonly"
                    | "unique"
                    | "ReadonlyArray"
                    | "ReturnType"
            ) =>
        {
            identifier.wrap_ok()
        }
        Ok(_) | Err(IdentifierError::ReservedWord(_)) => Identifier::try_from(format!("${name}")),
        Err(IdentifierError::NotIdentifierName(error)) => error.to::<IdentifierError>().wrap_err(),
    }
}

fn typescript_type(
    ty: &IsoType,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    match ty {
        IsoType::Parameter(name) => type_identifier(name.lookup()).map(TypeScriptType::reference),
        IsoType::Entity(entity) => typescript_entity_type(entity, alias),
    }
}

pub(crate) fn typescript_entity_type(
    entity: &EntityType,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    let name = match form(entity.name()) {
        TypeScriptForm::Primitive(primitive) => {
            return TypeScriptType::Keyword(primitive.keyword()).wrap_ok();
        }
        TypeScriptForm::ReadonlyArray => Identifier::try_from("ReadonlyArray")?,
        TypeScriptForm::Alias => alias(entity.name())?,
    };
    let arguments = entity
        .arguments()
        .iter()
        .map(|argument| typescript_type(argument, alias))
        .collect::<Result<_, _>>()?;
    TypeScriptType::generic(name, arguments).wrap_ok()
}

fn local_type(ty: &IsoType) -> Result<TypeScriptType, IdentifierError> {
    typescript_type(ty, &mut |name| Identifier::try_from(name.lookup()))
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
    let type_params = entity
        .type_parameters
        .iter()
        .map(|parameter| type_identifier(parameter.lookup()).map(TypeParam))
        .collect::<Result<Vec<_>, _>>()?;
    let aliased = match entity.shape.reference() {
        Shape::Opaque => {
            let arguments = type_params
                .iter()
                .map(|param| TypeScriptType::reference(param.0))
                .collect();
            let export = imports.entity_type(name, arguments)?;
            if type_params.is_empty() {
                export
            } else {
                TypeScriptType::generic(Identifier::try_from("ReturnType")?, export.wrap_vec())
            }
        }
        Shape::Struct(payload) => {
            let body = match payload {
                Payload::Wrapper(ty) => match wrapper_form(ty) {
                    WrapperForm::BrandedPrimitive => local_type(ty)?,
                    WrapperForm::KindAndValue => tagged_value(name.to_string(), local_type(ty)?)?,
                },
                Payload::Record(fields) => record(name, fields)?,
            };
            branded(name, type_params.as_slice(), body, imports)?
        }
        Shape::Enum(variants) => {
            let body = enum_type(name, variants)?;
            if type_params.is_empty() {
                body
            } else {
                branded(name, type_params.as_slice(), body, imports)?
            }
        }
    };
    TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: Identifier::try_from(name.lookup())?,
        type_params,
        aliased,
    })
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
) -> Result<TypeScriptType, IdentifierError> {
    let mut members = BTreeMap::from([kind(name.to_string())]);
    fields.iter().try_for_each(|(key, ty)| {
        let key = MemberKey::Named(PropertyName::try_from(key.lookup())?);
        members.insert(key, local_type(ty)?);
        ().wrap_ok::<IdentifierError>()
    })?;
    TypeScriptType::Object(members).wrap_ok()
}

fn enum_type(
    name: EntityName,
    variants: &BTreeMap<VariantName, Option<IsoType>>,
) -> Result<TypeScriptType, IdentifierError> {
    let types = variants.iter().map(|(variant, payload)| {
        let tag = format!("{name}.{variant}");
        match payload {
            None => TypeScriptType::Object(BTreeMap::from([kind(tag)])).wrap_ok(),
            Some(ty) => tagged_value(tag, local_type(ty)?).map_err(IdentifierError::from),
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
        let type_ = TypeScriptType::reference(param.0);
        tuple.push(TypeScriptType::Function(
            FunctionType {
                params: TypedName {
                    name: Identifier::try_from("value")?,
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
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> DiagnosticResult<TypeScriptType> {
    parameters
        .map(|parameter| {
            let (label, type_) = parameter?;
            TupleMember {
                label,
                type_: typescript_type(type_, alias)?,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Tuple)
}

#[cfg(test)]
mod tests;
