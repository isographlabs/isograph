# Step 5: the TypeScript host prints the artifacts

[overview.md](overview.md) is the overview. Its decisions 3, 4, 9, 13 and 14 and its section "The generated files" apply to this step. [10-artifact-memos.md](10-artifact-memos.md) states the memos of this step and the rules they follow. This document links to the sections of that document by name and does not repeat them.

This step is implemented by the commits `96abf9fb8`, `91129c384`, `e0de7fd78`, `1cef65c87` and `b83d4c74d` of the stack whose top is `792a5c647`. The snippets are the code at `792a5c647`.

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
- The demo's `param_type.ts` and `output_type.ts` files are the compiler's output ("The demo" below).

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

`crates/typescript_artifacts/src/generated_names.rs` holds every name, so that two files that refer to one thing cannot disagree. Step 4 adds the file with `EXECUTION_PLAN`, `RUNTIME`, `EXECUTION_PLAN_FILE`, `resolver_alias`, `field_folder` and `artifact_path`. This step adds the rest.

```rust
// from crates/typescript_artifacts/src/generated_names.rs
pub(crate) const RESOLVER: &str = "resolver";
pub(crate) const CONSTRUCTED_FIELD: &str = "constructedField";
pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const EXECUTE_ENTRYPOINT: &str = "executeEntrypoint";
pub(crate) const ITEM_CLEANUP_PAIR: &str = "ItemCleanupPair";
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

/// `User__bestFriend__resolver`
pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    format!("{}__{}__resolver", key.entity, key.selectable)
}

/// `entrypoint_User__bestFriend`
pub(crate) fn entrypoint_import_name(key: SelectableKey) -> String {
    format!("entrypoint_{}__{}", key.entity, key.selectable)
}

/// `User__entity`
pub(crate) fn entity_alias(name: EntityName) -> String {
    format!("{name}__entity")
}

/// `User/bestFriend`
pub(crate) fn field_folder(key: SelectableKey) -> String {
    format!("{}/{}", key.entity, key.selectable)
}

/// The path of the artifact `<stem>.ts` of `key`, relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}.ts", field_folder(key))
}

/// The path of the artifact `stem` of `key`, relative to the artifact folder and without its
/// extension.
pub(crate) fn artifact_module(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}", field_folder(key))
}
```

Each builder collects what its module imports in one `ModuleImports`, and `import_statements` turns the set into the module's import statements. ["Imports"](10-artifact-memos.md#imports) has `ModuleImports`, `ImportedName`, `RuntimeTypeName`, `import_statements` and `relative_module` as they are after this step. Step 4 adds the accumulator with the names `RuntimeType` and `Resolver`. This step adds the names `ExecuteEntrypoint`, `ItemCleanupPair`, `ResolverType`, `EntityType`, `OutputType`, `ConstructedField`, `ParamType`, `ExecutionPlan` and `Entrypoint`, the runtime types its files name, and default imports: `ExecutionPlan(key)` is `import executionPlan from`, and `Entrypoint(key)` is `import type entrypoint_<E>__<f> from`.

Import specifiers have no file extension. `import_statements` computes every specifier with `relative_module`, from the path of the target relative to the artifact folder.

- A source file's path from the artifact folder is the result of `source_from_artifact_folder`. For `src/HomePage.tsx` and the artifact folder `src/__isograph` it is `../HomePage`, and that is its specifier from `iso.ts`.
- From a file in `<Entity>/<field>/`, the same source file is `../../../HomePage`: one `..` for each folder of the importing file, then the path.
- From a file in `<Entity>/<field>/`, another field's artifact is `../../<OtherEntity>/<otherField>/<stem>`.
- From `iso.ts`, a field's artifact is `./<Entity>/<field>/<stem>`.
- A file in the folder of the importing file is `./<stem>`.

The order of the import statements and of the names in one statement is the order that `import_statements` sets: packages first, then relative modules, each in byte order of the specifier; for one module `import type` before `import`, and a default import before the named imports; the names in byte order of their local names. A name is imported once. A file imports only what it uses, because each import is added by the function that writes the name, and the demo's `tsconfig.json` has `noUnusedLocals`.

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

The imports are in the order that `import_statements` sets. `../../../HomePage` is before `../../User/bestFriendId/output_type` in byte order.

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
import type { Name__asString__param } from './Name/asString/param_type';
import type { Query__Header__param } from './Query/Header/param_type';
import type entrypoint_Query__HomePage from './Query/HomePage/entrypoint';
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

