use std::fmt::Display;

use iso_types::{
    Declarations, EntityName, Field, IsoType, Payload, RecordKey, Shape, TypeKind,
    TypeParameterName, VariableName, VariantName,
};
use nonempty::NonEmpty;
use prelude::Postfix;

/// A TypeScript type. Each `Display` prints the type as TypeScript.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeScriptType {
    /// `string`, `number`, `boolean`, `never`
    #[display("{_0}")]
    Keyword(TypeScriptKeyword),
    /// `ReadonlyArray<T>`
    #[display("ReadonlyArray<{_0}>")]
    ReadonlyArray(Box<TypeScriptType>),
    /// `Option<number>`: an alias that `typescript_declaration` declares.
    #[display("{_0}")]
    Alias(TypeScriptAlias),
    /// `typeof Clock__entity`, `ReturnType<typeof Handle__entity<number>>`
    #[display("{}", export_type_text(_0))]
    EntityExport(TypeScriptAlias),
    /// `T`
    #[display("{_0}")]
    Parameter(TypeParameterName),
    /// `'Range'`, `'Size.Compact'`
    #[display("{_0}")]
    Kind(Kind),
    /// `{ readonly kind: 'Range'; readonly from: number }`
    #[display("{}", object_text(_0))]
    Object(Vec<TypeScriptMember>),
    /// `{ readonly [nominal]: ['Option', (value: T) => T] }`
    #[display("{_0}")]
    Brand(TypeScriptBrand),
    /// `A | B`
    #[display("{}", joined(_0.iter(), " | "))]
    Union(Box<NonEmpty<TypeScriptType>>),
    /// `A & B`, with each union of more than one type in parentheses.
    #[display("{}", intersection_text(_0))]
    Intersection(Box<NonEmpty<TypeScriptType>>),
}

/// A name with its type arguments: `Option<number>`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{name}{}", angle_brackets(arguments))]
pub struct TypeScriptAlias {
    pub name: EntityName,
    pub arguments: Vec<TypeScriptType>,
}

/// The `kind` of a struct, `'Range'`, or of a variant, `'Size.Compact'`, as
/// a string literal.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("'{}'", self.text())]
pub struct Kind {
    pub entity: EntityName,
    pub variant: Option<VariantName>,
}

impl Kind {
    /// The characters of the string, `Range` or `Size.Compact`.
    pub fn text(&self) -> String {
        match self.variant.as_ref() {
            None => self.entity.0.clone(),
            Some(variant) => format!("{}.{variant}", self.entity),
        }
    }
}

/// The type-only object that makes a struct or a generic enum nominal: its
/// name, then each type argument as the parameter and the result of a
/// function type, which makes the brand invariant in it.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{{ readonly [nominal]: [{}] }}", brand_text(name, type_arguments))]
pub struct TypeScriptBrand {
    pub name: EntityName,
    pub type_arguments: Vec<TypeScriptType>,
}

