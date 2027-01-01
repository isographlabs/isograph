# TypeScript conversion of iso types

Upstream registers built-ins first and attaches the JavaScript scalar representation to each definition (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:36–65`). Its artifact generator asks the target platform for scalar types and writes plural types as `ReadonlyArray` strings (`../isograph/crates/artifact_content/src/format_parameter_type.rs:5–66`). The language in [the mental model](../../../docs-website/docs/design-docs/mental-model.md#where-entities-and-selectables-come-from) gives a named entity the same meaning across hosts. In i2, `iso_types` owns the definitions and arities. `typescript_artifacts` chooses their TypeScript representation and builds the same AST as its other artifacts. SWC prints the AST.

A user who declares `struct Cursor(String)` gets a branded string. The runtime value is the string itself. A user who declares `struct Box<T>(T)` gets a branded object with only `value` even for `Box<String>`. The declaration determines the representation. A field with parameters of types `Array<Option<Number>>` and `Boolean` gets a labeled readonly tuple in parameter order. [The examples](../../pending/language/iso-types-examples.md) cover the generated aliases and values.

The PR 7 excerpts below copy the production changes in #1239 verbatim. The before revision is `e07e16c18` and the after revision is `c76851623`. New modules show their production code through the last item before `#[cfg(test)]`. The last section shows the subsequent PR 10 import change separately.

## Resolved parameters and the host dependency

The field checker supplies each parameter's variable name and resolved type. `typescript_parameters` reads the name for the tuple label and the type for the corresponding element. Before PR 7, `iso_types` exports the entity shapes. PR 7 adds `Parameter` in the same crate.

Before

```rust
// from crates/iso_types/src/lib.rs at e07e16c18:17
pub use shape::{NamedEntity, Payload, Shape};
```

After

```rust
// from crates/iso_types/src/lib.rs at c76851623:22–26
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parameter {
    pub name: VariableName,
    pub type_: IsoType,
}
```

The host imports the resolved types through the `iso_types` dependency. The alias fixtures construct ordered parameter sets with `indexmap`, so only the tests in this crate require that dependency. Cargo records both dependency edges in `Cargo.lock`.

Before

```text
// from crates/typescript_artifacts/Cargo.toml at e07e16c18:7–27
[dependencies]
common_lang_types = { path = "../common_lang_types" }
derive_more = { workspace = true }
dprint-plugin-typescript = { version = "=0.101.0", default-features = false }
intern = { path = "../../relay-crates/intern" }
isograph_compiler = { path = "../isograph_compiler" }
isograph_parser = { path = "../isograph_parser" }
pathdiff = { workspace = true }
pico = { path = "../pico" }
pico_macros = { path = "../pico_macros" }
prelude = { path = "../prelude" }
sha2 = { workspace = true }
strum = { workspace = true }
swc_common = { version = "=27.0.0", default-features = false }
swc_ecma_ast = { version = "=30.0.2", default-features = false }
swc_ecma_codegen = { version = "=33.0.2", default-features = false }
thiserror = { workspace = true }
tracing = { workspace = true }

[dev-dependencies]
isograph_extract_typescript = { path = "../isograph_extract_typescript" }
```

After

```text
// from crates/typescript_artifacts/Cargo.toml at c76851623:7–29
[dependencies]
common_lang_types = { path = "../common_lang_types" }
derive_more = { workspace = true }
dprint-plugin-typescript = { version = "=0.101.0", default-features = false }
intern = { path = "../../relay-crates/intern" }
iso_types = { path = "../iso_types" }
isograph_compiler = { path = "../isograph_compiler" }
isograph_parser = { path = "../isograph_parser" }
pathdiff = { workspace = true }
pico = { path = "../pico" }
pico_macros = { path = "../pico_macros" }
prelude = { path = "../prelude" }
sha2 = { workspace = true }
strum = { workspace = true }
swc_common = { version = "=27.0.0", default-features = false }
swc_ecma_ast = { version = "=30.0.2", default-features = false }
swc_ecma_codegen = { version = "=33.0.2", default-features = false }
thiserror = { workspace = true }
tracing = { workspace = true }

[dev-dependencies]
indexmap = { workspace = true }
isograph_extract_typescript = { path = "../isograph_extract_typescript" }
```

The TypeScript crate registers the two private conversion modules.

Before

```rust
// from crates/typescript_artifacts/src/lib.rs at e07e16c18:1–7
mod entrypoint;
mod execution_plan;
mod format;
mod identifier;
mod imports;
mod iso;
mod module;
```

After

```rust
// from crates/typescript_artifacts/src/lib.rs at c76851623:1–9
mod built_in;
mod entrypoint;
mod execution_plan;
mod format;
mod identifier;
mod imports;
mod iso;
mod iso_type;
mod module;
```

## Built-in forms

`typescript_form` accepts a canonical `BuiltIn` from the [core definitions](../../pending/language/iso-types.md#types). A missing backend mapping for one of those entries violates the compiler invariant that every built-in has a host representation. `form` selects `Alias` for an entity name absent from the built-in definitions. `Primitive::keyword` supplies the same keyword for a type reference and a field that still uses a bare name.

Before PR 7, the backend reads entity exports by name and has no built-in conversion module.

After

```rust
// from crates/typescript_artifacts/src/native_type.rs at c76851623:1–39
use intern::Lookup;
use iso_types::BuiltIn;

use crate::module::TypeScriptKeyword;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptForm {
    Primitive(Primitive),
    ReadonlyArray,
    Alias,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Primitive {
    String,
    Number,
    Boolean,
}

impl Primitive {
    pub(crate) fn keyword(self) -> TypeScriptKeyword {
        match self {
            Self::String => TypeScriptKeyword::String,
            Self::Number => TypeScriptKeyword::Number,
            Self::Boolean => TypeScriptKeyword::Boolean,
        }
    }
}

pub(crate) fn typescript_form(entry: &BuiltIn) -> TypeScriptForm {
    match entry.name.lookup() {
        "String" => TypeScriptForm::Primitive(Primitive::String),
        "Number" => TypeScriptForm::Primitive(Primitive::Number),
        "Boolean" => TypeScriptForm::Primitive(Primitive::Boolean),
        "Array" => TypeScriptForm::ReadonlyArray,
        "Option" | "Result" | "Never" => TypeScriptForm::Alias,
        name => panic!("the TypeScript backend must define a form for built-in {name}"),
    }
}
```

## Aliases, wrappers and parameter tuples

PR 15 builds `types.ts` in entity-name order. For each valid alias it passes the name, borrowed `NamedEntity` and the module's import set to `iso_type_alias`. The result is a `TypeScriptItem::ExportedTypeAlias`. An opaque alias imports its export. A generic opaque alias applies its ordered parameters to the export before taking `ReturnType`. `local_type` resolves names in the same module. `branded` records the type-only `nominal` import and places each parameter in both positions of a function type so the brand is invariant with `strictFunctionTypes`.

`enum_type` uses `tagged_value` for each variant. The `value` type is `null` for a unit variant. An empty enum has its own tag and `value: never`. A single variant yields the object directly. Multiple variants form a union. `record` receives the declared fields and orders them by name.

The plan printers use `wrapper_form` in PR 8. PR 19 uses `typescript_parameters` to build the tuple and passes a closure that registers imports for alias references. Identifier errors propagate through the existing artifact diagnostics.

Before PR 7, the backend builds its parameter tuples from bare names in `parameters_type.rs`. The new module converts resolved types and declarations.

After

```rust
// from crates/typescript_artifacts/src/iso_type_alias.rs at c76851623:1–223, with revised struct and enum properties
use std::collections::BTreeMap;

use intern::Lookup;
use iso_types::{
    EntityName, IsoType, NamedEntity, Parameter, Payload, Shape, ValueKeyName, VariantName,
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

fn typescript_type(
    ty: &IsoType,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    match ty {
        IsoType::Parameter(name) => TypeScriptType::reference(Identifier::try_from(name.lookup())?),
        IsoType::Entity(entity) => {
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
            TypeScriptType::generic(name, arguments)
        }
    }
    .wrap_ok()
}

fn local_type(ty: &IsoType) -> Result<TypeScriptType, IdentifierError> {
    typescript_type(ty, &mut |name| Identifier::try_from(name.lookup()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WrapperForm {
    BrandedPrimitive,
    Object,
}

pub(crate) fn wrapper_form(payload: &IsoType) -> WrapperForm {
    match payload {
        IsoType::Entity(entity) => match form(entity.name()) {
            TypeScriptForm::Primitive(_) => WrapperForm::BrandedPrimitive,
            TypeScriptForm::Alias | TypeScriptForm::ReadonlyArray => WrapperForm::Object,
        },
        IsoType::Parameter(_) => WrapperForm::Object,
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
        .map(|parameter| Identifier::try_from(parameter.lookup()).map(TypeParam))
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
                    WrapperForm::Object => TypeScriptType::Object(BTreeMap::from([(
                        MemberKey::Named(PropertyName::try_from("value")?),
                        local_type(ty)?,
                    )])),
                },
                Payload::Record(fields) => record(fields)?,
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

fn tagged_value(
    tag: String,
    value: TypeScriptType,
) -> Result<TypeScriptType, NotIdentifierNameError> {
    TypeScriptType::Object(BTreeMap::from([
        (
            MemberKey::Named(PropertyName::try_from("kind")?),
            TypeScriptType::StringLiteral(tag),
        ),
        (MemberKey::Named(PropertyName::try_from("value")?), value),
    ]))
    .wrap_ok()
}

fn record(
    fields: &BTreeMap<ValueKeyName, IsoType>,
) -> Result<TypeScriptType, IdentifierError> {
    let mut members = BTreeMap::new();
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
        let value = match payload {
            None => TypeScriptType::Keyword(TypeScriptKeyword::Null),
            Some(ty) => local_type(ty)?,
        };
        tagged_value(tag, value).map_err(IdentifierError::from)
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
pub(crate) fn typescript_parameters(
    parameters: &[Parameter],
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError> {
    parameters
        .iter()
        .map(|param| {
            TupleMember {
                label: Identifier::try_from(param.name.lookup())?,
                type_: typescript_type(param.type_.reference(), alias)?,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(TypeScriptType::Tuple)
}
```

## TypeScript AST

Generic aliases keep parameters in declaration order. The object map sorts named properties by name, including `kind` and `value`. A computed property carries the identifier returned by the import set. The function node reuses `TypedName` for its parameters.

Before

```rust
// from crates/typescript_artifacts/src/module.rs at e07e16c18:63–67
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeAlias {
    pub name: Identifier,
    pub aliased: TypeScriptType,
}
```

After

```rust
// from crates/typescript_artifacts/src/module.rs at c76851623:63–68
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeAlias {
    pub type_params: Vec<TypeParam>,
    pub name: Identifier,
    pub aliased: TypeScriptType,
}
```

Before

```rust
// from crates/typescript_artifacts/src/module.rs at e07e16c18:98–139
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// A reference prints as `Name<Args>`, or as `Name` when `args` is empty.
    Reference(TypeReference),
    /// `'<text>'`
    StringLiteral(String),
    /// The text of an integer, with `-` before a negative one.
    NumberLiteral(NumberLiteralText),
    /// `true` or `false`
    BooleanLiteral(BooleanLiteral),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `{ readonly <name>: <type>; ... }`. A key is the name of a member.
    Object(BTreeMap<PropertyName, TypeScriptType>),
    /// `typeof <a>.<b><Args>`
    TypeofQuery(TypeofQuery),
    /// `<object>[<index>]`
    IndexedAccess(Box<IndexedAccess>),
    /// `readonly [<label>: <type>, ...]`. The members are in the order of
    /// the argument definitions, which is data.
    Tuple(Vec<TupleMember>),
    /// `readonly [<type>, ...]`
    UnlabelledTuple(Vec<TypeScriptType>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TupleMember {
    pub label: Identifier,
    pub type_: TypeScriptType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    String,
    Null,
    Unknown,
    Never,
    Object,
}
```

After

```rust
// from crates/typescript_artifacts/src/module.rs at c76851623:99–156, with revised struct and enum properties
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// A reference prints as `Name<Args>`, or as `Name` when `args` is empty.
    Reference(TypeReference),
    /// `'<text>'`
    StringLiteral(String),
    /// The text of an integer, with `-` before a negative one.
    NumberLiteral(NumberLiteralText),
    /// `true` or `false`
    BooleanLiteral(BooleanLiteral),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `{ readonly <name>: <type>; ... }`. A key is the name of a member.
    Object(BTreeMap<MemberKey, TypeScriptType>),
    /// `typeof <a>.<b><Args>`
    TypeofQuery(TypeofQuery),
    /// `<object>[<index>]`
    IndexedAccess(Box<IndexedAccess>),
    /// `readonly [<label>: <type>, ...]`. The members are in the order of
    /// the argument definitions, which is data.
    Tuple(Vec<TupleMember>),
    /// `readonly [<type>, ...]`
    UnlabelledTuple(Vec<TypeScriptType>),
    Function(Box<FunctionType>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionType {
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum MemberKey {
    Named(PropertyName),
    Computed(Identifier),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TupleMember {
    pub label: Identifier,
    pub type_: TypeScriptType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    Number,
    Boolean,
    String,
    Null,
    Unknown,
    Never,
    Object,
}
```

## Imports

`ModuleImports::nominal` records a type import and returns its local identifier. `ModuleImports::entity_type` records the source export and gives the `typeof` query its arguments. A bare name supplies an empty argument vector.

Before

```rust
// from crates/typescript_artifacts/src/imports.rs at e07e16c18:46–61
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
    SelectionName,
}
```

After

```rust
// from crates/typescript_artifacts/src/imports.rs at c76851623:46–63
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
```

Before, the runtime type imports supply type nodes. The new method supplies an identifier for a computed key.

After

```rust
// from crates/typescript_artifacts/src/imports.rs at c76851623:66–70
    pub(crate) fn nominal(&mut self) -> Result<Identifier, IdentifierError> {
        let name = RuntimeTypeName::Nominal;
        self.0.insert(ImportedName::RuntimeType(name));
        Identifier::try_from(name.to::<&str>())
    }
```

Before

```rust
// from crates/typescript_artifacts/src/imports.rs at e07e16c18:154–160
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), Vec::new()).wrap_ok()
    }
```

After

```rust
// from crates/typescript_artifacts/src/imports.rs at c76851623:162–169
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }
```

## Existing artifact readers

The entrypoint record and the target of a field overload use a bare name. The argument check in `iso.ts` keeps object entries as named keys.

Before

```rust
// from crates/typescript_artifacts/src/entrypoint.rs at e07e16c18:56
    let record_type = imports.entity_type(entrypoint.entity)?;
```

After

```rust
// from crates/typescript_artifacts/src/entrypoint.rs at c76851623:56
    let record_type = imports.entity_type(entrypoint.entity, Vec::new())?;
```

Before

```rust
// from crates/typescript_artifacts/src/iso.rs at e07e16c18:179–182
    let args = match declared.target {
        DeclaredFieldTarget::Opaque => param.wrap_vec(),
        DeclaredFieldTarget::To(target) => vec![param, imports.entity_type(target)?],
    };
```

After

```rust
// from crates/typescript_artifacts/src/iso.rs at c76851623:179–182
    let args = match declared.target {
        DeclaredFieldTarget::Opaque => param.wrap_vec(),
        DeclaredFieldTarget::To(target) => vec![param, imports.entity_type(target, Vec::new())?],
    };
```

Before

```rust
// from crates/typescript_artifacts/src/iso.rs at e07e16c18:279–287
        ArgumentValue::Object(entries) => {
            return entries
                .iter()
                .map(|(key, entry)| {
                    (PropertyName::try_from(key.lookup())?, argument_type(entry)?).wrap_ok()
                })
                .collect::<Result<_, _>>()
                .map(TypeScriptType::Object);
        }
```

After

```rust
// from crates/typescript_artifacts/src/iso.rs at c76851623:279–291
        ArgumentValue::Object(entries) => {
            return entries
                .iter()
                .map(|(key, entry)| {
                    (
                        crate::module::MemberKey::Named(PropertyName::try_from(key.lookup())?),
                        argument_type(entry)?,
                    )
                        .wrap_ok()
                })
                .collect::<Result<_, _>>()
                .map(TypeScriptType::Object);
        }
```

The output alias, the field parameter object and the parameters tuple each supply an empty parameter list. The object uses named keys. The field parent and each parameter type still use bare entity names.

Before

```rust
// from crates/typescript_artifacts/src/output_type.rs at e07e16c18:54–58
        DeclaredFieldTarget::Opaque => TypeScriptItem::ExportedTypeAlias(TypeAlias {
            name: output_type_name(field)?,
            aliased: returned,
        })
        .wrap_vec(),
```

After

```rust
// from crates/typescript_artifacts/src/output_type.rs at c76851623:54–59
        DeclaredFieldTarget::Opaque => TypeScriptItem::ExportedTypeAlias(TypeAlias {
            type_params: Vec::new(),
            name: output_type_name(field)?,
            aliased: returned,
        })
        .wrap_vec(),
```

Before

```rust
// from crates/typescript_artifacts/src/param_type.rs at e07e16c18:15–17
use crate::module::{
    TypeAlias, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType,
};
```

After

```rust
// from crates/typescript_artifacts/src/param_type.rs at c76851623:15–17
use crate::module::{
    MemberKey, TypeAlias, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType,
};
```

Before

```rust
// from crates/typescript_artifacts/src/param_type.rs at e07e16c18:64–73
    let self_type = imports.entity_type(field.entity)?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: param_type_name(field)?,
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type)?,
            property("parameters", parameters_type)?,
            property("self", self_type)?,
        ])),
    })
    .wrap_vec();
```

After

```rust
// from crates/typescript_artifacts/src/param_type.rs at c76851623:64–74
    let self_type = imports.entity_type(field.entity, Vec::new())?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        type_params: Vec::new(),
        name: param_type_name(field)?,
        aliased: TypeScriptType::Object(BTreeMap::from([
            property("data", data_type)?,
            property("parameters", parameters_type)?,
            property("self", self_type)?,
        ])),
    })
    .wrap_vec();
```

Before

```rust
// from crates/typescript_artifacts/src/param_type.rs at e07e16c18:120–125
fn property(
    name: &str,
    type_: TypeScriptType,
) -> Result<(PropertyName, TypeScriptType), NotIdentifierNameError> {
    (PropertyName::try_from(name)?, type_).wrap_ok()
}
```

After

```rust
// from crates/typescript_artifacts/src/param_type.rs at c76851623:121–126
fn property(
    name: &str,
    type_: TypeScriptType,
) -> Result<(MemberKey, TypeScriptType), NotIdentifierNameError> {
    (MemberKey::Named(PropertyName::try_from(name)?), type_).wrap_ok()
}
```

Before

```rust
// from crates/typescript_artifacts/src/parameters_type.rs at e07e16c18:52–73
    let members = definitions
        .iter()
        .map(|definition| {
            TupleMember {
                label: Identifier::try_from(definition.name.lookup()).map_err(|error| {
                    Diagnostic::new(
                        format!(
                            "`{field}` declares an argument that cannot label an element of the tuple type of the field's arguments. {error}"
                        ),
                        None,
                    )
                })?,
                type_: imports.entity_type(definition.type_)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        name: parameters_type_name(field)?,
        aliased: TypeScriptType::Tuple(members),
    })
    .wrap_vec();
```

After

```rust
// from crates/typescript_artifacts/src/parameters_type.rs at c76851623:52–74
    let members = definitions
        .iter()
        .map(|definition| {
            TupleMember {
                label: Identifier::try_from(definition.name.lookup()).map_err(|error| {
                    Diagnostic::new(
                        format!(
                            "`{field}` declares an argument that cannot label an element of the tuple type of the field's arguments. {error}"
                        ),
                        None,
                    )
                })?,
                type_: imports.entity_type(definition.type_, Vec::new())?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let items = TypeScriptItem::ExportedTypeAlias(TypeAlias {
        type_params: Vec::new(),
        name: parameters_type_name(field)?,
        aliased: TypeScriptType::Tuple(members),
    })
    .wrap_vec();
```

## SWC output

The SWC conversion emits the type parameter declaration, number and boolean keywords, the function types in a brand and the computed key. The parentheses around a union ensure that the intersection with the brand applies to every variant.

Before

```rust
// from crates/typescript_artifacts/src/swc.rs at e07e16c18:8–30
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, ArrowFunctionBody, AssignExpr, AssignOp, AssignTarget, BindingIdent, Bool,
    CallExpr, Callee, Decl, EsVersion, ExportDecl, ExportDefaultExpr, Expr, ExprOrSpread, FnDecl,
    Function, FunctionBody, Ident, IdentName, ImportDecl, ImportDefaultSpecifier,
    ImportNamedSpecifier, ImportPhase, KeyValueProp, Lit, Module, ModuleDecl, ModuleExportName,
    ModuleItem, NewExpr, Null, Number, ObjectLit, Param, ParenExpr, Pat, Prop, PropName,
    PropOrSpread, RestPat, SimpleAssignTarget, Stmt, Str, ThrowStmt, TsAsExpr, TsEntityName,
    TsIndexedAccessType, TsIntersectionType, TsKeywordType, TsKeywordTypeKind, TsLit, TsLitType,
    TsPropertySignature, TsQualifiedName, TsTupleElement, TsTupleType, TsType, TsTypeAliasDecl,
    TsTypeAnn, TsTypeElement, TsTypeLit, TsTypeOperator, TsTypeOperatorOp, TsTypeParam,
    TsTypeParamDecl, TsTypeParamInstantiation, TsTypeQuery, TsTypeQueryExpr, TsTypeRef,
    TsUnionOrIntersectionType, TsUnionType, UnaryExpr, UnaryOp, VarDecl, VarDeclKind,
    VarDeclarator,
};
use swc_ecma_codegen::text_writer::JsWriter;
use swc_ecma_codegen::{Config, Emitter};

use crate::identifier::{Identifier, PropertyName};
use crate::module::{
    BooleanLiteral, DeclaredConst, Expression, FunctionSignature, Import, ImportClause, ImportKind,
    ThrowingFunction, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType, TypedName,
};
```

After

```rust
// from crates/typescript_artifacts/src/swc.rs at c76851623:8–30
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, ArrowFunctionBody, AssignExpr, AssignOp, AssignTarget, BindingIdent, Bool,
    CallExpr, Callee, Decl, EsVersion, ExportDecl, ExportDefaultExpr, Expr, ExprOrSpread, FnDecl,
    Function, FunctionBody, Ident, IdentName, ImportDecl, ImportDefaultSpecifier,
    ImportNamedSpecifier, ImportPhase, KeyValueProp, Lit, Module, ModuleDecl, ModuleExportName,
    ModuleItem, NewExpr, Null, Number, ObjectLit, Param, ParenExpr, Pat, Prop, PropName,
    PropOrSpread, RestPat, SimpleAssignTarget, Stmt, Str, ThrowStmt, TsAsExpr, TsEntityName,
    TsFnOrConstructorType, TsFnParam, TsFnType, TsIndexedAccessType, TsIntersectionType,
    TsKeywordType, TsKeywordTypeKind, TsLit, TsLitType, TsParenthesizedType, TsPropertySignature,
    TsQualifiedName, TsTupleElement, TsTupleType, TsType, TsTypeAliasDecl, TsTypeAnn,
    TsTypeElement, TsTypeLit, TsTypeOperator, TsTypeOperatorOp, TsTypeParam, TsTypeParamDecl,
    TsTypeParamInstantiation, TsTypeQuery, TsTypeQueryExpr, TsTypeRef, TsUnionOrIntersectionType,
    TsUnionType, UnaryExpr, UnaryOp, VarDecl, VarDeclKind, VarDeclarator,
};
use swc_ecma_codegen::text_writer::JsWriter;
use swc_ecma_codegen::{Config, Emitter};

use crate::identifier::{Identifier, PropertyName};
use crate::module::{
    BooleanLiteral, DeclaredConst, Expression, FunctionSignature, Import, ImportClause, ImportKind,
    MemberKey, ThrowingFunction, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptModule, TypeScriptType, TypedName,
};
```

Before

```rust
// from crates/typescript_artifacts/src/swc.rs at e07e16c18:174–307
fn type_alias(alias: &TypeAlias) -> Box<TsTypeAliasDecl> {
    TsTypeAliasDecl {
        span: DUMMY_SP,
        declare: false,
        id: ident(alias.name.reference()),
        type_params: None,
        type_ann: ts_type(alias.aliased.reference()),
    }
    .boxed()
}

fn ts_type(ty: &TypeScriptType) -> Box<TsType> {
    match ty {
        TypeScriptType::Keyword(keyword) => TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: match keyword {
                TypeScriptKeyword::String => TsKeywordTypeKind::TsStringKeyword,
                TypeScriptKeyword::Null => TsKeywordTypeKind::TsNullKeyword,
                TypeScriptKeyword::Unknown => TsKeywordTypeKind::TsUnknownKeyword,
                TypeScriptKeyword::Never => TsKeywordTypeKind::TsNeverKeyword,
                TypeScriptKeyword::Object => TsKeywordTypeKind::TsObjectKeyword,
            },
        }),
        TypeScriptType::Reference(reference) => TsType::TsTypeRef(TsTypeRef {
            span: DUMMY_SP,
            type_name: TsEntityName::Ident(ident(reference.name.reference())),
            type_params: type_args(reference.args.as_slice()),
        }),
        TypeScriptType::StringLiteral(text) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Str(string(text.as_str())),
        }),
        TypeScriptType::NumberLiteral(value) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Number(number_text(value.lookup())),
        }),
        TypeScriptType::BooleanLiteral(value) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Bool(boolean(value.dereference())),
        }),
        TypeScriptType::Intersection(types) => TsType::TsUnionOrIntersectionType(
            TsUnionOrIntersectionType::TsIntersectionType(TsIntersectionType {
                span: DUMMY_SP,
                types: types.iter().map(ts_type).collect(),
            }),
        ),
        TypeScriptType::Union(types) => {
            TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(TsUnionType {
                span: DUMMY_SP,
                types: types.iter().map(ts_type).collect(),
            }))
        }
        TypeScriptType::Object(properties) => TsType::TsTypeLit(TsTypeLit {
            span: DUMMY_SP,
            members: properties
                .iter()
                .map(|(name, type_)| {
                    TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: true,
                        key: Expr::Ident(ident_name(name).to()).boxed(),
                        computed: false,
                        optional: false,
                        type_ann: type_annotation(type_).wrap_some(),
                    })
                })
                .collect(),
        }),
        TypeScriptType::TypeofQuery(query) => TsType::TsTypeQuery(TsTypeQuery {
            span: DUMMY_SP,
            expr_name: TsTypeQueryExpr::TsEntityName(query.rest.iter().fold(
                TsEntityName::Ident(ident(query.first.reference())),
                |left, right| {
                    TsEntityName::TsQualifiedName(
                        TsQualifiedName {
                            span: DUMMY_SP,
                            left,
                            right: ident_name(right),
                        }
                        .boxed(),
                    )
                },
            )),
            type_args: type_args(query.args.as_slice()),
        }),
        TypeScriptType::IndexedAccess(access) => TsType::TsIndexedAccessType(TsIndexedAccessType {
            span: DUMMY_SP,
            readonly: false,
            obj_type: ts_type(access.object.reference()),
            index_type: TsType::TsLitType(TsLitType {
                span: DUMMY_SP,
                lit: TsLit::Number(number(access.index)),
            })
            .boxed(),
        }),
        TypeScriptType::Tuple(members) => TsType::TsTypeOperator(TsTypeOperator {
            span: DUMMY_SP,
            op: TsTypeOperatorOp::ReadOnly,
            type_ann: TsType::TsTupleType(TsTupleType {
                span: DUMMY_SP,
                elem_types: members
                    .iter()
                    .map(|member| TsTupleElement {
                        span: DUMMY_SP,
                        label: Pat::Ident(BindingIdent {
                            id: ident(member.label.reference()),
                            type_ann: None,
                        })
                        .wrap_some(),
                        ty: ts_type(member.type_.reference()),
                    })
                    .collect(),
            })
            .boxed(),
        }),
        TypeScriptType::UnlabelledTuple(types) => TsType::TsTypeOperator(TsTypeOperator {
            span: DUMMY_SP,
            op: TsTypeOperatorOp::ReadOnly,
            type_ann: TsType::TsTupleType(TsTupleType {
                span: DUMMY_SP,
                elem_types: types
                    .iter()
                    .map(|type_| TsTupleElement {
                        span: DUMMY_SP,
                        label: None,
                        ty: ts_type(type_),
                    })
                    .collect(),
            })
            .boxed(),
        }),
    }
    .boxed()
}
```

After

```rust
// from crates/typescript_artifacts/src/swc.rs at c76851623:174–338, with revised struct and enum properties
fn type_alias(alias: &TypeAlias) -> Box<TsTypeAliasDecl> {
    TsTypeAliasDecl {
        span: DUMMY_SP,
        declare: false,
        id: ident(alias.name.reference()),
        type_params: type_param_decl(alias.type_params.as_slice()),
        type_ann: ts_type(alias.aliased.reference()),
    }
    .boxed()
}

fn ts_type(ty: &TypeScriptType) -> Box<TsType> {
    match ty {
        TypeScriptType::Keyword(keyword) => TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: match keyword {
                TypeScriptKeyword::Number => TsKeywordTypeKind::TsNumberKeyword,
                TypeScriptKeyword::Boolean => TsKeywordTypeKind::TsBooleanKeyword,
                TypeScriptKeyword::String => TsKeywordTypeKind::TsStringKeyword,
                TypeScriptKeyword::Null => TsKeywordTypeKind::TsNullKeyword,
                TypeScriptKeyword::Unknown => TsKeywordTypeKind::TsUnknownKeyword,
                TypeScriptKeyword::Never => TsKeywordTypeKind::TsNeverKeyword,
                TypeScriptKeyword::Object => TsKeywordTypeKind::TsObjectKeyword,
            },
        }),
        TypeScriptType::Reference(reference) => TsType::TsTypeRef(TsTypeRef {
            span: DUMMY_SP,
            type_name: TsEntityName::Ident(ident(reference.name.reference())),
            type_params: type_args(reference.args.as_slice()),
        }),
        TypeScriptType::StringLiteral(text) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Str(string(text.as_str())),
        }),
        TypeScriptType::NumberLiteral(value) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Number(number_text(value.lookup())),
        }),
        TypeScriptType::BooleanLiteral(value) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Bool(boolean(value.dereference())),
        }),
        TypeScriptType::Intersection(types) => TsType::TsUnionOrIntersectionType(
            TsUnionOrIntersectionType::TsIntersectionType(TsIntersectionType {
                span: DUMMY_SP,
                types: types
                    .iter()
                    .map(|operand| match operand {
                        TypeScriptType::Union(_) => {
                            TsType::TsParenthesizedType(TsParenthesizedType {
                                span: DUMMY_SP,
                                type_ann: ts_type(operand),
                            })
                            .boxed()
                        }
                        _ => ts_type(operand),
                    })
                    .collect(),
            }),
        ),
        TypeScriptType::Function(function) => {
            TsType::TsFnOrConstructorType(TsFnOrConstructorType::TsFnType(TsFnType {
                span: DUMMY_SP,
                params: function
                    .params
                    .iter()
                    .map(|param| TsFnParam::Ident(binding(param)))
                    .collect(),
                type_params: None,
                type_ann: type_annotation(function.return_type.reference()),
            }))
        }
        TypeScriptType::Union(types) => {
            TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(TsUnionType {
                span: DUMMY_SP,
                types: types.iter().map(ts_type).collect(),
            }))
        }
        TypeScriptType::Object(properties) => TsType::TsTypeLit(TsTypeLit {
            span: DUMMY_SP,
            members: properties
                .iter()
                .map(|(name, type_)| {
                    TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: true,
                        key: Expr::Ident(match name {
                            MemberKey::Named(property) => ident_name(property).to(),
                            MemberKey::Computed(key) => ident(key),
                        })
                        .boxed(),
                        computed: matches!(name, MemberKey::Computed(_)),
                        optional: false,
                        type_ann: type_annotation(type_).wrap_some(),
                    })
                })
                .collect(),
        }),
        TypeScriptType::TypeofQuery(query) => TsType::TsTypeQuery(TsTypeQuery {
            span: DUMMY_SP,
            expr_name: TsTypeQueryExpr::TsEntityName(query.rest.iter().fold(
                TsEntityName::Ident(ident(query.first.reference())),
                |left, right| {
                    TsEntityName::TsQualifiedName(
                        TsQualifiedName {
                            span: DUMMY_SP,
                            left,
                            right: ident_name(right),
                        }
                        .boxed(),
                    )
                },
            )),
            type_args: type_args(query.args.as_slice()),
        }),
        TypeScriptType::IndexedAccess(access) => TsType::TsIndexedAccessType(TsIndexedAccessType {
            span: DUMMY_SP,
            readonly: false,
            obj_type: ts_type(access.object.reference()),
            index_type: TsType::TsLitType(TsLitType {
                span: DUMMY_SP,
                lit: TsLit::Number(number(access.index)),
            })
            .boxed(),
        }),
        TypeScriptType::Tuple(members) => TsType::TsTypeOperator(TsTypeOperator {
            span: DUMMY_SP,
            op: TsTypeOperatorOp::ReadOnly,
            type_ann: TsType::TsTupleType(TsTupleType {
                span: DUMMY_SP,
                elem_types: members
                    .iter()
                    .map(|member| TsTupleElement {
                        span: DUMMY_SP,
                        label: Pat::Ident(BindingIdent {
                            id: ident(member.label.reference()),
                            type_ann: None,
                        })
                        .wrap_some(),
                        ty: ts_type(member.type_.reference()),
                    })
                    .collect(),
            })
            .boxed(),
        }),
        TypeScriptType::UnlabelledTuple(types) => TsType::TsTypeOperator(TsTypeOperator {
            span: DUMMY_SP,
            op: TsTypeOperatorOp::ReadOnly,
            type_ann: TsType::TsTupleType(TsTupleType {
                span: DUMMY_SP,
                elem_types: types
                    .iter()
                    .map(|type_| TsTupleElement {
                        span: DUMMY_SP,
                        label: None,
                        ty: ts_type(type_),
                    })
                    .collect(),
            })
            .boxed(),
        }),
    }
    .boxed()
}
```

## Bare names in PR 10

The presidents demo uses built-in `String`. The field `String.uppercase to String` has `string` as both its input record and its target. The compiler rejects bare references to generic entities, structs and enums in fields and entrypoints at this stage. The host can therefore convert a primitive with `Primitive::keyword` and import the export for each remaining opaque entity. PRs 19, 21 and 38 switch the four bare-name readers to resolved types. PR 38 leaves `entity_type` responsible for opaque exports.

Before

```rust
// from crates/typescript_artifacts/src/imports.rs at 00907fa15:162–169
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }
```

After

```rust
// from crates/typescript_artifacts/src/imports.rs at ccdf41f8b:11
use crate::built_in::{TypeScriptForm, typescript_form};
```

```rust
// from crates/typescript_artifacts/src/imports.rs at ccdf41f8b:163–175
    pub(crate) fn entity_type(
        &mut self,
        entity: EntityName,
        args: Vec<TypeScriptType>,
    ) -> Result<TypeScriptType, IdentifierError> {
        if let Some(TypeScriptForm::Primitive(primitive)) =
            iso_types::built_in(entity).map(typescript_form)
        {
            return TypeScriptType::Keyword(primitive.keyword()).wrap_ok();
        }
        self.0.insert(ImportedName::EntityType(entity));
        TypeScriptType::typeof_query(entity_alias(entity)?, Vec::new(), args).wrap_ok()
    }
```