- The imports are in the order that `import_statements` sets: the runtime's types, then one import per source file of the entities that a `to` clause names, then the `param_type` import of each field and the default type import of each entrypoint, in byte order of the specifier. An entity that no `to` clause names is not imported. A runtime type that no overload uses is not imported, and an empty project has no import.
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

One constructor is new. `typeof_query` is an associated function of `TypeScriptType`. `import_statements` builds each `Import` itself.

```rust
// from crates/typescript_artifacts/src/module.rs
    /// `typeof <first>.<rest...><args>`
    pub(crate) fn typeof_query(first: &str, rest: &[&str], args: Vec<TypeScriptType>) -> Self
```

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

`param_type_module` in `param_type.rs` builds `<E>/<f>/param_type.ts`, the type of the object that the field's function receives: `data`, `parameters` and `self`. It reads `selectable_reader_selection_set` of the field for `data`, and adds `ImportedName::EntityType` of the field's entity for `self`. ["How the printers resolve a selection"](10-artifact-memos.md#how-the-printers-resolve-a-selection) has `type_without_selection_set`, `constructed_field_function`, `selected_type` and `object_type`.

`output_type_module` in `output_type.rs` builds `<E>/<f>/output_type.ts`, the type of what the field's function returns. It reads `declared_field` of its own field, and nothing of any other field. `import_statements` reads `field_export` of the field for the `resolver` import. Two helpers build its types.

```rust
// from crates/typescript_artifacts/src/output_type.rs
/// `ReturnType<typeof resolver>` of `field`, and `[0]` of it for a field declared `@disposable`.
fn resolver_return_type(
    field: SelectableKey,
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> TypeScriptType {
    imports.add(ImportedName::ResolverType(field));
    let returned = TypeScriptType::generic(
        "ReturnType",
        TypeScriptType::typeof_query(RESOLVER, &[], Vec::new()).wrap_vec(),
    );
    match directive_set {
        SelectableDeclarationDirectiveSet::None(_) => returned,
        SelectableDeclarationDirectiveSet::Disposable(_) => TypeScriptType::IndexedAccess(
            IndexedAccess {
                object: returned,
                index: 0,
            }
            .boxed(),
        ),
    }
}

/// `CheckedConstructedField<typeof constructedField, typeof
/// constructedField.mergedSelectionSet<ConstructedOnRecord>, typeof
/// constructedField.readerSelectionSet<ConstructedOnRecord, object>>`
fn checked_constructed_field(imports: &mut ModuleImports) -> TypeScriptType {
    imports.add(ImportedName::RuntimeType(
        RuntimeTypeName::ConstructedOnRecord,
    ));
    let on_record = || TypeScriptType::reference(RuntimeTypeName::ConstructedOnRecord.as_str());
    imports.add(ImportedName::RuntimeType(
        RuntimeTypeName::CheckedConstructedField,
    ));
    TypeScriptType::generic(
        RuntimeTypeName::CheckedConstructedField.as_str(),
        vec![
            TypeScriptType::typeof_query(CONSTRUCTED_FIELD, &[], Vec::new()),
            TypeScriptType::typeof_query(
                CONSTRUCTED_FIELD,
                &["mergedSelectionSet"],
                on_record().wrap_vec(),
            ),
            TypeScriptType::typeof_query(
                CONSTRUCTED_FIELD,
                &["readerSelectionSet"],
                vec![
                    on_record(),
                    TypeScriptType::Keyword(TypeScriptKeyword::Object),
                ],
            ),
        ],
    )
}
```

`entrypoint_module` in `entrypoint.rs` builds `<E>/<f>/entrypoint.ts`. It reads `selectable_kind` of the entrypoint's field, adds `ImportedName::EntityType` of the entrypoint's entity for the record parameter, and calls `type_without_selection_set(entrypoint, kind, imports)` for the argument of `ItemCleanupPair`. `type_without_selection_set` adds the import of `<E>__<f>__output_type` or of `<E>__<f>__constructed_field` from `./output_type`.

`iso_module` in `iso.rs` builds `iso.ts`. It reads `declared_field_keys`, `declared_entity_names` and `entrypoint_keys`, and `declared_field` of each field. `import_statements` reads `entity_export` and `source_from_artifact_folder` of each `to` target.

```rust
// from crates/typescript_artifacts/src/iso.rs
/// One overload of `iso`: the literal it accepts and what it returns.
struct Overload {
    literal: String,
    returns: TypeScriptType,
}

impl Overload {
    /// `iso<T>(literal: T & MatchesWhitespaceAndString<'<literal>', T>): <returns>`
    fn signature(self, imports: &mut ModuleImports) -> FunctionSignature {
        let literal_type = || TypeScriptType::reference(LITERAL_TYPE_PARAM);
        imports.add(ImportedName::RuntimeType(
            RuntimeTypeName::MatchesWhitespaceAndString,
        ));
        let matches = RuntimeTypeName::MatchesWhitespaceAndString.as_str();
        FunctionSignature {
            name: ISO.to_owned(),
            type_params: TypeParam(LITERAL_TYPE_PARAM.to_owned()).wrap_vec(),
            params: TypedName {
                name: "literal".to_owned(),
                type_: TypeScriptType::Intersection(vec![
                    literal_type(),
                    TypeScriptType::generic(
                        matches,
                        vec![TypeScriptType::StringLiteral(self.literal), literal_type()],
                    ),
                ]),
            }
            .wrap_vec(),
            return_type: self.returns,
        }
    }
}

/// The overload for `entity <entity>`, which returns `Entity`.
fn entity_overload(entity: EntityName, imports: &mut ModuleImports) -> Overload {
    imports.add(ImportedName::RuntimeType(RuntimeTypeName::Entity));
    Overload {
        literal: format!("entity {entity}"),
        returns: TypeScriptType::reference(RuntimeTypeName::Entity.as_str()),
    }
}

/// The overload for `entrypoint <E>.<f>`, which returns the type of the default export of the
/// entrypoint's module.
fn entrypoint_overload(entrypoint: SelectableKey, imports: &mut ModuleImports) -> Overload {
    imports.add(ImportedName::Entrypoint(entrypoint));
    Overload {
        literal: format!("entrypoint {}.{}", entrypoint.entity, entrypoint.selectable),
        returns: TypeScriptType::typeof_query(
            entrypoint_import_name(entrypoint).as_str(),
            &[],
            Vec::new(),
        ),
    }
}

/// The overload for `field <E>.<f>`, which returns the runtime type that the field's target
/// and directive set select, applied to the field's param type and, for a field declared with
/// `to`, to the backing type of the target entity.
fn field_overload(
    key: SelectableKey,
    declared: &DeclaredField,
    imports: &mut ModuleImports,
) -> Overload {
    let identity = match (declared.target, declared.directive_set) {
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::None(_)) => {
            RuntimeTypeName::IdentityWithInput
        }
        (DeclaredFieldTarget::Opaque, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInput
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::None(_)) => {
            RuntimeTypeName::IdentityWithInputTo
        }
        (DeclaredFieldTarget::To(_), SelectableDeclarationDirectiveSet::Disposable(_)) => {
            RuntimeTypeName::DisposableIdentityWithInputTo
        }
    };
    imports.add(ImportedName::ParamType(key));
    let param = TypeScriptType::reference(param_type_name(key).as_str());
    let args = match declared.target {
        DeclaredFieldTarget::Opaque => param.wrap_vec(),
        DeclaredFieldTarget::To(target) => {
            imports.add(ImportedName::EntityType(target));
            vec![
                param,
                TypeScriptType::typeof_query(entity_alias(target).as_str(), &[], Vec::new()),
            ]
        }
    };
    imports.add(ImportedName::RuntimeType(identity));
    Overload {
        literal: format!("field {}.{}", key.entity, key.selectable),
        returns: TypeScriptType::generic(identity.as_str(), args),
    }
}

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

`signature` is a method of `Overload`. It adds `MatchesWhitespaceAndString`, and each `*_overload` function adds the names its return type writes.

## The demo

Each commit of this step that writes a kind of file replaces the demo's hand-written files of that kind with the compiler's output: `output_type.ts` in `91129c384` and `param_type.ts` in `e0de7fd78`. The demo's `iso.ts` and `entrypoint.ts` stay written by hand in this step, because the demo has no `isograph.config.json` and no Babel plugin yet. [06-construction-demo.md](06-construction-demo.md) adds both and generates the remaining files.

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
- The other tests of the module keep what they assert about writes, deletes and unchanged files.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

The step is five commits: `96abf9fb8` (the lists of declared fields and entities, and `entity_literal_context`), `91129c384` (`output_type.ts`), `e0de7fd78` (`param_type.ts` and `entity_export`), `1cef65c87` (`entrypoint.ts`) and `b83d4c74d` (`iso.ts`).
