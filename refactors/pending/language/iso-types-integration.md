# Iso types integration

Isograph checks every type and value in an iso literal with the iso type system of [iso-types.md](iso-types.md) ([iso-types-examples.md](iso-types-examples.md), [iso-types-algorithms.md](iso-types-algorithms.md), PRs #1203 to #1207), generates TypeScript from the iso types, and the presidents demo uses the built-in types. This doc is the stack of PRs on #1207 that does it, and the design questions that must be answered before the first of them is implemented.

The integration is too large for one doc that leaves no decision to the implementer. This doc holds the questions, the order of the PRs, the end-user experience, and the types and signatures of each PR. After the questions are answered, it splits into four docs, one per area, each written out to the level of `refactors/` (every snippet, every caller):

- `iso-types-integration-parser.md`: PR 5 and the parser parts of PRs 6 to 10.
- `iso-types-integration-compiler.md`: PRs 1 to 3 and the compiler parts of PRs 6 to 10.
- `iso-types-integration-typescript.md`: PR 4, the artifact, runtime and plugin parts of PRs 6 to 10, and PRs 11 and 12.
- `iso-types-integration-lsp.md`: the LSP parts of PRs 6 to 10.

The decisions of the iso type stack that this doc takes as settled, in addition to iso-types.md:

- Every struct and every generic enum carries a required brand, `readonly [nominal]: ['Name', ...typeArgs]`. A non-generic enum has no brand: `{ readonly kind: 'Size.Compact' }`.
- A wrapper whose payload is written `String`, `Number` or `Boolean` is a branded primitive: `type Cursor = string & { readonly [nominal]: ['Cursor'] }`, and its runtime value is the raw string. Another wrapper is `{ kind, value } & brand`. A record is `{ kind, ...keys } & brand`, and a record key named `kind` is an error.
- A value of a branded type is built with `make<T>(value)`, which `libs/isograph-runtime` exports with the type-only `nominal` symbol.
- Two fields with one name on one entity are allowed when their parents cannot match one record type. Every selection resolves at compile time to exactly one field declaration. Type arguments are erased at run time, and nothing in the plan or the runtime branches on them. The only consequence for Isograph is that `(entity, name)` no longer names one declaration.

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

- Every error of iso-types-examples.md is a diagnostic at the span of the name, type argument, type parameter, key, variant or value that has it, in the CLI and in the editor.
- Hover on a type name shows its declaration. Hover on a selection shows the field it resolved to and the type of the record under it. Go to definition leads from a type name, a variant, a record key, a type parameter or a selection to its declaration. Semantic tokens color type names, type parameters, variants, keys, numbers and the keywords `entity`, `struct`, `enum` and `to`.
- `__isograph/types.ts` exports a TypeScript alias for every declared entity and for `Option`, `Result` and `Never`. A field's `parameters`, `self` and record types use them. A function builds a value of a branded type with `make`.
- `iso.ts` no longer checks literal arguments in TypeScript. The iso type check has decided before TypeScript runs.

## Design questions

Each question has the options, what each changes and breaks, and the held option. The held option is upstream's behavior unless a reason to deviate is stated. Upstream paths are in `../isograph` (commit `262ee53df`).

### 1. Which parser reads the types, values and declarations inside an iso literal

iso-types.md says that Isograph's parser hands each type and value, and the text of each `entity`, `struct` and `enum` literal, to `iso_types_parser` (`parse_type`, `parse_value`, `parse_declarations`).

Upstream has one parser. The iso literal parser parses type annotations (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-874`) and values (`parse_iso_literal.rs:593-688`) itself, and the semantic tokens come from that parser (`../isograph/crates/isograph_lang_parser/src/peekable_lexer.rs:73-74`). Upstream does not keep the span of a named type inside a list type (`parse_iso_literal.rs:800-805`).

- Option A: `isograph_parser` delegates each substring to `iso_types_parser`. The written forms of `iso_types` have no spans, and a parse returns its first error with no recovery. A diagnostic can point only at the whole substring, because `TypeError::path` and `ValueError::path` index into a tree whose nodes have no spans. A name inside a type has no `ResolvePosition` node, so hover and go to definition do not work on `Page` in `Option<Page<Number>>`, and semantic tokens inside a type need a second tokenizer pass. One malformed argument loses the whole argument list, where the chunk parser loses only that slot.
- Option B: `iso_types_parser` returns spans as well (a span tree next to each written form, or written forms generic over a location type). The spans then map error paths. `ResolvePosition` still cannot be derived for types defined in `iso_types`, which does not depend on `resolve_position`, and AGENTS.md forbids manual `ResolvePosition` impls. Recovery and semantic tokens are still missing.
- Option C: `isograph_parser` parses types, values and declarations with its own grammar functions over the chunk tree, into spanned AST nodes that derive `ResolvePosition` and record semantic tokens. Plain functions convert the AST to the written forms of `iso_types`. The grammar then exists in `isograph_parser` and in `iso_types_parser`.

Held: C, upstream's structure. A and B cannot deliver the diagnostics spans, hover, go to definition and semantic tokens that the integration must have.

C has a consequence. After the integration, `iso_types_parser` has no caller outside `iso_types_tests`, and AGENTS.md says that an API only tests call should not exist. Held: the conversion functions live in `isograph_parser` (module `written`, which depends on `iso_types`), `iso_types_parser` is deleted, and `iso_types_tests` parses with `isograph_parser` and the conversion. This changes iso-types.md: `iso_types_tests` then depends on an Isograph crate. The alternative is to keep `iso_types_parser` as a second implementation of the same grammar, with a test that parses every example of iso-types-examples.md with both parsers and asserts equal written forms. That keeps a crate that nothing but tests calls, and the two grammars can drift apart between the runs of that test.

### 2. `<` and `>`

`iso_types_parser` lexes `<` and `>` as tokens and not as brackets, so that `>>` closes two lists. Upstream lexes neither character: both are `Error` tokens (`../isograph/crates/isograph_lang_parser/src/token_kind.rs:7-89`), and upstream has no generics anywhere.

`isograph_parser` splits the interior of each group into chunks at commas and line breaks (`crates/isograph_parser/src/chunk.rs:33-42`). In `field Root.Pairs(r: Result<A, B>)`, the comma inside `<...>` would split the parameter `r` into two chunks.

- Option A: `<` and `>` are a fourth `BracketKind`, `Angle`. `>>` lexes as two `>` tokens and closes two groups. A comma inside `<...>` is inside the group. A type argument list and a type parameter list are chunked levels with the recovery that every other list has. An unclosed `<` is a bracket error.
- Option B: tokens, as in `iso_types_parser`, and the chunker counts the depth of `<` to skip commas. The chunker then knows the type grammar, and a type argument list has no slots and no recovery.

Held: A. The deviation from `iso_types_parser` follows from the chunker. Nothing else in the iso grammar uses `<` or `>`, so the bracket reading has no conflict.

### 3. One invalid declaration and the rest of the project

`validate_declarations` returns `Result<Declarations, NonEmpty<DeclarationError>>`, and `validate_fields` returns `Result<Fields<'_>, NonEmpty<FieldError>>`. One invalid `struct` anywhere means that no field, value or selection in the project can be checked, and no artifact can be generated.

AGENTS.md ("Validate on demand"): invalid input does not break anything that does not depend on the invalid part. Upstream reports a duplicate field as a diagnostic and keeps going (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`).

- Option A: keep all-or-nothing. It breaks "Validate on demand".
- Option B: both functions return the valid part with the errors. A type that names a declaration with an error gets `TypeProblem::InvalidDeclaration`, and a selection whose only fields of that name have errors gets `SelectionError::InvalidField`, so the reader learns the cause and not "no type is named".

Held: B (PR 2).

### 4. A name declared twice

`iso_types` validates the earlier of two declarations of one name and reports `Redeclared` on the later one (iso-types-algorithms.md step 3). Upstream keeps the first definition (`client_declaration_access.rs:158-176`). mental-model.md, "Sources": "a name that two sources define is defined more than once, which is an error. A definition never hides or replaces another definition of the same name." i2 implements that rule (`crates/isograph_compiler/src/schema.rs:68-79`, `unique_definition`).

- Option A: the earlier declaration wins, as in `iso_types` and upstream. The result depends on the order of the source files, and it contradicts mental-model.md.
- Option B: neither wins. Both declarations get `Redeclared`, and a type that names the name gets `TypeProblem::InvalidDeclaration`. The same holds for two fields with one name whose parents overlap.

Held: B. mental-model.md states the model, and i2's lookups already follow it. This changes the semantics of `Redeclared` in #1205 and #1206.

### 5. The memo of `Fields` cannot borrow the memo of `Declarations`

`Fields<'a>` holds `&'a Declarations`. pico stores a memo's owned result, so a memo cannot return a value that borrows another memo's result (pico.md, "Memos return owned values; borrows are plain functions").

- Option A: `Fields` owns its data and `resolve_selection` takes `&Declarations` as a parameter (PR 1).
- Option B: one memo returns both, as a struct holding `Declarations` and a `Fields` that borrows it. That struct references itself, which Rust does not allow without `unsafe` or a crate for self-referencing structs.
- Option C: do not memoize `Fields`; every caller validates every field again. Every selection check then costs a validation of the whole project.

Held: A.

### 6. The identity of a field

A `SelectableKey { entity, selectable }` (`crates/isograph_compiler/src/validation.rs:132`) names one declaration today. After the iso type stack, `field Option<Cursor>.after` and `field Option<Range>.after` are two declarations. The key names the step of a plan (`StepKey`, `crates/isograph_compiler/src/execution_plan.rs:56-60`), the artifact folder `{entity}/fields/{name}` (`crates/typescript_artifacts/src/names.rs:62-69`), the TypeScript names `{entity}__{name}__param` (`names.rs:31-56`), the `iso()` overload key `field {entity}.{name}` (`crates/typescript_artifacts/src/iso.rs:193`), the entrypoint import that the babel and swc plugins build, and go to definition.

Upstream keys a selectable by `(EntityName, SelectableName)` (`../isograph/crates/common_lang_types/src/entity_and_selectable_name.rs:6-9`). Its artifact path is `Type/field/file` (`../isograph/crates/common_lang_types/src/path_and_content.rs:31`), and the plugins compute `/__isograph/${type}/${field}/${artifactType}.ts` from the literal (`../isograph/libs/isograph-babel-plugin/compileTag.js:125`). Upstream has no case to disambiguate.

- Option A: the key adds the parent as written, made canonical: each parent type parameter is replaced by its position, `$0`, `$1`. The overlap check guarantees that two fields of one name on one entity have different canonical parents, so the key is unique. A parent that is the entity applied to distinct parent type parameters (`User`, `Page<$0>`, `Array<$0>`) is general: it overlaps every other parent of that entity, so its field is the only field of that name on the entity, and its key, folder and names are unchanged. Every other parent is specific, and its folder and names add the first 16 hexadecimal digits of the SHA-256 of the canonical text. Record plan files already use the same hash (`crates/typescript_artifacts/src/names.rs:70-105`, `RecordPlanFile`). A field on every type (`field<T> T.describe`) has the folder `$any`, which no entity name can be.
- Option B: the key adds the parent's canonical text, and the folder and names encode that text character by character (`Option$oCursor$e`). It is readable and injective, and generated names grow with the type.
- Option C: the key adds the source position of the declaration. Moving a literal or editing a line above it changes every artifact path and name of that field.

Held: A. Nothing changes for any field that exists today.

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
#[display("{entity}{parent}.{selectable}")]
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
    /// `Option<Cursor>`, `Result<T, T>`: the canonical arguments,
    /// `<Cursor>` and `<$0, $0>`.
    #[display("{_0}")]
    Specific(CanonicalTypeArguments),
}
```

`CanonicalTypeArguments` is a `string_key_newtype!` in `common_lang_types`, so `SelectableKey` stays `Copy`. The field `entity` keeps its name and holds `FieldOwner`, because a field on every type has no entity. A different field name is a rename, which needs the user's approval.

### 7. The `iso()` overload key of a header that has `<`

The `iso()` overload matches the text at the start of a literal after leading whitespace: `MatchesWhitespaceAndString<'field Root.president', T>` (`libs/isograph-runtime/src/isoTypes.ts:9-14`). Upstream does the same (`../isograph/crates/artifact_content/src/iso_overload_file.rs:170-194`), and orders a name before any name that is its prefix (`iso_overload_file.rs:446-467`).

- Option A: the key is the header up to the field's name in its canonical spacing, `field<T> Page<T>.contains`, with the type parameter names as written. A literal written `field<T> Page< T >.contains` matches no overload until the formatter rewrites it. Today the same holds for `field  Root.president` with two spaces.
- Option B: a type-level function that strips all whitespace from the literal before matching. It is recursive over the whole literal, and tsc's limit of 1000 recursive instantiations applies to literals with long selection sets.

Held: A, upstream's matching rule. The formatter (`crates/isograph_parser/src/format.rs`) writes headers in the canonical spacing. A literal whose header is not canonical gets the diagnostic `IsoTypeError::NonCanonicalHeader` with the canonical text, so the TypeScript error "no overload matches" never arrives alone.

### 8. Entrypoints of generic fields

`entrypoint Root.GalleryPage` names an entity and a field. The record type of an entrypoint is the entity (iso-types-algorithms.md step 5). An entrypoint of `field Page<Number>.sum` or `field Root.printId<T>(id: Id<T>)` needs a full record type and the field's own type arguments.

- Option A: an entrypoint writes a type for its record and the field's own type arguments, like a selection: `entrypoint Page<Number>.sum`, `entrypoint Root.printId<User>`. Resolution is `resolve_selection` with the record type and a `Selection` without arguments. An entrypoint without `<` keeps its artifact folder `{entity}/fields/{name}`. An entrypoint with `<` has the folder `{entity}/entrypoints/{name}__{h}`, where `h` is the first 16 hexadecimal digits of the SHA-256 of the header after `entrypoint` with all whitespace removed (`Page<Number>.sum`). The babel and swc plugins compute the same path from the literal text, because removing whitespace is all the canonical form of a type does.
- Option B: an entrypoint names only a non-generic entity and a field without own type parameters. That leaves generic fields without entrypoints.

Held: A.

### 9. What `iso_types_typescript` returns

`iso_types_typescript` returns `String`. `typescript_artifacts` builds a TypeScript AST (`crates/typescript_artifacts/src/module.rs:94-120`), prints it with swc (`crates/typescript_artifacts/src/swc.rs:184`), and derives each import from the names the AST references (`crates/typescript_artifacts/src/imports.rs`).

- Option A: strings, and `typescript_artifacts` adds a verbatim type node. swc has no node for raw type text, the imports of the aliases and of the entity exports that a string names must be found by a second walk over the `IsoType`, and the printer no longer formats those types.
- Option B: `typescript_artifacts` converts `IsoType` to its own AST with the rules of `iso_types_typescript`. The conversion rules then exist twice.
- Option C: `iso_types_typescript` returns structured TypeScript (`TypeScriptType`, `TypeScriptDeclaration`, `JavaScriptValue<V>`), each with a `Display` that prints the text its tests assert. `typescript_artifacts` maps each variant to its own AST with an exhaustive match and takes the imports from the same tree.

Held: C (PR 4). Upstream prints TypeScript types as strings (`../isograph/crates/artifact_content/src/format_parameter_type.rs:5-66`). i2 deviates because its artifacts are an AST printed by swc.

### 10. Literal arguments in an execution plan

A plan step holds its arguments as data, `{ kind: 'Literal' | 'Variable' | 'Object' | 'List' }` (`libs/isograph-runtime/src/executionPlan.ts:104-114`), and the runtime substitutes the entrypoint's variables and builds the values (`executionPlan.ts:336-350`). The iso stack converts a value to a JavaScript expression that calls `make`. AGENTS.md: generated artifacts are plain object literals and types.

- Option A: the compiler lowers each checked value to the JavaScript shape of its type (a branded primitive to the raw primitive, a record to `{ kind, ...keys }`, a variant to `{ kind }` or `{ kind, value }`, an array to a list), as `JavaScriptValue<PlanVariable>`, and the plan prints it as the existing data kinds. `make<T>` cannot read `T` at run time, so it is the identity at run time, and data that has the value's shape is the value. The plan stays data, and the runtime is unchanged except that `null` leaves the `Literal` kind.
- Option B: the plan's arguments become a function `(variables) => [make<Option<number>>({ ... })]`. The artifact then holds generated code that calls the runtime, which AGENTS.md rules out.

Held: A. Upstream generates argument values as data too (`../isograph/libs/isograph-react/src/core/read.ts:586-599` reads them through `generateChildVariableMap`).

The value converter of #1207 (`typescript_value`) then has no caller outside tests. In PR 4 it becomes `javascript_value`, which returns `JavaScriptValue<V>`, and its `Display` is what the tests assert.

### 11. Where the TypeScript aliases live, and what a `struct` literal is

- Option A: `__isograph/types.ts` exports every alias: `type Cursor = string & { ... }`, `type Option<T> = ...`, `type Root = typeof Root__entity` (importing the const from the user's file). A `struct` or `enum` literal is a statement, ``iso(`struct Cursor(String)`);``, whose overload returns `void`, and the plugins remove it. A user imports `import type { Cursor } from './__isograph/types'`.
- Option B: the literal is assigned, `export const Cursor = iso(`struct Cursor(String)`)`, and returns a value whose type carries the alias. A const cannot carry a generic type alias, and the value is `undefined` at run time.
- Option C: one folder per entity, `__isograph/Cursor/type.ts`. One import per type in each user file and each artifact.

Held: A. Upstream has no declared types; its scalars map to `string`, `number` or `boolean` (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:50-136`), and it generates no enum types (`parse_nested_server_schema.rs:607-619`).

An opaque entity keeps its form: `export const Clock = iso(`entity Clock`)<number>();`, and `type Clock = typeof Clock__entity`. A generic opaque entity gives a generic function type as its backing type, `export const Handle = iso(`entity Handle<T>`)<<T>() => HandleImpl<T>>();`, and `type Handle<T> = ReturnType<typeof Handle__entity<T>>`, which is the conversion of #1207.

### 12. The function of a generic field in TypeScript

The function of `field<T> Page<T>.first to Option<T>` must work for every `T`, and its output type must be `ReturnType<typeof resolver<number>>` for a `Page<Number>`. The existing output types instantiate the methods of a constant (`typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>`, `demos/presidents/src/__isograph/Root/fields/president/output_type.ts`), and a constant cannot depend on the type parameter of an alias.

- Option A: the `iso()` overload of a generic field constrains the function to a generic signature: `<F extends <T>(input: Page__first__param<T>) => ConstructedField<Option<T>>>(field: F) => F`. tsc makes an arrow function passed there generic. The output type is `ReturnType<typeof resolver<T>>`. The reader type of a selection with a selection set is a declared generic function per field declared with `to`, `declare function Page__first__read<T, TRead extends object>(constructedField: ReturnType<typeof resolver<T>>): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;`, and a reader writes `ReturnType<typeof Page__first__read<T, { readonly isSome: ... }>>`. tsc 5.6.3 accepts this, including inside a generic alias.
- Option B: the overload instantiates `T` as `unknown`. The output of `contains` on a `Page<Number>` is then the output on a `Page<unknown>`.

Held: A, for every field with `to`, generic or not, so that the artifacts have one shape. Upstream has no generics.

### 13. Selecting into a parameter

iso-types-algorithms.md step 5 lists three sources of a record type, and the third is "the type of a variable that the selection set selects into (`ints { ... }` where `ints: Page<Number>`)". Today a selection names a field.

- Option A: a selection whose name is a parameter of the enclosing field, and that has a selection set, selects into the parameter's value. The record type is the parameter's type. The plan has a new step kind, `ConstructRecordOfArgument`, which runs a nested plan on the argument's value as the record and appends one value per selection set. The runtime passes the value through untouched. A parameter whose name is the name of a field that matches the field's parent is an error (`FieldProblem::ParameterNamesField`), as a type parameter with the name of a type is (`ShadowingTypeParameter`). Selecting into a parameter is allowed only in the field's own selection set and not in a nested one, because a nested selection set is read on another record.
- Option B: leave it out of the integration. The Gallery examples of iso-types-examples.md then fail.

Held: A (PR 10). It is a feature of the iso design, not of upstream.

### 14. `null`, object literals and block strings

Today a value is a variable, a string or block string, an `i64` integer, `true`, `false`, `null`, an object `{ k: v }` or a list `[a, b]` (`crates/isograph_parser/src/arguments.rs:69-78`), as upstream's (`../isograph/crates/isograph_lang_types/src/declarations/selection_argument.rs:49-59`). In the iso grammar, `null` is a variable name, a record writes its type (`Range { from: 1 }`), a list writes its type (`Array[1, 2]`), a block string is not a value (iso-types.md, open question 5), and a number is its text, checked against `Number` (`InexactInteger`, `NotFinite`).

Held: the iso grammar. `AstError::IntegerDoesNotFitI64` (`crates/isograph_parser/src/parse_error.rs:16`) is removed. `ValidationError::LiteralArgumentName` keeps rejecting a parameter named `true` or `false` and accepts one named `null`. The deviation from upstream is the iso type design.

The escapes of a string are the isograph lexer's (`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, `\uXXXX`, `crates/isograph_parser/src/token_kind.rs:113-133`), which answers iso-types.md open question 6. Each of them is also an escape of a JavaScript single-quoted string, so the text between the quotes converts unchanged, with each unescaped `'` escaped.

### 15. Directive arguments

Directives take the same value grammar today (`crates/isograph_compiler/src/directive_set.rs:91-120`). Held: they take the iso value grammar, and `DirectiveDeserializer` reads strings, numbers, booleans and lists. A constructed value deserializes as an error, because no directive takes one. The alternative, a second value grammar for directives, keeps a grammar alive only for directives.

### 16. TypeScript checks of literal arguments

`iso.ts` checks each literal argument against the parameters type (`ArgumentMismatch`, `CheckedArguments`, `crates/typescript_artifacts/src/iso.rs:205-299`, `libs/isograph-runtime/src/isoTypes.ts:51-72`). iso-types.md: the host language never decides whether a value is valid. Upstream checks arguments in Rust (`../isograph/crates/isograph_schema/src/validate_argument_types.rs:143`, `value_satisfies_type`).

Held: PR 8 removes both runtime types and `push_argument_mismatches`.

### 17. Plugin-provided entities

mental-model.md: "Until the plugin interface exists, no plugin provides an entity or a selectable, and iso literals are the only definitions." `crates/graphql_schema_parser` has no dependent.

Held: the declarations and fields that the compiler hands to `iso_types` come from iso literals, through `source_iso_literal_items` (`crates/isograph_compiler/src/schema.rs:335-356`). The memos `iso_declarations` and `iso_fields` are the single place that would iterate sources when the source trait exists. This integration does not design that trait.

### 18. mental-model.md and the invariants

mental-model.md says that a type in iso is an entity name with no list or non-null wrapper, that a nullable type is an entity backed by `number | null`, that TypeScript checks a literal argument against the backing type, and that a selectable is identified by `(parent, name)`. The iso type system replaces all four. Held: PR 0 rewrites "Entity", "EntityDeclaration", "Selectable", "Arguments" and the examples of mental-model.md before any code.

"The framework is dumb" holds. The runtime and the generated code still know nothing about the values that fields return: a `to Option<T>` field's function returns what it wants, and `constructRecord` receives whatever the function passes, untouched. The compiler knows the shape of argument literals, which the framework itself writes into plans. "No network protocol" is untouched. "Generated artifacts are plain object literals and types" holds by question 10.

### 19. Demos

`demos/presidents` is the only demo. `entity String` becomes an error (`ReservedName`) in PR 6, so PR 6 deletes it. `entity Int` stays valid as an opaque entity until PR 11 replaces it with `Number`. Held: PR 11 makes the required changes, and PR 12, which reviewers can approve on its own, shows the new features: `struct Name(String)` in place of `entity Name`, and `field Root.neighbor(number: Number, side: Neighbor) to President` with `enum Neighbor { Predecessor, Successor }` in place of `Root.predecessor` and `Root.successor`, so that a plan carries an enum literal.

### 20. `IsographSemanticToken::BooleanOrNull`

After question 14, `null` is a variable, and the token covers `true` and `false` only. AGENTS.md forbids a rename the user did not ask for. Held: keep the name; the user decides whether to rename it to `Boolean`.

## The PRs

Each PR is stacked on the previous one, and PR 1 is stacked on #1207. PRs 1 to 4 change the iso type crates. PR 5 is a parser prefactor. PRs 6 to 10 each deliver one part of the syntax end to end: parser, compiler, artifacts, plugins, LSP. PRs 11 and 12 change the demo.

### PR 0: mental-model.md describes the iso types

A doc change that ships without review. It describes `entity`, `struct` and `enum` declarations, a selectable whose parent and target are iso types, arguments as iso values checked by Isograph, and the identity of question 6.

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

The delta is the removed field and the added parameter. Callers: `iso_types_tests` (selection tests) and, from PR 6, `field_selection_checks`.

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
/// order. A name declared twice is in neither part's lookup: both
/// declarations have `Redeclared`.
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

`Redeclared` goes on both declarations of a name (question 4), on both fields of one name whose parents overlap, and a field that names a type with `InvalidDeclaration` is invalid. Callers: `iso_declarations` and `iso_fields` (PR 6), and the tests.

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
    /// `Page<Number>`, `Result<$0, $0>`: the name and the canonical text of
    /// its arguments, `<Number>` and `<$0, $0>`.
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

Callers: `typescript_artifacts` (PR 6: `types.ts`, `self`, record and parameters types; PR 8: plan arguments through `isograph_compiler`'s composition). The tests of #1207 assert `to_string()` of each result.

### PR 5: `<` and `>` are a bracket kind

```rust
// from crates/isograph_parser/src/non_bracket_token.rs
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
}
```

```rust
// from crates/isograph_parser/src/non_bracket_token.rs, after PR 5
pub enum BracketKind {
    Parenthesis,
    Brace,
    Bracket,
    /// `<` and `>`. `>>` is two closing brackets.
    Angle,
}
```

`IsographLangTokenKind` gains `#[token("<")] LessThan` and `#[token(">")] GreaterThan`, which `SplitToken::from` maps to `BracketToken::Open(BracketKind::Angle)` and `BracketToken::Close(BracketKind::Angle)`. `IsographSemanticToken` gains `AngleBracket`. No grammar function consumes an angle group yet, so `field Root.x<T>` reports the existing "Expected ..." error at the group, where today `<` is an `Error` token. Upstream has no angle brackets (question 2).

### PR 6: entity, struct and enum declarations

The user writes:

```text
iso(`struct Cursor(String)`);
iso(`struct Range { from: Number, to: Number }`);
iso(`enum Size { Compact, Full }`);
export const Clock = iso(`entity Clock`)<number>();
field Root.paint(size: Size) to Cursor
```

and sees each declaration error of iso-types-examples.md at its span, `types.ts` with each alias, and `size: Size` as `readonly [size: Size]` in the parameters type. A type in a field header is still a bare name in this PR: `Number`, `String`, `Boolean`, a declared entity, or a built-in enum, which names without arguments are an `ArgumentCount` error for `Option` and `Result`. PR 7 adds type arguments to field headers.

Parser. The literal item keeps its name, `EntityDeclaration`, and gains the keyword's body:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub struct EntityDeclaration {
    pub name: WithSpan<EntityNameWrapper>,
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after PR 6
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = IsoLiteralParsePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct EntityDeclaration {
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    pub type_parameters: Option<WithSpan<TypeParameterList>>,
    #[resolve_field]
    pub body: EntityDeclarationBody,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

/// What the keyword decides.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub enum EntityDeclarationBody {
    /// `entity Clock`
    Opaque,
    /// `struct Cursor(String)` or `struct Range { from: Number }`
    Struct(WithSpan<StructPayload>),
    /// `enum Size { Compact, Full }`
    Enum(WithSpan<VariantList>),
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub enum StructPayload {
    /// `(String)`
    Wrapper(WrappedType),
    /// `{ from: Number }`
    Record(RecordDeclaration),
}

/// The type in parentheses, `(String)`.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct WrappedType(#[resolve_field] pub WithSpan<TypeAnnotation>);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct RecordDeclaration(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<RecordKeyDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `from: Number`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct RecordKeyDeclaration {
    #[resolve_field]
    pub key: WithSpan<ValueKeyNameWrapper>,
    #[resolve_field]
    pub type_: WithSpan<TypeAnnotation>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct VariantList(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<VariantDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `Between(Range)` or `All`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct VariantDeclaration {
    #[resolve_field]
    pub name: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    pub payload: Option<WithSpan<WrappedType>>,
}

/// `Page<Number>`: a name and, when written, its type arguments.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct TypeAnnotation {
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    pub arguments: Option<WithSpan<TypeArgumentList>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct TypeArgumentList(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `<T, E>`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
pub struct TypeParameterList(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<TypeParameterNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

pub struct TypeParameterNameWrapper(pub common_lang_types::TypeParameterName);
pub struct VariantNameWrapper(pub common_lang_types::VariantName);
```

`common_lang_types` gains `TypeParameterName` and `VariantName` (`string_key_newtype!`). The `#[resolve_position]` attributes, the `*Path` aliases and the `IsographResolutionNode` variants of the new nodes follow the pattern of `SelectionSet`. `parse_entity` (`crates/isograph_parser/src/parse_iso_literal.rs:265`) dispatches on `struct`, `enum` and `entity` in `parse_iso_literal_item` (`parse_iso_literal.rs:216`), each with `IsographSemanticToken::Keyword`. A struct needs a payload, a variant takes its payload in parentheses, and an opaque entity takes none, as in `iso_types_parser`. A directive list stays after the declaration; validation accepts none.

In PR 6, a type in a field header is `WithSpan<TypeAnnotation>` whose `arguments` the grammar never fills: `parse_type_annotation` (`crates/isograph_parser/src/variables.rs:79`) returns a `TypeAnnotation` with `arguments: None`. PR 7 fills them.

Conversion, in `isograph_parser::written`:

```rust
// from crates/isograph_parser/src/written.rs
/// `None` when a slot of the annotation did not parse.
pub fn written_type(annotation: &TypeAnnotation) -> Option<iso_types::WrittenType>;

/// `None` when a slot of the declaration did not parse.
pub fn written_entity_declaration(
    declaration: &EntityDeclaration,
) -> Option<iso_types::EntityDeclaration>;
```

Compiler. Two project-wide memos, as upstream validates in the project-wide memo `validate_entire_schema` (`../isograph/crates/isograph_schema/src/validate.rs:31-37`):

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

`field_selection_checks` calls `Fields::resolve_selection` for each selection with the enclosing field's `Field::scope` and the record type (the field's parent, then each returned `record`), then `Declarations::check_arguments`. In PR 6 the arguments are still the old values, so `check_arguments` is not called and the old argument checks stay; PR 8 calls it. A field declaration that is invalid in `iso_fields` gets its own error and no selection checks.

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
// from crates/isograph_compiler/src/schema.rs, after PR 6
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
    #[error("This header is written `{0}` in its canonical form, which the `iso` overload matches.")]
    NonCanonicalHeader(String),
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
// from libs/isograph-runtime/src/isoTypes.ts, after PR 6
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

LSP. Semantic tokens come from the parser: `Keyword` for `struct` and `enum`, `Type(Declaration)` for the declared name, `TypeParameter(Declaration)` and `TypeParameter(Reference)`, `EnumMember(Declaration)`, `ObjectKey` for a record key, `AngleBracket`. `IsographSemanticToken` gains `TypeParameter(DeclarationOrReference)` and `EnumMember(DeclarationOrReference)`, which map to the LSP types `typeParameter` and `enumMember` (`crates/isograph_lsp/src/semantic_tokens.rs:292-343`). Hover on an `EntityNameWrapper` in any `TypeAnnotation` shows the entity (`crates/isograph_lsp/src/entity_or_selectable.rs:42-48`), and on a built-in name shows "built-in type `String`". Go to definition on a type name leads to its declaration, on a type parameter to its declaration in the list, and on a built-in name to nothing. Upstream jumps from a type annotation to its entity (`../isograph/crates/isograph_lsp/src/goto_definition.rs:211-213`) and returns no hover for one (`../isograph/crates/isograph_lsp/src/hover.rs:158-159`).

Demo. `demos/presidents/src/data-layer/entities.ts:19` deletes `StringEntity`, because `String` is built in. `field String.uppercase to String` and `field Name.asString to String` keep their text; their parent and record type are the built-in `String`, which converts to `string`, the type that `StringEntity` was backed by.

### PR 7: type arguments in field headers

The user writes `field Root.pages(after: Option<Cursor>) to Page<Number>` and `field User.ids(ids: Array<Id<User>>)`. `parse_type_annotation` consumes an angle group after the name as a `TypeArgumentList`, each slot a `TypeAnnotation`. `SelectableDeclaration` keeps its fields; `variable_definitions[i].type_` and `target_type` are `WithSpan<TypeAnnotation>` from PR 6 and now carry arguments. A field's parent stays a bare name (PR 9). Errors map through `type_error_span` with a non-empty path. Hover and go to definition work on each name inside the arguments because each is a `TypeAnnotation` node.

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs
export type Root__pages__parameters = readonly [after: Option<Cursor>];
```

### PR 8: iso values

The user writes `paint(Size.Compact)`, `page(Option.Some(Cursor("a")))`, `range(Range { from: 1, to: 16 })`, `ids(Array[id])`, and sees each value error of iso-types-examples.md at the value that has it.

Parser. `NonConstantValue` (`crates/isograph_parser/src/arguments.rs:69-78`) keeps its name and becomes the iso value grammar (question 14):

```rust
// from crates/isograph_parser/src/arguments.rs, after PR 8
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = NonConstantValueParent<'a>, resolved_node = IsographResolutionNode<'a>)]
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

/// The text of an integer with its sign, `-0`, `9007199254740993`.
pub struct IntegerValue(pub common_lang_types::NumberLiteralText);
/// The text of a float with its sign, `1.5`, `1e10`.
pub struct FloatValue(pub common_lang_types::NumberLiteralText);

/// The type a list or a constructed value writes before its payload.
pub struct ValueType {
    #[resolve_field]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    pub arguments: Option<WithSpan<TypeArgumentList>>,
}

pub struct ListLiteral {
    #[resolve_field]
    pub type_: Option<WithSpan<ValueType>>,
    #[resolve_field]
    pub items: WithSpan<ListItems>,
}

pub struct ListItems(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

pub struct EntityValue {
    #[resolve_field]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    pub payload: WithSpan<ConstructorPayload>,
}

pub enum ConstructorPayload {
    /// `("a")`
    Wrapped(WrappedValue),
    /// `{ from: 1 }`, in source order.
    Record(ObjectLiteral),
}

pub struct WrappedValue(#[resolve_field] pub WithSpan<NonConstantValue>);

pub struct VariantValue {
    #[resolve_field]
    pub entity: WithSpan<ValueType>,
    #[resolve_field]
    pub variant: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    pub payload: Option<WithSpan<WrappedValue>>,
}
```

`NullValue` and `AstError::IntegerDoesNotFitI64` are removed. `ObjectLiteral` and `ObjectEntry` keep their names and are the record payload; an object without a type before it is a parse error, "Expected a value". `ListLiteral` gains its type. `IsographSemanticToken` gains `Float`; `Integer` and `Float` map to the LSP type `number`. Directive arguments use the same grammar (question 15).

```rust
// from crates/isograph_parser/src/written.rs
/// `None` when a slot of the value did not parse.
pub fn written_value(value: &NonConstantValue) -> Option<iso_types::Value>;
```

Compiler. `field_selection_checks` calls `check_arguments` with the parameters that `resolve_selection` returned. The composition of a plan reads `SelectionChecks` and lowers each argument with `javascript_value` and the parameter's type:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Integer(i64),
    Boolean(Boolean),
    Null,
    Object(BTreeMap<ValueKeyName, ArgumentValue<TVariable>>),
    List(Vec<ArgumentValue<TVariable>>),
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 8
pub type ArgumentValue<TVariable> = iso_types_typescript::JavaScriptValue<TVariable>;
```

`compose_selection` (`crates/isograph_compiler/src/execution_plan.rs:284`) replaces each `Variable` with the entrypoint's value through `map_variables`. `VariableTypeMismatch` and `UndeclaredVariableError` (`execution_plan.rs:198-215`) are removed, because `check_value` reports `VariableMismatch` and `UnknownVariable` on the declaration. `GrowingArgumentError` stays; its walk follows `Object` and `Array`. `ValueStep` (`crates/isograph_compiler/src/plan_error.rs:68-74`) gains `Payload`, and `ArgumentAddress` addresses an iso `ValueError` path: `Item(i)` is `Item(i)`, `Key(k)` is `Entry(k)` of the first entry with that key, and `Payload` is the wrapped value. `MissingArgument` is on the argument list, or on the selection's name when the list is not written. `ArgumentCount` is on the first extra argument. `ValidationError::MissingFieldArgument`, `TooManyFieldArguments` and `DuplicateObjectKey` are removed, because `ArgumentListError` and `ValueProblem::DuplicateKey` report them.

Artifacts and runtime. `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:204`) prints `JavaScriptValue::Object` and `Array` as the data kinds `Object` and `List`, and a literal as `Literal`. A number prints its text, with `-0` as unary minus applied to `0`. The runtime's `Literal` value loses `null`:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after PR 8
type ArgumentValue =
  | { readonly kind: 'Variable'; readonly index: number }
  | { readonly kind: 'Literal'; readonly value: string | number | boolean }
  | {
      readonly kind: 'Object';
      readonly value: ReadonlyArray<readonly [string, ArgumentValue]>;
    }
  | { readonly kind: 'List'; readonly value: ReadonlyArray<ArgumentValue> };
```

`push_argument_mismatches`, `argument_type`, `write_selection` and `write_value` (`crates/typescript_artifacts/src/iso.rs:205-345`), and `ArgumentMismatch` and `CheckedArguments` (`libs/isograph-runtime/src/isoTypes.ts:51-72`) are removed (question 16). The record-plan hash text (`crates/typescript_artifacts/src/names.rs`, `push_argument_value_text`) prints the new kinds.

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

### PR 9: a field's parent is a type, and the field's identity

The user writes `field Page<Number>.sum`, `field Option<Cursor>.after` and `field Option<Range>.after` and selects `sum` on a `Page<Number>` record. This PR changes `SelectableKey` (question 6) and has no type parameters yet.

Parser:

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
pub struct SelectableDeclaration {
    pub parent_type: WithSpan<EntityNameWrapper>,
    // ...
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after PR 9
pub struct SelectableDeclaration {
    #[resolve_field]
    #[parent_variant(SelectableDeclaration)]
    pub parent_type: WithSpan<TypeAnnotation>,
    // the other fields unchanged
}
```

`parse_type_dot_name` (`parse_iso_literal.rs:239`) reads a `TypeAnnotation` before the period for a field. An entrypoint keeps a bare name until PR 10.

Compiler:

```rust
// from crates/isograph_compiler/src/iso_types.rs
/// The key of `field`, from `Field::parent_key`.
pub fn selectable_key_of_field(field: &iso_types::Field) -> SelectableKey;
```

Callers: `iso_fields` (to key `field_selection_checks`), `field_selection_checks` (each `SelectionResolution::field`), `declared_field_keys` (`crates/isograph_compiler/src/schema.rs:198`), which lists every key from `iso_fields`. `field_declaration` (`crates/isograph_compiler/src/field_declaration.rs:34`) is keyed by `SelectableKey` in place of `EntityNameAndSelectableName`, and so are `field_argument_definitions`, `selectable_reader_selection_set`, `field_directive_set`, `selectable_kind` and `selection_set_target`. `source_selectable_definitions` matches by key.

Artifacts. `field_folder`, `artifact_path` and the name functions of `crates/typescript_artifacts/src/names.rs:31-69` read the key: `{E}/fields/{name}` and `{E}__{name}` for `ParentPattern::General`, `{E}/fields/{name}__{h}` and `{E}__{name}__{h}` for `Specific`, `$any/...` for `FieldOwner::EveryType`. The overload key is the canonical header (question 7):

```rust
// from crates/typescript_artifacts/src/iso.rs:193
literal: format!("field {}.{}", key.entity, key.selectable),
```

```rust
// from crates/typescript_artifacts/src/iso.rs, after PR 9
literal: canonical_header(declaration),
```

`canonical_header(&SelectableDeclaration) -> String` in `isograph_parser::format` prints the header up to the name in the formatter's spacing. `overload_order` (`iso.rs:383`) keeps a longer key ahead of any key that is its prefix. Go to definition and hover on a selection read `SelectionResolution::field` from `field_selection_checks`, so `after` on an `Option<Cursor>` leads to `field Option<Cursor>.after`.

### PR 10: type parameters, entrypoints with type arguments, and selecting into a parameter

The user writes every field declaration and selection of iso-types-examples.md, `entrypoint Page<Number>.sum`, and `ints { contains(5) }`.

Parser. `SelectableDeclaration` gains `parent_type_parameters: Option<WithSpan<TypeParameterList>>` (after `field`) and `type_parameters: Option<WithSpan<TypeParameterList>>` (after the name). `Selection` (`crates/isograph_parser/src/selections.rs:20-35`) gains `type_arguments: Option<WithSpan<TypeArgumentList>>` after its name. `EntrypointDeclaration` (`parse_iso_literal.rs:43-53`) changes `parent_type` to `WithSpan<TypeAnnotation>` and gains `type_arguments`.

```rust
// from crates/isograph_parser/src/written.rs
pub fn written_field_declaration(
    declaration: &SelectableDeclaration,
) -> Option<iso_types::FieldDeclaration>;
pub fn written_selection(selection: &Selection) -> Option<iso_types::Selection>;
```

Compiler. `field_selection_checks` takes the record type of a selection whose name is a parameter of the enclosing field from the parameter's type (question 13), and records it as `SelectionResolution` with `field` absent:

```rust
// from crates/isograph_compiler/src/iso_types.rs, after PR 10
pub enum SelectionTarget {
    Field(SelectableKey),
    /// A parameter of the enclosing field, which the selection set reads as
    /// its record.
    Parameter(VariableName),
}

pub struct SelectionResolution {
    pub target: SelectionTarget,
    pub resolved: iso_types::ResolvedSelection,
}
```

The field name `field` becomes `target` with a new type; that rename is part of question 13 and needs the user's approval with it.

`entrypoint_execution_plan` (`crates/isograph_compiler/src/execution_plan.rs:105`) is keyed by an `EntrypointKey { record: IsoType, field: SelectableKey }` built from the entrypoint's resolution. `ExecutionPlanStep` gains a target for a parameter:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after PR 10
pub enum ExecutionPlanStepKind {
    Field(SelectableKey),
    /// Runs `nested` on the value of the argument as the record.
    RecordOfArgument(ArgumentValue<PlanVariable>),
}
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after PR 10
/**
 * Runs the plan of `nested` with the value of `argument` as its record, and
 * appends the object of each selection set.
 */
type ConstructRecordOfArgumentStep = {
  readonly kind: 'ConstructRecordOfArgument';
  readonly argument: ArgumentValue;
  readonly nested: () => NestedPlan;
};
```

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

`module.rs` gains generic type aliases, generic declared functions, and function types with type parameters. The babel and swc plugins match `field` followed by `<` or whitespace, and compute an entrypoint's path by question 8. Hover on a selection shows `ResolvedSelection::type_arguments` and the record type.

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

`President`'s backing type has `readonly name: Name`, `fakeEndpoint.ts` builds it with `make<Name>(...)`, and `field President.name to Name` returns `applyDirectly(self.name, self.name)` unchanged. `Root.predecessor` and `Root.successor` become one field:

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
