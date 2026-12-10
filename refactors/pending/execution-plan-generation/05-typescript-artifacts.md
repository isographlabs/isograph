# Step 5: the TypeScript host prints the artifacts

Overview: [overview.md](overview.md), decisions 3, 4, 9, 13 and 14, and "The generated files".

After this step the compiler writes, for a supported project (step 4, "What is supported"):

```
<artifact folder>/iso.ts
<artifact folder>/tsconfig.json
<artifact folder>/<Entity>/<field>/param_type.ts      one per field literal
<artifact folder>/<Entity>/<field>/output_type.ts     one per field literal
<artifact folder>/<Entity>/<field>/execution_plan.ts  one per entrypoint
<artifact folder>/<Entity>/<field>/entrypoint.ts      one per entrypoint
```

For a project that is not supported it writes nothing and logs the error, as it does today for an artifact that cannot be printed (`crates/isograph_cli/src/compile.rs:78-97`). Files written by an earlier compile stay on disk.

The file names `param_type.ts`, `output_type.ts` and `entrypoint.ts`, the type names `<Entity>__<field>__param` and `<Entity>__<field>__output_type`, the import alias `resolver`, the entrypoint import `entrypoint_<Entity>__<field>` and the overload text `field <Entity>.<field>` are upstream's (`../isograph/crates/artifact_content/src/generate_artifacts.rs:47-72`, `eager_reader_artifact.rs:95-98`, `:335-342`, `:520-570`, `iso_overload_file.rs:22-138`). Upstream builds each file with `format!`. i2 builds a module model, prints it with swc and formats it with dprint (`crates/typescript_artifacts`), and this step keeps that.

## Existing properties this step alters

- `HostLanguage::generate_artifacts` takes the artifact folder and the project's `SourceDeclarations`. Today it takes nothing.
- `HostLanguage::GenerationError` for TypeScript becomes an enum. Today it is `Box<ArtifactFormatError>`.
- `iso.ts` no longer has the signature `iso(_isographLiteralText: string): IdentityWithParam<any>` or the type `IdentityWithParam`. A literal with no overload does not typecheck.
- `crates/typescript_artifacts/src/module.rs` is rewritten. `TypeScriptItem::TypeAlias`, `TypeParam` on an alias and `TypeScriptType::Function` have no reader after this step and are removed. `crates/typescript_artifacts/src/iso.rs` is rewritten.
- The compiler writes nothing for a project that selects a GraphQL field or has an entrypoint on a GraphQL type (overview, decision 14).

## The seam

```rust
// from crates/isograph_compiler/src/host_language.rs, HostLanguage, before
    /// The path and text of every artifact.
    fn generate_artifacts() -> Result<Vec<(ArtifactPath, String)>, Self::GenerationError>;
```

```rust
// from crates/isograph_compiler/src/host_language.rs, HostLanguage, after
    /// The path and text of every artifact of `declarations`. `artifact_folder` is the folder
    /// the artifacts are written to, relative to the directory source file paths are relative
    /// to.
    fn generate_artifacts(
        artifact_folder: &Path,
        declarations: &SourceDeclarations<Self::LiteralContext>,
    ) -> Result<Vec<(ArtifactPath, String)>, Self::GenerationError>;
```

Every test profile's `HostLanguage` implements the new signature. One that returns no artifact today returns none.

```rust
// from crates/isograph_cli/src/compile.rs, generate_artifacts, before
    let Some(files) = TProfile::HostLanguage::generate_artifacts()
        .map_err(|error| tracing::error!(%error, "artifacts not written"))
        .ok()
    else {
        return no_effects();
    };
```

```rust
// from crates/isograph_cli/src/compile.rs, generate_artifacts, after
    let input = state.compile_input();
    let Some(declarations) = source_declarations(input.db, input.client)
        .map_err(|error| tracing::error!(%error, "artifacts not written"))
        .ok()
    else {
        return no_effects();
    };
    let Some(files) = TProfile::HostLanguage::generate_artifacts(
        state.globs.artifact_folder(),
        declarations.reference(),
    )
    .map_err(|error| tracing::error!(%error, "artifacts not written"))
    .ok()
    else {
        return no_effects();
    };
```

```rust
// hypothetical crates/isograph_cli/src/watch.rs, impl ProjectGlobs
    /// The artifact folder, relative to the config's directory.
    pub(crate) fn artifact_folder(&self) -> &Path {
        self.artifact_folder.as_path()
    }
```

