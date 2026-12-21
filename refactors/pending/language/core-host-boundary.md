# Keep host-language conversion in typescript_artifacts

## Scope and preserved properties

The core iso_types crate owns language definitions and operations over them. typescript_artifacts owns the total transformation of a valid built-in into its TypeScript form. This correction removes BuiltIn.typescript and moves TypeScriptForm, Primitive, and typescript_form into the TypeScript crate. Existing names remain unchanged; typescript_form now receives &BuiltIn rather than EntityName.

The single BUILT_INS definition list, entity identities, ordered arbitrary-arity type parameters, shapes, literal kinds, literal checking, parent matching, generated type/value shapes, and output ordering remain unchanged. The host mapping is presentation logic, not a second collection of entity definitions. String, Array<T>, and Result<T, E> continue to use the same definition representation with arities zero, one, and two. No TypeScript-specific payload, enum, import, or conversion remains in the core crate.

This plan supersedes the earlier TypeScript-data-on-core-entry snippets. The complete production snippets below use the reviewed combined stack at bfcced903 as their before state. Implementation amends #1236 for core ownership, #1239 for host conversion, and #1257 for its temporary import reader, then restacks dependents. No source code is changed by this document.

## Typed built-in names

Upstream interns entity names once with `lazy_static!` in `../isograph/crates/isograph_schema/src/isograph_schema.rs:10-17`. The i2 extractor already uses `std::sync::LazyLock` in `crates/isograph_extract_typescript/src/lib.rs:49`. The same standard type initializes the immutable array below because `Intern::intern` runs at runtime. One array preserves static references for the compiler and the pure type operations. Each entry stores its entity name, ordered type parameters and enum variants under their respective name types. The payloads refer to the same `t` and `e` as the declarations. A description remains text.

The compiler reads the name directly when collecting entity names. The TypeScript conversion reads the text once when choosing a host representation. The user still writes `Array<Number>` as a type and `[1, 2]` as its value. The definition order, arities and emitted host types stay the same.

```rust
// from crates/isograph_compiler/src/schema.rs (before)
BUILT_INS.iter().map(BuiltIn::entity_name)
```

```rust
// from crates/isograph_compiler/src/schema.rs (after)
BUILT_INS.iter().map(|entry| entry.name)
```

## Transformation contract

The TypeScript transformation accepts an entry from the canonical BUILT_INS list. Every valid entry produces a TypeScriptForm. An unknown name means an internally malformed built-in definition and panics with the stated invariant; user-written entities take the separate alias branch before this function is called. User source validation continues returning its existing diagnostics. Arity and shapes remain the core entity application and schema responsibilities; this change adds no second definition validator.

The three production readers are typescript_type (rendering), wrapper_form (branding shape), and ModuleImports::entity_type (the existing temporary primitive import conversion). Each resolves built-in membership in the host crate and calls the same total function. Declared entities remain Alias. Primitive keyword conversion stays in typescript_artifacts.

## Complete production changes

### crates/iso_types/src/built_in.rs

The complete production portion before and after follows. Existing unit-test source is excluded.

```rust
// from crates/iso_types/src/built_in.rs (before)
use intern::Lookup;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::{EntityHead, EntityName, IsoType, NamedEntity, Shape};

/// A named entity that no literal declares.
#[derive(Debug, PartialEq, Eq)]
pub struct BuiltIn {
    pub name: &'static str,
    pub description: &'static str,
    pub type_parameters: &'static [&'static str],
    pub shape: BuiltInShape,
    pub literal_kinds: &'static [LiteralKind],
    pub typescript: TypeScriptForm,
}

#[derive(Debug, PartialEq, Eq)]
pub enum BuiltInShape {
    Opaque,
    /// Each variant, with the type parameter that its payload is.
    Enum(&'static [(&'static str, Option<&'static str>)]),
}

/// The TypeScript type of a value of a built-in entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeScriptForm {
    /// `string`, `number` or `boolean`. A wrapper of it is the primitive
    /// with the brand.
    Primitive(Primitive),
    /// `ReadonlyArray<T>`, applied to the converted type argument.
    ReadonlyArray,
    /// The alias that `types.ts` declares for the entity.
    Alias,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Primitive {
    String,
    Number,
    Boolean,
}

/// The kind of a literal value, whose type is a built-in entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralKind {
    String,
    Integer,
    Float,
    Boolean,
    /// A list, `Array[1, 2]`. Its items have the entity's one type argument.
    List,
}

impl LiteralKind {
    pub fn built_in(self) -> &'static BuiltIn {
        BUILT_INS
            .iter()
            .find(|entry| entry.literal_kinds.contains(self.reference()))
            .expect("every literal kind belongs to a built-in entity")
    }
}

pub const BUILT_INS: [BuiltIn; 7] = [
    BuiltIn {
        name: "String",
        description: "The built-in type of text.",
        type_parameters: &[],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::String],
        typescript: TypeScriptForm::Primitive(Primitive::String),
    },
    BuiltIn {
        name: "Number",
        description: "The built-in number type, an IEEE double.",
        type_parameters: &[],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::Integer, LiteralKind::Float],
        typescript: TypeScriptForm::Primitive(Primitive::Number),
    },
    BuiltIn {
        name: "Boolean",
        description: "The built-in type of `true` and `false`.",
        type_parameters: &[],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::Boolean],
        typescript: TypeScriptForm::Primitive(Primitive::Boolean),
    },
    BuiltIn {
        name: "Array",
        description: "The built-in list of items of type `T`.",
        type_parameters: &["T"],
        shape: BuiltInShape::Opaque,
        literal_kinds: &[LiteralKind::List],
        typescript: TypeScriptForm::ReadonlyArray,
    },
    BuiltIn {
        name: "Option",
        description: "The built-in enum of `Some(T)` and `None`.",
        type_parameters: &["T"],
        shape: BuiltInShape::Enum(&[("Some", Some("T")), ("None", None)]),
        literal_kinds: &[],
        typescript: TypeScriptForm::Alias,
    },
    BuiltIn {
        name: "Result",
        description: "The built-in enum of `Ok(T)` and `Err(E)`.",
        type_parameters: &["T", "E"],
        shape: BuiltInShape::Enum(&[("Ok", Some("T")), ("Err", Some("E"))]),
        literal_kinds: &[],
        typescript: TypeScriptForm::Alias,
    },
    BuiltIn {
        name: "Never",
        description: "The built-in enum without variants, which has no values.",
        type_parameters: &[],
        shape: BuiltInShape::Enum(&[]),
        literal_kinds: &[],
        typescript: TypeScriptForm::Alias,
    },
];

pub fn built_in(name: EntityName) -> Option<&'static BuiltIn> {
    let name = name.lookup();
    BUILT_INS.iter().find(|entry| entry.name == name)
}

impl BuiltIn {
    pub fn entity_name(&self) -> EntityName {
        self.name.intern().to()
    }

    pub fn head(&self) -> EntityHead {
        EntityHead {
            name: self.entity_name(),
            arity: self.type_parameters.len(),
        }
    }

    pub fn named_entity(&self) -> NamedEntity {
        NamedEntity {
            type_parameters: self
                .type_parameters
                .iter()
                .map(|name| name.intern().to())
                .collect(),
            shape: match self.shape {
                BuiltInShape::Opaque => Shape::Opaque,
                BuiltInShape::Enum(variants) => Shape::Enum(
                    variants
                        .iter()
                        .map(|(name, parameter)| {
                            (
                                name.intern().to(),
                                parameter.map(|p| IsoType::parameter(p.intern().to())),
                            )
                        })
                        .collect(),
                ),
            },
        }
    }
}

pub fn typescript_form(name: EntityName) -> TypeScriptForm {
    built_in(name).map_or(TypeScriptForm::Alias, |entry| entry.typescript)
}
```

