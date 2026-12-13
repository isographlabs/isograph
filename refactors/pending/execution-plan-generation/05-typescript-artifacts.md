# Step 5: the TypeScript host prints the artifacts

[overview.md](overview.md) is the overview. Its decisions 3, 4, 9, 13 and 14 and its section "The generated files" apply to this step. [10-artifact-memos.md](10-artifact-memos.md) states the memos of this step and the rules they follow. This document links to the sections of that document by name and does not repeat them.

After this step the compiler writes these files.

```text
<artifact folder>/iso.ts
<artifact folder>/tsconfig.json
<artifact folder>/<Entity>/<field>/param_type.ts      one per field literal
<artifact folder>/<Entity>/<field>/output_type.ts     one per field literal
<artifact folder>/<Entity>/<field>/execution_plan.ts  one per entrypoint
<artifact folder>/<Entity>/<field>/entrypoint.ts      one per entrypoint
```

[Step 4](04-execution-plan-model.md) writes `execution_plan.ts`. This step writes `param_type.ts`, `output_type.ts` and `entrypoint.ts`, and gives `iso.ts` one overload per literal. This step does not change `tsconfig.json`.

When any artifact memo returns an error, the compiler logs the message, writes no file and deletes no file. Files written by an earlier compile stay on disk.

The file names `param_type.ts`, `output_type.ts` and `entrypoint.ts`, the type names `<Entity>__<field>__param` and `<Entity>__<field>__output_type`, the import alias `resolver`, the entrypoint import `entrypoint_<Entity>__<field>` and the overload text `field <Entity>.<field>` are upstream's (`../isograph/crates/artifact_content/src/generate_artifacts.rs:47-72`, `eager_reader_artifact.rs:95-98`, `:335-342`, `:520-570`, `iso_overload_file.rs:22-138`). Upstream builds each file with `format!`. i2 builds a module model, prints it with swc and formats it with dprint (`crates/typescript_artifacts`), and this step keeps that.

## Existing properties this step alters

- `typescript_artifacts::generate_artifacts` also returns two files per field and `entrypoint.ts` per entrypoint. In step 4 it returns `iso.ts`, the execution plan of each entrypoint, and `tsconfig.json`.
- `iso_artifact` takes the client and has the bound on `LiteralContext`. In step 4 it takes only the database, because `iso.ts` is a constant module there.
- `iso.ts` has one overload of `iso` per literal. It does not have the signature `iso(_isographLiteralText: string): IdentityWithParam<any>` or the type `IdentityWithParam`, which step 4's `iso.ts` has. A literal with no overload does not typecheck.
- In `crates/typescript_artifacts/src/module.rs`, `Import.specifiers` becomes `Import.clause`, `TypeAlias` loses `type_params`, and `FunctionSignature` gains `type_params`. `TypeScriptItem::TypeAlias`, `TypeScriptType::Function`, `FunctionType` and `TypeScriptKeyword::Any` have no reader after this step and are removed.
- A field whose parent entity, or whose `to` target, has no `entity` literal makes the compiler write nothing. The message is "Entity `X` is not defined.".
- Removing an `entrypoint` literal rewrites `iso.ts`, because `iso.ts` has an overload for the entrypoint.
- The construction demo runs on generated files ("The demo" below).

## The seam