Before writing this, the implementer confirms two facts in the code and stops if either is false: a `RelativePathToSourceFile` is relative to the config's directory, and `ProjectGlobs::artifact_folder` is `<output_directory>/__isograph` relative to that same directory whenever `IsographState::artifact_folder` is `Some`.

The TypeScript host resolves each literal's export name and hands the rest to `typescript_artifacts`, which cannot name `TypeScriptLiteralContext` because `isograph_extract_typescript` depends on it:

```rust
// from crates/isograph_extract_typescript/src/lib.rs, before
    type GenerationError = Box<ArtifactFormatError>;

    fn generate_artifacts() -> Result<Vec<(ArtifactPath, String)>, Box<ArtifactFormatError>> {
        typescript_artifacts::generate_artifacts()
    }
```

```rust
// from crates/isograph_extract_typescript/src/lib.rs, after
    type GenerationError = TypeScriptGenerationError;

    fn generate_artifacts(
        artifact_folder: &Path,
        declarations: &SourceDeclarations<TypeScriptLiteralContext>,
    ) -> Result<Vec<(ArtifactPath, String)>, TypeScriptGenerationError> {
        let entities = declarations
            .entities
            .iter()
            .map(|entity| {
                DeclaredEntity {
                    name: entity.name,
                    path: entity.path,
                    context: entity
                        .context
                        .const_export_name
                        .ok_or(TypeScriptGenerationError::EntityNotExported(entity.name))?,
                }
                .wrap_ok()
            })
            .collect::<Result<Vec<_>, TypeScriptGenerationError>>()?;
        let fields = declarations
            .fields
            .iter()
            .map(|field| {
                DeclaredField {
                    key: field.key,
                    path: field.path,
                    context: field
                        .context
                        .const_export_name
                        .ok_or(TypeScriptGenerationError::FieldNotExported(field.key))?,
                    target: field.target,
                    directive_set: field.directive_set,
                    data: field.data.clone(),
                }
                .wrap_ok()
            })
            .collect::<Result<Vec<_>, TypeScriptGenerationError>>()?;
        typescript_artifacts::generate_artifacts(
            artifact_folder,
            SourceDeclarations {
                entities,
                fields,
                entrypoints: declarations.entrypoints.clone(),
            }
            .reference(),
        )
        .map_err(TypeScriptGenerationError::Artifacts)
    }
```

```rust
// hypothetical crates/isograph_extract_typescript/src/lib.rs
/// Why the TypeScript host wrote no artifact.
#[derive(Debug, Error)]
pub enum TypeScriptGenerationError {
    #[error("The `entity {0}` literal is not assigned to an exported const.")]
    EntityNotExported(EntityName),
    #[error("The `field {0}` literal is not assigned to an exported const.")]
    FieldNotExported(SelectableKey),
    #[error("{0}")]
    Artifacts(ArtifactError),
}
```

`MissingExport` and `MissingEntityExport` (step 3) are host errors, and the compiler generates only when a project has none, so the two `NotExported` variants do not occur in a compile. They exist because `const_export_name` is an `Option`.

```rust
// from crates/typescript_artifacts/src/lib.rs, before
pub fn generate_artifacts() -> Result<Vec<(ArtifactPath, String)>, Box<ArtifactFormatError>>
```

```rust
// from crates/typescript_artifacts/src/lib.rs, after
/// The path and text of every artifact: `iso.ts`, `tsconfig.json`, then two files per field
/// in `declarations.fields` order, then two files per entrypoint. `declarations` carries each
/// literal's exported const name.
pub fn generate_artifacts(
    artifact_folder: &Path,
    declarations: &SourceDeclarations<ConstExportName>,
) -> Result<Vec<(ArtifactPath, String)>, ArtifactError>

/// Why an artifact could not be written.
#[derive(Debug, thiserror::Error)]
pub enum ArtifactError {
    #[error("{0}")]
    Format(Box<ArtifactFormatError>),
    #[error("`{0}` is the parent of a field or is named in a `to` clause, and no `entity` literal declares it.")]
    EntityNotDeclared(EntityName),
    #[error("`{0}` is selected, and no `field` literal declares it.")]
    FieldNotDeclared(SelectableKey),
}
```