```rust
// from crates/iso_types/src/built_in.rs (after)
use std::sync::LazyLock;

use intern::string_key::Intern;
use prelude::Postfix;

use crate::{EntityHead, EntityName, IsoType, NamedEntity, Shape, TypeParameterName, VariantName};

/// A named entity that no literal declares.
#[derive(Debug, PartialEq, Eq)]
pub struct BuiltIn {
    pub name: EntityName,
    pub description: &'static str,
    pub type_parameters: Vec<TypeParameterName>,
    pub shape: BuiltInShape,
    pub literal_kinds: &'static [LiteralKind],
}

#[derive(Debug, PartialEq, Eq)]
pub enum BuiltInShape {
    Opaque,
    /// Each variant, with the type parameter that its payload is.
    Enum(Vec<(VariantName, Option<TypeParameterName>)>),
}

/// The kind of a literal value, whose type is a built-in entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LiteralKind {
    String,
    Integer,
    Float,
    Boolean,
    /// A list, `[1, 2]`. Its items have the expected array type's element type.
    List,
}

impl LiteralKind {
    pub fn built_in(self) -> &'static BuiltIn {
        BUILT_INS
            .iter()
            .find(|entry| entry.literal_kinds.contains(self.reference()))
            .expect("every literal kind belongs to a built-in entity")
    }
}

pub static BUILT_INS: LazyLock<[BuiltIn; 7]> = LazyLock::new(|| {
    let t = "T".intern().to::<TypeParameterName>();
    let e = "E".intern().to::<TypeParameterName>();
    [
        BuiltIn {
            name: "String".intern().to(),
            description: "The built-in type of text.",
            type_parameters: Vec::new(),
            shape: BuiltInShape::Opaque,
            literal_kinds: &[LiteralKind::String],
        },
        BuiltIn {
            name: "Number".intern().to(),
            description: "The built-in number type, an IEEE double.",
            type_parameters: Vec::new(),
            shape: BuiltInShape::Opaque,
            literal_kinds: &[LiteralKind::Integer, LiteralKind::Float],
        },
        BuiltIn {
            name: "Boolean".intern().to(),
            description: "The built-in type of `true` and `false`.",
            type_parameters: Vec::new(),
            shape: BuiltInShape::Opaque,
            literal_kinds: &[LiteralKind::Boolean],
        },
        BuiltIn {
            name: "Array".intern().to(),
            description: "The built-in list of items of type `T`.",
            type_parameters: t.wrap_vec(),
            shape: BuiltInShape::Opaque,
            literal_kinds: &[LiteralKind::List],
        },
        BuiltIn {
            name: "Option".intern().to(),
            description: "The built-in enum of `Some(T)` and `None`.",
            type_parameters: t.wrap_vec(),
            shape: BuiltInShape::Enum(vec![
                ("Some".intern().to(), t.wrap_some()),
                ("None".intern().to(), None),
            ]),
            literal_kinds: &[],
        },
        BuiltIn {
            name: "Result".intern().to(),
            description: "The built-in enum of `Ok(T)` and `Err(E)`.",
            type_parameters: vec![t, e],
            shape: BuiltInShape::Enum(vec![
                ("Ok".intern().to(), t.wrap_some()),
                ("Err".intern().to(), e.wrap_some()),
            ]),
            literal_kinds: &[],
        },
        BuiltIn {
            name: "Never".intern().to(),
            description: "The built-in enum without variants, which has no values.",
            type_parameters: Vec::new(),
            shape: BuiltInShape::Enum(Vec::new()),
            literal_kinds: &[],
        },
    ]
});

pub fn built_in(name: EntityName) -> Option<&'static BuiltIn> {
    BUILT_INS.iter().find(|entry| entry.name == name)
}

impl BuiltIn {
    pub fn head(&self) -> EntityHead {
        EntityHead {
            name: self.name,
            arity: self.type_parameters.len(),
        }
    }

    pub fn named_entity(&self) -> NamedEntity {
        NamedEntity {
            type_parameters: self.type_parameters.clone(),
            shape: match self.shape.reference() {
                BuiltInShape::Opaque => Shape::Opaque,
                BuiltInShape::Enum(variants) => Shape::Enum(
                    variants
                        .iter()
                        .copied()
                        .map(|(name, parameter)| (name, parameter.map(IsoType::parameter)))
                        .collect(),
                ),
            },
        }
    }
}
```

### crates/iso_types/src/lib.rs

The complete production portion before and after follows. Existing unit-test source is excluded.

```rust
// from crates/iso_types/src/lib.rs (before)
mod built_in;
mod iso_type;
mod matching;
mod names;
mod parameter;
mod shape;

pub use built_in::{
    BUILT_INS, BuiltIn, BuiltInShape, LiteralKind, Primitive, TypeScriptForm, built_in,
    typescript_form,
};
pub use iso_type::{EntityHead, EntityType, IsoType, TypeArgumentCountError, TypeKind};
pub use matching::{
    ParentKey, ParentKeyEntity, ParentKeyKind, common_record, match_parent, parent_key,
};
pub use names::{
    EntityName, NumberLiteralText, SelectableName, StringLiteralValue, TypeParameterName,
    ValueKeyName, VariableName, VariantName,
};
pub use parameter::Parameter;
pub use shape::{NamedEntity, Payload, Shape};
```

```rust
// from crates/iso_types/src/lib.rs (after)
mod built_in;
mod iso_type;
mod matching;
mod names;
mod parameter;
mod shape;

pub use built_in::{
    BUILT_INS, BuiltIn, BuiltInShape, LiteralKind, built_in,
};
pub use iso_type::{EntityHead, EntityType, IsoType, TypeArgumentCountError, TypeKind};
pub use matching::{
    ParentKey, ParentKeyEntity, ParentKeyKind, common_record, match_parent, parent_key,
};
pub use names::{
    EntityName, NumberLiteralText, SelectableName, StringLiteralValue, TypeParameterName,
    ValueKeyName, VariableName, VariantName,
};
pub use parameter::Parameter;
pub use shape::{NamedEntity, Payload, Shape};
```

### crates/typescript_artifacts/src/iso_type.rs

The complete production portion before and after follows. Existing unit-test source is excluded.

