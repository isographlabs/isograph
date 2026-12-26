use std::collections::BTreeMap;

use common_lang_types::DiagnosticResult;
use intern::Lookup;
use iso_types::{
    EntityName, EntityType, IsoType, NamedEntity, Payload, Shape, ValueKeyName, VariantName,
};
use prelude::Postfix;

use crate::built_in::{NativeType, native_type};
use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{LocalName, ModuleImports, TypeOwner};
use crate::module::{
    FunctionType, MemberKey, RenamedTypeAlias, TupleMember, TypeAlias, TypeParam, TypeScriptItem,
    TypeScriptKeyword, TypeScriptType, TypedName,
};
use crate::names::{READONLY_ARRAY, VARIANT_KIND, VARIANT_VALUE, WRAPPER_VALUE, variant_tag};
use crate::param_type::return_type;

pub(crate) fn typescript_type(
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
    let name = match native_type(entity.name()) {
        Some(NativeType::String) => {
            return TypeScriptType::Keyword(TypeScriptKeyword::String).wrap_ok();
        }
        Some(NativeType::Number) => {
            return TypeScriptType::Keyword(TypeScriptKeyword::Number).wrap_ok();
        }
        Some(NativeType::Boolean) => {
            return TypeScriptType::Keyword(TypeScriptKeyword::Boolean).wrap_ok();
        }
        Some(NativeType::Null) => {
            return TypeScriptType::Keyword(TypeScriptKeyword::Null).wrap_ok();
        }
        Some(NativeType::Array) => imports.identifier(LocalName::Generated(READONLY_ARRAY))?,
        None => match owner {
            TypeOwner::Entity(_) => imports.identifier(LocalName::Alias(entity.name()))?,
            TypeOwner::Field(_) | TypeOwner::Comparison(_) | TypeOwner::Loadable => {
                imports.iso_type_alias(entity.name())?
            }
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
    Object,
}

/// `payload` is the entity of the declared payload, or `None` for a type
/// parameter.
pub(crate) fn wrapper_form(payload: Option<EntityName>) -> WrapperForm {
    match payload.and_then(native_type) {
        Some(NativeType::String | NativeType::Number | NativeType::Boolean) => {
            WrapperForm::BrandedPrimitive
        }
        Some(NativeType::Array | NativeType::Null) | None => WrapperForm::Object,
    }
}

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
            let arguments = TypeParam::arguments(type_params.as_slice());
            let export = imports.entity_type(name, arguments)?;
            if type_params.is_empty() {
                export
            } else {
                return_type(export, imports)?
            }
        }
        Shape::Struct(payload) => {
            let body = match payload {
                Payload::Wrapper(ty) => match wrapper_form(ty.entity_name()) {
                    WrapperForm::BrandedPrimitive => typescript_type(ty, owner, imports)?,
                    WrapperForm::Object => TypeScriptType::Object(BTreeMap::from([(
                        MemberKey::Named(WRAPPER_VALUE.parse::<PropertyName>()?),
                        typescript_type(ty, owner, imports)?,
                    )])),
                },
                Payload::Record(fields) => record(fields, owner, imports)?,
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
            exported: name.lookup().parse::<PropertyName>()?,
        })
    }
    .wrap_ok()
}

fn tagged_value(
    tag: String,
    value: TypeScriptType,
) -> Result<TypeScriptType, NotIdentifierNameError> {
    TypeScriptType::Object(BTreeMap::from([
        (
            MemberKey::Named(VARIANT_KIND.parse::<PropertyName>()?),
            TypeScriptType::StringLiteral(tag),
        ),
        (
            MemberKey::Named(VARIANT_VALUE.parse::<PropertyName>()?),
            value,
        ),
    ]))
    .wrap_ok()
}

fn record(
    fields: &BTreeMap<ValueKeyName, IsoType>,
    owner: TypeOwner,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    fields
        .iter()
        .map(|(key, ty)| {
            let key = MemberKey::Named(key.lookup().parse::<PropertyName>()?);
            (key, typescript_type(ty, owner, imports)?).wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Object)
}

fn enum_type(
    name: EntityName,
    variants: &BTreeMap<VariantName, IsoType>,
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let owner = TypeOwner::Entity(name);
    if variants.is_empty() {
        return tagged_value(
            name.to_string(),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        )
        .map_err(IdentifierError::from);
    }
    tagged_union(name, variants, |ty| typescript_type(ty, owner, imports))
}

pub(crate) fn tagged_union<V, E: From<NotIdentifierNameError>>(
    name: EntityName,
    variants: &BTreeMap<VariantName, V>,
    mut value_type: impl FnMut(&V) -> Result<TypeScriptType, E>,
) -> Result<TypeScriptType, E> {
    let types = variants.iter().map(|(variant, value)| {
        let tag = variant_tag(name, variant.dereference());
        tagged_value(tag, value_type(value)?).map_err(E::from)
    });
    let mut types = types.peekable();
    match types.next().transpose()? {
        None => TypeScriptType::Keyword(TypeScriptKeyword::Never).wrap_ok(),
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

pub(crate) fn typescript_parameters<'a>(
    field: isograph_compiler::SelectableKey,
    parameters: impl Iterator<Item = DiagnosticResult<(Identifier, &'a IsoType)>>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    parameters
        .map(|parameter| {
            let (label, type_) = parameter?;
            TupleMember {
                label,
                type_: imports.iso_type(TypeOwner::Field(field), type_)?,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Tuple)
}

#[cfg(test)]
mod tests;