`Format` converts with `derive_more::From` (`#[from]` on that variant). `typescript_artifacts` gains the dependencies `common_lang_types`, `derive_more`, `intern` and `pathdiff`, at the versions the workspace already uses.

## Names and import paths

One module, `crates/typescript_artifacts/src/names.rs`, holds every name, so that two files that refer to one thing cannot disagree.

| Function | Result for `User.bestFriend` or `User` |
| --- | --- |
| `param_type_name(key)` | `User__bestFriend__param` |
| `output_type_name(key)` | `User__bestFriend__output_type` |
| `constructed_field_name(key)` | `User__bestFriend__constructed_field` |
| `resolver_alias(key)` | `User__bestFriend__resolver` |
| `entrypoint_import_name(key)` | `entrypoint_User__bestFriend` |
| `entity_alias(name)` | `User__entity` |
| `field_folder(key)` | `User/bestFriend` |

The constants: `RESOLVER = "resolver"`, `CONSTRUCTED_FIELD = "constructedField"`, `EXECUTION_PLAN = "executionPlan"`, `RUNTIME = "@isograph/runtime"`, `DISPOSABLE_TYPES = "@isograph/disposable-types"`, and the file stems `PARAM_TYPE = "param_type"`, `OUTPUT_TYPE = "output_type"`, `EXECUTION_PLAN_FILE = "execution_plan"`, `ENTRYPOINT = "entrypoint"`.

Import specifiers have no file extension.

- A source file, from `iso.ts`: `pathdiff::diff_paths(<source path without its extension>, artifact_folder)`, with `\` replaced by `/`, and with `./` in front when it does not start with `../`. For `src/HomePage.tsx` and `src/__isograph` it is `../HomePage`.
- A source file, from a file in `<Entity>/<field>/`: `../../` followed by the specifier from `iso.ts`. For the same file it is `../../../HomePage`.
- Another field's artifact, from a file in `<Entity>/<field>/`: `../../<OtherEntity>/<otherField>/<stem>`.
- A field's artifact, from `iso.ts`: `./<Entity>/<field>/<stem>`.
- A file in the same folder: `./<stem>`.

`pathdiff::diff_paths` returns `None` only for paths it cannot relate, which two relative paths with the same base are not. If it returns `None`, the specifier is the source path itself with `/` in front replaced by nothing. The implementer does not add a panic for this.

Every list of imports and every list of import specifiers is sorted by byte order: import declarations by specifier within their group, specifiers by local name. A name is imported once. A file imports only what it uses, because the demo's `tsconfig.json` has `noUnusedLocals`.

In byte order `I` comes before `_`, so `User__bestFriendId__resolver` comes before `User__bestFriend__resolver`.

The formatter keeps the order of the specifiers. dprint sorts named imports case-insensitively by imported name unless told otherwise, so `configuration()` sets it to keep the order it is given, as it already does for import declarations.

```rust
// from crates/typescript_artifacts/src/format.rs, before
        .module_sort_import_declarations(SortOrder::Maintain)
        .module_blank_lines_after_imports(1)
```

```rust
// from crates/typescript_artifacts/src/format.rs, after
        .module_sort_import_declarations(SortOrder::Maintain)
        .import_declaration_sort_named_imports(SortOrder::Maintain)
        .module_blank_lines_after_imports(1)