/// `readonly from: number`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("readonly {key}: {type_}")]
pub struct TypeScriptMember {
    pub key: TypeScriptMemberKey,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum TypeScriptMemberKey {
    #[display("{_0}")]
    Named(RecordKey),
    /// `kind`
    #[display("kind")]
    Kind,
    /// `value`
    #[display("value")]
    Value,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeScriptKeyword {
    #[display("string")]
    String,
    #[display("number")]
    Number,
    #[display("boolean")]
    Boolean,
    #[display("never")]
    Never,
}

/// `type Option<T> = ...`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("type {name}{} = {aliased}", angle_brackets(type_parameters))]
pub struct TypeScriptDeclaration {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub aliased: TypeScriptType,
}

/// `readonly [number: number]`
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("readonly [{}]", joined(_0.iter().map(|(name, type_)| format!("{name}: {type_}")), ", "))]
pub struct TypeScriptTuple(pub Vec<(VariableName, TypeScriptType)>);

/// The TypeScript type of a value of `type_`. A struct or an enum is the
/// name of its alias with its type arguments, and an opaque entity is the
/// type of its export.
pub fn typescript_type(declarations: &Declarations, type_: &IsoType) -> TypeScriptType {
    match type_.kind() {
        TypeKind::String => TypeScriptType::Keyword(TypeScriptKeyword::String),
        TypeKind::Number => TypeScriptType::Keyword(TypeScriptKeyword::Number),
        TypeKind::Boolean => TypeScriptType::Keyword(TypeScriptKeyword::Boolean),
        TypeKind::Array(item) => {
            TypeScriptType::ReadonlyArray(typescript_type(declarations, item).boxed())
        }
        TypeKind::Parameter(name) => TypeScriptType::Parameter(name.clone()),
        TypeKind::Entity(entity) => {
            let alias = TypeScriptAlias {
                name: entity.name().clone(),
                arguments: entity
                    .arguments()
                    .iter()
                    .map(|argument| typescript_type(declarations, argument))
                    .collect(),
            };
            match declarations
                .entity(entity.name())
                .map(|declared| declared.shape())
            {
                Some(Shape::Opaque) => TypeScriptType::EntityExport(alias),
                Some(Shape::Payload(_) | Shape::Enum(_)) | None => TypeScriptType::Alias(alias),
            }
        }
    }
}

/// The TypeScript alias of `entity`, `type Cursor = ...`. `None` when
/// `declarations` holds no entity named `entity`.
pub fn typescript_declaration(
    declarations: &Declarations,
    entity: &EntityName,
) -> Option<TypeScriptDeclaration> {
    let declared = declarations.entity(entity)?;
    let type_parameters = declared.type_parameters();
    let parameter_types = || {
        type_parameters
            .iter()
            .cloned()
            .map(TypeScriptType::Parameter)
            .collect::<Vec<_>>()
    };
    let branded = |type_: TypeScriptType| {
        TypeScriptType::Intersection(
            NonEmpty {
                head: type_,
                tail: TypeScriptType::Brand(TypeScriptBrand {
                    name: entity.clone(),
                    type_arguments: parameter_types(),
                })
                .wrap_vec(),
            }
            .boxed(),
        )
    };
    let kind = |variant: Option<VariantName>| TypeScriptMember {
        key: TypeScriptMemberKey::Kind,
        type_: TypeScriptType::Kind(Kind {
            entity: entity.clone(),
            variant,
        }),
    };
    let value = |type_: TypeScriptType| TypeScriptMember {
        key: TypeScriptMemberKey::Value,
        type_,
    };
    let aliased = match declared.shape() {
        Shape::Opaque => TypeScriptType::EntityExport(TypeScriptAlias {
            name: entity.clone(),
            arguments: parameter_types(),
        }),
        Shape::Payload(Payload::Wrapper(payload)) => branded(match wrapper_form(payload) {
            WrapperForm::BrandedPrimitive => typescript_type(declarations, payload),
            WrapperForm::KindAndValue => TypeScriptType::Object(vec![
                kind(None),
                value(typescript_type(declarations, payload)),
            ]),
        }),
        Shape::Payload(Payload::Record(keys)) => branded(TypeScriptType::Object(
            std::iter::once(kind(None))
                .chain(keys.iter().map(|(key, type_)| TypeScriptMember {
                    key: TypeScriptMemberKey::Named(key.clone()),
                    type_: typescript_type(declarations, type_),
                }))
                .collect(),
        )),
        Shape::Enum(variants) => {
            let variant_objects = variants.iter().map(|(variant, payload)| {
                TypeScriptType::Object(
                    std::iter::once(kind(variant.clone().wrap_some()))
                        .chain(
                            payload
                                .iter()
                                .map(|payload| value(typescript_type(declarations, payload))),
                        )
                        .collect(),
                )
            });
            let enumeration = match NonEmpty::collect(variant_objects) {
                Some(objects) => TypeScriptType::Union(objects.boxed()),
                None => TypeScriptType::Object(vec![
                    kind(None),
                    value(TypeScriptType::Keyword(TypeScriptKeyword::Never)),
                ]),
            };
            if type_parameters.is_empty() {
                enumeration
            } else {
                branded(enumeration)
            }
        }
    };
    TypeScriptDeclaration {
        name: entity.clone(),
        type_parameters: type_parameters.to_vec(),
        aliased,
    }
    .wrap_some()
}

/// The TypeScript tuple of `field`'s parameters, `readonly [number: number]`.
pub fn typescript_parameters(declarations: &Declarations, field: &Field) -> TypeScriptTuple {
    TypeScriptTuple(
        field
            .parameters()
            .iter()
            .map(|parameter| {
                (
                    parameter.name.clone(),
                    typescript_type(declarations, parameter.type_.reference()),
                )
            })
            .collect(),
    )
}

/// The form of a wrapper of the declared payload type `payload`.
pub(crate) enum WrapperForm {
    /// The payload type is `String`, `Number` or `Boolean`: the primitive
    /// with the brand.
    BrandedPrimitive,
    /// `{ kind, value }` with the brand.
    KindAndValue,
}

pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm {
    match payload.kind() {
        TypeKind::String | TypeKind::Number | TypeKind::Boolean => WrapperForm::BrandedPrimitive,
        TypeKind::Array(_) | TypeKind::Entity(_) | TypeKind::Parameter(_) => {
            WrapperForm::KindAndValue
        }
    }
}

/// `'Name', (value: A) => A, (value: B) => B`
fn brand_text(name: &EntityName, type_arguments: &[TypeScriptType]) -> String {
    joined(
        std::iter::once(format!("'{name}'")).chain(
            type_arguments
                .iter()
                .map(|argument| format!("(value: {argument}) => {argument}")),
        ),
        ", ",
    )
}

/// `.Compact`, or nothing without a variant.
/// `typeof Clock__entity`, or `ReturnType<typeof Handle__entity<T>>` with
/// type arguments.
fn export_type_text(alias: &TypeScriptAlias) -> String {
    if alias.arguments.is_empty() {
        format!("typeof {}__entity", alias.name)
    } else {
        format!(
            "ReturnType<typeof {}__entity{}>",
            alias.name,
            angle_brackets(alias.arguments.as_slice())
        )
    }
}

/// `{ a; b }`, or `{}` without members.
fn object_text(members: &[TypeScriptMember]) -> String {
    if members.is_empty() {
        "{}".to_string()
    } else {
        format!("{{ {} }}", joined(members, "; "))
    }
}

fn intersection_text(types: &NonEmpty<TypeScriptType>) -> String {
    joined(
        types.iter().map(|type_| match type_ {
            TypeScriptType::Union(members) if members.len() > 1 => format!("({type_})"),
            type_ => type_.to_string(),
        }),
        " & ",
    )
}

/// `<A, B>`, or nothing without items.
fn angle_brackets<T: Display>(items: &[T]) -> String {
    if items.is_empty() {
        String::new()
    } else {
        format!("<{}>", joined(items, ", "))
    }
}

/// Each item printed, with `separator` between two items.
pub(crate) fn joined<T: Display>(items: impl IntoIterator<Item = T>, separator: &str) -> String {
    items
        .into_iter()
        .map(|item| item.to_string())
        .collect::<Vec<_>>()
        .join(separator)
}
