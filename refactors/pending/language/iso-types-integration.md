# Iso types integration

Isograph checks every type and value in an iso literal with the iso type system of [iso-types.md](iso-types.md) ([iso-types-examples.md](iso-types-examples.md), [iso-types-algorithms.md](iso-types-algorithms.md), PRs #1203 to #1207), generates TypeScript from the iso types, and the presidents demo uses the built-in types. This doc holds the design questions, the small PRs at the bottom of the stack, the parser of the iso syntax (#1204), and the PRs on #1207 that bring the iso types into the compiler, the artifacts, the plugins, the LSP and the demo.

The stack, bottom first:

- The extracted PRs E1 to E5, each a change that reviewers can approve on its own.
- #1203: the iso type crates with unimplemented bodies and failing tests.
- #1204: `isograph_parser` parses the iso syntax, and its `written` module converts the parse to the written forms of `iso_types`.
- #1205 to #1207: `iso_types` and `iso_types_typescript`, as iso-types.md describes them.
- PRs 1 to 12 below.

The integration PRs are too large for one doc that leaves no decision to the implementer. After the open questions of the restructure are answered, PRs 1 to 12 split into three docs, one per area, each written out to the level of `refactors/` (every snippet, every caller):

- `iso-types-integration-compiler.md`: PRs 1 to 3 and the compiler parts of PRs 5 to 10.
- `iso-types-integration-typescript.md`: PR 4, the artifact, runtime and plugin parts of PRs 5 to 10, and PRs 11 and 12.
- `iso-types-integration-lsp.md`: the LSP parts of PRs 5 to 10.

The parser has no such doc. #1204 below is written out in full.

The decisions of the iso type stack that this doc takes as settled, in addition to iso-types.md:

- Every struct and every generic enum carries a required brand, `readonly [nominal]: ['Name', ...typeArgs]`. A non-generic enum has no brand: `{ readonly kind: 'Size.Compact' }`.
- A wrapper whose payload is written `String`, `Number` or `Boolean` is a branded primitive: `type Cursor = string & { readonly [nominal]: ['Cursor'] }`, and its runtime value is the raw string. Another wrapper is `{ kind, value } & brand`. A record is `{ kind, ...keys } & brand`, and a record key named `kind` is an error.
- A value of a branded type that a user writes in TypeScript is built with `make<T>(value)`, which `libs/isograph-runtime` exports with the type-only `nominal` symbol. Generated artifacts never call `make` (question 10).
- Two fields with one name on one entity are allowed when their parents cannot match one record type. Every selection resolves at compile time to exactly one field declaration. Type arguments are erased at run time, and nothing in the plan or the runtime branches on them. The only consequence for Isograph is that `(entity, name)` no longer names one declaration.
- Each iso literal holds exactly one declaration.

## What the user writes and sees

```text
// iso literals after the stack
iso(`struct Cursor(String)`)
iso(`struct Page<T> { items: Array<T>, next: Option<Cursor> }`)
iso(`enum Neighbor { Predecessor, Successor }`)
export const Clock = iso(`entity Clock`)<number>();

field Root.president(number: Number) to President
field<T> Page<T>.first to Option<T>
field Root.printId<T>(id: Id<T>)
field Root.GalleryPage(number: Number) {
  president(number) { Card }
  previous: neighbor(number, Neighbor.Predecessor) { number }
}
entrypoint Root.GalleryPage
```

- Every error of iso-types-examples.md is a diagnostic at the span of the name, type argument, type parameter, key, variant or value that has it, in the CLI and in the editor. A parse error in one item of a list leaves the other items of the list parsed.
- Hover on a type name shows its declaration. Hover on a selection shows the field it resolved to and the type of the record under it. Go to definition leads from a type name, a variant, a record key, a type parameter or a selection to its declaration, and to every declaration when the name is declared more than once. Semantic tokens color type names, type parameters, variants, keys, numbers and the keywords `entity`, `struct`, `enum` and `to`.
- `__isograph/types.ts` exports a TypeScript alias for every declared entity and for `Option`, `Result` and `Never`. A field's `parameters`, `self` and record types use them. A function builds a value of a branded type with `make`.
- `iso.ts` no longer checks literal arguments in TypeScript. The iso type check has decided before TypeScript runs.

## Design questions

Each question has the options, what each changes and breaks, and the held option. The held option is upstream's behavior unless a reason to deviate is stated. Upstream paths are in `../isograph` (commit `262ee53df`). A question that the user decided says so and keeps only the decision.

### 1. Which parser reads the types, values and declarations inside an iso literal

Decided: `isograph_parser` parses the types, values and `entity`, `struct` and `enum` declarations of an iso literal with its own grammar functions over the chunk tree, into spanned AST nodes that derive `ResolvePosition` and record semantic tokens (#1204). Its module `written` converts the AST to the written forms of `iso_types`. No other parser of the iso syntax exists, and the iso type crates have no grammar: `iso_types_tests` parses its fixtures with `isograph_parser` and the conversion.

Upstream has one parser too. The iso literal parser parses type annotations (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-874`) and values (`parse_iso_literal.rs:593-688`) itself, and the semantic tokens come from that parser (`../isograph/crates/isograph_lang_parser/src/peekable_lexer.rs:73-74`).

### 2. `<` and `>`

Decided: `<` and `>` are a fourth `BracketKind`, `Angle` (E2). `>>` lexes as two `>` tokens and closes two groups. A comma inside `<...>` is inside the group, so the chunker (`crates/isograph_parser/src/chunk.rs:33-42`) does not split `Result<A, B>` in `field Root.Pairs(r: Result<A, B>)`. A type argument list and a type parameter list are chunked levels with the recovery that every other list has. An unclosed `<` is a bracket error. Upstream lexes neither character: both are `Error` tokens (`../isograph/crates/isograph_lang_parser/src/token_kind.rs:7-89`), and upstream has no generics. Nothing else in the iso grammar uses `<` or `>`, so the bracket reading has no conflict.

### 3. One invalid declaration and the rest of the project

`validate_declarations` returns `Result<Declarations, NonEmpty<DeclarationError>>`, and `validate_fields` returns `Result<Fields<'_>, NonEmpty<FieldError>>`. One invalid `struct` anywhere means that no field, value or selection in the project can be checked, and no artifact can be generated.

AGENTS.md ("Validate on demand"): invalid input does not break anything that does not depend on the invalid part. Upstream reports a duplicate field as a diagnostic and keeps going (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`).

- Option A: keep all-or-nothing. It breaks "Validate on demand".
- Option B: both functions return the valid part with the errors. A type that names a declaration with an error gets `TypeProblem::InvalidDeclaration`, and a selection whose only fields of that name have errors gets `SelectionError::InvalidField`, so the reader learns the cause and not "no type is named".

Held: B (PR 2). A declaration that does not convert because of a parse error is open question V.

### 4. A name declared twice

Decided: the first declaration of a name wins, and each later declaration of the name gets the error. Go to definition on a use of the name returns every declaration. The rule holds for every definition in i2: an entity, a field, and an `entity`, `struct` or `enum` declaration of the iso types. Two fields of one name whose parents overlap follow it too: the first wins, and the later one gets `Redeclared`.

First is source order: the paths of the source files ordered by their text, then the start of the literal in its file, which `IsoLiteralStartIndex` gives. Both are deterministic. The order of `source_file_paths` (`crates/isograph_compiler/src/database.rs:148-164`) is not: it is a `BTreeSet<RelativePathToSourceFile>`, and a `string_key_newtype!` orders by the index that the interner assigned when the path was first interned (`relay-crates/intern/src/string_key.rs:29`), which depends on the order of discovery and of editor events. E1 orders definitions by `path.lookup()`.

Today no definition wins: `unique_definition` (`crates/isograph_compiler/src/schema.rs:68-79`) returns `Duplicated` for every definition of the name, and mental-model.md, "Sources", says "A definition never hides or replaces another definition of the same name". E1 changes both. Upstream keeps the first definition too (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`). `iso_types` validates the earlier of two declarations of one name and reports `Redeclared` on the later one (iso-types-algorithms.md step 3), which is this rule.

### 5. The memo of `Fields` cannot borrow the memo of `Declarations`

`Fields<'a>` holds `&'a Declarations`. pico stores a memo's owned result, so a memo cannot return a value that borrows another memo's result (pico.md, "Memos return owned values; borrows are plain functions").

- Option A: `Fields` owns its data and `resolve_selection` takes `&Declarations` as a parameter (PR 1).
- Option B: one memo returns both, as a struct holding `Declarations` and a `Fields` that borrows it. That struct references itself, which Rust does not allow without `unsafe` or a crate for self-referencing structs.
- Option C: do not memoize `Fields`; every caller validates every field again. Every selection check then costs a validation of the whole project.

Held: A.

### 6. The identity of a field

A `SelectableKey { entity, selectable }` (`crates/isograph_compiler/src/validation.rs:132`) names one declaration today. After the iso type stack, `field Option<Cursor>.after` and `field Option<Range>.after` are two declarations. The key names the step of a plan (`StepKey`, `crates/isograph_compiler/src/execution_plan.rs:56-60`), the artifact folder `{entity}/fields/{name}` (`crates/typescript_artifacts/src/names.rs:62-69`), the TypeScript names `{entity}__{name}__param` (`names.rs:31-56`), the `iso()` overload key `field {entity}.{name}` (`crates/typescript_artifacts/src/iso.rs:193`), the entrypoint import that the babel and swc plugins build, and go to definition.

Upstream keys a selectable by `(EntityName, SelectableName)` (`../isograph/crates/common_lang_types/src/entity_and_selectable_name.rs:6-9`). Its artifact path is `Type/field/file` (`../isograph/crates/common_lang_types/src/path_and_content.rs:31`), and the plugins compute `/__isograph/${type}/${field}/${artifactType}.ts` from the literal (`../isograph/libs/isograph-babel-plugin/compileTag.js:125`). Upstream has no case to disambiguate.

Decided: the key adds the parent as written, made canonical, and the folder and the TypeScript names spell the canonical parent arguments in a readable encoding.

- Each parent type parameter is replaced by its position, `$0`, `$1`. The overlap check guarantees that two fields of one name on one entity have different canonical parents, so the key is unique.
- A parent that is the entity applied to distinct parent type parameters (`User`, `Page<$0>`, `Array<$0>`) is general. It overlaps every other parent of that entity, so its field is the only field of that name on the entity, and its key, folder and names are unchanged.
- Every other parent is specific. Its arguments are encoded in prefix notation: each type is `$` followed by its name, then its arguments, each encoded the same way. A parent type parameter is `$` followed by its position. No brackets or commas are needed, because every type name has a known arity. Iso names cannot contain `$`, so the encoding is injective within one compile.
- A field on every type (`field<T> T.describe`) has the owner `$any`, which no entity name can be.

```text
// the folder and the param type name of each field
field Option<Cursor>.after       -> Option/fields/after$Cursor        Option__after$Cursor__param
field Option<Range>.after        -> Option/fields/after$Range         Option__after$Range__param
field<T> Result<T, T>.either     -> Result/fields/either$$0$$0        Result__either$$0$$0__param
field<T> Option<Option<T>>.flat  -> Option/fields/flat$Option$$0      Option__flat$Option$$0__param
field<T> Page<T>.contains        -> Page/fields/contains              Page__contains__param
field<T> T.describe              -> $any/fields/describe              $any__describe__param
```

`$` is checked in every place that reads these names:

- ECMAScript allows `$` at the start of and inside an identifier, and tsc 5.6.3 accepts `Option__after$Cursor__param`, `Result__either$$0$$0__param` and `$any__describe__param` as type and value names. `Identifier::try_from` (`crates/typescript_artifacts/src/identifier.rs:37-53`) accepts them, because swc's `Ident::is_valid_start` and `is_valid_continue` accept `$`.
- `$` is not a reserved character in a file name on macOS, Linux or Windows (Windows reserves `<>:"/\|?*`, NUL and the control characters).
- A relative ESM import of `./Option/fields/after$Cursor/param.ts`, `./$any/fields/describe/param.ts` and `./Result/fields/either$$0$$0/value.ts` resolves under Node 24 (`--experimental-strip-types`), Vite 5.4.21 (`vite build`, and the dev server, which serves `/src/$any/fields/describe/param.ts` with status 200), and tsc with `moduleResolution: bundler`.
- The babel plugin builds the import with `addDefault(path, specifier, { nameHint })` (`libs/isograph-babel-plugin/compileTag.js:168`); with the specifier `./__isograph/Page/entrypoints/sum$Number/entrypoint.ts` and the hint `sum$Number`, @babel/core 7.28.3 prints `import _sum$Number from "./__isograph/Page/entrypoints/sum$Number/entrypoint.ts"`. The swc plugin builds the path with `format!` (`crates/swc_isograph_plugin/src/lib.rs:317-322`) and the identifier `_{type}__{field}` (`lib.rs:361-364`), neither of which escapes or rejects `$`.

No hash and no length check is added. A generated name is limited as a field name is today: 255 bytes per path component, and 260 bytes for the whole path on Windows unless long paths are enabled. A name over the limit fails as an overlong field name fails today: `write_artifacts` (`crates/isograph_cli/src/write_artifacts.rs:88-104`) returns `WriteArtifactsError::CreateFolder` or `Write`, and the daemon logs "could not write the artifacts" and reads the artifact folder back (`crates/isograph_cli/src/daemon.rs:278-289`).

```rust
// from crates/isograph_compiler/src/validation.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{entity}.{selectable}")]
pub struct SelectableKey {
    pub entity: EntityName,
    pub selectable: SelectableName,
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after PR 9
/// Names one field declaration. Two declarations with one name on one
/// entity have parents that cannot match one record type, so their
/// canonical parents differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{entity}.{selectable}{parent}")]
pub struct SelectableKey {
    pub entity: FieldOwner,
    pub selectable: SelectableName,
    pub parent: ParentPattern,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum FieldOwner {
    #[display("{_0}")]
    Entity(EntityName),
    /// `field<T> T.describe`
    #[display("$any")]
    EveryType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum ParentPattern {
    /// `User`, `Page<T>`, `T`: the entity applied to distinct parent type
    /// parameters, or a parent type parameter alone.
    #[display("")]
    General,
    /// `Option<Cursor>`, `Result<T, T>`: the encoded arguments, `$Cursor`
    /// and `$$0$$0`.
    #[display("{_0}")]
    Specific(CanonicalTypeArguments),
}
```

`CanonicalTypeArguments` is a `string_key_newtype!` in `common_lang_types` that holds the encoded text, so `SelectableKey` stays `Copy`. The folder is `{entity}/fields/{selectable}{parent}` and each name is `{entity}__{selectable}{parent}__{suffix}`. The field `entity` keeps its name and holds `FieldOwner`, because a field on every type has no entity. A different field name is a rename, which needs the user's approval.

### 7. The `iso()` overload key of a header that has `<`

The `iso()` overload matches the text at the start of a literal after leading whitespace: `MatchesWhitespaceAndString<'field Root.president', T>` (`libs/isograph-runtime/src/isoTypes.ts:9-14`). Upstream does the same (`../isograph/crates/artifact_content/src/iso_overload_file.rs:170-194`), and orders a name before any name that is its prefix (`iso_overload_file.rs:446-467`).

Decided: the key is the header up to the field's name in its canonical spacing, `field<T> Page<T>.contains`, with the type parameter names as written. The formatter (`crates/isograph_parser/src/format.rs`) writes headers in the canonical spacing (#1204), and nothing else reports a header that is not canonical. A literal written `field<T> Page< T >.contains` matches no overload until it is formatted, as `field  Root.president` with two spaces does today and as upstream does.

### 8. Entrypoints of generic fields

`entrypoint Root.GalleryPage` names an entity and a field. The record type of an entrypoint is the entity (iso-types-algorithms.md step 5). An entrypoint of `field Page<Number>.sum` or `field Root.printId<T>(id: Id<T>)` needs a full record type and the field's own type arguments.

- Option A: an entrypoint writes a type for its record and the field's own type arguments, like a selection: `entrypoint Page<Number>.sum`, `entrypoint Root.printId<User>`. Resolution is `resolve_selection` with the record type and a `Selection` without arguments. An entrypoint without `<` keeps its artifact path `{entity}/fields/{name}/entrypoint.ts`. An entrypoint with `<` has the path `{entity}/entrypoints/{name}{arguments}/entrypoint.ts`, where `{arguments}` encodes the record type's arguments and then the field's own type arguments as question 6 does, without `$0` because an entrypoint has no type parameters: `Page/entrypoints/sum$Number`, `Root/entrypoints/printId$User`, `Option/entrypoints/after$Cursor`. The babel and swc plugins compute the same path from the literal text: from `Page<Number>.sum`, they take the entity `Page`, the field name `sum`, and every other name of the header in order, each written as `$` followed by the name. The encoding of a valid entrypoint is injective, because the entity's arity says how many of the encoded types are the record's.
- Option B: an entrypoint names only a non-generic entity and a field without own type parameters. That leaves generic fields without entrypoints.

Held: A. An entrypoint folder is named by the text of the entrypoint and not by the field's key, because the plugins see only the text: they cannot tell whether `entrypoint Page<Number>.contains` selects a field on the general parent `Page<T>` (folder `Page/fields/contains`) or on `Page<Number>`. An entrypoint of a field on every type, `entrypoint Number.describe`, has the path `Number/fields/describe/entrypoint.ts`, a folder that holds no other artifact, because the field's artifacts are in `$any/fields/describe`.

### 9. What `iso_types_typescript` returns

`iso_types_typescript` returns `String`. `typescript_artifacts` builds a TypeScript AST (`crates/typescript_artifacts/src/module.rs:94-120`), prints it with swc (`crates/typescript_artifacts/src/swc.rs:184`), and derives each import from the names the AST references (`crates/typescript_artifacts/src/imports.rs`).

- Option A: strings, and `typescript_artifacts` adds a verbatim type node. swc has no node for raw type text, the imports of the aliases and of the entity exports that a string names must be found by a second walk over the `IsoType`, and the printer no longer formats those types.
- Option B: `typescript_artifacts` converts `IsoType` to its own AST with the rules of `iso_types_typescript`. The conversion rules then exist twice.
- Option C: `iso_types_typescript` returns structured TypeScript (`TypeScriptType`, `TypeScriptDeclaration`, `JavaScriptValue<V>`), each with a `Display` that prints the text its tests assert. `typescript_artifacts` maps each variant to its own AST with an exhaustive match and takes the imports from the same tree.

Held: C (PR 4). Upstream prints TypeScript types as strings (`../isograph/crates/artifact_content/src/format_parameter_type.rs:5-66`). i2 deviates because its artifacts are an AST printed by swc.

### 10. Literal arguments in an execution plan

Decided: a plan stores each literal argument as plain data, with no `make` call. A plan step holds its arguments as data, `{ kind: 'Literal' | 'Variable' | 'Object' | 'List' }` (`libs/isograph-runtime/src/executionPlan.ts:104-114`), and the runtime substitutes the entrypoint's variables and builds the values (`executionPlan.ts:336-350`). The compiler lowers each checked value to the JavaScript shape of its type (a branded primitive to the raw primitive, a record to `{ kind, ...keys }`, a variant to `{ kind }` or `{ kind, value }`, an array to a list), as `JavaScriptValue<PlanVariable>`, and the plan prints it as the existing data kinds. `make<T>` cannot read `T` at run time, so it is the identity at run time, and data that has the value's shape is the value. The runtime is unchanged except that `null` leaves the `Literal` kind (E3). Upstream generates argument values as data too (`../isograph/libs/isograph-react/src/core/read.ts:586-599` reads them through `generateChildVariableMap`).

The value converter of #1207 (`typescript_value`, which prints `make<T>(...)`) then has no caller outside tests. In PR 4 it becomes `javascript_value`, which returns `JavaScriptValue<V>`, and its `Display` is what the tests assert. No generated file calls `make`. `make`, `Unbranded` and `nominal` stay in `libs/isograph-runtime/src/isoTypes.ts`: `make` and `Unbranded` are read by TypeScript that a user writes, such as `make<Name>(...)` in the demo's `fakeEndpoint.ts` (PR 12), and `nominal` by every generated brand. The value lines of the TypeScript section of iso-types-examples.md (`Cursor("abc") -> make<Cursor>('abc')`) describe `typescript_value` of #1207, which PR 4 replaces with data (`Cursor("abc") -> 'abc'`).

### 11. Where the TypeScript aliases live, and what a `struct` literal is

Decided: `__isograph/types.ts` exports every alias: `type Cursor = string & { ... }`, `type Option<T> = ...`, `type Root = typeof Root__entity` (importing the const from the user's file). A `struct` or `enum` literal is a statement, ``iso(`struct Cursor(String)`);``, whose overload returns `void`, and the plugins remove it. A user imports `import type { Cursor } from './__isograph/types'`. Upstream has no declared types; its scalars map to `string`, `number` or `boolean` (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:50-136`), and it generates no enum types (`parse_nested_server_schema.rs:607-619`).

An opaque entity keeps its form: `export const Clock = iso(`entity Clock`)<number>();`, and `type Clock = typeof Clock__entity`. A generic opaque entity gives a generic function type as its backing type, `export const Handle = iso(`entity Handle<T>`)<<T>() => HandleImpl<T>>();`, and `type Handle<T> = ReturnType<typeof Handle__entity<T>>`, which is the conversion of #1207.

### 12. The function of a generic field in TypeScript

The function of `field<T> Page<T>.first to Option<T>` must work for every `T`, and its output type must be `ReturnType<typeof resolver<number>>` for a `Page<Number>`. The existing output types instantiate the methods of a constant (`typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>`, `demos/presidents/src/__isograph/Root/fields/president/output_type.ts`), and a constant cannot depend on the type parameter of an alias.

- Option A: the `iso()` overload of a generic field constrains the function to a generic signature: `<F extends <T>(input: Page__first__param<T>) => ConstructedField<Option<T>>>(field: F) => F`. tsc makes an arrow function passed there generic. The output type is `ReturnType<typeof resolver<T>>`. The reader type of a selection with a selection set is a declared generic function per field declared with `to`, `declare function Page__first__read<T, TRead extends object>(constructedField: ReturnType<typeof resolver<T>>): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;`, and a reader writes `ReturnType<typeof Page__first__read<T, { readonly isSome: ... }>>`. tsc 5.6.3 accepts this, including inside a generic alias.
- Option B: the overload instantiates `T` as `unknown`. The output of `contains` on a `Page<Number>` is then the output on a `Page<unknown>`.

Held: A, for every field with `to`, generic or not, so that the artifacts have one shape. Upstream has no generics.

### 13. `null`, object literals and block strings

Today a value is a variable, a string or block string, an `i64` integer, `true`, `false`, `null`, an object `{ k: v }` or a list `[a, b]` (`crates/isograph_parser/src/arguments.rs:69-78`), as upstream's (`../isograph/crates/isograph_lang_types/src/declarations/selection_argument.rs:49-59`). In the iso grammar, a record writes its type (`Range { from: 1 }`), a list may write its type (`Array[1, 2]`), a block string is not a value (iso-types.md, open question 2), and a number is its text, checked against `Number` (`InexactInteger`, `NotFinite`).

Decided: `null` is an ordinary variable name (E3), and `true` and `false` stay lowercase booleans. The rest is the iso grammar (#1204). The integer range check leaves the parser in E5 (`ValidationError::IntegerDoesNotFitI64`), and PR 7 replaces it with the iso check. `ValidationError::LiteralArgumentName` keeps rejecting a parameter named `true` or `false` and accepts one named `null` (E3). The deviation from upstream is the iso type design.

The escapes of a string are the isograph lexer's (`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, `\uXXXX`, `crates/isograph_parser/src/token_kind.rs:113-133`). Each of them is also an escape of a JavaScript single-quoted string, so the text between the quotes converts unchanged, with each unescaped `'` escaped.

### 14. Directive arguments

Directives take the same value grammar today (`crates/isograph_compiler/src/directive_set.rs:91-120`). Held: they take the iso value grammar, and `DirectiveDeserializer` reads strings, numbers, booleans and lists. A constructed value deserializes as an error, because no directive takes one. The alternative, a second value grammar for directives, keeps a grammar alive only for directives.

### 15. TypeScript checks of literal arguments

Decided: literal arguments in iso syntax are checked in Rust, and the TypeScript checks are removed. `iso.ts` checks each literal argument against the parameters type today (`ArgumentMismatch`, `CheckedArguments`, `crates/typescript_artifacts/src/iso.rs:205-299`, `libs/isograph-runtime/src/isoTypes.ts:51-72`). PR 8 removes both runtime types and `push_argument_mismatches`, after PR 7 has made the Rust check report every case they reported. Upstream checks arguments in Rust (`../isograph/crates/isograph_schema/src/validate_argument_types.rs:143`, `value_satisfies_type`).

### 16. Plugin-provided entities

mental-model.md: "Until the plugin interface exists, no plugin provides an entity or a selectable, and iso literals are the only definitions." `crates/graphql_schema_parser` has no dependent.

Held: the declarations and fields that the compiler hands to `iso_types` come from iso literals, through `source_iso_literal_items` (`crates/isograph_compiler/src/schema.rs:335-356`). The memos `iso_declarations` and `iso_fields` are the single place that would iterate sources when the source trait exists. This integration does not design that trait.

### 17. mental-model.md and the invariants

mental-model.md says that a type in iso is an entity name with no list or non-null wrapper, that a nullable type is an entity backed by `number | null`, that TypeScript checks a literal argument against the backing type, and that a selectable is identified by `(parent, name)`. The iso type system replaces all four. Held: E6 rewrites "Entity", "EntityDeclaration", "Selectable", "Arguments" and the examples of mental-model.md before any code.

"The framework is dumb" holds. The runtime and the generated code still know nothing about the values that fields return: a `to Option<T>` field's function returns what it wants, and `constructRecord` receives whatever the function passes, untouched. The compiler knows the shape of argument literals, which the framework itself writes into plans. "No network protocol" is untouched. "Generated artifacts are plain object literals and types" holds by question 10.

### 18. Demos

Decided: `demos/presidents` is the only demo. `entity String` becomes an error (`ReservedName`) in PR 5, so PR 5 deletes it. `entity Int` stays valid as an opaque entity until PR 11 replaces it with `Number`. PR 11 makes the required changes, and PR 12, which reviewers can approve on its own, shows the new features: `struct Name(String)` in place of `entity Name`, and `field Root.neighbor(number: Number, side: Neighbor) to President` with `enum Neighbor { Predecessor, Successor }` in place of `Root.predecessor` and `Root.successor`, so that a plan carries an enum literal.

### 19. `IsographSemanticToken::BooleanOrNull`

Decided: the token is renamed `Boolean` (E4), directly after E3 makes `null` a variable, from which point the token covers `true` and `false` only.

## Open questions of the restructure

These questions come from moving the whole iso grammar into #1204 and from the rulings above. Each has a held option in the section named.

- R. What a reader outside the parser does with syntax that #1204 parses and no PR checks yet (#1204, "Open question R"). Held: `ValidationError::UnsupportedIsoSyntax`.
- V. A `struct` or `enum` whose text has a parse error does not convert, so it is not passed to `validate_declarations`. Option A: a type that names it gets `UnknownName`. Option B: `validate_declarations` takes the names of the declarations that did not convert as a second parameter, `invalid_names: &[EntityName]`, and a type that names one gets `TypeProblem::InvalidDeclaration`, as for a declaration with a validation error (question 3). Held: B, because A reports a name that the user declared as unknown. B changes the signature of `validate_declarations` in #1205 (with PR 2).
- T. A name in a type that refers to a type parameter of the same literal is colored `Type(Reference)`. Option A: the parser records `Type(Reference)` for every name in a type, because it does not resolve names (AGENTS.md, "Validate on demand"). Option B: the parser records `TypeParameter(Reference)` for a name that a type parameter list in scope in the same literal declares, which is name resolution in the parser. Option C: the LSP's semantic tokens handler recolors type parameter references from the compiler's resolution, which needs a second source of semantic tokens. Held: A.
- W. `written` returns `None` for a node with any parse error under it, including a slot that parsed with leftover `extra`. The alternative converts the parsed item and ignores the leftover, so that `Option<Number String>` checks as `Option<Number>`. Held: `None`, because the alternative checks text that the user did not write.
- P. The 111 parser tests and the new parser tests (trailing commas, per-slot recovery, `ResolvePosition`, semantic tokens, formatting) are unit tests of `isograph_parser` that land in #1204, not failing tests in #1203: they read nodes, `Expectation` variants and semantic tokens that #1204 adds, so in #1203 they do not compile. #1203 keeps the failing tests of the iso type crates.
- B. `EntityDeclaration` holds its payload as `body: Option<WithSpan<EntityBody>>`, `None` for `entity`, in place of the previous plan's `EntityDeclarationBody` with an `Opaque` variant: the `ResolvePosition` derive supports only enum variants with one unnamed field (`crates/resolve_position_macros/src/resolve_position_macro.rs:363-373`). The alternative is a prefactor that teaches the derive unit variants.
- O. First-wins needs an order of sources, and mental-model.md says "The set has no order" (E1). E1 changes the model to an order by path text, then position, which is the order the ruling names.
- F. The rebuild folds PRs 1 to 4 into #1205 to #1207. iso-types.md then describes the folded API (`Fields` without a borrow, `ValidatedDeclarations` and `ValidatedFields`, `Redeclared` on later declarations only, the parent key, structured TypeScript and `javascript_value`), and the value lines of the TypeScript section of iso-types-examples.md print data. This doc still describes PRs 1 to 4 on #1207, and iso-types.md the API of #1205 to #1207 before them.

## Extracted PRs

Each extracted PR is one commit that reviewers can approve without the rest of the stack. They are at the bottom of the stack, in this order, below #1203:

1. E1: the first definition of a name wins.
2. E2: `<` and `>` are a bracket kind.
3. E3: `null` is an ordinary variable name.
4. E4: `IsographSemanticToken::BooleanOrNull` is `Boolean`.
5. E5: an integer value holds its text, and its range check moves from the parser to validation.
6. E6: mental-model.md describes the iso types.

Two candidates stay inside the PR that needs them. `TypeParameterName` and `VariantName` in `common_lang_types` have no reader before #1204, and "We do not have anything we do not use" rules out a PR that adds them alone, so #1204 adds them. Removing `ArgumentMismatch` and `CheckedArguments` would leave literal arguments unchecked until the iso value check exists, so it is PR 8, directly above PR 7, which adds that check.

### E1: the first definition of a name wins

The user writes `iso(`entity Owner`)` in `src/a.ts` and again in `src/b.ts`, and sees "Entity `Owner` is defined more than once." on the one in `src/b.ts` only. Every use of `Owner` refers to the one in `src/a.ts`; go to definition on a use lists both.

mental-model.md, "Sources", today: "The set has no order. It is not a stack, and no source in it takes precedence over another. Lookup asks each source in the set, and the rule above applies within the set: a name that two sources define is defined more than once, which is an error. A definition never hides or replaces another definition of the same name." After E1: the definitions of a name are in source order (the paths of the source files ordered by their text, then the position in the file). The first definition is the definition of the name. Each later definition is an error at that definition, and go to definition on a use of the name lists every definition. The paragraph at line 49 changes the same way: a name is not defined, defined once, or defined more than once, and a name defined more than once has a first definition.

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionsError {
    Undefined,
    Duplicated,
}

pub(crate) fn unique_definition<T>(
    mut definitions: impl Iterator<Item = T>,
) -> Result<T, DefinitionsError>;

pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<Entity, DefinitionsError>;

pub(crate) fn selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> Result<Selectable, DefinitionsError>;
```

```rust
// from crates/isograph_compiler/src/schema.rs, after E1
/// Every definition of one name, in source order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Definitions<T> {
    pub first: T,
    pub later: Vec<T>,
}

impl<T> Definitions<T> {
    /// `None` when the name has no definition.
    pub(crate) fn of(definitions: impl IntoIterator<Item = T>) -> Option<Self>;
    pub fn iter(&self) -> impl Iterator<Item = &T>;
}

pub(crate) fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<Definitions<Entity>>;

pub(crate) fn selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> Option<Definitions<Selectable>>;
```

`DefinitionsError` and `unique_definition` are removed. `entity_named` and `selectable_named` keep their signatures and return the first definition, or the `UnknownEntityError` or `UnknownSelectableError` diagnostic when there is none. `duplicate_entity_error` and the duplicate check of `selectable_declaration_errors` (`crates/isograph_compiler/src/validation.rs:204-245`) report `DuplicateDefinition` on a declaration whose `DefinitionLocation` is in `later`, and on no other. Each other match on `DefinitionsError` (`validation.rs:326`, `:342`, `:353`, `:426`, `:443`, `crates/isograph_compiler/src/field_declaration.rs:71`) reads the first definition where it read `Ok`, and has no `Duplicated` arm.

Source order is the order of `source_iso_literal_items`, which walks `source_file_paths` and, in each file, the literals in the order of `extract_iso_literals`. `source_file_paths` orders by the text of each path:

```rust
// from crates/isograph_compiler/src/database.rs
pub fn source_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<RelativePathToSourceFile>;
```

```rust
// from crates/isograph_compiler/src/database.rs, after E1
/// Ordered by the text of each path, without duplicates.
pub fn source_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<RelativePathToSourceFile>;
```

The body collects into the `BTreeSet` as today, then into a `Vec` sorted by `path.lookup()`. The other callers (`crates/isograph_cli/src/compile.rs:129`, `crates/isograph_lsp/src/references.rs:62`) only iterate the result.

LSP. `EntityOrSelectable::definition` (`crates/isograph_lsp/src/entity_or_selectable.rs:17`) becomes `definitions(&self, db, client) -> Vec<DefinitionLocation>`, which returns the locations of `entity_definitions` or `selectable_definitions` of the name in source order. `definition_at_lsp_position` returns `Vec<DefinitionLocation>`, and `crates/isograph_cli/src/adapter.rs:69-72` answers `GotoDefinitionResponse::Array` with one location per definition. Hover shows the first definition. Upstream returns one location (`../isograph/crates/isograph_lsp/src/goto_definition.rs:211-213`) because its first definition is the only one it keeps.

The tests `a_duplicated_entity_is_an_error_on_every_definition` and `a_duplicated_field_is_an_error_on_every_definition` (`crates/isograph_lsp/src/file_diagnostics.rs:645`, `:672`) become tests that the error is on the later definition only, one of them with the later definition in a path whose text sorts first but which is inserted into the database last.

### E2: `<` and `>` are a bracket kind

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
}
```

```rust
// from crates/isograph_parser/src/non_bracket_token.rs, after E2
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
    /// `<` and `>`. `>>` is two closing brackets.
    Angle,
}
```

`IsographLangTokenKind` gains `#[token("<")] LessThan` and `#[token(">")] GreaterThan`, which `SplitToken::from` maps to `BracketToken::Open(BracketKind::Angle)` and `BracketToken::Close(BracketKind::Angle)`. `BracketKind::opening` and `closing` return `"'<'"` and `"'>'"`. `IsographSemanticToken` gains `AngleBracket`, which `crates/isograph_lsp/src/semantic_tokens.rs` maps as it maps `Bracket`. `list_indent` in `crates/isograph_parser/src/format.rs` returns `ListIndent::Neither` for an angle bracket, so an angle group does not indent. No grammar function consumes an angle group yet, so `field Root.x<T>` reports the existing "Expected ..." error at the group, where today `<` is an `Error` token. Upstream has no angle brackets (question 2).

### E3: `null` is an ordinary variable name

```rust
// from crates/isograph_parser/src/arguments.rs
enum IdentifierValue {
    Boolean(Boolean),
    Null,
    Variable,
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after E3
enum IdentifierValue {
    Boolean(Boolean),
    Variable,
}
```

`NonConstantValue::Null`, `NullValue`, `NullValuePath`, `IsographResolutionNode::NullValue`, `ArgumentValue::Null` (`crates/isograph_compiler/src/field_declaration.rs`) and the `null` of the runtime's `Literal` value (`libs/isograph-runtime/src/executionPlan.ts:104-114`) are removed. `LiteralArgumentName` (`crates/isograph_compiler/src/validation.rs:46`, `:309`) rejects `true` and `false` and accepts `null`, and its message is "Naming variables `true` or `false` is not allowed." `DirectiveDeserializer` (`crates/isograph_compiler/src/directive_set.rs:163`) loses its `visit_none` arm. `Expectation::Value` reads "a value, like foo, 42, \"bar\", true, false, or an object literal".

### E4: `IsographSemanticToken::BooleanOrNull` is `Boolean`

A rename, with no other change: `crates/isograph_parser/src/semantic_token.rs`, `arguments.rs`, and the LSP mapping in `crates/isograph_lsp/src/semantic_tokens.rs`.

### E5: an integer value holds its text

The parser records the text of an integer, and validation, which answers whether the value fits the plan's integer, reports the range error.

```rust
// from crates/isograph_parser/src/arguments.rs
pub struct IntegerValue(pub i64);
```

```rust
// from crates/isograph_parser/src/arguments.rs, after E5
/// The text of an integer with its sign, `-0`, `9007199254740993`.
pub struct IntegerValue(pub common_lang_types::NumberLiteralText);
```

`common_lang_types` gains `NumberLiteralText` (`string_key_newtype!`). `AstError::IntegerDoesNotFitI64` is removed, and `ValidationError` gains `IntegerDoesNotFitI64` with the same message, reported at the integer by the literal walk of `crates/isograph_compiler/src/validation.rs:520-540`. `ArgumentValue::Integer` holds `NumberLiteralText`, and `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:204`) prints the text as a number literal, with `-0` as unary minus applied to `0`. `DirectiveDeserializer` parses the text with `i64::from_str` and returns a deserialization error when it does not fit. PR 7 replaces `ValidationError::IntegerDoesNotFitI64` with the iso check (`InexactInteger`).

### E6: mental-model.md describes the iso types

A doc change that ships without review. It describes `entity`, `struct` and `enum` declarations, a selectable whose parent and target are iso types, arguments as iso values checked by Isograph, and the identity of question 6. It rewrites "Entity", "EntityDeclaration", "Selectable", "Arguments" and the examples (question 17).

## #1203 and #1204

### #1203: the iso type crates and their failing tests

#1203 adds `crates/iso_types`, `crates/iso_types_typescript` and `crates/iso_types_tests` as iso-types.md describes them, with unimplemented bodies and failing tests. None of them has a grammar. `isograph_parser` depends on `iso_types` and gains the module `written`, whose three public functions have unimplemented bodies until #1204:

```rust
// from crates/isograph_parser/src/written.rs
/// `None` when the declaration or a node under it has a parse error.
pub fn written_entity_declaration(
    declaration: &EntityDeclaration,
) -> Option<iso_types::EntityDeclaration>;

/// `None` when the header or a node under it has a parse error. The
/// directives, the description and the selection set are not read.
pub fn written_field_declaration(
    declaration: &SelectableDeclaration,
) -> Option<iso_types::FieldDeclaration>;

/// `None` when the selection's name, type arguments or arguments have a
/// parse error. The alias, the directives and the selection set are not
/// read.
pub fn written_selection(selection: &Selection) -> Option<iso_types::Selection>;
```

The three functions take nodes that exist before #1204, so #1203 compiles. Callers: the helpers of `iso_types_tests`; `iso_declarations` (PR 5), `field_selection_checks` (PR 5) and `iso_fields` (PR 5, with parents from PR 9).

`iso_types_tests` depends on `isograph_parser` and parses every fixture as source text through `parse_iso_literal` and the `written` functions. A type or a value is parsed in the place where an iso literal writes one:

```rust
// from crates/iso_types_tests/src/tests/mod.rs
/// The item of `literal`, which parses without an error.
fn item(literal: &str) -> IsoLiteralItem;

/// Each non-empty line of `source` is one literal, and the declaration at
/// index `i` is the literal on the `i`-th non-empty line.
fn compile(source: &str) -> Result<Declarations, NonEmpty<DeclarationError>>;

fn compiled(source: &str) -> Declarations;

/// The type of the parameter in `field Root.t(x: {type_})`.
fn written(type_: &str) -> WrittenType;

/// `written(type_)` with its arguments as a `WrittenValueType`.
fn value_type(type_: &str) -> WrittenValueType;

/// The argument of the selection in `field Root.t { t({value}) }`.
fn value(value: &str) -> Value;

/// `field("field<T> Page<T>.contains(item: T)")`
fn field(literal: &str) -> FieldDeclaration;

/// The selection in `field Root.t { {selection} }`.
fn selection(selection: &str) -> Selection;
```

`CompileError` is removed, because no fixture has a parse error: the parse errors are the tests of #1204. Each helper reads the fixture with `expect`, whose message names the invariant that the test's fixtures parse. A fixture that declares several types writes one declaration per line, and each line is its own literal.

### #1204: `isograph_parser` parses the iso syntax

The user writes every literal of iso-types-examples.md, and `parse_iso_literal` returns its AST, every parse error, and its semantic tokens. A malformed item of a list is an `Err` slot, and the other items of the list parse. `written` converts the AST to the written forms of `iso_types`. The parser resolves no name and checks no arity: `Option`, `Page<Number, String>` and `Foo<Bar>` all parse.

#### Lists

One rule covers every list: the chunker (`crates/isograph_parser/src/chunk.rs:33-51`) splits the interior of a group into chunks at each separator. A separator is a comma, one or more line breaks, or a comma together with line breaks. A trailing separator at the end of the group is allowed, and a comma with no item before it is `CommaWithoutItem`. With `<` and `>` as the `Angle` bracket kind (E2), the rule covers type arguments and type parameters, the variants of an enum, the keys of a record declaration, the entries of a record value, the items of a list value, the arguments of a selection and of a directive, the parameters of a field, and the selections of a selection set. Each of these lists has a test that accepts a trailing comma.

A type argument list and a type parameter list have at least one item. Every other list may be empty.

#### Grammar

```text
// from crates/isograph_parser/src, the grammar of an iso literal after #1204
literal         = entity | struct | enum | field | entrypoint ;
entity          = "entity" , name , [ type-parameters ] , directives ;
struct          = "struct" , name , [ type-parameters ] , ( wrapped-type | record-keys ) , directives ;
enum            = "enum" , name , [ type-parameters ] , "{" , list( variant ) , "}" , directives ;
field           = "field" , [ type-parameters ] , type , "." , name , [ type-parameters ] ,
                  [ "(" , list( parameter ) , ")" ] , [ "to" , type ] , directives ,
                  [ description ] , [ selection-set ] ;
entrypoint      = "entrypoint" , type , "." , name , [ type-arguments ] , directives ;
type-parameters = "<" , list1( name ) , ">" ;
type-arguments  = "<" , list1( type ) , ">" ;
type            = name , [ type-arguments ] ;
wrapped-type    = "(" , type , ")" ;
record-keys     = "{" , list( name , ":" , type ) , "}" ;
variant         = name , [ wrapped-type ] ;
parameter       = name , ":" , type ;
selection-set   = "{" , list( selection ) , "}" ;
selection       = [ name , ":" ] , name , [ type-arguments ] , [ "(" , list( value ) , ")" ] ,
                  directives , [ selection-set ] ;
value           = name | string | integer | float
                | [ value-type ] , "[" , list( value ) , "]"
                | value-type , "(" , value , ")"
                | value-type , "{" , list( name , ":" , value ) , "}"
                | value-type , "." , name , [ "(" , value , ")" ] ;
value-type      = name , [ type-arguments ] ;
list( x )       = [ x , { separator , x } , [ separator ] ] ;
list1( x )      = x , { separator , x } , [ separator ] ;
```

- Each literal holds exactly one declaration. Content after it is `Expected the end of the declaration` at the first item after it, and is the slot's `extra`.
- Keywords are contextual: `entity entity` is an opaque entity named `entity`.
- A name as a value is a variable, except `true` and `false`, which are booleans. `null` is a variable (E3).
- A name followed directly by an angle group, a parenthesis group, a brace group, a square bracket group or a period starts a constructed value or a typed list. After a value type with type arguments, the value continues with `(`, `{`, `[` or `.`; otherwise the error is `Expected '(', '{', '[' or '.' after the type of a value`. A brace group alone is not a value: a record writes its type.
- A wrapped type and a wrapped value hold one item. An empty group is `Expected a type` or `Expected a value`, found nothing more. Each chunk after the first is `Expected ')'` at its first item and is kept in `extra`.
- A block string is not a value (iso-types.md, open question 2). A string keeps its text between the quotes, with the escapes of the isograph lexer (question 13).
- A number keeps its text with its sign. A number token that the lexer rejects (`01`, `1a`, `1.`, `.5`) and a character outside the iso syntax (`-` apart from its number, `$`) are `Expected a value` at that token.

#### AST

The new and changed nodes. Each derives `Clone, Debug, PartialEq, Eq, ResolvePosition` with `resolved_node = IsographResolutionNode<'a>`, and each `*Path` alias is `PositionResolutionPath<&'a Node, Parent>`, the pattern of `SelectionSet`. A name wrapper also derives `Copy`.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub struct EntityDeclaration {
    pub name: WithSpan<EntityNameWrapper>,
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

pub struct EntrypointDeclaration {
    pub parent_type: WithSpan<EntityNameWrapper>,
    pub name: WithSpan<SelectableNameWrapper>,
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

pub struct SelectableDeclaration {
    pub parent_type: WithSpan<EntityNameWrapper>,
    pub name: WithSpan<SelectableNameWrapper>,
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    pub target_type: Option<WithSpan<EntityNameWrapper>>,
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    pub description: Option<WithSpan<Description>>,
    pub selection_set: Option<WithSpan<SelectionSet>>,
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after #1204
#[resolve_position(parent_type = IsoLiteralParsePath<'a>)]
pub struct EntityDeclaration {
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub type_parameters: Option<WithSpan<TypeParameterList>>,
    /// `None` for `entity`, which has no payload.
    #[resolve_field]
    pub body: Option<WithSpan<EntityBody>>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

/// The payload of a `struct` and the variants of an `enum`. The keyword
/// decides which grammar reads the group.
#[resolve_position(parent_type = EntityDeclarationPath<'a>)]
pub enum EntityBody {
    /// `(String)` after `struct Cursor`
    Wrapper(#[parent_variant(Struct)] WrappedType),
    /// `{ from: Number, to: Number }` after `struct Range`
    Record(RecordDeclaration),
    /// `{ Compact, Full }` after `enum Size`
    Enum(VariantList),
}

#[resolve_position(parent_type = IsoLiteralParsePath<'a>)]
pub struct EntrypointDeclaration {
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub parent_type: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub name: WithSpan<SelectableNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub type_arguments: Option<WithSpan<TypeArgumentList>>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

#[resolve_position(parent_type = IsoLiteralParsePath<'a>)]
pub struct SelectableDeclaration {
    /// After `field`.
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub parent_type_parameters: Option<WithSpan<TypeParameterList>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub parent_type: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub name: WithSpan<SelectableNameWrapper>,
    /// After the name.
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub type_parameters: Option<WithSpan<TypeParameterList>>,
    #[resolve_field]
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub target_type: Option<WithSpan<TypeAnnotation>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    pub description: Option<WithSpan<Description>>,
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub selection_set: Option<WithSpan<SelectionSet>>,
}
```

The variants of `EntityBody` pass `EntityDeclarationPath` to their payloads: `WrappedType` wraps it in `WrappedTypeParent::Struct`, and `RecordDeclaration` and `VariantList` take it as their parent.

```rust
// from crates/isograph_parser/src/types.rs, new in #1204
/// `Page<Number>`: a name and, when written, its type arguments. The name
/// of a type parameter is an `EntityNameWrapper` too, because the parser
/// does not resolve names.
#[resolve_position(parent_type = TypeAnnotationParent<'a>)]
pub struct TypeAnnotation {
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub arguments: Option<WithSpan<TypeArgumentList>>,
}

/// `<Number, String>`
#[resolve_position(parent_type = TypeArgumentListParent<'a>)]
pub struct TypeArgumentList(
    #[resolve_field]
    pub NonEmpty<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `<T, E>`
#[resolve_position(parent_type = TypeParameterListParent<'a>)]
pub struct TypeParameterList(
    #[resolve_field]
    pub NonEmpty<
        WithSpan<Result<Slot<TypeParameterNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>,
    >,
);

#[resolve_position(parent_type = TypeParameterSlotPath<'a>)]
pub struct TypeParameterNameWrapper(pub common_lang_types::TypeParameterName);

/// `(String)`
#[resolve_position(parent_type = WrappedTypeParent<'a>)]
pub struct WrappedType {
    #[resolve_field]
    pub item: WithSpan<Result<Slot<WrappedTypeItem, UnparsedChunkItems>, UnparsedChunkItems>>,
    /// The chunks after the first, `Number` in `(String, Number)`. Each is
    /// an error.
    #[resolve_field]
    #[parent_variant(WrappedTypeExtra)]
    pub extra: Vec<WithSpan<UnparsedChunkItems>>,
}

/// The type in a `WrappedType`. A slot item of its own, as `Argument` and
/// `ListLiteralValue` are, because the `ResolvePosition` derive of `Slot`
/// takes one parent per item type.
#[resolve_position(parent_type = WrappedTypeItemSlotPath<'a>)]
pub struct WrappedTypeItem(
    #[resolve_field]
    #[parent_variant(WrappedTypeItem)]
    pub WithSpan<TypeAnnotation>,
);

/// `{ from: Number, to: Number }`
#[resolve_position(parent_type = EntityDeclarationPath<'a>)]
pub struct RecordDeclaration(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<RecordKeyDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `from: Number`
#[resolve_position(parent_type = RecordKeyDeclarationSlotPath<'a>)]
pub struct RecordKeyDeclaration {
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub key: WithSpan<ValueKeyNameWrapper>,
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
}

/// `{ Compact, Between(Range) }`
#[resolve_position(parent_type = EntityDeclarationPath<'a>)]
pub struct VariantList(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<VariantDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `Between(Range)` or `All`
#[resolve_position(parent_type = VariantDeclarationSlotPath<'a>)]
pub struct VariantDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedType>>,
}

#[resolve_position(parent_type = VariantNameWrapperParent<'a>)]
pub struct VariantNameWrapper(pub common_lang_types::VariantName);
```

```rust
// from crates/isograph_parser/src/types.rs, the parents of the new nodes
#[derive(Debug, derive_more::From)]
pub enum TypeAnnotationParent<'a> {
    #[from(skip)]
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    #[from(skip)]
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
    #[from(skip)]
    VariableDeclaration(VariableDeclarationPath<'a>),
    #[from(skip)]
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    #[from(skip)]
    WrappedTypeItem(WrappedTypeItemPath<'a>),
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
}

#[derive(Debug)]
pub enum TypeArgumentListParent<'a> {
    TypeAnnotation(TypeAnnotationPath<'a>),
    ValueType(ValueTypePath<'a>),
    Selection(SelectionPath<'a>),
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum TypeParameterListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum WrappedTypeParent<'a> {
    Struct(EntityDeclarationPath<'a>),
    Variant(VariantDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum VariantNameWrapperParent<'a> {
    Declaration(VariantDeclarationPath<'a>),
    Value(VariantValuePath<'a>),
}

pub type TypeAnnotationPath<'a> = PositionResolutionPath<&'a TypeAnnotation, TypeAnnotationParent<'a>>;
pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, TypeArgumentListParent<'a>>;
pub type TypeArgumentSlotPath<'a> = PositionResolutionPath<
    &'a Slot<TypeAnnotation, UnparsedChunkItems>,
    TypeArgumentListPath<'a>,
>;
pub type TypeParameterListPath<'a> =
    PositionResolutionPath<&'a TypeParameterList, TypeParameterListParent<'a>>;
pub type TypeParameterSlotPath<'a> = PositionResolutionPath<
    &'a Slot<TypeParameterNameWrapper, UnparsedChunkItems>,
    TypeParameterListPath<'a>,
>;
pub type TypeParameterNameWrapperPath<'a> =
    PositionResolutionPath<&'a TypeParameterNameWrapper, TypeParameterSlotPath<'a>>;
pub type WrappedTypePath<'a> = PositionResolutionPath<&'a WrappedType, WrappedTypeParent<'a>>;
pub type WrappedTypeItemSlotPath<'a> =
    PositionResolutionPath<&'a Slot<WrappedTypeItem, UnparsedChunkItems>, WrappedTypePath<'a>>;
pub type WrappedTypeItemPath<'a> =
    PositionResolutionPath<&'a WrappedTypeItem, WrappedTypeItemSlotPath<'a>>;
pub type RecordDeclarationPath<'a> =
    PositionResolutionPath<&'a RecordDeclaration, EntityDeclarationPath<'a>>;
pub type RecordKeyDeclarationSlotPath<'a> = PositionResolutionPath<
    &'a Slot<RecordKeyDeclaration, UnparsedChunkItems>,
    RecordDeclarationPath<'a>,
>;
pub type RecordKeyDeclarationPath<'a> =
    PositionResolutionPath<&'a RecordKeyDeclaration, RecordKeyDeclarationSlotPath<'a>>;
pub type VariantListPath<'a> = PositionResolutionPath<&'a VariantList, EntityDeclarationPath<'a>>;
pub type VariantDeclarationSlotPath<'a> =
    PositionResolutionPath<&'a Slot<VariantDeclaration, UnparsedChunkItems>, VariantListPath<'a>>;
pub type VariantDeclarationPath<'a> =
    PositionResolutionPath<&'a VariantDeclaration, VariantDeclarationSlotPath<'a>>;
pub type VariantNameWrapperPath<'a> =
    PositionResolutionPath<&'a VariantNameWrapper, VariantNameWrapperParent<'a>>;
```

The derive of `Slot` (`crates/isograph_parser/src/chunk.rs:185-196`) gains the pairs `(<TypeAnnotation, UnparsedChunkItems>, TypeArgumentListPath<'a>)`, `(<TypeParameterNameWrapper, UnparsedChunkItems>, TypeParameterListPath<'a>)`, `(<WrappedTypeItem, UnparsedChunkItems>, WrappedTypePath<'a>)`, `(<RecordKeyDeclaration, UnparsedChunkItems>, RecordDeclarationPath<'a>)`, `(<VariantDeclaration, UnparsedChunkItems>, VariantListPath<'a>)` and `(<PayloadValue, UnparsedChunkItems>, WrappedValuePath<'a>)`, and its `ListLiteralValue` pair takes `ListItemsPath<'a>` in place of `ListLiteralPath<'a>`. `UnparsedChunkItemsParent` gains a variant for each new list path and slot path, and `WrappedTypeExtra(WrappedTypePath<'a>)` and `WrappedValueExtra(WrappedValuePath<'a>)` for the chunks after the first of a wrapped group. `IsographResolutionNode` gains a variant for each new path, with `#[from]` on each slot path, as today.

```rust
// from crates/isograph_parser/src/arguments.rs, after E5
pub enum NonConstantValue {
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Boolean(BooleanValue),
    Object(ObjectLiteral),
    List(ListLiteral),
}

pub struct ListLiteral(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
);
```

```rust
// from crates/isograph_parser/src/arguments.rs, after #1204
#[resolve_position(parent_type = NonConstantValueParent<'a>)]
pub enum NonConstantValue {
    Variable(#[parent_variant(Usage)] VariableNameWrapper),
    String(StringLiteralValueWrapper),
    Integer(IntegerValue),
    Float(FloatValue),
    Boolean(BooleanValue),
    /// `Array<Number>[1, 2]`, `Array[1, 2]` or `[1, 2]`
    List(ListLiteral),
    /// `Cursor("a")` or `Range { from: 1 }`
    Entity(EntityValue),
    /// `Size.Compact` or `Option.Some(5)`
    Variant(VariantValue),
}

/// The text of a float with its sign, `1.5`, `-1e10`.
#[resolve_position(parent_type = NonConstantValueParent<'a>)]
pub struct FloatValue(pub common_lang_types::NumberLiteralText);

/// The type that a list or a constructed value writes before its payload.
#[resolve_position(parent_type = ValueTypeParent<'a>)]
pub struct ValueType {
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub arguments: Option<WithSpan<TypeArgumentList>>,
}

#[resolve_position(parent_type = NonConstantValueParent<'a>)]
pub struct ListLiteral {
    #[resolve_field]
    #[parent_variant(List)]
    pub type_: Option<WithSpan<ValueType>>,
    #[resolve_field]
    pub items: WithSpan<ListItems>,
}

#[resolve_position(parent_type = ListLiteralPath<'a>)]
pub struct ListItems(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[resolve_position(parent_type = NonConstantValueParent<'a>)]
pub struct EntityValue {
    #[resolve_field]
    #[parent_variant(Entity)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    pub payload: WithSpan<ConstructorPayload>,
}

#[resolve_position(parent_type = EntityValuePath<'a>)]
pub enum ConstructorPayload {
    /// `("a")`
    Wrapped(#[parent_variant(Entity)] WrappedValue),
    /// `{ from: 1 }`, in source order.
    Record(ObjectLiteral),
}

/// `("a")` or `(5)`
#[resolve_position(parent_type = WrappedValueParent<'a>)]
pub struct WrappedValue {
    #[resolve_field]
    pub item: WithSpan<Result<Slot<PayloadValue, UnparsedChunkItems>, UnparsedChunkItems>>,
    /// The chunks after the first, `2` in `(1, 2)`. Each is an error.
    #[resolve_field]
    #[parent_variant(WrappedValueExtra)]
    pub extra: Vec<WithSpan<UnparsedChunkItems>>,
}

#[resolve_position(parent_type = PayloadValueSlotPath<'a>)]
pub struct PayloadValue(
    #[resolve_field]
    #[parent_variant(Payload)]
    pub WithSpan<NonConstantValue>,
);

#[resolve_position(parent_type = NonConstantValueParent<'a>)]
pub struct VariantValue {
    #[resolve_field]
    #[parent_variant(Variant)]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    #[parent_variant(Value)]
    pub variant: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedValue>>,
}

#[derive(Debug)]
pub enum ValueTypeParent<'a> {
    List(ListLiteralPath<'a>),
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum WrappedValueParent<'a> {
    Entity(EntityValuePath<'a>),
    Variant(VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum NonConstantValueParent<'a> {
    Argument(Box<ArgumentPath<'a>>),
    ObjectEntry(Box<ObjectEntryPath<'a>>),
    List(Box<ListLiteralValuePath<'a>>),
    Payload(Box<PayloadValuePath<'a>>),
}
```

`ListLiteral`, `EntityValue` and `VariantValue` take `NonConstantValueParent<'a>` as their parent, as `ListLiteral` and `ObjectLiteral` do today, because the `ResolvePosition` derive of an enum passes the enum's parent to each payload. `ObjectLiteral` and `ObjectEntry` keep their names and are the record payload; `ObjectLiteral` takes `EntityValuePath<'a>` as its parent in place of `NonConstantValueParent<'a>`. `ObjectEntry` and `ListLiteralValue` are unchanged. The paths `ListLiteralPath`, `ListItemsPath`, `EntityValuePath`, `WrappedValuePath`, `PayloadValueSlotPath`, `PayloadValuePath`, `VariantValuePath`, `ValueTypePath` and `FloatValuePath` follow the pattern above.

The other changed nodes:

```rust
// from crates/isograph_parser/src/variables.rs, after #1204
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableNameWrapper>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
}

// from crates/isograph_parser/src/selections.rs, after #1204
pub struct Selection {
    #[resolve_field]
    pub reader_alias: Option<WithSpan<SelectionNameWrapper>>,
    #[resolve_field]
    pub name: WithSpan<SelectionNameWrapper>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub type_arguments: Option<WithSpan<TypeArgumentList>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub arguments: Option<WithSpan<ArgumentList>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub selection_set: Option<WithSpan<SelectionSet>>,
}

// from crates/isograph_parser/src/parse_iso_literal.rs, after #1204
#[derive(Debug)]
pub enum EntityNameWrapperParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    TypeAnnotation(TypeAnnotationPath<'a>),
    ValueType(ValueTypePath<'a>),
}

// from crates/isograph_parser/src/arguments.rs, after #1204
#[derive(Debug)]
pub enum ValueKeyNameWrapperParent<'a> {
    ObjectEntry(ObjectEntryPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
}
```

`EntityNameWrapperParent` loses `EntrypointDeclaration`, `SelectableDeclaration` and `VariableDeclaration`, because each of those holds a `TypeAnnotation`. `ValueKeyNameWrapper` takes `ValueKeyNameWrapperParent<'a>` in place of `ObjectEntryPath<'a>`. `common_lang_types` gains `TypeParameterName` and `VariantName` (`string_key_newtype!`).

#### Grammar functions

Each consumes from an `ItemCursor` and follows the shape of `consume_variable_declaration_list` and `parse_variable_declaration` (`crates/isograph_parser/src/variables.rs:41-77`).

```rust
// from crates/isograph_parser/src/types.rs
pub(crate) fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, WithSpan<AstError>>;

pub(crate) fn consume_type_argument_list(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<TypeArgumentList>>, WithSpan<AstError>>;

pub(crate) fn consume_type_parameter_list(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<TypeParameterList>>, WithSpan<AstError>>;

pub(crate) fn consume_wrapped_type(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<WrappedType>>, WithSpan<AstError>>;

// from crates/isograph_parser/src/parse_iso_literal.rs
fn parse_entity_body(
    cursor: &mut ItemCursor<'_>,
    keyword: BodyKeyword,
) -> Result<Option<WithSpan<EntityBody>>, WithSpan<AstError>>;

/// The keyword of an entity declaration.
#[derive(Copy, Clone)]
enum BodyKeyword {
    Entity,
    Struct,
    Enum,
}

fn parse_record_key_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<RecordKeyDeclaration, WithSpan<AstError>>;

fn parse_variant_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<VariantDeclaration, WithSpan<AstError>>;

// from crates/isograph_parser/src/arguments.rs
fn parse_constructed_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>>;

fn consume_wrapped_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<WrappedValue>>, WithSpan<AstError>>;
```

- `consume_type_argument_list` and `consume_type_parameter_list` return `Ok(None)` when no angle group is next, and the error `Expected a type` or `Expected a type parameter`, found nothing more, at the group's interior when the group is empty.
- `consume_wrapped_type` and `consume_wrapped_value` return `Ok(None)` when no parenthesis group is next. They parse the first chunk of the group, report `Expected ')'` at the first item of each later chunk, and keep those chunks in `extra`. An empty group is an error of the enclosing parse, `Expected a type` or `Expected a value`, found nothing more, at the group's interior.
- `parse_iso_literal_item` dispatches on `entity`, `struct`, `enum`, `entrypoint` and `field`. `parse_entity` (`parse_iso_literal.rs:265`) becomes the parse of all three declaration keywords, with `parse_entity_body`. `parse_type_dot_name` (`parse_iso_literal.rs:239`) reads a `TypeAnnotation` before the period and the type parameters or type arguments after the name. `parse_selectable_declaration` reads the type parameters after `field`. `consume_to_target` reads a `TypeAnnotation`. `parse_selection` reads type arguments after the name.
- `parse_non_constant_value` (`arguments.rs:326`) reads a float, and calls `parse_constructed_value` when an identifier is followed by an angle group, a group of another kind or a period (`ItemCursor::peek_kind_after_next`).

#### Parse errors

The error types stay `ParseError` (`Ast`, `Bracket`, `Comma`) with `WithSpan`, relative to the literal (`crates/isograph_parser/src/parse_error.rs`). `AstError` is unchanged after E5. `Expectation` gains the variants of the iso syntax:

```rust
// from crates/isograph_parser/src/parse_error.rs, after #1204
pub enum Expectation {
    Token(NonBracketTokenKind),
    Keyword(&'static str),
    Description,
    OneOf(&'static [Expectation]),
    EndOfDeclaration,
    SelectionSet,
    Selection,
    Separator(BracketKind),
    Value,
    ObjectEntry,
    VariableDeclaration,
    TypeAnnotation,
    TypeParameter,
    StructPayload,
    EnumVariants,
    VariantDeclaration,
    RecordKeyDeclaration,
    Variant,
    Constructor,
    EndOfGroup(BracketKind),
}
```

```rust
// from crates/isograph_parser/src/parse_error.rs, the new and changed
// arms of Display for Expectation
Expectation::Value => write!(
    f,
    "a value, like foo, 42, \"bar\", true, Size.Compact, Cursor(\"a\") or Array[1]"
),
Expectation::TypeAnnotation => write!(f, "a type, like 'Number' or 'Option<Cursor>'"),
Expectation::TypeParameter => write!(f, "a type parameter, like 'T'"),
Expectation::StructPayload => {
    write!(f, "a payload, like '(String)' or '{{ name: String }}'")
}
Expectation::EnumVariants => write!(f, "the variants of the enum, like '{{ Compact, Full }}'"),
Expectation::VariantDeclaration => write!(f, "a variant, like 'Compact' or 'Between(Range)'"),
Expectation::RecordKeyDeclaration => write!(f, "a record key, like 'name: String'"),
Expectation::Variant => write!(f, "a variant, like 'Compact'"),
Expectation::Constructor => {
    write!(f, "'(', '{{', '[' or '.' after the type of a value")
}
Expectation::EndOfGroup(kind) => write!(f, "{}", kind.closing()),
```

```rust
// from crates/isograph_parser/src/parse_error.rs, after #1204
pub const DECLARATION_KEYWORD: Expectation = Expectation::OneOf(&[
    Expectation::Keyword("entity"),
    Expectation::Keyword("struct"),
    Expectation::Keyword("enum"),
    Expectation::Keyword("entrypoint"),
    Expectation::Keyword("field"),
]);
```

#### Semantic tokens

The parser records `Keyword` for `struct` and `enum`, `Type(Declaration)` for a declared name, `TypeParameter` for each name in a type parameter list, `Type(Reference)` for each name in a type or a value type, `EnumMember(Declaration)` for a variant in an enum and `EnumMember(Reference)` for a variant in a value, `ObjectKey` for a record key, `Float` for a float, and `AngleBracket` (E2) for `<` and `>`. A name in a type that refers to a type parameter is recorded as `Type(Reference)`, because the parser does not resolve names.

```rust
// from crates/isograph_parser/src/semantic_token.rs, after #1204
pub enum IsographSemanticToken {
    Keyword,
    Type(DeclarationOrReference),
    /// A name in a type parameter list.
    TypeParameter,
    EnumMember(DeclarationOrReference),
    FieldName(DeclarationOrReference),
    ObjectKey,
    DirectiveName,
    Variable(DeclarationOrReference),
    Integer,
    Float,
    String,
    Boolean,
    Period,
    Colon,
    Parenthesis,
    Brace,
    Content,
    Bracket,
    AngleBracket,
    Error,
    Description,
    At,
    Comma,
}
```

`leftover_token` maps `FloatLiteral` to `Float`. `crates/isograph_lsp/src/semantic_tokens.rs:292-343` maps `TypeParameter` to the LSP type `typeParameter` with the `declaration` modifier, `EnumMember` to `enumMember` (with `declaration` for `Declaration`), and `Float` to `number`.

#### Formatter

`format_recorded` (`crates/isograph_parser/src/format.rs`) writes an angle group on one line with no space inside it: `Page<Number>`, `Result<A, B>`, `field<T> Page<T>.contains<U>`. `Formatted` gains the kinds of the open groups:

```rust
// from crates/isograph_parser/src/format.rs, after #1204
struct Formatted {
    out: String,
    indent: usize,
    previous: Previous,
    /// The groups that enclose the next token, innermost last.
    open_groups: Vec<GroupLayout>,
}

/// How a group lays out its items.
#[derive(Copy, Clone)]
enum GroupLayout {
    /// `(`, `{` and `[`: one item per line.
    Lines,
    /// `<`: every item on the line of the opening bracket.
    Inline,
}
```

`gap` returns `Gap::None` before an opening `<`, after an opening `<` and before a closing `>`, and `Gap::Space` after a comma whose innermost open group is `Inline`. After a closing `>`, the gap is the gap after a name. This is the canonical spacing of question 7.

#### Conversion

```rust
// from crates/isograph_parser/src/written.rs, after #1204
pub fn written_entity_declaration(
    declaration: &EntityDeclaration,
) -> Option<iso_types::EntityDeclaration>;
pub fn written_field_declaration(
    declaration: &SelectableDeclaration,
) -> Option<iso_types::FieldDeclaration>;
pub fn written_selection(selection: &Selection) -> Option<iso_types::Selection>;

fn written_type(annotation: &TypeAnnotation) -> Option<iso_types::WrittenType>;
fn written_value_type(value_type: &ValueType) -> Option<iso_types::WrittenValueType>;
fn written_value(value: &NonConstantValue) -> Option<iso_types::Value>;
fn written_wrapped_type(wrapped: &WrappedType) -> Option<iso_types::WrittenType>;
fn written_wrapped_value(wrapped: &WrappedValue) -> Option<iso_types::Value>;

/// The item of a slot that parsed with no leftover.
fn parsed<T>(slot: &Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>) -> Option<&T>;
```

- A node converts when it and every node under it parsed with no error: no `Err` slot, no slot with `extra`, and no `WrappedType` or `WrappedValue` with `extra`. Otherwise the result is `None`, and the parse errors are in `ParsedIsoLiteral::errors`.
- A name converts to the `String` newtype of `iso_types` from `lookup()`: `EntityName(name.item.0.lookup().to_string())`, and the same for `TypeParameterName`, `VariantName`, `RecordKey` (from `ValueKeyName`), `FieldName` (from `SelectableName` and `SelectionName`) and `VariableName`.
- `EntityBody::Wrapper` is `DeclarationBody::Payload(PayloadDeclaration::Wrapper(..))`, `Record` is `PayloadDeclaration::Record(..)` with the keys in source order, `Enum` is `DeclarationBody::Enum(..)`, and `body: None` is `DeclarationBody::Opaque`.
- `ValueType::arguments` converts to `Option<NonEmpty<WrittenType>>` and `TypeAnnotation::arguments` to `Vec<WrittenType>` (empty when not written).
- A string is `StringLiteral(text)`, the text between the quotes as written. An integer and a float are their text. `ConstructorPayload::Record` is `ConstructorPayload::Record` with the entries in source order, duplicates kept.
- `written_field_declaration` reads `parent_type_parameters`, `parent_type`, `name`, `type_parameters`, `variable_definitions` (an absent list is no parameters) and `target_type`. `written_selection` reads `name`, `type_arguments` and `arguments` (an absent list is no arguments).

#### Readers of the changed nodes outside the parser

The compiler, the LSP and `isograph_extract_typescript` read `VariableDeclaration::type_`, `SelectableDeclaration::parent_type` and `target_type`, `EntrypointDeclaration::parent_type` and `NonConstantValue` (`crates/isograph_compiler/src/field_declaration.rs:141-156`, `:276-282`, `validation.rs:247-256`, `:520-540`, `directive_set.rs:157-171`, `plan_error.rs:219-238`, `references.rs:90-94`, `schema.rs:190-235`, `:397`, `crates/isograph_lsp/src/completion.rs`, `entity_or_selectable.rs`, `crates/isograph_extract_typescript/src/lib.rs:138-170`). Before PR 5 these readers have no iso type check behind them. What each does with the syntax that #1204 adds until the PR that checks it is open question R below. Every reader of a type reads `annotation.name` where it read the `EntityNameWrapper`.

#### Tests

Every test of the parser of the previous #1204 is a unit test of `isograph_parser`, listed below with its new fixture and, for an error, the error it asserts now. A success test asserts the written form that `written` returns; an error test asserts `ParsedIsoLiteral::errors`. Each test parses one literal: a type inside `field Root.t(x: ...)`, a value inside `field Root.t { t(...) }`, a declaration as the whole literal. The helper functions of that file (`written`, `named`, `wrapper`, `record`, `enumeration`, `unit_variant`, `payload_variant`, `variable`, `integer`, `string`, `named_value_type`, `applied_value_type`, `list`, `float_value`, `entries`, `wrapped`, `record_value`, `qualified`, `unit_variant_value`, `wrapped_variant_value`, `expected`) move to the tests of `written.rs`.

In the tests of `crates/isograph_parser/src/written.rs`, each fixture inside `field Root.t(x: ...)`:

- `a_name_parses_as_a_type`
- `type_arguments_parse_in_order`
- `adjacent_closing_angle_brackets_close_nested_type_arguments`
- `spaces_around_angle_brackets_are_ignored`
- `a_trailing_comma_in_type_arguments_parses`
- `true_parses_as_a_type_name`

In the tests of `crates/isograph_parser/src/types.rs`, each fixture inside `field Root.t(x: ...)`:

- `empty_type_arguments_are_an_error`: `Array<>`: Expected a type, found nothing more, at the interior of `<>`.
- `type_arguments_without_a_separator_are_an_error`: `Result<Number String>`: Expected a comma, a line break, or '>', found identifier, at `String`, the slot's `extra`.
- `unclosed_type_arguments_are_an_error`: `Option<Number` in `field Root.t(x: Option<Number)`: `BracketError::UnmatchedOpen` at `<`, because the `)` closes the parameter list.
- `a_doubled_comma_in_type_arguments_is_an_error`: `CommaWithoutItem` at the second comma, as before.
- `an_empty_type_is_an_error`: `field Root.t(x: )`: Expected a type, found nothing more.
- `a_qualified_variant_is_not_a_type`: `Size.Compact`: Expected a comma, a line break, or ')', found period ('.'), at the period.
- `a_name_after_a_type_is_an_error`: `Number String`: Expected a comma, a line break, or ')', found identifier.

In the tests of `crates/isograph_parser/src/parse_iso_literal.rs`, each fixture as one literal:

- `an_empty_source_has_no_declarations`, renamed `an_empty_literal_is_an_error`: `""` is `AstError::EmptyLiteral`, the existing rule for an empty literal.
- `line_breaks_alone_have_no_declarations`, renamed `a_literal_of_line_breaks_is_empty`: `"\n\n"` is `AstError::EmptyLiteral`.
- `two_declarations_on_one_line_are_an_error`, renamed `two_declarations_in_one_literal_are_an_error`: `struct A(Number)`, a line break, then `struct B(Number)`: Expected the end of the declaration, found identifier, at the second `struct`.
- `a_declaration_without_the_keyword_is_an_error`: Expected the keyword `entity`, `struct`, `enum`, `entrypoint`, or `field`, found identifier.
- `a_declaration_without_a_name_is_an_error`: `entity`: Expected identifier, found nothing more.
- `an_opaque_declaration_with_a_wrapper_payload_is_an_error`: Expected the end of the declaration, found a group opened by '('.
- `an_opaque_declaration_with_a_record_payload_is_an_error`: Expected the end of the declaration, found a group opened by '{'.
- `a_struct_without_a_payload_is_an_error`: Expected a payload, found nothing more.
- `a_struct_payload_in_square_brackets_is_an_error`: Expected a payload, found a group opened by '['.
- `an_enum_without_braces_is_an_error`: Expected the variants of the enum, found nothing more.
- `variants_without_a_separator_are_an_error`: Expected a comma, a line break, or '}', found identifier, the slot's `extra`.
- `a_record_key_in_an_enum_is_an_error`: Expected a comma, a line break, or '}', found colon (':').
- `a_record_variant_declaration_is_an_error`: Expected a comma, a line break, or '}', found a group opened by '{'.
- `a_variant_declaration_payload_in_square_brackets_is_an_error`: Expected a comma, a line break, or '}', found a group opened by '['.
- `a_record_key_without_a_type_is_an_error`: `{ name }`: Expected colon, found nothing more, at the end of `name` (before: at the `}`).
- `a_record_key_with_a_colon_and_no_type_is_an_error`: Expected a type, found nothing more (before: found the `}`).
- `an_empty_payload_is_an_error`: `struct Cursor()`: Expected a type, found nothing more, at the interior of `()`.
- `a_payload_of_two_types_is_an_error`: `struct Cursor(Number, Number)`: Expected ')', found identifier, at the second `Number` (before: at the comma).
- `an_unclosed_parenthesis_is_an_error`: `BracketError::UnmatchedOpen` at `(`.
- `an_extra_closing_parenthesis_is_an_error`: `BracketError::UnmatchedClose` at the second `)`.
- `a_doubled_comma_in_a_record_declaration_is_an_error`: `CommaWithoutItem`, as before.
- `a_comma_before_the_first_record_key_is_an_error`: `CommaWithoutItem`, as before.

In the tests of `crates/isograph_parser/src/written.rs`, each fixture as one literal:

- `an_opaque_declaration_parses`
- `type_parameters_parse_in_order`
- `a_wrapper_declaration_parses`
- `a_record_declaration_parses`
- `record_keys_may_be_separated_by_line_breaks`
- `a_trailing_comma_in_a_record_declaration_parses`
- `an_empty_record_declaration_parses`
- `an_enum_declaration_parses`
- `enum_variants_may_be_separated_by_line_breaks`
- `a_trailing_comma_in_an_enum_declaration_parses`
- `enum_variants_with_payloads_parse`
- `declarations_on_separate_lines_parse_in_order`
- `an_entity_named_entity_parses`
- `an_enum_without_variants_parses`

In the tests of `crates/isograph_parser/src/written.rs`, each fixture inside `field Root.t { t(...) }`:

- `a_name_parses_as_a_variable`
- `true_and_false_parse_as_booleans_and_not_as_variables`
- `a_string_parses_as_its_characters`
- `an_empty_string_parses`
- `brackets_inside_a_string_are_not_structural`
- `an_escaped_quote_does_not_end_a_string`
- `an_integer_parses_as_written`
- `a_negative_integer_parses_as_written`
- `minus_zero_keeps_its_sign`
- `a_float_parses_as_written`
- `a_float_with_an_exponent_parses_as_written`
- `a_float_with_a_signed_exponent_parses_as_written`
- `a_float_with_a_fraction_and_an_exponent_parses_as_written`
- `a_list_with_its_type_parses_in_order`
- `a_list_without_its_type_parses`
- `an_empty_list_parses`
- `a_list_of_only_a_line_break_is_empty`
- `nested_lists_parse`
- `a_trailing_comma_in_a_list_parses`
- `list_items_may_be_separated_by_line_breaks`
- `a_comma_and_a_line_break_between_list_items_are_one_separator`
- `a_wrapper_value_parses`
- `a_wrapper_value_with_type_arguments_parses`
- `an_empty_record_value_parses`
- `a_record_value_parses_in_source_order`
- `a_record_value_with_type_arguments_parses`
- `record_value_entries_may_be_separated_by_line_breaks`
- `a_record_value_with_a_duplicate_key_parses`
- `a_qualified_unit_variant_parses`
- `spaces_inside_a_qualified_variant_are_ignored`
- `a_wrapper_variant_parses`
- `a_value_may_start_with_a_type`
- `a_value_that_leaves_its_type_arguments_out_writes_none`
- `a_list_after_its_type_name_parses_without_type_arguments`

In the tests of `crates/isograph_parser/src/arguments.rs`, each fixture inside `field Root.t { t(...) }`:

- `a_leading_zero_is_an_error`: `01`: Expected a value, found unsupported number literal (`ErrorNumberLiteralLeadingZero`).
- `a_negative_leading_zero_is_an_error`: `-01`: the same.
- `a_float_without_an_integer_part_is_an_error`: `.5`: Expected a value, found unsupported number literal (`ErrorFloatLiteralMissingZero`).
- `a_letter_after_a_number_is_an_error`: `1a`: Expected a value, found unsupported number literal (`ErrorNumberLiteralTrailingInvalid`).
- `a_period_after_a_number_is_an_error`: `1.`: the same.
- `a_minus_sign_apart_from_its_number_is_an_error`: `- 1`: Expected a value, found error, at `-`; the `1` is the slot's `extra`.
- `a_dollar_sign_is_an_error`: `$x`: Expected a value, found error, at `$`.
- `an_unterminated_string_is_an_error`: `"abc` on its own line inside `t(` and `)`: Expected a value, found unterminated string.
- `an_empty_value_is_an_error`, renamed `an_empty_argument_list_has_no_arguments`: `t()` is a selection with no arguments, which parses, and the check reports `ArgumentCount`.
- `a_second_value_is_an_error`: `t(1 2)`: Expected a comma, a line break, or ')', found integer value.
- `a_parenthesized_value_is_an_error`: `t((1))`: Expected a value, found a group opened by '('.
- `a_doubled_comma_in_a_list_is_an_error`: `CommaWithoutItem`, as before.
- `a_comma_before_the_first_list_item_is_an_error`: `CommaWithoutItem`, as before.
- `list_items_without_a_separator_are_an_error`: `[1 2]`: Expected a comma, a line break, or ']', found integer value.
- `an_unclosed_list_is_an_error`: `t([1)`: `BracketError::UnmatchedOpen` at `[`.
- `a_closing_square_bracket_without_an_opening_one_is_an_error`: `t(1])`: `BracketError::UnmatchedClose` at `]`.
- `a_list_closed_by_a_parenthesis_is_an_error`: `t([1))`: `BracketError::UnmatchedOpen` at `[`, then `BracketError::UnmatchedClose` at the last `)` (before: one error at the `)`).
- `a_record_entry_without_a_value_is_an_error`: `Range { from }`: Expected colon, found nothing more.
- `a_record_entry_with_a_colon_and_no_value_is_an_error`: `Range { from: }`: Expected a value, found nothing more.
- `an_empty_payload_value_is_an_error`: `Cursor()`: Expected a value, found nothing more.
- `a_payload_of_two_values_is_an_error`: `Cursor(1, 2)`: Expected ')', found integer value, at `2`.
- `a_type_without_a_constructor_is_an_error`: `Option<Number>`: Expected '(', '{', '[' or '.' after the type of a value, found nothing more.
- `a_variant_value_with_its_payload_in_braces_is_an_error`: `Option.Some { value: 5 }`: Expected a comma, a line break, or ')', found a group opened by '{'.
- `a_line_break_after_the_period_of_a_variant_is_an_error`: `Size.` then a line break then `Compact`: the line break is a separator, so `Size.` is Expected a variant, found nothing more, and `Compact` is a second argument, a variable.
- `a_period_without_a_variant_name_is_an_error`: `Size.`: Expected a variant, found nothing more.
- `a_second_period_after_a_variant_is_an_error`: `Size.Compact.Full`: Expected a comma, a line break, or ')', found period ('.').
- `a_variant_value_payload_in_square_brackets_is_an_error`: `Option.Some[5]`: Expected a comma, a line break, or ')', found a group opened by '['.
- `empty_type_arguments_of_a_value_are_an_error`: `Option<>.None`: Expected a type, found nothing more, at the interior of `<>`.

New tests in #1204:

- A trailing comma parses in each list: type arguments, type parameters after a declared name, after `field` and after a field's name, the variants of an enum, the keys of a record declaration, the entries of a record value, the items of a list value, the arguments of a selection and of a directive, the parameters of a field, and the selections of a selection set. The lists that exist before #1204 already have such a test where one exists; each list without one gains one.
- Per-slot recovery: in `field Root.t(a: Option<>, b: Cursor)`, the slot of `a` is `Err` and the slot of `b` parses; in `enum Size { Compact Full, Large }`, `Compact` parses with `Full` as its `extra` and `Large` parses; in `t(Size., 2)`, the first argument is `Err` and `2` parses. Each asserts the errors and the slots.
- `ResolvePosition`: a position on `Number` in `Option<Page<Number>>`, on `T` in a type parameter list, on `Compact` in `Size.Compact`, on `from` in `Range { from: 1 }` and on `Compact` in `enum Size { Compact }` resolves to the name wrapper with its parent chain.
- Semantic tokens of each declaration keyword, of a type parameter list, of a variant declaration and a variant value, of a float, and of angle brackets, with `assert_semantic_tokens`.
- The formatter writes `field<T>  Page< T >.contains( item : T )` as `field<T> Page<T>.contains(item: T)` and keeps a type argument list on one line.
- `written` returns `None` for a declaration, a field header and a selection with an `Err` slot, with a slot `extra`, and with a wrapped group `extra`.

#### Changes from the parser of the previous #1204

The previous version of the stack had `crates/iso_types_parser` in #1203 and #1204, a second lexer and grammar of the same syntax. The restructured stack has no such crate, and `isograph_parser` parses the syntax with these differences from it:

- A literal holds one declaration. Line breaks do not separate declarations, and two declarations in one literal are `Expected the end of the declaration` whatever separates them. `parse_declarations`, `parse_type` and `parse_value` do not exist: a type and a value are parsed only where a literal writes them.
- Every error is reported, not the first one: bracket errors, comma errors and one grammar error per slot, in `ParsedIsoLiteral::errors`. A malformed item of a list is an `Err` slot, and the other items parse. This answers open question 3 of the previous iso-types.md ("A parse returns its first error, with no recovery").
- `<` and `>` are brackets. An unclosed `<` is `BracketError::UnmatchedOpen` at the `<`, and the matcher's recovery applies (a closer of an enclosing kind closes that group, and the level after an unclosed group yields no items). Before, an unclosed type argument list was `Expected TypeArgumentSeparator` at the end of the input.
- Two items without a separator are the slot's `extra`, `Expected a comma, a line break, or '>'`, where before they were `Expected TypeArgumentSeparator` or `ItemSeparator`.
- A wrapped payload of two items is `Expected ')'` at the second item, where before it was `Expected EndOfGroup` at the comma. A missing value or type before a closing bracket is found as "nothing more" at the end of the chunk, where before it was found as the closing bracket.
- A line break inside a group is a separator, so a line break after the period of a variant splits the value in two items.
- The lexer is the isograph lexer. A string accepts only the escapes `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t` and `\uXXXX`; before, any character after `\` was accepted. A rejected number (`01`, `1a`, `1.`, `.5`) and an unsupported character (`-` apart from its number, `$`) are tokens that the grammar reports as `Expected a value, found ...`, where before they were the lexical errors `LeadingZero`, `TrailingCharacters`, `MissingIntegerPart` and `UnsupportedCharacter`. A block string lexes and is `Expected a value, found block string`.
- An error's span is relative to the literal, as `WithSpan`, in place of a `Range<usize>` into a source.
- An empty argument list is a selection without arguments, so `an_empty_value_is_an_error` has no counterpart.

#### Open question R: the syntax that #1204 parses and no reader checks yet

#1204 parses type arguments, type parameters, a parent with type arguments, an entrypoint with type arguments, `struct` and `enum` declarations, floats, constructed values, typed lists, and it reads a brace group only as the payload of a record value. The compiler checks each of them only from the integration PR that brings it (PRs 5, 6, 7, 9 and 10), after #1205 to #1207 exist. Between #1204 and that PR, a reader receives nodes it has no check for, and each commit must compile and pass its tests.

- Option A: each reader reports `ValidationError::UnsupportedIsoSyntax(IsoSyntax)` at the span of the syntax it does not check yet, and treats the item as it treats an item with a validation error today. `IsoSyntax` has one variant per construct; PRs 5, 6, 7, 9 and 10 each remove the variants they check, and PR 10 removes the error. The tests that pass an untyped object literal (`crates/isograph_compiler/src/plan_error.rs:311`, `field_declaration.rs:509-513`, `directive_set.rs:250`) rewrite it as a record value, which reports the error until PR 7, so they assert the error until PR 7 restores them.
- Option B: each reader lowers what it can without a check: a type reads its name and ignores its arguments, a record value lowers to today's `ArgumentValue::Object` without its type name, and a `struct` or `enum` declares an entity name as `entity` does. Today's behavior holds for every literal that parsed before #1204, and a literal that uses new syntax compiles with less checking than its syntax implies until its PR.
- Option C: #1204 parses only what #1203's tests need, and each integration PR adds the grammar of its syntax, as the previous plan had it. #1203's tests need all of the syntax, so this option is not available.

Held: A. B accepts text that later becomes an error, and A says what is not checked yet.

## The PRs

Each PR is stacked on the previous one, and PR 1 is stacked on #1207. PRs 1 to 4 change the iso type crates. PRs 5 to 10 each bring one part of the syntax, which the parser reads since #1204, into the compiler, the artifacts, the plugins and the LSP. PR 8 removes the TypeScript checks that PR 7 replaces. PRs 11 and 12 change the demo.

### PR 1: `Fields` owns its fields

```rust
// from crates/iso_types/src/fields.rs (#1206)
pub struct Fields<'a> {
    pub(crate) declarations: &'a Declarations,
    pub(crate) all: Vec<Field>,
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
}

impl Fields<'_> {
    pub fn resolve_selection(
        &self,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection, NonEmpty<SelectionError>>;
}
```

```rust
// from crates/iso_types/src/fields.rs, after PR 1
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields {
    pub(crate) all: Vec<Field>,
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
}

impl Fields {
    pub fn resolve_selection(
        &self,
        declarations: &Declarations,
        scope: &Scope,
        record: &IsoType,
        selection: &Selection,
    ) -> Result<ResolvedSelection, NonEmpty<SelectionError>>;
}
```

The delta is the removed field and the added parameter. Callers: `iso_types_tests` (selection tests) and, from PR 5, `field_selection_checks`.

### PR 2: validation returns the valid part

```rust
// from crates/iso_types/src/declarations.rs (#1205)
pub fn validate_declarations(
    declarations: &[EntityDeclaration],
) -> Result<Declarations, NonEmpty<DeclarationError>>;

// from crates/iso_types/src/fields.rs (#1206)
impl Declarations {
    pub fn validate_fields(
        &self,
        fields: &[FieldDeclaration],
    ) -> Result<Fields<'_>, NonEmpty<FieldError>>;
}
```

```rust
// from crates/iso_types/src/declarations.rs, after PR 2
/// Every declaration without an error, and every error in declaration
/// order. The first declaration of a name is in the lookup, and each
/// later one has `Redeclared`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedDeclarations {
    pub declarations: Declarations,
    pub errors: Vec<DeclarationError>,
}

pub fn validate_declarations(declarations: &[EntityDeclaration]) -> ValidatedDeclarations;

/// The entities without an error, and the name of each declaration that
/// has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Declarations {
    pub(crate) valid: BTreeMap<EntityName, Entity>,
    pub(crate) invalid: BTreeSet<EntityName>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TypeProblem {
    #[error("No type is named `{0}`.")]
    UnknownName(EntityName),
    #[error("{0}")]
    ArgumentCount(ArgumentCountMismatch),
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
}

// from crates/iso_types/src/fields.rs, after PR 2
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedFields {
    pub fields: Fields,
    pub errors: Vec<FieldError>,
}

impl Declarations {
    pub fn validate_fields(&self, fields: &[FieldDeclaration]) -> ValidatedFields;
}

/// The fields without an error, at the index of their declaration, and the
/// name of each field declaration that has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fields {
    pub(crate) all: Vec<Option<Field>>,
    pub(crate) by_name: BTreeMap<FieldName, Vec<usize>>,
    pub(crate) invalid: BTreeSet<FieldName>,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SelectionError {
    #[error("No field is named `{0}`.")]
    UnknownField(FieldName),
    #[error("{0}")]
    ParentMismatch(Box<ParentMismatch>),
    #[error("{0}")]
    TypeArgumentCount(TypeArgumentCountMismatch),
    #[error("{0}")]
    TypeArgument(TypeArgumentError),
    /// No valid field of the name matches, and a field of the name has an
    /// error.
    #[error("A field named `{0}` has an error in its declaration.")]
    InvalidField(FieldName),
}
```

`Redeclared` goes on each later declaration of a name (question 4) and on each later field of one name whose parent overlaps an earlier one's, and a field that names a type with `InvalidDeclaration` is invalid. Callers: `iso_declarations` and `iso_fields` (PR 5), and the tests.

### PR 3: keys for pico and the canonical parent

pico memo parameters are `Clone + Eq + Hash`. `IsoType`, `EntityType`, `TypeKind`, the six name types, `WrittenType`, `WrittenValueType` and `Value` with its parts gain `Hash`, `PartialOrd` and `Ord`.

```rust
// from crates/iso_types/src/fields.rs, after PR 3
impl Field {
    /// The parent with each parent type parameter replaced by `$` and its
    /// position: `Result<$0, $0>` for `field<T> Result<T, T>.either`.
    pub fn parent_key(&self) -> ParentKey;
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::Display)]
#[display("{_0}")]
pub struct ParentKey(pub(crate) IsoType);

/// What a parent key says about the fields of its name.
pub enum ParentKeyKind<'a> {
    /// `$0`: the field is on every type.
    EveryType,
    /// `User`, `String`, `Page<$0>`, `Result<$0, $1>`: a name applied to
    /// distinct parameters, in order. No other field of the name is on
    /// this entity.
    General(&'a EntityName),
    /// `Page<Number>`, `Result<$0, $0>`: the name and the encoding of its
    /// arguments, `$Number` and `$$0$$0` (question 6).
    Specific(SpecificParent<'a>),
}

pub struct SpecificParent<'a> {
    pub name: &'a EntityName,
    pub arguments: String,
}

impl ParentKey {
    pub fn kind(&self) -> ParentKeyKind<'_>;
}
```

`Array` and the built-in enums are names here like any entity. Caller: `selectable_key_of_field` in `isograph_compiler` (PR 9), which builds `SelectableKey` from `ParentKeyKind`.

### PR 4: `iso_types_typescript` returns structured TypeScript

```rust
// from crates/iso_types_typescript/src/lib.rs (#1207)
pub fn typescript_type(declarations: &Declarations, type_: &IsoType) -> String;
pub fn typescript_declaration(declarations: &Declarations, entity: &EntityName) -> Option<String>;
pub fn typescript_value(value: &Value) -> String;
pub fn typescript_parameters(declarations: &Declarations, field: &Field) -> String;
```

```rust
// from crates/iso_types_typescript/src/lib.rs, after PR 4
pub fn typescript_type(declarations: &Declarations, type_: &IsoType) -> TypeScriptType;
pub fn typescript_declaration(
    declarations: &Declarations,
    entity: &EntityName,
) -> Option<TypeScriptDeclaration>;
/// The value's JavaScript shape as a value of `type_`, which
/// `Declarations::check_value` accepted.
pub fn javascript_value(
    declarations: &Declarations,
    value: &Value,
    type_: &IsoType,
) -> JavaScriptValue<VariableName>;
pub fn typescript_parameters(declarations: &Declarations, field: &Field) -> TypeScriptTuple;

/// Each `Display` prints the text that #1207's tests assert.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub enum TypeScriptType {
    /// `string`, `number`, `boolean`, `never`
    Keyword(TypeScriptKeyword),
    /// `ReadonlyArray<T>`
    ReadonlyArray(Box<TypeScriptType>),
    /// `Option<number>`: an alias that `typescript_declaration` declares.
    Alias(TypeScriptAlias),
    /// `typeof Clock__entity`, `ReturnType<typeof Handle__entity<number>>`
    EntityExport(TypeScriptAlias),
    /// `T`
    Parameter(TypeParameterName),
    /// `'Size.Compact'`
    StringLiteral(String),
    /// `['Option', T]`
    Tuple(Vec<TypeScriptType>),
    /// `{ readonly kind: 'Range'; readonly from: number }`
    Object(Vec<TypeScriptMember>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
}

pub struct TypeScriptAlias {
    pub name: EntityName,
    pub arguments: Vec<TypeScriptType>,
}

pub struct TypeScriptMember {
    pub key: TypeScriptMemberKey,
    pub type_: TypeScriptType,
}

pub enum TypeScriptMemberKey {
    Named(RecordKey),
    /// `[nominal]`
    Nominal,
}

pub enum TypeScriptKeyword {
    String,
    Number,
    Boolean,
    Never,
}

/// `export type Option<T> = ...`
pub struct TypeScriptDeclaration {
    pub name: EntityName,
    pub type_parameters: Vec<TypeParameterName>,
    pub aliased: TypeScriptType,
}

/// `readonly [number: number]`
pub struct TypeScriptTuple(pub Vec<(VariableName, TypeScriptType)>);

/// A JavaScript value as data, with each variable left in place.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum JavaScriptValue<V> {
    Variable(V),
    String(StringLiteral),
    /// A number's text, as written.
    Number(String),
    Boolean(BooleanLiteral),
    /// `{ kind: 'Range', from: 1 }`, keys in declaration order with `kind`
    /// first.
    Object(Vec<(String, JavaScriptValue<V>)>),
    Array(Vec<JavaScriptValue<V>>),
}

impl<V> JavaScriptValue<V> {
    pub fn map_variables<W>(self, map: &mut impl FnMut(V) -> W) -> JavaScriptValue<W>;
}
```

Callers: `typescript_artifacts` (PR 5: `types.ts`, `self`, record and parameters types; PR 7: plan arguments through `isograph_compiler`'s composition). The tests of #1207 assert `to_string()` of each result.

### PR 5: entity, struct and enum declarations

The user writes:

```text
iso(`struct Cursor(String)`);
iso(`struct Range { from: Number, to: Number }`);
iso(`enum Size { Compact, Full }`);
export const Clock = iso(`entity Clock`)<number>();
field Root.paint(size: Size) to Cursor
```

and sees each declaration error of iso-types-examples.md at its span, `types.ts` with each alias, and `size: Size` as `readonly [size: Size]` in the parameters type. A type in a field header is still a bare name in this PR: `Number`, `String`, `Boolean`, a declared entity, or a built-in enum, which names without arguments are an `ArgumentCount` error for `Option` and `Result`. PR 6 checks type arguments in field headers; until then they are `UnsupportedIsoSyntax` (open question R).

Compiler. `iso_declarations` reads each `EntityDeclaration` through `written_entity_declaration`, and `IsoSyntax::Struct` and `IsoSyntax::Enum` are removed. Two project-wide memos, as upstream validates in the project-wide memo `validate_entire_schema` (`../isograph/crates/isograph_schema/src/validate.rs:31-37`):

```rust
// from crates/isograph_compiler/src/iso_types.rs
/// Every `entity`, `struct` and `enum` literal that parsed, in source
/// order, validated.
#[memo]
pub fn iso_declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> IsoDeclarations;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoDeclarations {
    /// The literal of each declaration, at the index that `iso_types` uses.
    pub sources: Vec<LiteralSource>,
    pub validated: iso_types::ValidatedDeclarations,
}

/// Every `field` literal that parsed, in source order, validated against
/// `iso_declarations`.
#[memo]
pub fn iso_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> IsoFields;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoFields {
    pub sources: Vec<LiteralSource>,
    pub validated: iso_types::ValidatedFields,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiteralSource {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
}

/// The resolution of each selection of the field's declaration selection
/// set, and each argument error.
#[memo]
pub fn field_selection_checks<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<SelectionChecks>>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionChecks(pub BTreeMap<SelectionName, SelectionCheck>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionCheck {
    pub resolution: Result<SelectionResolution, NonEmpty<iso_types::SelectionError>>,
    pub argument_errors: Vec<iso_types::ArgumentListError>,
    /// `Err` when the selection has a selection set and its field has no `to`.
    pub selection_set: Option<Result<SelectionChecks, SelectionSetOnFieldWithoutTargetError>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionResolution {
    pub field: SelectableKey,
    pub resolved: iso_types::ResolvedSelection,
}
```

`field_selection_checks` calls `Fields::resolve_selection` for each selection with the enclosing field's `Field::scope` and the record type (the field's parent, then each returned `record`), then `Declarations::check_arguments`. Each selection is read through `written_selection`. In PR 5, `check_arguments` is not called and the old argument checks stay; PR 7 calls it. A field declaration that is invalid in `iso_fields` gets its own error and no selection checks.

The per-name lookups stay. `entity_named` (`crates/isograph_compiler/src/schema.rs:110`) finds a declaration of any keyword, and `selectable_named` keeps its keys. `Selectable::kind` changes:

```rust
// from crates/isograph_compiler/src/schema.rs
pub enum SelectableKind {
    Opaque,
    /// The entity that the type after `to` names.
    To(EntityName),
}
```

```rust
// from crates/isograph_compiler/src/schema.rs, after PR 5
pub enum SelectableKind {
    Opaque,
    /// The type after `to`, as `iso_types` resolved it.
    To(iso_types::IsoType),
}
```

`SelectableKind` loses `Copy`; `selection_set_target` returns `DiagnosticResult<IsoType>`. `selectable_reader_selection_set` and the planner read `field_selection_checks` for the field of each selection, in place of `SelectableKey { entity, selectable: selection.name }` (`crates/isograph_compiler/src/execution_plan.rs:290-297`). `RecordPlanKey.entity` (`execution_plan.rs:83-88`) becomes `FieldOwner` (question 6): the outermost name of the type after `to`, or `$any` for a type parameter. It names the record plan's folder only; two keys with equal selection sets are equal plans.

Errors. `iso_type_errors_in_file(db, client, path) -> Option<Vec<WithFileSpan<IsoTypeError>>>`, a memo, collects the errors of `iso_declarations`, `iso_fields` and `field_selection_checks` whose literal is in `path`, with the span that a plain function finds in the literal's parse:

```rust
// from crates/isograph_compiler/src/iso_type_errors.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IsoTypeError {
    #[error("{0}")]
    Declaration(iso_types::DeclarationProblem),
    #[error("{0}")]
    Field(iso_types::FieldProblem),
    #[error("{0}")]
    Selection(iso_types::SelectionError),
    #[error("{0}")]
    Argument(iso_types::ArgumentListError),
}

/// The span of the name at `path` in `annotation`: each index selects a
/// type argument. `None` when a slot on the way did not parse.
fn type_error_span(annotation: &WithSpan<TypeAnnotation>, path: &[usize]) -> Option<Span>;

/// The span of the type that `position` names, then `type_error_span`.
fn declaration_error_span(declaration: &EntityDeclaration, error: &DeclarationError) -> Option<Span>;
fn field_error_span(declaration: &SelectableDeclaration, error: &FieldError) -> Option<Span>;
```

`ReservedName` and `Redeclared` are on the name, `DuplicateTypeParameter` on the second occurrence, `ShadowingTypeParameter` on the parameter, `DuplicateKey` and `DuplicateVariant` on the second key or variant, and `Type` on the name at the end of its path; `ArgumentCount` is on the whole annotation. `CompilerError` (`crates/isograph_compiler/src/compiler_errors.rs:12-22`) gains `IsoType(IsoTypeError)`, and `compiler_errors_in_file` chains `iso_type_errors_in_file`. `ValidationError::UnknownEntity`, `UnknownSelectable`, `DuplicateDefinition` for entities and selectables, and `DuplicateArgumentDefinition` are removed, because `TypeProblem::UnknownName`, `SelectionError::UnknownField`, `Redeclared` and `DuplicateParameter` report them. Upstream reports a diagnostic with an embedded location (`../isograph/crates/common_lang_types/src/location.rs:30-35`).

Artifacts. `__isograph/types.ts` (question 11) holds `typescript_declaration` of every entity of `iso_declarations` and of `Option`, `Result` and `Never`, mapped to `module.rs`'s `TypeScriptType`. `module.rs` gains a computed member key for `[nominal]` and imports `type { nominal }` from `@isograph/runtime`. `ModuleImports::entity_type` (`crates/typescript_artifacts/src/imports.rs`) becomes `iso_type`, which converts an `IsoType` and imports each alias from `types.ts`. `self` is the converted parent, `parameters` is the converted parameter tuple, and the record type of `IdentityWithInputTo` is the converted type after `to`.

```ts
// generated by crates/typescript_artifacts/src/types.rs
import type { nominal } from '@isograph/runtime';
import type { Clock as Clock__entity } from '../data-layer/entities';

export type Clock = typeof Clock__entity;
export type Cursor = string & { readonly [nominal]: ['Cursor'] };
export type Range = { readonly kind: 'Range'; readonly from: number; readonly to: number } & { readonly [nominal]: ['Range'] };
export type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' };
export type Option<T> = ({ readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' }) & { readonly [nominal]: ['Option', T] };
export type Result<T, E> = ({ readonly kind: 'Result.Ok'; readonly value: T } | { readonly kind: 'Result.Err'; readonly value: E }) & { readonly [nominal]: ['Result', T, E] };
export type Never = { readonly kind: 'Never'; readonly value: never };
```

Runtime. `libs/isograph-runtime/src/isoTypes.ts` exports the brand and `make`:

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after PR 5
export declare const nominal: unique symbol;

type Branded = { readonly [nominal]: ReadonlyArray<unknown> };

/** `T` without its brand: the value that `make` takes. */
export type Unbranded<T> = T extends infer U & Branded
  ? U extends Branded
    ? Omit<U, typeof nominal>
    : U
  : T;

/** The value with its brand, which exists only in the type. */
export function make<T extends Branded>(value: Unbranded<T>): T {
  return value as T;
}
```

`make` is the identity at run time (question 10). tsc 5.6.3 accepts `make<Cursor>('abc')`, `make<Range>({ kind: 'Range', from: 1, to: 2 })` and `make<Option<number>>({ kind: 'Option.None' })`, rejects `make<Option<number>>({ kind: 'Option.Some', value: 'a' })`, and rejects an `Option<number>` where an `Option<string>` is expected, with `nominal` imported by `import type`.

Plugins. The babel plugin (`libs/isograph-babel-plugin/compileTag.js:62`) and the swc plugin (`crates/swc_isograph_plugin/src/lib.rs:29-30`) match `^\s*(entity|struct|enum)\s+\S`. An `entity` call is replaced with `undefined` as today, and a `struct` or `enum` statement is removed.

LSP. The semantic tokens are the parser's (#1204). Hover on an `EntityNameWrapper` in any `TypeAnnotation` shows the entity (`crates/isograph_lsp/src/entity_or_selectable.rs:42-48`), and on a built-in name shows "built-in type `String`". Go to definition on a type name leads to its declarations (question 4), on a type parameter to its declaration in the list, and on a built-in name to nothing. Upstream jumps from a type annotation to its entity (`../isograph/crates/isograph_lsp/src/goto_definition.rs:211-213`) and returns no hover for one (`../isograph/crates/isograph_lsp/src/hover.rs:158-159`).

Demo. `demos/presidents/src/data-layer/entities.ts:19` deletes `StringEntity`, because `String` is built in. `field String.uppercase to String` and `field Name.asString to String` keep their text; their parent and record type are the built-in `String`, which converts to `string`, the type that `StringEntity` was backed by.

### PR 6: type arguments in field headers

The user writes `field Root.pages(after: Option<Cursor>) to Page<Number>` and `field User.ids(ids: Array<Id<User>>)`. The parser has read them since #1204. `iso_fields` reads each parameter type and the type after `to` with their arguments through `written_field_declaration`, and `IsoSyntax::TypeArguments` is removed for those positions. A field's parent stays a bare name (PR 9). Errors map through `type_error_span` with a non-empty path. Hover and go to definition work on each name inside the arguments because each is a `TypeAnnotation` node.

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs
export type Root__pages__parameters = readonly [after: Option<Cursor>];
```

### PR 7: iso values

The user writes `paint(Size.Compact)`, `page(Option.Some(Cursor("a")))`, `range(Range { from: 1, to: 16 })`, `ids(Array[id])`, and sees each value error of iso-types-examples.md at the value that has it.

Compiler. `field_selection_checks` calls `check_arguments` with the parameters that `resolve_selection` returned. The composition of a plan reads `SelectionChecks` and lowers each argument with `javascript_value` and the parameter's type:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Integer(NumberLiteralText),
    Boolean(Boolean),
    Object(BTreeMap<ValueKeyName, ArgumentValue<TVariable>>),
    List(Vec<ArgumentValue<TVariable>>),
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 7
pub type ArgumentValue<TVariable> = iso_types_typescript::JavaScriptValue<TVariable>;
```

`compose_selection` (`crates/isograph_compiler/src/execution_plan.rs:284`) replaces each `Variable` with the entrypoint's value through `map_variables`. `VariableTypeMismatch` and `UndeclaredVariableError` (`execution_plan.rs:198-215`) are removed, because `check_value` reports `VariableMismatch` and `UnknownVariable` on the declaration. `GrowingArgumentError` stays; its walk follows `Object` and `Array`. `ValueStep` (`crates/isograph_compiler/src/plan_error.rs:68-74`) gains `Payload`, and `ArgumentAddress` addresses an iso `ValueError` path: `Item(i)` is `Item(i)`, `Key(k)` is `Entry(k)` of the first entry with that key, and `Payload` is the wrapped value. `MissingArgument` is on the argument list, or on the selection's name when the list is not written. `ArgumentCount` is on the first extra argument. `ValidationError::MissingFieldArgument`, `TooManyFieldArguments` and `DuplicateObjectKey` are removed, because `ArgumentListError` and `ValueProblem::DuplicateKey` report them.

Artifacts. `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:204`) prints `JavaScriptValue::Object` and `Array` as the data kinds `Object` and `List`, and a literal as `Literal`, with a number's text as E5 prints it. The record-plan hash text (`crates/typescript_artifacts/src/names.rs`, `push_argument_value_text`) prints the new kinds. `ValidationError::IntegerDoesNotFitI64` (E5) is removed, because `ValueProblem::InexactInteger` reports an integer that `Number` does not hold exactly, and the `IsoSyntax` variants of values are removed.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, for paint(Size.Compact)
args: [
  {
    kind: 'Object',
    value: [['kind', { kind: 'Literal', value: 'Size.Compact' }]],
  },
],
```

LSP. Hover on a variant shows its enum and payload type. Go to definition on a variant leads to the variant in its enum, on a key in a record value to the key in its struct, and on a value's type name to its declaration. Each needs the expected type, which `field_selection_checks` holds per argument.

### PR 8: the TypeScript checks of literal arguments are removed

`push_argument_mismatches`, `argument_type`, `write_selection` and `write_value` (`crates/typescript_artifacts/src/iso.rs:205-345`), and `ArgumentMismatch` and `CheckedArguments` (`libs/isograph-runtime/src/isoTypes.ts:51-72`) are removed (question 15). PR 7 reports every case they reported, in Rust.

### PR 9: a field's parent is a type, and the field's identity

The user writes `field Page<Number>.sum`, `field Option<Cursor>.after` and `field Option<Range>.after` and selects `sum` on a `Page<Number>` record. This PR changes `SelectableKey` (question 6) and has no type parameters yet. `iso_fields` reads the parent with its arguments, and `IsoSyntax::TypeArguments` is removed for a parent.

Compiler:

```rust
// from crates/isograph_compiler/src/iso_types.rs
/// The key of `field`, from `Field::parent_key`.
pub fn selectable_key_of_field(field: &iso_types::Field) -> SelectableKey;
```

Callers: `iso_fields` (to key `field_selection_checks`), `field_selection_checks` (each `SelectionResolution::field`), `declared_field_keys` (`crates/isograph_compiler/src/schema.rs:198`), which lists every key from `iso_fields`. `field_declaration` (`crates/isograph_compiler/src/field_declaration.rs:34`) is keyed by `SelectableKey` in place of `EntityNameAndSelectableName`, and so are `field_argument_definitions`, `selectable_reader_selection_set`, `field_directive_set`, `selectable_kind` and `selection_set_target`. `source_selectable_definitions` matches by key.

Artifacts. `field_folder`, `artifact_path` and the name functions of `crates/typescript_artifacts/src/names.rs:31-69` read the key: `{E}/fields/{name}` and `{E}__{name}` for `ParentPattern::General`, `{E}/fields/{name}{arguments}` and `{E}__{name}{arguments}` with the encoded arguments for `Specific`, `$any/...` for `FieldOwner::EveryType` (question 6). The overload key is the canonical header (question 7):

```rust
// from crates/typescript_artifacts/src/iso.rs:193
literal: format!("field {}.{}", key.entity, key.selectable),
```

```rust
// from crates/typescript_artifacts/src/iso.rs, after PR 9
literal: canonical_header(declaration),
```

`canonical_header(&SelectableDeclaration) -> String` in `isograph_parser::format` prints the header up to the name in the formatter's spacing. `overload_order` (`iso.rs:383`) keeps a longer key ahead of any key that is its prefix. Go to definition and hover on a selection read `SelectionResolution::field` from `field_selection_checks`, so `after` on an `Option<Cursor>` leads to `field Option<Cursor>.after`.

### PR 10: type parameters and entrypoints with type arguments

The user writes every field declaration and selection of iso-types-examples.md and `entrypoint Page<Number>.sum`.

The parser has read type parameters, selection type arguments and entrypoint type arguments since #1204. `iso_fields` reads both type parameter lists, `field_selection_checks` passes each selection's type arguments to `resolve_selection`, and `UnsupportedIsoSyntax` is removed with its last variants.

Compiler. `entrypoint_execution_plan` (`crates/isograph_compiler/src/execution_plan.rs:105`) is keyed by an `EntrypointKey { record: IsoType, field: SelectableKey }` built from the entrypoint's resolution.

Artifacts. Every type of a field is generic over the parent type parameters, then the field's own, the order of `ResolvedSelection::type_arguments` (question 12):

```ts
// generated by crates/typescript_artifacts, for field<T> Page<T>.first to Option<T>
export type Page__first__parameters<T> = readonly [];
export type Page__first__param<T> = {
  readonly data: null;
  readonly parameters: Page__first__parameters<T>;
  readonly self: Page<T>;
};
export declare function Page__first__read<T, TRead extends object>(
  constructedField: ReturnType<typeof resolver<T>>,
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;

// in iso.ts
export function iso<L>(
  literal: L & MatchesWhitespaceAndString<'field<T> Page<T>.first', L>,
): <F extends <T>(input: Page__first__param<T>) => ConstructedField<Option<T>>>(
  field: F,
) => F;
```

`module.rs` gains generic type aliases, generic declared functions, and function types with type parameters. The babel and swc plugins match `field` followed by `<` or whitespace, and compute an entrypoint's path by question 8, with the encoding of question 6. Hover on a selection shows `ResolvedSelection::type_arguments` and the record type.

### PR 11: the presidents demo uses the built-in types

```ts
// from demos/presidents/src/data-layer/entities.ts
export const Int = iso(`entity Int`)<number>();
```

The line is deleted. In `demos/presidents/src/data-layer/fields.ts`, `field President.number to Int` becomes `to Number`, and `(number: Int)` becomes `(number: Number)` in `Root.president`, `Root.predecessor` and `Root.successor` (`fields.ts:59`, `:74`, `:89`), and in `Root.GalleryPage`, `Root.LineagePage` and `Root.Stepper` (`application/pages/GalleryPage.tsx:10`, `application/pages/LineagePage.tsx:8`, `application/components/Stepper.tsx:8`). The generated parameters type is `readonly [number: number]`, the type that `typeof Int__entity` was, so no function changes.

### PR 12: the presidents demo shows structs, enums and literal arguments

```ts
// from demos/presidents/src/data-layer/entities.ts, after PR 12
iso(`struct Name(String)`);
iso(`enum Neighbor { Predecessor, Successor }`);
```

`President`'s backing type has `readonly name: Name`, `fakeEndpoint.ts` builds it with `make<Name>(...)`, the reader of `make` (question 10), and `field President.name to Name` returns `applyDirectly(self.name, self.name)` unchanged. `Root.predecessor` and `Root.successor` become one field:

```ts
// from demos/presidents/src/data-layer/fields.ts, after PR 12
export const neighbor = iso(`
  field Root.neighbor(number: Number, side: Neighbor) to President @disposable
`)(({ parameters: [number, side] }) => {
  const path = side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
  const [wrapper, cancel] = fetchDisposable<typeof President | null>(
    `/presidents/${number}/${path}`,
  );
  return [
    promisedRecord(wrapper),
    function cleanup() {
      log('destroying', 'Root.neighbor');
      cancel();
    },
  ];
});
```

`Root.GalleryPage` selects `predecessor: neighbor(number, Neighbor.Predecessor)` and `successor: neighbor(number, Neighbor.Successor)`, and `Root.Stepper` selects `previous: neighbor(number, Neighbor.Predecessor)` and `next: neighbor(number, Neighbor.Successor)`. The aliases keep the names that the functions read, and the plans carry the literals `{ kind: 'Neighbor.Predecessor' }` and `{ kind: 'Neighbor.Successor' }`.