```

The builders match on `SelectableDeclarationDirectiveSet::Disposable(_)` and `SelectableDeclarationDirectiveSet::None(_)` where a file depends on `@disposable`. `typescript_artifacts` names the type through `isograph_compiler`, which exports it, and does not depend on `isograph_parser` for it.

## The files

`E` and `f` are the field's entity and name. `export(x)` is the exported const name of the literal of `x`. Each block is the exact output for the construction demo, before dprint wraps long lines.

### `<E>/<f>/output_type.ts`

A field declared without `to`. `[0]` is present when the field is `@disposable`:

```ts
// generated by crates/typescript_artifacts/src/output_type.rs
import type { Header as resolver } from '../../../HomePage';
export type Query__Header__output_type = ReturnType<typeof resolver>[0];
```

A field declared with `to`. `[0]` is present when the field is `@disposable`:

```ts
// generated by crates/typescript_artifacts/src/output_type.rs
import type { CheckedConstructedField, ConstructedOnRecord } from '@isograph/runtime';
import type { user as resolver } from '../../../HomePage';
declare const constructedField: ReturnType<typeof resolver>[0];
export declare const Query__user__constructed_field: CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
```

### `<E>/<f>/param_type.ts`

```ts
// generated by crates/typescript_artifacts/src/param_type.rs
import type { User as User__entity } from '../../../HomePage';
import type { User__bestFriendId__constructed_field } from '../../User/bestFriendId/output_type';
export type User__bestFriend__param = {
  readonly data: {
    readonly bestFriendId: ReturnType<typeof User__bestFriendId__constructed_field.noSelectionSet>;
  };
  readonly parameters: Record<PropertyKey, never>;
  readonly self: typeof User__entity;
};
```

The import of the entity comes first, then the imports from other fields' `output_type.ts`, sorted.

The type of `data`:

- The field has no braces: `null`.
- The field has braces: the object type of its `ReaderSelectionSet`.

The object type of a `ReaderSelectionSet` has one `readonly <alias>: <type>` per selection, in written order. An empty selection set is `Record<PropertyKey, never>`. The type of a selection of `X.y`:

- `Opaque`: `X__y__output_type`.
- `WithoutSelectionSet`: `ReturnType<typeof X__y__constructed_field.noSelectionSet>`.
- `WithSelectionSet(s)`: `ReturnType<typeof X__y__constructed_field.readerSelectionSet<unknown, T>>`, where `T` is the object type of `s`.

`demos/construction/src/__isograph/Query/HomePage/param_type.ts` and `Query/Header/param_type.ts` at i2 `343106432` show three levels of this.

### `<E>/<f>/execution_plan.ts`

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  asString as Name__asString__resolver,
  Header as Query__Header__resolver,
  HomePage as Query__HomePage__resolver,
  user as Query__user__resolver,
  uppercase as String__uppercase__resolver,
  bestFriendId as User__bestFriendId__resolver,
  bestFriend as User__bestFriend__resolver,
  email as User__email__resolver,
  friends as User__friends__resolver,
  name as User__name__resolver,
} from '../../../HomePage';
let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan =>
  (executionPlan ??= [
    {
      kind: 'ConstructDisposableField',
      field: Query__user__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: {
        steps: [
          {
            kind: 'ConstructField',
            field: User__email__resolver,
            args: [],
            data: null,
            selectedWithoutSelectionSet: true,
            nested: null,
          },
          // User.name, User.bestFriendId, User.bestFriend and User.friends follow, as step 4 lists them
        ],
        selectionSets: [
          [
            { alias: 'email' as SelectionName, valueIndex: 0 },
            { alias: 'name' as SelectionName, valueIndex: 2 },
          ],
          [
            { alias: 'name' as SelectionName, valueIndex: 1 },
            { alias: 'bestFriend' as SelectionName, valueIndex: 4 },
            { alias: 'friends' as SelectionName, valueIndex: 5 },
          ],
        ],
      },
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: Query__Header__resolver,
      args: [],
      data: [{ alias: 'user' as SelectionName, valueIndex: 0 }],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Query__HomePage__resolver,
      args: [],
      data: [
        { alias: 'Header' as SelectionName, valueIndex: 2 },
        { alias: 'user' as SelectionName, valueIndex: 1 },
      ],
    },
  ]);
```

The comment in the block above stands for four steps and is not generated. A generated file has no comment.

- One value import per source module, with one specifier per field the plan has a step for, at any depth.
- `SelectionName` is imported only when the plan has at least one selection.
- A step is an object with the properties in this order: `kind`, `field`, `args`, `data`, and for a `To` step `selectedWithoutSelectionSet` and `nested`.
- `kind` is `ConstructOpaqueField`, `ConstructDisposableOpaqueField`, `ConstructField` or `ConstructDisposableField`, from the step's `kind` and `directive_set`.
- `args` is `[]`.
- `data` is `null` or the array of `{ alias: '<alias>' as SelectionName, valueIndex: <n> }`.
- `nested` is `null` or `{ steps: [...], selectionSets: [[...], ...] }`.

### `<E>/<f>/entrypoint.ts`

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Query as Query__entity } from '../../../HomePage';
import executionPlan from './execution_plan';
import type { Query__HomePage__output_type } from './output_type';
export default (record: typeof Query__entity) =>
  executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<Query__HomePage__output_type>;