```rust
// from crates/typescript_artifacts/src/iso_type.rs (before)
use std::collections::BTreeMap;

use intern::Lookup;
use iso_types::{
    EntityName, IsoType, NamedEntity, Parameter, Payload, Primitive, Shape, TypeKind,
    TypeParameterName, TypeScriptForm, VariantName, typescript_form,
};
use prelude::Postfix;

use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::ModuleImports;
use crate::module::{
    FunctionType, MemberKey, TupleMember, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptType, TypedName,
};

/// `alias` supplies the local name and records any required import.
pub(crate) fn typescript_type(
    type_: &IsoType,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    match type_.kind() {
        TypeKind::Parameter(name) => {
            Identifier::try_from(name.lookup()).map(TypeScriptType::reference)
        }
        TypeKind::Entity(entity) => {
            let name = match typescript_form(entity.name()) {
                TypeScriptForm::Primitive(primitive) => {
                    return TypeScriptType::Keyword(primitive_keyword(primitive)).wrap_ok();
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
    }
}

pub(crate) fn primitive_keyword(primitive: Primitive) -> TypeScriptKeyword {
    match primitive {
        Primitive::String => TypeScriptKeyword::String,
        Primitive::Number => TypeScriptKeyword::Number,
        Primitive::Boolean => TypeScriptKeyword::Boolean,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IsoTypeAlias {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub body: IsoTypeAliasBody,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum IsoTypeAliasBody {
    Opaque,
    Branded(TypeScriptType),
    Unbranded(TypeScriptType),
}

#[cfg_attr(not(test), expect(dead_code, reason = "PR 15 generates types.ts"))]
pub(crate) fn iso_type_alias(
    name: EntityName,
    entity: &NamedEntity,
) -> Result<IsoTypeAlias, IdentifierError> {
    let body = match entity.shape.reference() {
        Shape::Opaque => IsoTypeAliasBody::Opaque,
        Shape::Struct(payload) => IsoTypeAliasBody::Branded(struct_type(name, payload)?),
        Shape::Enum(variants) => {
            let type_ = enum_type(name, variants)?;
            if entity.type_parameters.is_empty() {
                IsoTypeAliasBody::Unbranded(type_)
            } else {
                IsoTypeAliasBody::Branded(type_)
            }
        }
    };
    IsoTypeAlias {
        name,
        type_parameters: entity.type_parameters.clone(),
        body,
    }
    .wrap_ok()
}

fn local_type(type_: &IsoType) -> Result<TypeScriptType, IdentifierError> {
    typescript_type(type_, &mut |name| Identifier::try_from(name.lookup()))
}

fn struct_type(name: EntityName, payload: &Payload) -> Result<TypeScriptType, IdentifierError> {
    match payload {
        Payload::Wrapper(type_) => {
            let value = local_type(type_)?;
            match wrapper_form(type_) {
                WrapperForm::BrandedPrimitive => value.wrap_ok(),
                WrapperForm::KindAndValue => {
                    kind_and_value(name.to_string(), value).map_err(IdentifierError::from)
                }
            }
        }
        Payload::Record(keys) => {
            let mut members = members_with_kind(name.to_string());
            keys.iter().try_for_each(|(key, type_)| {
                members.insert(
                    MemberKey::Named(PropertyName::try_from(key.lookup())?),
                    local_type(type_)?,
                );
                ().wrap_ok::<IdentifierError>()
            })?;
            TypeScriptType::Object(members).wrap_ok()
        }
    }
}

fn enum_type(
    name: EntityName,
    variants: &BTreeMap<VariantName, Option<IsoType>>,
) -> Result<TypeScriptType, IdentifierError> {
    let mut types = variants.iter().map(|(variant, payload)| {
        let tag = format!("{name}.{variant}");
        match payload {
            None => TypeScriptType::Object(members_with_kind(tag)).wrap_ok(),
            Some(type_) => kind_and_value(tag, local_type(type_)?).map_err(IdentifierError::from),
        }
    });
    let Some(first) = types.next() else {
        return kind_and_value(
            name.to_string(),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        )
        .map_err(IdentifierError::from);
    };
    if variants.len() == 1 {
        return first;
    }
    std::iter::once(first)
        .chain(types)
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Union)
}

pub(crate) fn members_with_kind(tag: String) -> BTreeMap<MemberKey, TypeScriptType> {
    BTreeMap::from([(MemberKey::Kind, TypeScriptType::StringLiteral(tag))])
}

pub(crate) fn kind_and_value(
    tag: String,
    value: TypeScriptType,
) -> Result<TypeScriptType, NotIdentifierNameError> {
    let mut members = members_with_kind(tag);
    members.insert(MemberKey::Named(PropertyName::try_from("value")?), value);
    TypeScriptType::Object(members).wrap_ok()
}

#[cfg_attr(not(test), expect(dead_code, reason = "PR 15 generates types.ts"))]
pub(crate) fn iso_type_alias_item(
    alias: IsoTypeAlias,
    imports: &mut ModuleImports,
) -> Result<TypeScriptItem, IdentifierError> {
    let type_params = alias
        .type_parameters
        .iter()
        .map(|name| Identifier::try_from(name.lookup()).map(TypeParam))
        .collect::<Result<Vec<_>, _>>()?;
    let aliased = match alias.body {
        IsoTypeAliasBody::Opaque => {
            let args = type_params
                .iter()
                .map(|param| TypeScriptType::reference(param.0))
                .collect();
            let exported = imports.entity_type(alias.name, args)?;
            if type_params.is_empty() {
                exported
            } else {
                TypeScriptType::generic(Identifier::try_from("ReturnType")?, exported.wrap_vec())
            }
        }
        IsoTypeAliasBody::Branded(type_) => TypeScriptType::Intersection(vec![
            type_,
            brand(alias.name, type_params.as_slice(), imports)?,
        ]),
        IsoTypeAliasBody::Unbranded(type_) => type_,
    };
    TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: Identifier::try_from(alias.name.lookup())?,
        type_params,
        aliased,
    })
    .wrap_ok()
}

fn brand(
    name: EntityName,
    params: &[TypeParam],
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let mut members = TypeScriptType::StringLiteral(name.to_string()).wrap_vec();
    params.iter().try_for_each(|param| {
        let parameter = TypedName {
            name: Identifier::try_from("value")?,
            type_: TypeScriptType::reference(param.0),
        };
        members.push(TypeScriptType::Function(
            FunctionType {
                params: parameter.wrap_vec(),
                return_type: TypeScriptType::reference(param.0),
            }
            .boxed(),
        ));
        ().wrap_ok::<IdentifierError>()
    })?;
    TypeScriptType::Object(BTreeMap::from([(
        imports.nominal(),
        TypeScriptType::UnlabelledTuple(members),
    )]))
    .wrap_ok()
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "PR 19 converts field parameters")
)]
pub(crate) fn typescript_parameters(
    parameters: &[Parameter],
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    parameters
        .iter()
        .map(|parameter| {
            TupleMember {
                label: Identifier::try_from(parameter.name.lookup())?,
                type_: typescript_type(parameter.type_.reference(), alias)?,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Tuple)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WrapperForm {
    BrandedPrimitive,
    KindAndValue,
}

/// A generic wrapper keeps its representation after substitution.
pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm {
    match payload.kind() {
        TypeKind::Parameter(_) => WrapperForm::KindAndValue,
        TypeKind::Entity(entity) => match typescript_form(entity.name()) {
            TypeScriptForm::Primitive(_) => WrapperForm::BrandedPrimitive,
            TypeScriptForm::ReadonlyArray | TypeScriptForm::Alias => WrapperForm::KindAndValue,
        },
    }
}
```