`HostLanguage::generate_artifacts` and `compile` do not change in this step. [Step 4, "The compile path"](04-execution-plan-model.md#the-compile-path) describes them.

`typescript_artifacts::generate_artifacts` returns `iso.ts`, then `param_type.ts` and `output_type.ts` of each field in key order, then `execution_plan.ts` and `entrypoint.ts` of each entrypoint in key order, then `tsconfig.json`. It returns the first error when any artifact memo fails. ["`generate_artifacts`"](10-artifact-memos.md#generate_artifacts) has the function as this step leaves it.

Each generated file is the result of one memo, keyed by the client and by the entity and field that the file is for. This step adds three artifact memos, `param_type_artifact`, `output_type_artifact` and `entrypoint_artifact`, and gives `iso_artifact` the client. ["The memos"](10-artifact-memos.md#the-memos) states what each memo reads, and ["Each memo against the rule on failure"](10-artifact-memos.md#each-memo-against-the-rule-on-failure) states when each fails.

This step adds four lookups for those memos.

- `declared_field_keys` is a memo in `crates/isograph_compiler/src/schema.rs` that returns the key of every `field` literal, each once, in key order.
- `declared_entity_names` is a memo in `schema.rs` that returns the name of every `entity` literal, each once, in name order. ["The three lists of keys"](10-artifact-memos.md#the-three-lists-of-keys) has it and `declared_field_keys`.
- `entity_literal_context` is a memo in `schema.rs` that returns the host-language context of one `entity` literal. ["The literal context of an entity"](10-artifact-memos.md#the-literal-context-of-an-entity) has it.
- `entity_export` is a memo in `crates/typescript_artifacts/src/project.rs` that returns the exported const name and the source file of one `entity` literal. ["`project.rs`"](10-artifact-memos.md#projectrs) has it.

`crates/isograph_compiler/src/lib.rs` also exports `selectable_kind` and `selection_set_target`, which `param_type.rs` and `entrypoint.rs` call.

A field that no entrypoint reaches, and that declares variables or passes arguments to a selection, does not fail. No plan contains it, and its `param_type.ts` and `output_type.ts` do not depend on variables or arguments.

## Names and import paths

`crates/typescript_artifacts/src/names.rs` holds every name, so that two files that refer to one thing cannot disagree. Step 4 adds the file. Every constant of the file and the functions that this step adds are below. Step 4 adds `EXECUTION_PLAN`, `RUNTIME` and `EXECUTION_PLAN_FILE`, and this step adds the other constants.

```rust
// from crates/typescript_artifacts/src/names.rs
pub(crate) const RESOLVER: &str = "resolver";
pub(crate) const CONSTRUCTED_FIELD: &str = "constructedField";
pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const RUNTIME: &str = "@isograph/runtime";
pub(crate) const DISPOSABLE_TYPES: &str = "@isograph/disposable-types";

pub(crate) const PARAM_TYPE: &str = "param_type";
pub(crate) const OUTPUT_TYPE: &str = "output_type";
pub(crate) const EXECUTION_PLAN_FILE: &str = "execution_plan";
pub(crate) const ENTRYPOINT: &str = "entrypoint";

/// `User__bestFriend__param`
pub(crate) fn param_type_name(key: SelectableKey) -> String {
    format!("{}__{}__param", key.entity, key.selectable)
}

/// `User__bestFriend__output_type`
pub(crate) fn output_type_name(key: SelectableKey) -> String {
    format!("{}__{}__output_type", key.entity, key.selectable)
}

/// `User__bestFriend__constructed_field`
pub(crate) fn constructed_field_name(key: SelectableKey) -> String {
    format!("{}__{}__constructed_field", key.entity, key.selectable)
}

/// `entrypoint_User__bestFriend`
pub(crate) fn entrypoint_import_name(key: SelectableKey) -> String {
    format!("entrypoint_{}__{}", key.entity, key.selectable)
}

/// `User__entity`
pub(crate) fn entity_alias(name: EntityName) -> String {
    format!("{name}__entity")
}

/// The specifier of the artifact `stem` of `key`, from `iso.ts`.
pub(crate) fn artifact_from_artifact_folder(key: SelectableKey, stem: &str) -> String {
    format!("./{}/{stem}", field_folder(key))
}

/// The specifier of the artifact `stem` of `key`, from a file in another field's folder.
pub(crate) fn artifact_from_field_folder(key: SelectableKey, stem: &str) -> String {
    format!("../../{}/{stem}", field_folder(key))
}

/// The specifier of the artifact `stem` in the same folder.
pub(crate) fn same_folder(stem: &str) -> String {
    format!("./{stem}")
}
```

Import specifiers have no file extension.

- The specifier of a source file from `iso.ts` is the result of `source_from_artifact_folder`. For `src/HomePage.tsx` and the artifact folder `src/__isograph` it is `../HomePage`.
- The specifier of a source file from a file in `<Entity>/<field>/` is `../../` followed by the specifier from `iso.ts`. For the same file it is `../../../HomePage`.
- The specifier of another field's artifact from a file in `<Entity>/<field>/` is `../../<OtherEntity>/<otherField>/<stem>`.
- The specifier of a field's artifact from `iso.ts` is `./<Entity>/<field>/<stem>`.
- The specifier of a file in the same folder is `./<stem>`.

Every list of imports and every list of import specifiers is sorted by byte order: import declarations by specifier within their group, specifiers by local name. A name is imported once. A file imports only what it uses, because the demo's `tsconfig.json` has `noUnusedLocals`.

In byte order `/` comes before `I`, so in `iso.ts` the import from `./User/bestFriend/param_type` comes before the import from `./User/bestFriendId/param_type`.

The formatter keeps the order it is given, for import declarations and for specifiers ([step 4, "Names and import paths"](04-execution-plan-model.md#names-and-import-paths)).

The builders match on `SelectableDeclarationDirectiveSet::Disposable(_)` and `SelectableDeclarationDirectiveSet::None(_)` where a file depends on `@disposable`. `typescript_artifacts` names the type through `isograph_compiler`, which exports it, and does not depend on `isograph_parser` for it.

## The files

`E` and `f` are the field's entity and name. Each block is the text of a file in `demos/construction/src/__isograph/`.

### `<E>/<f>/output_type.ts`

`Query/Header/output_type.ts` is the file of a field declared without `to`. `[0]` is present when the field is `@disposable`.

```ts
// generated by crates/typescript_artifacts/src/output_type.rs
import type { Header as resolver } from '../../../HomePage';

export type Query__Header__output_type = ReturnType<typeof resolver>[0];
```

`Query/user/output_type.ts` is the file of a field declared with `to`. `[0]` is present when the field is `@disposable`.

```ts
// generated by crates/typescript_artifacts/src/output_type.rs
import type {
  CheckedConstructedField,
  ConstructedOnRecord,
} from '@isograph/runtime';
import type { user as resolver } from '../../../HomePage';

declare const constructedField: ReturnType<typeof resolver>[0];
export declare const Query__user__constructed_field: CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
```

### `<E>/<f>/param_type.ts`

`User/bestFriend/param_type.ts` is the file of a field whose braces select one field.

```ts
// generated by crates/typescript_artifacts/src/param_type.rs
import type { User as User__entity } from '../../../HomePage';
import type { User__bestFriendId__constructed_field } from '../../User/bestFriendId/output_type';

export type User__bestFriend__param = {
  readonly data: {
    readonly bestFriendId: ReturnType<
      typeof User__bestFriendId__constructed_field.noSelectionSet
    >;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof User__entity;
};
```

The import of the entity comes first, then the imports from other fields' `output_type.ts`, sorted.

The type of `data` depends on the field's braces, which `selectable_reader_selection_set` returns.

- A field without braces has `data: null`.
- A field with braces has the object type of its `ReaderSelectionSet`.

The object type of a `ReaderSelectionSet` has one `readonly <alias>: <type>` per selection, in written order. An empty selection set is `Record<PropertyKey, never>`. The type of a selection of `X.y` depends on the selection's braces and on the kind of `X.y`.

- A selection without braces of a field declared without `to` has the type `X__y__output_type`.
- A selection without braces of a field declared with `to` has the type `ReturnType<typeof X__y__constructed_field.noSelectionSet>`.
- A selection with braces has the type `ReturnType<typeof X__y__constructed_field.readerSelectionSet<unknown, T>>`, where `T` is the object type of the braces.

The builder looks up each selection where it reads it. It calls `selectable_kind` for a selection without braces, and `selection_set_target` for the entity that braces select on. It does not read the directive set, the variables or the braces of a selected field. ["How the printers resolve a selection"](10-artifact-memos.md#how-the-printers-resolve-a-selection) has the functions.

`demos/construction/src/__isograph/Query/HomePage/param_type.ts` and `Query/Header/param_type.ts` have selections with braces inside braces.

### `<E>/<f>/execution_plan.ts`

Step 4 writes this file. [Step 4, "`execution_plan.ts`"](04-execution-plan-model.md#execution_plants) has its shape.

### `<E>/<f>/entrypoint.ts`

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Query as Query__entity } from '../../../HomePage';
import executionPlan from './execution_plan';
import type { Query__HomePage__output_type } from './output_type';

export default (record: typeof Query__entity) =>
  executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<
    Query__HomePage__output_type
  >;
```

The default export takes the record of the entrypoint's entity (overview, decision 9) and calls `executeEntrypoint` with the execution plan. Its result is what a selection of the entrypoint's field without braces reads. For a field declared without `to` that is `ItemCleanupPair<<E>__<f>__output_type>`. For a field declared with `to` it is `ItemCleanupPair<ReturnType<typeof <E>__<f>__constructed_field.noSelectionSet>>`, and the module imports `<E>__<f>__constructed_field` from `./output_type`.

### `iso.ts`

`demos/construction/src/__isograph/iso.ts` is the whole file. The block below has its imports, five of its fifteen overloads, and the implementation.

```ts
// generated by crates/typescript_artifacts/src/iso.rs
import type {
  DisposableIdentityWithInput,
  DisposableIdentityWithInputTo,
  Entity,
  IdentityWithInput,
  IdentityWithInputTo,
  MatchesWhitespaceAndString,
} from '@isograph/runtime';
import type {
  Name as Name__entity,
  StringEntity as String__entity,
  User as User__entity,
} from '../HomePage';
import type entrypoint_Query__HomePage from './Query/HomePage/entrypoint';
import type { Name__asString__param } from './Name/asString/param_type';
import type { Query__Header__param } from './Query/Header/param_type';
// eight more param_type imports

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entity Name', T>,
): Entity;
// overloads left out
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.HomePage', T>,
): typeof entrypoint_Query__HomePage;
// overloads left out
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.user', T>,
): DisposableIdentityWithInputTo<Query__user__param, typeof User__entity>;
// overloads left out
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.bestFriendId', T>,
): IdentityWithInputTo<User__bestFriendId__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.bestFriend', T>,
): DisposableIdentityWithInputTo<User__bestFriend__param, typeof User__entity>;
// overloads left out
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
```

Each comment in the block above stands for lines that are left out here. The generated `iso.ts` has no comment.

- The import groups are in this order: the runtime's types, one import per source file of the entities that a `to` clause names, one default type import per entrypoint, one `param_type` import per field. An entity that no `to` clause names is not imported. A runtime type that no overload uses is not imported, and an empty project has no import.
- The file has one overload per `entity` literal, per `field` literal and per `entrypoint`. Its literal text is `entity <E>`, `field <E>.<f>` or `entrypoint <E>.<f>`.
- All overloads are sorted by literal text with this comparison, which is upstream's `sort_field_name` (`iso_overload_file.rs:446`) applied to the whole text: when one text starts with the other, the longer is first; otherwise byte order. `MatchesWhitespaceAndString<'field User.bestFriend', T>` accepts a literal that starts with `field User.bestFriend`, so `field User.bestFriendId` has to be tried first.
- The return type of an entity's overload is `Entity`. The return type of an entrypoint's overload is `typeof entrypoint_<E>__<f>`, the type of the entrypoint module's default export. The return type of a field's overload follows from the field's target and directive set: `IdentityWithInput<P>`, `DisposableIdentityWithInput<P>`, `IdentityWithInputTo<P, typeof <Target>__entity>` or `DisposableIdentityWithInputTo<P, typeof <Target>__entity>`, where `P` is the field's param type.
- The implementation throws the message `UNEXPECTED_INVOCATION` of `iso.rs` and has the return type `never`.

### `tsconfig.json`

This step does not change `tsconfig.json`.

## The module model

`crates/typescript_artifacts/src/module.rs` gains what these modules need: default imports, exported type aliases, `declare const`, function overloads, string literal types, intersections, object types, `typeof` queries, indexed access and call expressions. The types that this step adds or changes are below. The other types of the file do not change, and [step 4, "The module model"](04-execution-plan-model.md#the-module-model) has those that step 4 adds.

```rust
// from crates/typescript_artifacts/src/module.rs
/// `import <clause> from '<from>';`, with `type` after `import` for `ImportKind::Type`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Import {
    pub kind: ImportKind,
    pub clause: ImportClause,
    pub from: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ImportClause {
    /// `<local>`
    Default(String),
    /// `{ <specifier>, ... }`
    Named(Vec<ImportSpecifier>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptItem {
    /// `export type <name> = <type>;`
    ExportedTypeAlias(TypeAlias),
    /// `declare const <name>: <type>;`
    DeclaredConst(DeclaredConst),
    /// `export declare const <name>: <type>;`
    ExportedDeclaredConst(DeclaredConst),
    /// `export function <name><type_params>(<params>): <type>;`
    ExportedFunctionOverload(FunctionSignature),
    /// `export function <name>(<params>): <type> { throw new Error("<message>"); }`
    ExportedThrowingFunction(ThrowingFunction),
    /// `let <name>: <type> = null;`
    NullInitializedLet(TypedName),
    /// `export default <expression>;`
    ExportDefault(Expression),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeAlias {
    pub name: String,
    pub aliased: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DeclaredConst {
    pub name: String,
    pub type_: TypeScriptType,
}

/// A type parameter's name.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeParam(pub String);

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionSignature {
    pub name: String,
    pub type_params: Vec<TypeParam>,
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// `Name<Args>`, or `Name` with no arguments.
    Reference(TypeReference),
    /// `'<text>'`
    StringLiteral(String),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `{ readonly <name>: <type>; ... }`
    Object(Vec<ReadonlyProperty>),
    /// `typeof <a>.<b><Args>`
    TypeofQuery(TypeofQuery),
    /// `<object>[<index>]`
    IndexedAccess(Box<IndexedAccess>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    String,
    Null,
    Unknown,
    Never,
    Object,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeReference {
    pub name: String,
    pub args: Vec<TypeScriptType>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ReadonlyProperty {
    pub name: String,
    pub type_: TypeScriptType,
}

/// `typeof <first>.<rest...><args>`
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeofQuery {
    pub first: String,
    pub rest: Vec<String>,
    pub args: Vec<TypeScriptType>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IndexedAccess {
    pub object: TypeScriptType,
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Identifier(String),
    String(String),
    Number(usize),
    Boolean(BooleanLiteral),
    Null,
    Array(Vec<Expression>),
    Object(Vec<ObjectProperty>),
    /// `<expression> as <type>`
    As(Box<AsExpression>),
    /// `<callee>(<args>)`
    Call(Box<CallExpression>),
    /// `(<params>): <return_type> => <body>`
    Arrow(Box<ArrowFunction>),
    /// `(<target> ??= <value>)`
    NullishAssign(Box<NullishAssign>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CallExpression {
    pub callee: Expression,
    pub args: Vec<Expression>,
}
```

Two constructors are new.

```rust
// from crates/typescript_artifacts/src/module.rs
    /// `typeof <first>.<rest...><args>`
    pub(crate) fn typeof_query(first: &str, rest: &[&str], args: Vec<TypeScriptType>) -> Self

    /// `import <kind> <local> from '<from>';`
    pub(crate) fn default_binding(kind: ImportKind, local: String, from: String) -> Self
```

`typeof_query` is an associated function of `TypeScriptType`, and `default_binding` is an associated function of `Import`.

`crates/typescript_artifacts/src/swc.rs` converts each new model type to the `swc_ecma_ast` node of the same syntax.

- An `Import` whose clause is `ImportClause::Default` becomes an `ImportDecl` with one `ImportDefaultSpecifier`.
- `ExportedTypeAlias` becomes an `ExportDecl` of a `TsTypeAliasDecl`.
- `DeclaredConst` becomes a `VarDecl` with `declare: true`, `kind: Const`, and a `BindingIdent` that has a type annotation and no initializer. `ExportedDeclaredConst` is the same `VarDecl` in an `ExportDecl`.
- `ExportedFunctionOverload` becomes an `ExportDecl` of a `FnDecl` whose `Function::body` is `None`.
- `StringLiteral` becomes a `TsLitType` of `TsLit::Str`.
- `Intersection` becomes a `TsIntersectionType`.
- `Object` becomes a `TsTypeLit` of `TsPropertySignature` with `readonly: true`.
- `TypeofQuery` becomes a `TsTypeQuery` whose `expr_name` is a `TsEntityName`, which is a `TsQualifiedName` when `rest` is not empty, with `type_args`.
- `IndexedAccess` becomes a `TsIndexedAccessType` with a `TsLit::Number` index.
- `Call` becomes a `CallExpr`.

## The builders

`crates/typescript_artifacts/src/` has one file per artifact kind. Each file has the memo, which returns `DiagnosticResult<(ArtifactPath, String)>`, and the memo's builder, which returns `DiagnosticResult<TypeScriptModule>`. The memo is the builder followed by `printed`. ["The artifact memos"](10-artifact-memos.md#the-artifact-memos) has `execution_plan_artifact` in full, states that the other memos have the same signature, bound and body, and has the signature of each builder.

`param_type_module` in `param_type.rs` builds `<E>/<f>/param_type.ts`, the type of the object that the field's function receives: `data`, `parameters` and `self`. It reads `entity_export` of the field's entity for the `self` import, and `selectable_reader_selection_set` of the field for `data`. ["How the printers resolve a selection"](10-artifact-memos.md#how-the-printers-resolve-a-selection) has `selected_output_type_name`, `type_without_selection_set`, `selected_type`, and the signatures of `object_type` and `push_output_type_imports`.

`output_type_module` in `output_type.rs` builds `<E>/<f>/output_type.ts`, the type of what the field's function returns. It reads `field_export` and `declared_field` of its own field, and nothing of any other field. Two helpers build its types.

```rust
// from crates/typescript_artifacts/src/output_type.rs
/// `ReturnType<typeof resolver>`, and `[0]` of it for a field declared `@disposable`.
fn resolver_return_type(directive_set: SelectableDeclarationDirectiveSet) -> TypeScriptType

/// `CheckedConstructedField<typeof constructedField, typeof
/// constructedField.mergedSelectionSet<ConstructedOnRecord>, typeof
/// constructedField.readerSelectionSet<ConstructedOnRecord, object>>`
fn checked_constructed_field() -> TypeScriptType
```

`entrypoint_module` in `entrypoint.rs` builds `<E>/<f>/entrypoint.ts`. It reads `entity_export` of the entrypoint's entity and `selectable_kind` of the entrypoint's field. It calls `selected_output_type_name(entrypoint, kind)` for the name it imports from `./output_type`, and `type_without_selection_set(entrypoint, kind)` for the argument of `ItemCleanupPair`.

`iso_module` in `iso.rs` builds `iso.ts`. It reads `declared_field_keys`, `declared_entity_names` and `entrypoint_keys`, `declared_field` of each field, and `entity_export` and `source_from_artifact_folder` of each `to` target.

```rust
// from crates/typescript_artifacts/src/iso.rs
/// One overload of `iso`: the literal it accepts and what it returns.
struct Overload {
    literal: String,
    returns: TypeScriptType,
}

    /// `iso<T>(literal: T & MatchesWhitespaceAndString<'<literal>', T>): <returns>`
    fn signature(self) -> FunctionSignature

/// The runtime type the overload of the field `key` returns, and the return type itself.
fn field_return_type(
    key: SelectableKey,
    declared: &DeclaredField,
) -> (&'static str, TypeScriptType)

/// Upstream's `sort_field_name` on the whole literal text: when one text starts with the other,
/// the longer is first; otherwise byte order. `MatchesWhitespaceAndString<'field User.bestFriend',
/// T>` accepts a literal that starts with `field User.bestFriend`, so `field User.bestFriendId` is
/// tried first.
fn overload_order(a: &str, b: &str) -> Ordering {
    if a.starts_with(b) || b.starts_with(a) {
        b.len().cmp(&a.len())
    } else {
        a.cmp(b)
    }
}
```

`signature` is a method of `Overload`. `field_return_type` returns the name of the runtime type as well as the type, because `iso_module` imports each runtime type that an overload names.

## The demo

This step includes the demo changes that [06-construction-demo.md](06-construction-demo.md) describes.

- `demos/construction/isograph.config.json` is new, so `isograph start --config demos/construction/isograph.config.json` compiles the demo.
- `demos/construction/package.json` gains the dev dependency `@isograph/babel-plugin`, and `demos/construction/vite.config.ts` passes the plugin to `@vitejs/plugin-react`.
- `demos/construction/src/App.tsx` writes ``iso(`entrypoint Query.HomePage`)`` and passes `null` as the Query record. The Babel plugin replaces the call with an import of `__isograph/Query/HomePage/entrypoint.ts`.
- Every file in `demos/construction/src/__isograph/` is the compiler's output. The folder has 24 files: `iso.ts`, `tsconfig.json`, two files for each of the ten fields, and two files for the entrypoint.

The demo typechecks and builds, and regenerating it changes no file.

## Tests

["Tests"](10-artifact-memos.md#tests) states the layout of the tests: where each test lives, and the helpers of `crates/typescript_artifacts/tests/generate_artifacts.rs`. Each test of that file states its project as source text and asserts with `contains`, or with the position of one substring before another in the generated text.

This step adds these tests to `tests/generate_artifacts.rs`.

- An empty project generates `iso.ts` and `tsconfig.json`. Its `iso.ts` has no import and no overload, and has the implementation.
- The overload of `field User.bestFriendId` is before the overload of `field User.bestFriend`, and `entity UserProfile` is before `entity User`.
- A source file at `src/pages/Home.tsx` with the artifact folder `src/__isograph` is imported from `../pages/Home` in `iso.ts` and from `../../../pages/Home` in `param_type.ts`.
- The entrypoint of a field declared with `to` imports `<E>__<f>__constructed_field` and returns `ItemCleanupPair<ReturnType<typeof <E>__<f>__constructed_field.noSelectionSet>>`. The entrypoint of a field declared without `to` returns `ItemCleanupPair<<E>__<f>__output_type>`.
- The four combinations of a target and `@disposable` print the four return types in `iso.ts`, the four `kind` strings in `execution_plan.ts`, and `[0]` in `output_type.ts` exactly for the two disposable ones.
- A field without braces has `readonly data: null`, and a field with empty braces has `readonly data: Record<PropertyKey, never>`.
- An entity that no `to` clause names is not imported in `iso.ts`.
- A field whose parent entity has no `entity` literal returns "Entity `Query` is not defined.".
- An `entity` literal that is not exported returns "The `entity Query` literal is not assigned to an exported const.".

The `tests` module of `crates/isograph_compiler/src/schema.rs` gains these assertions.

- On the demo's literals, `declared_entity_names` has 4 names and `declared_field_keys` has 10 keys.
- An empty project has three empty lists.

The module `generation_tests` of `crates/isograph_cli/src/compile.rs` changes as follows.

- `ARTIFACT_FILES` is the eight paths `Query/HomeRoute/entrypoint.ts`, `Query/HomeRoute/execution_plan.ts`, `Query/HomeRoute/output_type.ts`, `Query/HomeRoute/param_type.ts`, `Query/id/output_type.ts`, `Query/id/param_type.ts`, `iso.ts` and `tsconfig.json`, in path order.
- Removing the `entrypoint` literal deletes `Query/HomeRoute/entrypoint.ts` and `Query/HomeRoute/execution_plan.ts`, and writes `iso.ts`.
- A new test compiles the demo's two source files, `HomePage.tsx` and `App.tsx`, and expects no project errors and 24 written artifacts.
- The other tests of the module keep what they assert about writes, deletes and unchanged files.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

As a PR this step is one commit: ``Generate `iso.ts`, the param and output types and the entrypoints, and run the construction demo on them``.