```

The entrypoint takes the root record (overview, decision 9). An entrypoint's field is declared without `to` (step 3), so its `output_type.ts` exports `<E>__<f>__output_type`.

### `iso.ts`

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
import type { Name as Name__entity, StringEntity as String__entity, User as User__entity } from '../HomePage';
import type entrypoint_Query__HomePage from './Query/HomePage/entrypoint';
import type { Name__asString__param } from './Name/asString/param_type';
// one param_type import per field follows
export function iso<T>(literal: T & MatchesWhitespaceAndString<'entity Name', T>): Entity;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Query.HomePage', T>,
): typeof entrypoint_Query__HomePage;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.user', T>,
): DisposableIdentityWithInputTo<Query__user__param, typeof User__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.bestFriendId', T>,
): IdentityWithInputTo<User__bestFriendId__param, typeof String__entity>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.bestFriend', T>,
): DisposableIdentityWithInputTo<User__bestFriend__param, typeof User__entity>;
// the other overloads
export function iso(_literal: string): never {
  throw new Error(
    'iso: Unexpected invocation at runtime. Either the Babel transform was not set up, or it failed to identify this call site. Make sure it is being used verbatim as `iso`.',
  );
}
```

The two comments in the block above stand for lines left out here and are not generated.

- Import groups, in this order: the runtime's types, one import per source module of the entities used as a `to` target, one default type import per entrypoint, one `param_type` import per field. An entity that no `to` clause names is not imported.
- One overload per `entity` literal, per `field` literal and per `entrypoint`. Its literal text is `entity <E>`, `field <E>.<f>` or `entrypoint <E>.<f>`.
- All overloads are sorted by literal text with this comparison, which is upstream's `sort_field_name` (`iso_overload_file.rs:446`) applied to the whole text: when one text starts with the other, the longer is first; otherwise byte order. `MatchesWhitespaceAndString<'field User.bestFriend', T>` accepts a literal that starts with `field User.bestFriend`, so `field User.bestFriendId` has to be tried first.
- The return type of an entity's overload is `Entity`. Of an entrypoint's, `typeof entrypoint_<E>__<f>`. Of a field's, by `target` and `directive_set`: `IdentityWithInput<P>`, `DisposableIdentityWithInput<P>`, `IdentityWithInputTo<P, typeof <Target>__entity>` or `DisposableIdentityWithInputTo<P, typeof <Target>__entity>`, where `P` is the field's param type.
- The implementation has the message `UNEXPECTED_INVOCATION` that `iso.rs` has today and the return type `never`.

### `tsconfig.json`

Unchanged.

## The module model

`crates/typescript_artifacts/src/module.rs`, in full. Everything is `pub(crate)` and derives `Clone, Debug, PartialEq`.

```rust
// from crates/typescript_artifacts/src/module.rs, after
/// A TypeScript module: its path, its imports, and its items, in order.
pub(crate) struct TypeScriptModule {
    pub path: ArtifactPath,
    pub imports: Vec<Import>,
    pub items: Vec<TypeScriptItem>,
}

/// `import <clause> from '<from>';`, with `type` after `import` for `ImportKind::Type`.
pub(crate) struct Import {
    pub kind: ImportKind,
    pub clause: ImportClause,
    pub from: String,
}

pub(crate) enum ImportKind {
    Type,
    Value,
}

pub(crate) enum ImportClause {
    /// `<local>`
    Default(String),
    /// `{ <specifier>, ... }`
    Named(Vec<ImportSpecifier>),
}

/// `<imported> as <local>`, or `<imported>` when `local` is `None`.
pub(crate) struct ImportSpecifier {
    pub imported: String,
    pub local: Option<String>,
}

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

pub(crate) struct TypeAlias {
    pub name: String,
    pub aliased: TypeScriptType,
}

pub(crate) struct DeclaredConst {
    pub name: String,
    pub type_: TypeScriptType,
}

/// A name and its type: a function parameter, or a `let`.
pub(crate) struct TypedName {
    pub name: String,
    pub type_: TypeScriptType,
}

/// A type parameter's name.
pub(crate) struct TypeParam(pub String);

pub(crate) struct FunctionSignature {
    pub name: String,
    pub type_params: Vec<TypeParam>,
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

pub(crate) struct ThrowingFunction {
    pub signature: FunctionSignature,
    pub message: String,
}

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

pub(crate) enum TypeScriptKeyword {
    String,
    Null,
    Unknown,
    Never,
    Object,
}

pub(crate) struct TypeReference {
    pub name: String,
    pub args: Vec<TypeScriptType>,
}

pub(crate) struct ReadonlyProperty {
    pub name: String,
    pub type_: TypeScriptType,
}

/// `typeof <first>.<rest...><args>`
pub(crate) struct TypeofQuery {
    pub first: String,
    pub rest: Vec<String>,
    pub args: Vec<TypeScriptType>,
}

pub(crate) struct IndexedAccess {
    pub object: TypeScriptType,
    pub index: usize,
}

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

pub(crate) enum BooleanLiteral {
    True,
    False,
}

pub(crate) struct ObjectProperty {
    pub name: String,
    pub value: Expression,
}

pub(crate) struct AsExpression {
    pub expression: Expression,
    pub type_: TypeScriptType,
}

pub(crate) struct CallExpression {
    pub callee: Expression,
    pub args: Vec<Expression>,
}

pub(crate) struct ArrowFunction {
    pub params: Vec<TypedName>,
    pub return_type: Option<TypeScriptType>,
    pub body: Expression,
}

pub(crate) struct NullishAssign {
    pub target: String,
    pub value: Expression,
}
```