```rust
// from crates/typescript_artifacts/src/iso_type.rs (after)
use crate::built_in::{Primitive, TypeScriptForm, typescript_form};
use std::collections::BTreeMap;

use intern::Lookup;
use iso_types::{
    EntityName, IsoType, NamedEntity, Parameter, Payload, Shape, TypeKind,
    TypeParameterName, VariantName, built_in,
};
use prelude::Postfix;

use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::ModuleImports;
use crate::module::{
    FunctionType, MemberKey, TupleMember, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptType, TypedName,
};

/// `alias` supplies the local name and records any required import.
pub(crate) fn typescript_type(
    type_: &IsoType,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    match type_.kind() {
        TypeKind::Parameter(name) => {
            Identifier::try_from(name.lookup()).map(TypeScriptType::reference)
        }
        TypeKind::Entity(entity) => {
            let name = match built_in(entity.name()).map_or(TypeScriptForm::Alias, typescript_form) {
                TypeScriptForm::Primitive(primitive) => {
                    return TypeScriptType::Keyword(primitive_keyword(primitive)).wrap_ok();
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
    }
}

pub(crate) fn primitive_keyword(primitive: Primitive) -> TypeScriptKeyword {
    match primitive {
        Primitive::String => TypeScriptKeyword::String,
        Primitive::Number => TypeScriptKeyword::Number,
        Primitive::Boolean => TypeScriptKeyword::Boolean,
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IsoTypeAlias {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub body: IsoTypeAliasBody,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum IsoTypeAliasBody {
    Opaque,
    Branded(TypeScriptType),
    Unbranded(TypeScriptType),
}

#[cfg_attr(not(test), expect(dead_code, reason = "PR 15 generates types.ts"))]
pub(crate) fn iso_type_alias(
    name: EntityName,
    entity: &NamedEntity,
) -> Result<IsoTypeAlias, IdentifierError> {
    let body = match entity.shape.reference() {
        Shape::Opaque => IsoTypeAliasBody::Opaque,
        Shape::Struct(payload) => IsoTypeAliasBody::Branded(struct_type(name, payload)?),
        Shape::Enum(variants) => {
            let type_ = enum_type(name, variants)?;
            if entity.type_parameters.is_empty() {
                IsoTypeAliasBody::Unbranded(type_)
            } else {
                IsoTypeAliasBody::Branded(type_)
            }
        }
    };
    IsoTypeAlias {
        name,
        type_parameters: entity.type_parameters.clone(),
        body,
    }
    .wrap_ok()
}

fn local_type(type_: &IsoType) -> Result<TypeScriptType, IdentifierError> {
    typescript_type(type_, &mut |name| Identifier::try_from(name.lookup()))
}

fn struct_type(name: EntityName, payload: &Payload) -> Result<TypeScriptType, IdentifierError> {
    match payload {
        Payload::Wrapper(type_) => {
            let value = local_type(type_)?;
            match wrapper_form(type_) {
                WrapperForm::BrandedPrimitive => value.wrap_ok(),
                WrapperForm::KindAndValue => {
                    kind_and_value(name.to_string(), value).map_err(IdentifierError::from)
                }
            }
        }
        Payload::Record(keys) => {
            let mut members = members_with_kind(name.to_string());
            keys.iter().try_for_each(|(key, type_)| {
                members.insert(
                    MemberKey::Named(PropertyName::try_from(key.lookup())?),
                    local_type(type_)?,
                );
                ().wrap_ok::<IdentifierError>()
            })?;
            TypeScriptType::Object(members).wrap_ok()
        }
    }
}

fn enum_type(
    name: EntityName,
    variants: &BTreeMap<VariantName, Option<IsoType>>,
) -> Result<TypeScriptType, IdentifierError> {
    let mut types = variants.iter().map(|(variant, payload)| {
        let tag = format!("{name}.{variant}");
        match payload {
            None => TypeScriptType::Object(members_with_kind(tag)).wrap_ok(),
            Some(type_) => kind_and_value(tag, local_type(type_)?).map_err(IdentifierError::from),
        }
    });
    let Some(first) = types.next() else {
        return kind_and_value(
            name.to_string(),
            TypeScriptType::Keyword(TypeScriptKeyword::Never),
        )
        .map_err(IdentifierError::from);
    };
    if variants.len() == 1 {
        return first;
    }
    std::iter::once(first)
        .chain(types)
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Union)
}

pub(crate) fn members_with_kind(tag: String) -> BTreeMap<MemberKey, TypeScriptType> {
    BTreeMap::from([(MemberKey::Kind, TypeScriptType::StringLiteral(tag))])
}

pub(crate) fn kind_and_value(
    tag: String,
    value: TypeScriptType,
) -> Result<TypeScriptType, NotIdentifierNameError> {
    let mut members = members_with_kind(tag);
    members.insert(MemberKey::Named(PropertyName::try_from("value")?), value);
    TypeScriptType::Object(members).wrap_ok()
}

#[cfg_attr(not(test), expect(dead_code, reason = "PR 15 generates types.ts"))]
pub(crate) fn iso_type_alias_item(
    alias: IsoTypeAlias,
    imports: &mut ModuleImports,
) -> Result<TypeScriptItem, IdentifierError> {
    let type_params = alias
        .type_parameters
        .iter()
        .map(|name| Identifier::try_from(name.lookup()).map(TypeParam))
        .collect::<Result<Vec<_>, _>>()?;
    let aliased = match alias.body {
        IsoTypeAliasBody::Opaque => {
            let args = type_params
                .iter()
                .map(|param| TypeScriptType::reference(param.0))
                .collect();
            let exported = imports.entity_type(alias.name, args)?;
            if type_params.is_empty() {
                exported
            } else {
                TypeScriptType::generic(Identifier::try_from("ReturnType")?, exported.wrap_vec())
            }
        }
        IsoTypeAliasBody::Branded(type_) => TypeScriptType::Intersection(vec![
            type_,
            brand(alias.name, type_params.as_slice(), imports)?,
        ]),
        IsoTypeAliasBody::Unbranded(type_) => type_,
    };
    TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: Identifier::try_from(alias.name.lookup())?,
        type_params,
        aliased,
    })
    .wrap_ok()
}

fn brand(
    name: EntityName,
    params: &[TypeParam],
    imports: &mut ModuleImports,
) -> Result<TypeScriptType, IdentifierError> {
    let mut members = TypeScriptType::StringLiteral(name.to_string()).wrap_vec();
    params.iter().try_for_each(|param| {
        let parameter = TypedName {
            name: Identifier::try_from("value")?,
            type_: TypeScriptType::reference(param.0),
        };
        members.push(TypeScriptType::Function(
            FunctionType {
                params: parameter.wrap_vec(),
                return_type: TypeScriptType::reference(param.0),
            }
            .boxed(),
        ));
        ().wrap_ok::<IdentifierError>()
    })?;
    TypeScriptType::Object(BTreeMap::from([(
        imports.nominal(),
        TypeScriptType::UnlabelledTuple(members),
    )]))
    .wrap_ok()
}

#[cfg_attr(
    not(test),
    expect(dead_code, reason = "PR 19 converts field parameters")
)]
pub(crate) fn typescript_parameters(
    parameters: &[Parameter],
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    parameters
        .iter()
        .map(|parameter| {
            TupleMember {
                label: Identifier::try_from(parameter.name.lookup())?,
                type_: typescript_type(parameter.type_.reference(), alias)?,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Tuple)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WrapperForm {
    BrandedPrimitive,
    KindAndValue,
}

/// A generic wrapper keeps its representation after substitution.
pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm {
    match payload.kind() {
        TypeKind::Parameter(_) => WrapperForm::KindAndValue,
        TypeKind::Entity(entity) => match built_in(entity.name()).map_or(TypeScriptForm::Alias, typescript_form) {
            TypeScriptForm::Primitive(_) => WrapperForm::BrandedPrimitive,
            TypeScriptForm::ReadonlyArray | TypeScriptForm::Alias => WrapperForm::KindAndValue,
        },
    }
}
```

### crates/typescript_artifacts/src/imports.rs

The complete production portion before and after follows. Existing unit-test source is excluded.

```rust
// from crates/typescript_artifacts/src/imports.rs (before)
use std::collections::{BTreeMap, BTreeSet};

use crate::iso_type::primitive_keyword;
use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile};
use intern::Lookup;
use iso_types::{TypeScriptForm, typescript_form};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
};
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;
use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::module::{Expression, Import, ImportClause, ImportKind, MemberKey, TypeScriptType};
use crate::names::{
    DISPOSABLE_TYPES, EXECUTE_ENTRYPOINT, EXECUTION_PLAN, EntrypointArtifact, FieldArtifact,
    ITEM_CLEANUP_PAIR, RESOLVER, RUNTIME, RecordPlanFile, artifact_module, constructed_field_name,
    entity_alias, entrypoint_artifact_module, entrypoint_import_name, output_type_name,
    param_type_name, parameters_type_name, record_plan_alias, record_plan_module_path,
    resolver_alias,
};
use crate::project::{entity_export, field_export, source_from_artifact_folder};

#[derive(Default)]
pub(crate) struct ModuleImports(BTreeSet<ImportedName>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportedName {
    /// `import type { <name> } from '@isograph/runtime'`
    RuntimeType(RuntimeTypeName),
    /// `import { executeEntrypoint } from '@isograph/runtime'`
    ExecuteEntrypoint,
    /// `import type { ItemCleanupPair } from '@isograph/disposable-types'`
    ItemCleanupPair,
    Resolver(SelectableKey),
    ResolverType(SelectableKey),
    EntityType(EntityName),
    OutputType(SelectableKey),
    ConstructedField(SelectableKey),
    ParamType(SelectableKey),
    ParametersType(SelectableKey),
    ExecutionPlan(SelectableKey),
    Entrypoint(SelectableKey),
    /// `import <E>__record_plan__<hash> from '<path to E/record_plans/hash>'`
    RecordPlan(RecordPlanFile),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
pub(crate) enum RuntimeTypeName {
    ArgumentMismatch,
    CheckedArguments,
    CheckedConstructedField,
    ConstructedOnRecord,
    DisposableIdentityWithInput,
    DisposableIdentityWithInputTo,
    Entity,
    ExecutionPlan,
    IdentityWithInput,
    IdentityWithInputTo,
    MatchesWhitespaceAndString,
    NestedPlan,
    #[strum(serialize = "nominal")]
    Nominal,
    SelectionName,
}

impl ModuleImports {
    /// The identifier of the function of `field`.
    pub(crate) fn resolver(&mut self, field: SelectableKey) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::Resolver(field));
        resolver_alias(field).map(Expression::Identifier)
    }

    /// The identifier of the default export of `file`.
    pub(crate) fn record_plan(
        &mut self,
        file: RecordPlanFile,
    ) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::RecordPlan(file));
        record_plan_alias(file).map(Expression::Identifier)
    }

    pub(crate) fn nominal(&mut self) -> MemberKey {
        self.0
            .insert(ImportedName::RuntimeType(RuntimeTypeName::Nominal));
        MemberKey::Nominal
    }

    /// The reference to the type `name` that `@isograph/runtime` exports.
    pub(crate) fn runtime_type(
        &mut self,
        name: RuntimeTypeName,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::RuntimeType(name));
        Identifier::try_from(name.to::<&str>()).map(TypeScriptType::reference)
    }

    /// `name<args>`, where `name` is a type that `@isograph/runtime` exports.
    pub(crate) fn generic_runtime_type(
        &mut self,
        name: RuntimeTypeName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::RuntimeType(name));
        TypeScriptType::generic(Identifier::try_from(name.to::<&str>())?, args).wrap_ok()
    }

    /// The identifier of the default export of the `execution_plan.ts` of
    /// `entrypoint`.
    pub(crate) fn execution_plan(
        &mut self,
        entrypoint: SelectableKey,
    ) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::ExecutionPlan(entrypoint));
        Identifier::try_from(EXECUTION_PLAN).map(Expression::Identifier)
    }

    /// The identifier of `executeEntrypoint` from `@isograph/runtime`.
    pub(crate) fn execute_entrypoint(&mut self) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::ExecuteEntrypoint);
        Identifier::try_from(EXECUTE_ENTRYPOINT).map(Expression::Identifier)
    }

    /// `ItemCleanupPair<item>`
    pub(crate) fn item_cleanup_pair(
        &mut self,
        item: TypeScriptType,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ItemCleanupPair);
        TypeScriptType::generic(Identifier::try_from(ITEM_CLEANUP_PAIR)?, item.wrap_vec()).wrap_ok()
    }

    /// The type that the `param_type.ts` of `field` exports.
    pub(crate) fn param_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParamType(field));
        param_type_name(field).map(TypeScriptType::reference)
    }

    /// The type that the `parameters_type.ts` of `field` exports.
    pub(crate) fn parameters_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParametersType(field));
        parameters_type_name(field).map(TypeScriptType::reference)
    }

    /// `typeof <name>`, where `<name>` is the default export of the
    /// `entrypoint.ts` of `entrypoint`, imported as a type.
    pub(crate) fn entrypoint_type(
        &mut self,
        entrypoint: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::Entrypoint(entrypoint));
        TypeScriptType::typeof_query(entrypoint_import_name(entrypoint)?, Vec::new(), Vec::new())
            .wrap_ok()
    }

    /// A primitive keyword or the type of the exported const.
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        // Temporary until PR 38 converts the last reader of a bare name.
        if let TypeScriptForm::Primitive(primitive) = typescript_form(entity) {
            return TypeScriptType::Keyword(primitive_keyword(primitive)).wrap_ok();
        }
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }

    /// The type that the `output_type.ts` of `field` exports.
    pub(crate) fn output_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::OutputType(field));
        output_type_name(field).map(TypeScriptType::reference)
    }

    /// `typeof <E>__<f>__constructed_field.<function><args>`
    pub(crate) fn constructed_field_function(
        &mut self,
        field: SelectableKey,
        function: &str,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ConstructedField(field));
        TypeScriptType::typeof_query(
            constructed_field_name(field)?,
            PropertyName::try_from(function)?.wrap_vec(),
            args,
        )
        .wrap_ok()
    }

    /// `typeof resolver`, where `resolver` is the function of `field`, imported
    /// as a type.
    pub(crate) fn resolver_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ResolverType(field));
        TypeScriptType::typeof_query(Identifier::try_from(RESOLVER)?, Vec::new(), Vec::new())
            .wrap_ok()
    }

    /// Statements from packages come first and statements from relative modules
    /// after, and each group is in byte order of the specifier. For one
    /// specifier, `import type` comes before `import`, a default import comes
    /// before the named imports, and the named imports are in byte order of
    /// their local names.
    pub(crate) fn statements<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        importer: &ArtifactPath,
    ) -> DiagnosticResult<Vec<Import>>
    where
        TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
    {
        self.0
            .into_iter()
            .map(|name| imported_binding(db, client, importer, name))
            .try_fold(
                BTreeMap::<(ImportedModule, ImportKind), Bindings>::new(),
                |mut statements, imported| {
                    let imported = imported?;
                    let bindings = statements
                        .entry((imported.from, imported.kind))
                        .or_default();
                    match imported.binding {
                        Binding::Default(local) => {
                            bindings.defaults.insert(local);
                        }
                        Binding::Named(specifier) => {
                            bindings.named.insert(specifier.local, specifier.imported);
                        }
                    }
                    statements.wrap_ok::<Diagnostic>()
                },
            )?
            .into_iter()
            .flat_map(|((from, kind), bindings)| {
                let from = match from {
                    ImportedModule::Package(package) => package.to_owned(),
                    ImportedModule::Relative(specifier) => specifier,
                };
                let named = if bindings.named.is_empty() {
                    None
                } else {
                    ImportClause::Named(bindings.named).wrap_some()
                };
                bindings
                    .defaults
                    .into_iter()
                    .map(ImportClause::Default)
                    .chain(named)
                    .map(move |clause| Import {
                        kind,
                        clause,
                        from: from.clone(),
                    })
            })
            .collect::<Vec<_>>()
            .wrap_ok()
    }
}

/// The derived `Ord` orders import statements. Packages come before relative
/// modules, and the specifiers of one variant are in byte order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportedModule {
    Package(&'static str),
    Relative(String),
}

struct ImportedBinding {
    from: ImportedModule,
    kind: ImportKind,
    binding: Binding,
}

enum Binding {
    /// `import <local> from`
    Default(Identifier),
    /// `import { <specifier> } from`
    Named(ImportSpecifier),
}

/// `<imported> as <local>`. `imported` is an export name of the module.
struct ImportSpecifier {
    imported: String,
    local: Identifier,
}

impl ImportSpecifier {
    fn plain(local: Identifier) -> Self {
        ImportSpecifier {
            imported: local.as_str().to_owned(),
            local,
        }
    }

    fn renamed(imported: &str, local: Identifier) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local,
        }
    }
}

/// A key of `named` is the local name of a specifier, and its value is the
/// imported name.
#[derive(Default)]
struct Bindings {
    defaults: BTreeSet<Identifier>,
    named: BTreeMap<Identifier, String>,
}

fn imported_binding<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: &ArtifactPath,
    name: ImportedName,
) -> DiagnosticResult<ImportedBinding>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let artifact = |key: SelectableKey, artifact: FieldArtifact| {
        relative_module(importer, artifact_module(key, artifact).as_str())
    };
    let entrypoint_artifact = |key: SelectableKey, artifact: EntrypointArtifact| {
        relative_module(importer, entrypoint_artifact_module(key, artifact).as_str())
    };
    let named_type = |from: ImportedModule, specifier: ImportSpecifier| ImportedBinding {
        from,
        kind: ImportKind::Type,
        binding: Binding::Named(specifier),
    };
    match name {
        ImportedName::RuntimeType(name) => named_type(
            ImportedModule::Package(RUNTIME),
            ImportSpecifier::plain(Identifier::try_from(name.to::<&str>())?),
        ),
        ImportedName::ExecuteEntrypoint => ImportedBinding {
            from: ImportedModule::Package(RUNTIME),
            kind: ImportKind::Value,
            binding: Binding::Named(ImportSpecifier::plain(Identifier::try_from(
                EXECUTE_ENTRYPOINT,
            )?)),
        },
        ImportedName::ItemCleanupPair => named_type(
            ImportedModule::Package(DISPOSABLE_TYPES),
            ImportSpecifier::plain(Identifier::try_from(ITEM_CLEANUP_PAIR)?),
        ),
        ImportedName::Resolver(key) => {
            let export = field_export(db, client, key.entity, key.selectable).clone_err()?;
            ImportedBinding {
                from: source_module(db, importer, export.path)?,
                kind: ImportKind::Value,
                binding: Binding::Named(ImportSpecifier::renamed(
                    export.name.lookup(),
                    resolver_alias(key)?,
                )),
            }
        }
        ImportedName::ResolverType(key) => {
            let export = field_export(db, client, key.entity, key.selectable).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), Identifier::try_from(RESOLVER)?),
            )
        }
        ImportedName::EntityType(entity) => {
            let export = entity_export(db, client, entity).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), entity_alias(entity)?),
            )
        }
        ImportedName::OutputType(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(output_type_name(key)?),
        ),
        ImportedName::ConstructedField(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(constructed_field_name(key)?),
        ),
        ImportedName::ParamType(key) => named_type(
            artifact(key, FieldArtifact::ParamType),
            ImportSpecifier::plain(param_type_name(key)?),
        ),
        ImportedName::ParametersType(key) => named_type(
            artifact(key, FieldArtifact::ParametersType),
            ImportSpecifier::plain(parameters_type_name(key)?),
        ),
        ImportedName::ExecutionPlan(key) => ImportedBinding {
            from: entrypoint_artifact(key, EntrypointArtifact::ExecutionPlan),
            kind: ImportKind::Value,
            binding: Binding::Default(Identifier::try_from(EXECUTION_PLAN)?),
        },
        ImportedName::Entrypoint(key) => ImportedBinding {
            from: entrypoint_artifact(key, EntrypointArtifact::Entrypoint),
            kind: ImportKind::Type,
            binding: Binding::Default(entrypoint_import_name(key)?),
        },
        ImportedName::RecordPlan(file) => ImportedBinding {
            from: relative_module(importer, record_plan_module_path(file).as_str()),
            kind: ImportKind::Value,
            binding: Binding::Default(record_plan_alias(file)?),
        },
    }
    .wrap_ok()
}

/// `target` is a path from the artifact folder, without an extension. A module
/// in the folder of `importer` gets the specifier `./<file>`. Any other module
/// gets one `..` for each folder between the artifact folder and `importer`,
/// followed by `target`.
fn relative_module(importer: &ArtifactPath, target: &str) -> ImportedModule {
    let importer_folder = importer.as_str().rsplit_once('/').map(|(folder, _)| folder);
    let from_importer = match target.rsplit_once('/') {
        Some((folder, file)) if importer_folder == folder.wrap_some() => file.to_owned(),
        Some(_) | None => importer_folder
            .into_iter()
            .flat_map(|folder| folder.split('/'))
            .map(|_| "..")
            .chain(std::iter::once(target))
            .collect::<Vec<_>>()
            .join("/"),
    };
    ImportedModule::Relative(if from_importer.starts_with("../") {
        from_importer
    } else {
        format!("./{from_importer}")
    })
}

fn source_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    importer: &ArtifactPath,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<ImportedModule> {
    relative_module(
        importer,
        source_from_artifact_folder(db, path).clone_err()?.as_str(),
    )
    .wrap_ok()
}
```