`BooleanLiteral` is an enum of the two literals `true` and `false` of TypeScript's syntax. `FunctionParam` becomes `TypedName` because a `let` has the same two parts. A property name that is not an identifier (an alias is always an identifier) does not occur.

`crates/typescript_artifacts/src/swc.rs` stays the one module that names swc. It converts each model type to the `swc_ecma_ast` node of the same syntax:

| Model | swc node |
| --- | --- |
| `Import` | `ImportDecl` with `type_only`; `ImportDefaultSpecifier` or `ImportNamedSpecifier` with `imported` set when `local` is `Some` |
| `ExportedTypeAlias` | `ExportDecl` of `TsTypeAliasDecl` |
| `DeclaredConst`, `ExportedDeclaredConst` | `VarDecl` with `declare: true`, `kind: Const`, a `BindingIdent` with a type annotation and no initializer |
| `ExportedFunctionOverload` | `ExportDecl` of `FnDecl` whose `Function::body` is `None` |
| `NullInitializedLet` | `VarDecl` with `kind: Let` and a `Lit::Null` initializer |
| `ExportDefault` | `ExportDefaultExpr` |
| `StringLiteral` | `TsLitType` of `TsLit::Str` |
| `Intersection`, `Union` | `TsIntersectionType`, `TsUnionType` |
| `Object` | `TsTypeLit` of `TsPropertySignature` with `readonly: true` |
| `TypeofQuery` | `TsTypeQuery` whose `expr_name` is a `TsEntityName` (`TsQualifiedName` when `rest` is not empty), with `type_args` |
| `IndexedAccess` | `TsIndexedAccessType` with a `TsLit::Number` index |
| `As` | `TsAsExpr` |
| `Arrow` | `ArrowExpr` with an expression body |
| `NullishAssign` | `ParenExpr` of `AssignExpr` with `AssignOp::NullishAssign` |

If `swc_ecma_codegen` at the pinned version cannot print a node in this table (the type arguments of a `typeof` query are the one at risk), the step stops and goes to the main chat. It does not print text by hand.

## The builders

One file per artifact kind in `crates/typescript_artifacts/src/`, each with one function that returns a `TypeScriptModule` or an `ArtifactError`:

```rust
// hypothetical crates/typescript_artifacts/src/
// iso.rs
pub(crate) fn iso_module(project: &Project<'_>) -> Result<TypeScriptModule, ArtifactError>;
// param_type.rs
pub(crate) fn param_type_module(project: &Project<'_>, field: &DeclaredField<ConstExportName>) -> Result<TypeScriptModule, ArtifactError>;
// output_type.rs
pub(crate) fn output_type_module(project: &Project<'_>, field: &DeclaredField<ConstExportName>) -> TypeScriptModule;
// execution_plan.rs
pub(crate) fn execution_plan_module(project: &Project<'_>, entrypoint: &DeclaredEntrypoint) -> Result<TypeScriptModule, ArtifactError>;
// entrypoint.rs
pub(crate) fn entrypoint_module(project: &Project<'_>, entrypoint: &DeclaredEntrypoint) -> Result<TypeScriptModule, ArtifactError>;

// project.rs
/// The declarations of a project, indexed for the builders.
pub(crate) struct Project<'a> {
    pub artifact_folder: &'a Path,
    pub declarations: &'a SourceDeclarations<ConstExportName>,
    entities: BTreeMap<EntityName, &'a DeclaredEntity<ConstExportName>>,
    fields: BTreeMap<SelectableKey, &'a DeclaredField<ConstExportName>>,
}

impl<'a> Project<'a> {
    pub(crate) fn new(artifact_folder: &'a Path, declarations: &'a SourceDeclarations<ConstExportName>) -> Self;
    /// `EntityNotDeclared` when no `entity` literal declares `name`.
    pub(crate) fn entity(&self, name: EntityName) -> Result<&'a DeclaredEntity<ConstExportName>, ArtifactError>;
    /// `FieldNotDeclared` when no `field` literal declares `key`.
    pub(crate) fn field(&self, key: SelectableKey) -> Result<&'a DeclaredField<ConstExportName>, ArtifactError>;
    /// The specifier of the source file at `path` from `iso.ts`.
    pub(crate) fn source_from_artifact_folder(&self, path: RelativePathToSourceFile) -> String;
}
```

`generate_artifacts` builds the `Project`, builds every module, and prints each with the existing `printed` function. `swc::print` prints `module.imports` before `module.items`.

## Tests

Changed, because the behaviour they assert changes:

- `crates/isograph_cli/src/compile.rs`, module `generation_tests`: the fixture `HOME_ROUTE` selects the GraphQL field `id`, which is no longer supported. It becomes `export const Query = iso(\`entity Query\`)<null>();\nexport const HomeRoute = iso(\`field Query.HomeRoute\`)(() => null);\niso(\`entrypoint Query.HomeRoute\`)\n`, the schema file the helper `state()` writes is removed if nothing else in the module needs it, and `ARTIFACT_FILES` becomes the six paths `iso.ts`, `tsconfig.json`, `Query/HomeRoute/param_type.ts`, `Query/HomeRoute/output_type.ts`, `Query/HomeRoute/execution_plan.ts`, `Query/HomeRoute/entrypoint.ts`, in the order `written_paths` returns them. Each test in the module keeps what it asserts about writes, deletes and unchanged files.
- `crates/typescript_artifacts/src/lib.rs`, `tsconfig_json_is_upstreams_text_with_a_trailing_newline`: it calls the new signature with an empty `SourceDeclarations`.

Added:

- `compile.rs`, `generation_tests`: a project whose field selects a GraphQL field writes nothing.
- `compile.rs`, `generation_tests`: removing the `entrypoint` literal deletes `execution_plan.ts` and `entrypoint.ts` and nothing else.
- `typescript_artifacts`, with a `SourceDeclarations<ConstExportName>` the test builds. Each asserts with `contains` or with the position of one substring before another in the printed text:
  - an empty project prints `iso.ts` with no import and no overload, and prints `tsconfig.json`;
  - the overload of `field User.bestFriendId` is before the overload of `field User.bestFriend`, and `entity UserProfile` is before `entity User`;
  - a source file at `src/pages/Home.tsx` with the artifact folder `src/__isograph` is imported from `../pages/Home` in `iso.ts` and from `../../../pages/Home` in `param_type.ts`;
  - the four combinations of `target` and `directive_set` print the four return types in `iso.ts`, the four `kind` strings in `execution_plan.ts`, and `[0]` in `output_type.ts` exactly for the two disposable ones;
  - a field without braces has `readonly data: null`, and a field with empty braces has `readonly data: Record<PropertyKey, never>`;
  - an entity that no `to` clause names is not imported in `iso.ts`;
  - a plan with no selection does not import `SelectionName`;
  - a field whose parent entity has no `entity` literal is `EntityNotDeclared`.

The whole of the output is checked by step 6, which typechecks and runs the demo on generated files.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

`demos/pet-demo/src/__isograph/iso.ts` is committed and is not regenerated by any check, so the pet demo's typecheck in CI is unaffected until step 7 deletes the demo.

As a PR this step is one commit: `Generate iso.ts, param and output types, execution plans and entrypoints`.