```rust
// from crates/typescript_artifacts/src/imports.rs (after)
use std::collections::{BTreeMap, BTreeSet};

use crate::iso_type::primitive_keyword;
use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile};
use intern::Lookup;
use iso_types::built_in;
use crate::built_in::{TypeScriptForm, typescript_form};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
};
use prelude::{ErrClone, Postfix};

use crate::TypeScriptLiteralContext;
use crate::identifier::{Identifier, IdentifierError, PropertyName};
use crate::module::{Expression, Import, ImportClause, ImportKind, MemberKey, TypeScriptType};
use crate::names::{
    DISPOSABLE_TYPES, EXECUTE_ENTRYPOINT, EXECUTION_PLAN, EntrypointArtifact, FieldArtifact,
    ITEM_CLEANUP_PAIR, RESOLVER, RUNTIME, RecordPlanFile, artifact_module, constructed_field_name,
    entity_alias, entrypoint_artifact_module, entrypoint_import_name, output_type_name,
    param_type_name, parameters_type_name, record_plan_alias, record_plan_module_path,
    resolver_alias,
};
use crate::project::{entity_export, field_export, source_from_artifact_folder};

#[derive(Default)]
pub(crate) struct ModuleImports(BTreeSet<ImportedName>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportedName {
    /// `import type { <name> } from '@isograph/runtime'`
    RuntimeType(RuntimeTypeName),
    /// `import { executeEntrypoint } from '@isograph/runtime'`
    ExecuteEntrypoint,
    /// `import type { ItemCleanupPair } from '@isograph/disposable-types'`
    ItemCleanupPair,
    Resolver(SelectableKey),
    ResolverType(SelectableKey),
    EntityType(EntityName),
    OutputType(SelectableKey),
    ConstructedField(SelectableKey),
    ParamType(SelectableKey),
    ParametersType(SelectableKey),
    ExecutionPlan(SelectableKey),
    Entrypoint(SelectableKey),
    /// `import <E>__record_plan__<hash> from '<path to E/record_plans/hash>'`
    RecordPlan(RecordPlanFile),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::IntoStaticStr)]
pub(crate) enum RuntimeTypeName {
    ArgumentMismatch,
    CheckedArguments,
    CheckedConstructedField,
    ConstructedOnRecord,
    DisposableIdentityWithInput,
    DisposableIdentityWithInputTo,
    Entity,
    ExecutionPlan,
    IdentityWithInput,
    IdentityWithInputTo,
    MatchesWhitespaceAndString,
    NestedPlan,
    #[strum(serialize = "nominal")]
    Nominal,
    SelectionName,
}

impl ModuleImports {
    /// The identifier of the function of `field`.
    pub(crate) fn resolver(&mut self, field: SelectableKey) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::Resolver(field));
        resolver_alias(field).map(Expression::Identifier)
    }

    /// The identifier of the default export of `file`.
    pub(crate) fn record_plan(
        &mut self,
        file: RecordPlanFile,
    ) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::RecordPlan(file));
        record_plan_alias(file).map(Expression::Identifier)
    }

    pub(crate) fn nominal(&mut self) -> MemberKey {
        self.0
            .insert(ImportedName::RuntimeType(RuntimeTypeName::Nominal));
        MemberKey::Nominal
    }

    /// The reference to the type `name` that `@isograph/runtime` exports.
    pub(crate) fn runtime_type(
        &mut self,
        name: RuntimeTypeName,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::RuntimeType(name));
        Identifier::try_from(name.to::<&str>()).map(TypeScriptType::reference)
    }

    /// `name<args>`, where `name` is a type that `@isograph/runtime` exports.
    pub(crate) fn generic_runtime_type(
        &mut self,
        name: RuntimeTypeName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::RuntimeType(name));
        TypeScriptType::generic(Identifier::try_from(name.to::<&str>())?, args).wrap_ok()
    }

    /// The identifier of the default export of the `execution_plan.ts` of
    /// `entrypoint`.
    pub(crate) fn execution_plan(
        &mut self,
        entrypoint: SelectableKey,
    ) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::ExecutionPlan(entrypoint));
        Identifier::try_from(EXECUTION_PLAN).map(Expression::Identifier)
    }

    /// The identifier of `executeEntrypoint` from `@isograph/runtime`.
    pub(crate) fn execute_entrypoint(&mut self) -> Result<Expression, IdentifierError> {
        self.0.insert(ImportedName::ExecuteEntrypoint);
        Identifier::try_from(EXECUTE_ENTRYPOINT).map(Expression::Identifier)
    }

    /// `ItemCleanupPair<item>`
    pub(crate) fn item_cleanup_pair(
        &mut self,
        item: TypeScriptType,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ItemCleanupPair);
        TypeScriptType::generic(Identifier::try_from(ITEM_CLEANUP_PAIR)?, item.wrap_vec()).wrap_ok()
    }

    /// The type that the `param_type.ts` of `field` exports.
    pub(crate) fn param_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParamType(field));
        param_type_name(field).map(TypeScriptType::reference)
    }

    /// The type that the `parameters_type.ts` of `field` exports.
    pub(crate) fn parameters_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ParametersType(field));
        parameters_type_name(field).map(TypeScriptType::reference)
    }

    /// `typeof <name>`, where `<name>` is the default export of the
    /// `entrypoint.ts` of `entrypoint`, imported as a type.
    pub(crate) fn entrypoint_type(
        &mut self,
        entrypoint: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::Entrypoint(entrypoint));
        TypeScriptType::typeof_query(entrypoint_import_name(entrypoint)?, Vec::new(), Vec::new())
            .wrap_ok()
    }

    /// A primitive keyword or the type of the exported const.
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        // Temporary until PR 38 converts the last reader of a bare name.
        if let TypeScriptForm::Primitive(primitive) = built_in(entity).map_or(TypeScriptForm::Alias, typescript_form) {
            return TypeScriptType::Keyword(primitive_keyword(primitive)).wrap_ok();
        }
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }

    /// The type that the `output_type.ts` of `field` exports.
    pub(crate) fn output_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::OutputType(field));
        output_type_name(field).map(TypeScriptType::reference)
    }

    /// `typeof <E>__<f>__constructed_field.<function><args>`
    pub(crate) fn constructed_field_function(
        &mut self,
        field: SelectableKey,
        function: &str,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ConstructedField(field));
        TypeScriptType::typeof_query(
            constructed_field_name(field)?,
            PropertyName::try_from(function)?.wrap_vec(),
            args,
        )
        .wrap_ok()
    }

    /// `typeof resolver`, where `resolver` is the function of `field`, imported
    /// as a type.
    pub(crate) fn resolver_type(
        &mut self,
        field: SelectableKey,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::ResolverType(field));
        TypeScriptType::typeof_query(Identifier::try_from(RESOLVER)?, Vec::new(), Vec::new())
            .wrap_ok()
    }

    /// Statements from packages come first and statements from relative modules
    /// after, and each group is in byte order of the specifier. For one
    /// specifier, `import type` comes before `import`, a default import comes
    /// before the named imports, and the named imports are in byte order of
    /// their local names.
    pub(crate) fn statements<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        importer: &ArtifactPath,
    ) -> DiagnosticResult<Vec<Import>>
    where
        TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
    {
        self.0
            .into_iter()
            .map(|name| imported_binding(db, client, importer, name))
            .try_fold(
                BTreeMap::<(ImportedModule, ImportKind), Bindings>::new(),
                |mut statements, imported| {
                    let imported = imported?;
                    let bindings = statements
                        .entry((imported.from, imported.kind))
                        .or_default();
                    match imported.binding {
                        Binding::Default(local) => {
                            bindings.defaults.insert(local);
                        }
                        Binding::Named(specifier) => {
                            bindings.named.insert(specifier.local, specifier.imported);
                        }
                    }
                    statements.wrap_ok::<Diagnostic>()
                },
            )?
            .into_iter()
            .flat_map(|((from, kind), bindings)| {
                let from = match from {
                    ImportedModule::Package(package) => package.to_owned(),
                    ImportedModule::Relative(specifier) => specifier,
                };
                let named = if bindings.named.is_empty() {
                    None
                } else {
                    ImportClause::Named(bindings.named).wrap_some()
                };
                bindings
                    .defaults
                    .into_iter()
                    .map(ImportClause::Default)
                    .chain(named)
                    .map(move |clause| Import {
                        kind,
                        clause,
                        from: from.clone(),
                    })
            })
            .collect::<Vec<_>>()
            .wrap_ok()
    }
}

/// The derived `Ord` orders import statements. Packages come before relative
/// modules, and the specifiers of one variant are in byte order.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum ImportedModule {
    Package(&'static str),
    Relative(String),
}

struct ImportedBinding {
    from: ImportedModule,
    kind: ImportKind,
    binding: Binding,
}

enum Binding {
    /// `import <local> from`
    Default(Identifier),
    /// `import { <specifier> } from`
    Named(ImportSpecifier),
}

/// `<imported> as <local>`. `imported` is an export name of the module.
struct ImportSpecifier {
    imported: String,
    local: Identifier,
}

impl ImportSpecifier {
    fn plain(local: Identifier) -> Self {
        ImportSpecifier {
            imported: local.as_str().to_owned(),
            local,
        }
    }

    fn renamed(imported: &str, local: Identifier) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local,
        }
    }
}

/// A key of `named` is the local name of a specifier, and its value is the
/// imported name.
#[derive(Default)]
struct Bindings {
    defaults: BTreeSet<Identifier>,
    named: BTreeMap<Identifier, String>,
}

fn imported_binding<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: &ArtifactPath,
    name: ImportedName,
) -> DiagnosticResult<ImportedBinding>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let artifact = |key: SelectableKey, artifact: FieldArtifact| {
        relative_module(importer, artifact_module(key, artifact).as_str())
    };
    let entrypoint_artifact = |key: SelectableKey, artifact: EntrypointArtifact| {
        relative_module(importer, entrypoint_artifact_module(key, artifact).as_str())
    };
    let named_type = |from: ImportedModule, specifier: ImportSpecifier| ImportedBinding {
        from,
        kind: ImportKind::Type,
        binding: Binding::Named(specifier),
    };
    match name {
        ImportedName::RuntimeType(name) => named_type(
            ImportedModule::Package(RUNTIME),
            ImportSpecifier::plain(Identifier::try_from(name.to::<&str>())?),
        ),
        ImportedName::ExecuteEntrypoint => ImportedBinding {
            from: ImportedModule::Package(RUNTIME),
            kind: ImportKind::Value,
            binding: Binding::Named(ImportSpecifier::plain(Identifier::try_from(
                EXECUTE_ENTRYPOINT,
            )?)),
        },
        ImportedName::ItemCleanupPair => named_type(
            ImportedModule::Package(DISPOSABLE_TYPES),
            ImportSpecifier::plain(Identifier::try_from(ITEM_CLEANUP_PAIR)?),
        ),
        ImportedName::Resolver(key) => {
            let export = field_export(db, client, key.entity, key.selectable).clone_err()?;
            ImportedBinding {
                from: source_module(db, importer, export.path)?,
                kind: ImportKind::Value,
                binding: Binding::Named(ImportSpecifier::renamed(
                    export.name.lookup(),
                    resolver_alias(key)?,
                )),
            }
        }
        ImportedName::ResolverType(key) => {
            let export = field_export(db, client, key.entity, key.selectable).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), Identifier::try_from(RESOLVER)?),
            )
        }
        ImportedName::EntityType(entity) => {
            let export = entity_export(db, client, entity).clone_err()?;
            named_type(
                source_module(db, importer, export.path)?,
                ImportSpecifier::renamed(export.name.lookup(), entity_alias(entity)?),
            )
        }
        ImportedName::OutputType(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(output_type_name(key)?),
        ),
        ImportedName::ConstructedField(key) => named_type(
            artifact(key, FieldArtifact::OutputType),
            ImportSpecifier::plain(constructed_field_name(key)?),
        ),
        ImportedName::ParamType(key) => named_type(
            artifact(key, FieldArtifact::ParamType),
            ImportSpecifier::plain(param_type_name(key)?),
        ),
        ImportedName::ParametersType(key) => named_type(
            artifact(key, FieldArtifact::ParametersType),
            ImportSpecifier::plain(parameters_type_name(key)?),
        ),
        ImportedName::ExecutionPlan(key) => ImportedBinding {
            from: entrypoint_artifact(key, EntrypointArtifact::ExecutionPlan),
            kind: ImportKind::Value,
            binding: Binding::Default(Identifier::try_from(EXECUTION_PLAN)?),
        },
        ImportedName::Entrypoint(key) => ImportedBinding {
            from: entrypoint_artifact(key, EntrypointArtifact::Entrypoint),
            kind: ImportKind::Type,
            binding: Binding::Default(entrypoint_import_name(key)?),
        },
        ImportedName::RecordPlan(file) => ImportedBinding {
            from: relative_module(importer, record_plan_module_path(file).as_str()),
            kind: ImportKind::Value,
            binding: Binding::Default(record_plan_alias(file)?),
        },
    }
    .wrap_ok()
}

/// `target` is a path from the artifact folder, without an extension. A module
/// in the folder of `importer` gets the specifier `./<file>`. Any other module
/// gets one `..` for each folder between the artifact folder and `importer`,
/// followed by `target`.
fn relative_module(importer: &ArtifactPath, target: &str) -> ImportedModule {
    let importer_folder = importer.as_str().rsplit_once('/').map(|(folder, _)| folder);
    let from_importer = match target.rsplit_once('/') {
        Some((folder, file)) if importer_folder == folder.wrap_some() => file.to_owned(),
        Some(_) | None => importer_folder
            .into_iter()
            .flat_map(|folder| folder.split('/'))
            .map(|_| "..")
            .chain(std::iter::once(target))
            .collect::<Vec<_>>()
            .join("/"),
    };
    ImportedModule::Relative(if from_importer.starts_with("../") {
        from_importer
    } else {
        format!("./{from_importer}")
    })
}

fn source_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    importer: &ArtifactPath,
    path: RelativePathToSourceFile,
) -> DiagnosticResult<ImportedModule> {
    relative_module(
        importer,
        source_from_artifact_folder(db, path).clone_err()?.as_str(),
    )
    .wrap_ok()
}
```

### crates/typescript_artifacts/src/lib.rs

The complete production portion before and after follows. Existing unit-test source is excluded.

```rust
// from crates/typescript_artifacts/src/lib.rs (before)
mod entrypoint;
mod execution_plan;
mod format;
mod identifier;
mod imports;
mod iso;
mod iso_type;
mod module;
mod names;
mod output_type;
mod param_type;
mod parameters_type;
mod project;
mod swc;

use common_lang_types::{ConstExportName, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, declared_field_keys,
    entrypoint_keys, record_plan_keys,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::module::TypeScriptModule;

pub use identifier::{Identifier, IdentifierError, ReservedWordError};

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptLiteralContext {
    pub const_export_name: Option<ConstExportName>,
    pub call: IsoCall,
    pub associated_js_function: AssociatedJsFunction,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IsoCall {
    FunctionCall,
    TaggedTemplate,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AssociatedJsFunction {
    Present,
    Absent,
}

/// The artifacts are in this order: `iso.ts`, the files of each field, two
/// files for each entrypoint, each record plan, and `tsconfig.json`. A field
/// has two files, and a third when it declares an argument.
pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let fields = declared_field_keys(db, client).iter().flat_map(|key| {
        [
            param_type::param_type_artifact(db, client, key.entity, key.selectable)
                .clone_err()
                .wrap_some(),
            parameters_type::parameters_type_artifact(db, client, key.entity, key.selectable)
                .clone_err()
                .map(Option::as_ref)
                .transpose(),
            output_type::output_type_artifact(db, client, key.entity, key.selectable)
                .clone_err()
                .wrap_some(),
        ]
        .into_iter()
        .flatten()
    });
    let entrypoints = entrypoint_keys(db, client).iter().flat_map(|key| {
        [
            execution_plan::execution_plan_artifact(db, client, key.entity, key.selectable),
            entrypoint::entrypoint_artifact(db, client, key.entity, key.selectable),
        ]
    });
    let record_plans = record_plan_keys(db, client)
        .clone_err()?
        .iter()
        .map(|key| execution_plan::record_plan_artifact(db, client, key.clone()));
    std::iter::once(iso::iso_artifact(db, client).clone_err())
        .chain(fields)
        .chain(
            entrypoints
                .chain(record_plans)
                .map(|artifact| artifact.clone_err()),
        )
        .chain(std::iter::once(tsconfig_artifact(db).clone_err()))
        .collect()
}

/// This function is a memo so that its result can be borrowed from the database
/// like every other artifact.
#[memo]
fn tsconfig_artifact<TProfile: CompilationProfile>(
    _db: &IsographDb<TProfile>,
) -> DiagnosticResult<(ArtifactPath, String)> {
    (
        ArtifactPath::try_from("tsconfig.json".to_owned())?,
        TSCONFIG_JSON.to_owned(),
    )
        .wrap_ok()
}

fn printed(module: TypeScriptModule) -> DiagnosticResult<(ArtifactPath, String)> {
    let text = format::formatted(
        format::configuration().reference(),
        module.path.reference(),
        swc::print(module.reference())?,
    )?;
    (module.path, text).wrap_ok()
}
```

```rust
// from crates/typescript_artifacts/src/lib.rs (after)
mod entrypoint;
mod built_in;
mod execution_plan;
mod format;
mod identifier;
mod imports;
mod iso;
mod iso_type;
mod module;
mod names;
mod output_type;
mod param_type;
mod parameters_type;
mod project;
mod swc;

use common_lang_types::{ConstExportName, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, declared_field_keys,
    entrypoint_keys, record_plan_keys,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::module::TypeScriptModule;

pub use identifier::{Identifier, IdentifierError, ReservedWordError};

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptLiteralContext {
    pub const_export_name: Option<ConstExportName>,
    pub call: IsoCall,
    pub associated_js_function: AssociatedJsFunction,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IsoCall {
    FunctionCall,
    TaggedTemplate,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AssociatedJsFunction {
    Present,
    Absent,
}

/// The artifacts are in this order: `iso.ts`, the files of each field, two
/// files for each entrypoint, each record plan, and `tsconfig.json`. A field
/// has two files, and a third when it declares an argument.
pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let fields = declared_field_keys(db, client).iter().flat_map(|key| {
        [
            param_type::param_type_artifact(db, client, key.entity, key.selectable)
                .clone_err()
                .wrap_some(),
            parameters_type::parameters_type_artifact(db, client, key.entity, key.selectable)
                .clone_err()
                .map(Option::as_ref)
                .transpose(),
            output_type::output_type_artifact(db, client, key.entity, key.selectable)
                .clone_err()
                .wrap_some(),
        ]
        .into_iter()
        .flatten()
    });
    let entrypoints = entrypoint_keys(db, client).iter().flat_map(|key| {
        [
            execution_plan::execution_plan_artifact(db, client, key.entity, key.selectable),
            entrypoint::entrypoint_artifact(db, client, key.entity, key.selectable),
        ]
    });
    let record_plans = record_plan_keys(db, client)
        .clone_err()?
        .iter()
        .map(|key| execution_plan::record_plan_artifact(db, client, key.clone()));
    std::iter::once(iso::iso_artifact(db, client).clone_err())
        .chain(fields)
        .chain(
            entrypoints
                .chain(record_plans)
                .map(|artifact| artifact.clone_err()),
        )
        .chain(std::iter::once(tsconfig_artifact(db).clone_err()))
        .collect()
}

/// This function is a memo so that its result can be borrowed from the database
/// like every other artifact.
#[memo]
fn tsconfig_artifact<TProfile: CompilationProfile>(
    _db: &IsographDb<TProfile>,
) -> DiagnosticResult<(ArtifactPath, String)> {
    (
        ArtifactPath::try_from("tsconfig.json".to_owned())?,
        TSCONFIG_JSON.to_owned(),
    )
        .wrap_ok()
}

fn printed(module: TypeScriptModule) -> DiagnosticResult<(ArtifactPath, String)> {
    let text = format::formatted(
        format::configuration().reference(),
        module.path.reference(),
        swc::print(module.reference())?,
    )?;
    (module.path, text).wrap_ok()
}
```

### crates/typescript_artifacts/src/built_in.rs

This file does not exist before the change. Its complete content follows.

```rust
// from crates/typescript_artifacts/src/built_in.rs
use intern::Lookup;
use iso_types::BuiltIn;

/// The TypeScript type of a value of a built-in entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptForm {
    /// `string`, `number` or `boolean`. A wrapper of it is the primitive
    /// with the brand.
    Primitive(Primitive),
    /// `ReadonlyArray<T>`, applied to the converted type argument.
    ReadonlyArray,
    /// The alias that `types.ts` declares for the entity.
    Alias,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Primitive {
    String,
    Number,
    Boolean,
}

pub(crate) fn typescript_form(built_in: &BuiltIn) -> TypeScriptForm {
    match built_in.name.lookup() {
        "String" => TypeScriptForm::Primitive(Primitive::String),
        "Number" => TypeScriptForm::Primitive(Primitive::Number),
        "Boolean" => TypeScriptForm::Primitive(Primitive::Boolean),
        "Array" => TypeScriptForm::ReadonlyArray,
        "Option" | "Result" | "Never" => TypeScriptForm::Alias,
        _ => panic!("a built-in definition belongs to the canonical BUILT_INS list"),
    }
}
```

## Tests and review

Core tests retain semantic builtin identities, arities, shapes, literal membership and substitution assertions. TypeScript-form assertions move to the TypeScript crate. A host test maps every canonical entry to its expected form, covers an ordinary declared entity through the alias reader, and asserts string/number/boolean wrapper branding and Array/Option/Result/Never object/alias behavior. The malformed-internal-definition case asserts the invariant panic directly. Existing generated-output assertions establish unchanged imports and types. These are behavior tests, not another parser or printer.

Before publication, an independent reviewer checks every affected exact PR head against this ownership rule and all complete snippets, and verifies that the core source contains no TypeScript vocabulary. CI supplies formatting, Clippy, tests and generated-output checks. No schema identity or rendering decision changes as a side effect of moving ownership.
