# Iso types integration

Isograph checks every type and value in an iso literal with the iso type system of [iso-types.md](iso-types.md) ([iso-types-examples.md](iso-types-examples.md), [iso-types-algorithms.md](iso-types-algorithms.md), PRs #1203 to #1207), generates TypeScript from the iso types, and the presidents demo uses the built-in types. This doc holds the design questions, the small extracted PRs, the parser of the iso syntax (#1224), the tests of the iso type crates (#1203), and the PRs on #1207 that bring the iso types into the compiler, the artifacts, the plugins, the LSP and the demo.

The stack, bottom first:

- The extracted PRs E1 to E7, each a change that reviewers can approve on its own.
- #1224: `isograph_parser` parses the iso syntax, and its `written` module converts the parse to the written forms of `iso_types`, which this PR adds as data. Its tests pass.
- The extracted PRs E8 and E9, which read the nodes that #1224 adds.
- #1203: the iso type crates with `todo!()` bodies, and their tests, which parse their fixtures through #1224. Each test that reaches a `todo!()` body is marked `#[should_panic(expected = "not yet implemented")]` until the commit that makes it pass.
- #1205 to #1207: `iso_types` and `iso_types_typescript`, as iso-types.md describes them.
- PRs 1 to 9 below.

#1224 is written out in full below, and the API of #1205 to #1207 is in iso-types.md. PRs 1 to 9 give the types, the signatures and the user-visible behavior of each PR.

The decisions of the iso type stack that this doc takes as settled, in addition to iso-types.md:

- Every struct and every generic enum carries a required brand, `readonly [nominal]: readonly ['Name', (value: T1) => T1, ..., (value: Tn) => Tn]`, which is invariant in each type argument: `type Option<T> = (...) & { readonly [nominal]: readonly ['Option', (value: T) => T] }`. A non-generic enum has no brand: `{ readonly kind: 'Size.Compact' }`.
- A wrapper whose payload is written `String`, `Number` or `Boolean` is a branded primitive: `type Cursor = string & { readonly [nominal]: readonly ['Cursor'] }`, and its runtime value is the raw string. Another wrapper is `{ kind, value } & brand`. A record is `{ kind, ...keys } & brand`, and a record key named `kind` is an error.
- A value of a branded type that a user writes in TypeScript is built with `brand<T>(value)`, which `libs/isograph-runtime` exports with the type-only `nominal` symbol. Generated artifacts never call `brand` (question 10).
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
- `__isograph/types.ts` exports a TypeScript alias for every declared entity and for `Option`, `Result` and `Never`. A field's `parameters`, `self` and record types use them. A function builds a value of a branded type with `brand`.
- `iso.ts` no longer checks literal arguments in TypeScript. The iso type check has decided before TypeScript runs.

## Design questions

Each question has the options, what each changes and breaks, and the held option. The held option is upstream's behavior unless a reason to deviate is stated. Upstream paths are in `../isograph` (commit `262ee53df`). A question that the user decided says so and keeps only the decision.

### 1. Which parser reads the types, values and declarations inside an iso literal

Decided: `isograph_parser` parses the types, values and `entity`, `struct` and `enum` declarations of an iso literal with its own grammar functions over the chunk tree, into spanned AST nodes that derive `ResolvePosition` and record semantic tokens (#1224). Its module `written` converts the AST to the written forms of `iso_types`. No other parser of the iso syntax exists, and the iso type crates have no grammar: `iso_types_tests` parses its fixtures with `isograph_parser` and the conversion.

Upstream has one parser too. The iso literal parser parses type annotations (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-874`) and values (`parse_iso_literal.rs:593-688`) itself, and the semantic tokens come from that parser (`../isograph/crates/isograph_lang_parser/src/peekable_lexer.rs:73-74`).

### 2. `<` and `>`

Decided: `<` and `>` are a fourth `BracketKind`, `Angle` (E2). `>>` lexes as two `>` tokens and closes two groups. A comma inside `<...>` is inside the group, so the chunker (`crates/isograph_parser/src/chunk.rs:33-42`) does not split `Result<A, B>` in `field Root.Pairs(r: Result<A, B>)`. A type argument list and a type parameter list are chunked levels with the recovery that every other list has. An unclosed `<` is a bracket error. Upstream lexes neither character: both are `Error` tokens (`../isograph/crates/isograph_lang_parser/src/token_kind.rs:7-89`), and upstream has no generics. Nothing else in the iso grammar uses `<` or `>`, so the bracket reading has no conflict.

### 3. One invalid declaration and the rest of the project

`validate_declarations` returns `Result<Declarations, NonEmpty<DeclarationError>>`, and `validate_fields` returns `Result<Fields<'_>, NonEmpty<FieldError>>`. One invalid `struct` anywhere means that no field, value or selection in the project can be checked, and no artifact can be generated.

AGENTS.md ("Validate on demand"): invalid input does not break anything that does not depend on the invalid part. Upstream reports a duplicate field as a diagnostic and keeps going (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`).

- Option A: keep all-or-nothing. It breaks "Validate on demand".
- Option B: both functions return the valid part with the errors. A type that names a declaration with an error gets `TypeProblem::InvalidDeclaration`, and a selection whose only fields of that name have errors gets `SelectionError::InvalidField`, so the reader learns the cause and not "no type is named".

Decided: B (#1205 and #1206). A type that names a declaration that did not convert because of a parse error gets `InvalidDeclaration` too (decision V).

### 4. A name declared twice

Decided: the first declaration of a name wins, and each later declaration of the name gets the error. Go to definition on a use of the name returns every declaration. The rule holds for every definition in i2: an entity, a field, and an `entity`, `struct` or `enum` declaration of the iso types. Two fields of one name whose parents overlap follow it too: the first wins, and the later one gets `Overlap`, with the earlier declaration as related information. The rule covers the argument definitions of a field and the aliases of a selection set too: the reader uses the first argument definition or selection of a name, and validation reports the error on each later one. Validation counts the arguments of a selection against the same first argument definitions that the plan reads, so `field Query.a(size: Int, size: ID)` takes one argument, and `a(1, 2)` passes too many in validation and in the plan.

First is source order: the paths of the source files ordered by their text, then the start of the literal in its file, which `IsoLiteralStartIndex` gives. Both are deterministic. `source_file_paths` (`crates/isograph_compiler/src/database.rs:148-164`) returns a `BTreeSet<RelativePathToSourceFile>`, and an interned path compares by its text: `StringId`'s `Ord` compares `as_str` (`relay-crates/intern/src/string.rs:136-140`). The set already orders the paths by their text, and E1 does not change it.

Today no definition wins: `unique_definition` (`crates/isograph_compiler/src/schema.rs:68-79`) returns `Duplicated` for every definition of the name, and mental-model.md, "Sources", says "A definition never hides or replaces another definition of the same name". E1 changes both. Upstream keeps the first definition too (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`). `iso_types` validates the earlier of two declarations of one name and reports `Redeclared` on the later one (iso-types-algorithms.md step 3), which is this rule.

### 5. The memo of `Fields` cannot borrow the memo of `Declarations`

`Fields<'a>` holds `&'a Declarations`. pico stores a memo's owned result, so a memo cannot return a value that borrows another memo's result (pico.md, "Memos return owned values; borrows are plain functions").

- Option A: `Fields` owns its data and `resolve_selection` takes `&Declarations` as a parameter (#1206).
- Option B: one memo returns both, as a struct holding `Declarations` and a `Fields` that borrows it. That struct references itself, which Rust does not allow without `unsafe` or a crate for self-referencing structs.
- Option C: do not memoize `Fields`; every caller validates every field again. Every selection check then costs a validation of the whole project.

Held: A.

### 6. The identity of a field

A `SelectableKey { entity, selectable }` (`crates/isograph_compiler/src/validation.rs:132`) names one declaration today. After the iso type stack, `field Option<Cursor>.after` and `field Option<Range>.after` are two declarations. The key names the step of a plan (`StepKey`, `crates/isograph_compiler/src/execution_plan.rs:56-60`), the artifact folder `{entity}/fields/{name}` (`crates/typescript_artifacts/src/names.rs:62-69`), the TypeScript names `{entity}__{name}__param` (`names.rs:31-56`), the `iso()` overload key `field {entity}.{name}` (`crates/typescript_artifacts/src/iso.rs:193`), the entrypoint import that the babel and swc plugins build, and go to definition.

Upstream keys a selectable by `(EntityName, SelectableName)` (`../isograph/crates/common_lang_types/src/entity_and_selectable_name.rs:6-9`). Its artifact path is `Type/field/file` (`../isograph/crates/common_lang_types/src/path_and_content.rs:31`), and the plugins compute `/__isograph/${type}/${field}/${artifactType}.ts` from the literal (`../isograph/libs/isograph-babel-plugin/compileTag.js:125`). Upstream has no case to disambiguate.

Decided: the key adds the parent as written, made canonical, and the folder and the TypeScript names spell the canonical parent arguments in a readable encoding.

- Each parent type parameter is replaced by its position, `$0`, `$1`. The encoding reads `Field::parent_key`, a `ParentKey` whose `Position` variant is a parent type parameter, and writes `$` followed by the position; it reads no text of a type parameter. The overlap check guarantees that two fields of one name on one entity have different canonical parents, so the key is unique.
- A parent that is the entity applied to distinct parent type parameters (`User`, `Page<$0>`, `Array<$0>`) is general. It overlaps every other parent of that entity, so its field is the only field of that name on the entity, and its key, folder and names are unchanged.
- Every other parent is specific. Its arguments are encoded in prefix notation: each type is `$` followed by its name, then its arguments, each encoded the same way. A parent type parameter is the type `$0`, `$1`, ..., so it is encoded as `$` followed by `$` and its position: `$$0`, as in `either$$0$$0`. No brackets or commas are needed, because every type name has a known arity. Iso names cannot contain `$`, so the encoding is injective within one compile.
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
// from crates/isograph_compiler/src/validation.rs, after PR 6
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

Decided: the key is the header up to the field's name in its canonical spacing, `field<T> Page<T>.contains`, with the type parameter names as written. The formatter (`crates/isograph_parser/src/format.rs`) writes headers in the canonical spacing (#1224), and nothing else reports a header that is not canonical. A literal written `field<T> Page< T >.contains` matches no overload until it is formatted, as `field  Root.president` with two spaces does today and as upstream does.

### 8. Entrypoints of generic fields

`entrypoint Root.GalleryPage` names an entity and a field. The record type of an entrypoint is the entity (iso-types-algorithms.md step 5). An entrypoint of `field Page<Number>.sum` or `field Root.printId<T>(id: Id<T>)` needs a full record type and the field's own type arguments.

Decided: an entrypoint writes a type for its record and the field's own type arguments, like a selection: `entrypoint Page<Number>.sum`, `entrypoint Root.printId<User>`. Resolution is `resolve_selection` with the record type and a `Selection` without arguments. Every entrypoint's artifacts are in one folder with one rule: `{Type}/entrypoints/{name}{arguments}`, where `{Type}` is the name of the record type and `{arguments}` encodes the record type's arguments and then the field's own type arguments as question 6 does (each type is `$` followed by its name, then its arguments). An entrypoint has no type parameters, so no `$0` appears.

```text
// the folder of each entrypoint's entrypoint.ts and execution_plan.ts
entrypoint Root.GalleryPage      -> Root/entrypoints/GalleryPage
entrypoint Page<Number>.sum      -> Page/entrypoints/sum$Number
entrypoint Root.printId<User>    -> Root/entrypoints/printId$User
entrypoint Option<Cursor>.after  -> Option/entrypoints/after$Cursor
entrypoint Number.describe       -> Number/entrypoints/describe
```

The compiler and the babel and swc plugins compute the folder from the text of the literal, the same way: the first name of the header is `{Type}`, the name after the period is `{name}`, and every other name of the header, in order, is written as `$` followed by the name. The encoding of a valid entrypoint is injective, because the entity's arity says how many of the encoded types are the record's. The folder does not depend on which field declaration the entrypoint resolves to, which the plugins cannot know. E7 moves today's entrypoints to `{Type}/entrypoints/{name}`; PR 8 adds the arguments.

### 9. What `iso_types_typescript` returns

`iso_types_typescript` returns `String`. `typescript_artifacts` builds a TypeScript AST (`crates/typescript_artifacts/src/module.rs:94-120`), prints it with swc (`crates/typescript_artifacts/src/swc.rs:184`), and derives each import from the names the AST references (`crates/typescript_artifacts/src/imports.rs`).

- Option A: strings, and `typescript_artifacts` adds a verbatim type node. swc has no node for raw type text, the imports of the aliases and of the entity exports that a string names must be found by a second walk over the `IsoType`, and the printer no longer formats those types.
- Option B: `typescript_artifacts` converts `IsoType` to its own AST with the rules of `iso_types_typescript`. The conversion rules then exist twice.
- Option C: `iso_types_typescript` returns structured TypeScript (`TypeScriptType`, `TypeScriptDeclaration`, `JavaScriptValue<V>`), each with a `Display` that prints the text its tests assert. `typescript_artifacts` maps each variant to its own AST with an exhaustive match and takes the imports from the same tree.

Decided: C (#1207). Upstream prints TypeScript types as strings (`../isograph/crates/artifact_content/src/format_parameter_type.rs:5-66`). i2 deviates because its artifacts are an AST printed by swc.

### 10. Literal arguments in an execution plan

Decided: a plan stores each literal argument as plain data, with no `brand` call. A plan step holds its arguments as data, `{ kind: 'Literal' | 'Variable' | 'Object' | 'List' }` (`libs/isograph-runtime/src/executionPlan.ts:104-114`), and the runtime substitutes the entrypoint's variables and builds the values (`executionPlan.ts:336-350`). The compiler lowers each checked value to the JavaScript shape of its type (a branded primitive to the raw primitive, a record to `{ kind, ...keys }`, a variant to `{ kind }` or `{ kind, value }`, an array to a list), as `JavaScriptValue<PlanVariable>`, and the plan prints it as the existing data kinds. `brand<T>` cannot read `T` at run time, so it is the identity at run time, and data that has the value's shape is the value. The runtime is unchanged except that `null` leaves the `Literal` kind (E3). Upstream generates argument values as data too (`../isograph/libs/isograph-react/src/core/read.ts:586-599` reads them through `generateChildVariableMap`).

#1207's value converter is `javascript_value(declarations: &Declarations, value: &Value) -> JavaScriptValue<VariableName>`, which reads the declaration of the struct that a wrapper or a record value names, and its `Display` is what the tests assert. A `kind` is `JavaScriptValue::Kind`, which holds the entity name and the variant name, a number is `JavaScriptValue::Number`, which holds the `prelude::NumberLiteral` of the integer or the float from PR 4 on and prints its text, and an object is keyed by `TypeScriptMemberKey`, as a TypeScript object type is. No generated file calls `brand`. `brand`, `Unbranded` and `nominal` stay in `libs/isograph-runtime/src/isoTypes.ts`: `brand` and `Unbranded` are read by TypeScript that a user writes, such as `brand<Name>(body.name)` in a field function of the demo (PR 9), and `nominal` by every generated brand. The value lines of the TypeScript section of iso-types-examples.md print that data (`Cursor("abc") -> 'abc'`).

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

Decided: `null` is an ordinary variable name (E3), and `true` and `false` stay lowercase booleans. The rest is the iso grammar (#1224). The integer range check leaves the parser in E5 (`ValidationError::IntegerDoesNotFitI64`), and PR 4 replaces it with the iso check. `ValidationError::LiteralArgumentName` keeps rejecting a parameter named `true` or `false` and accepts one named `null` (E3). The deviation from upstream is the iso type design.

The escapes of a string are the isograph lexer's (`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, `\uXXXX`, `crates/isograph_parser/src/token_kind.rs:113-133`). Each of them is also an escape of a JavaScript single-quoted string, so the text between the quotes converts unchanged, with each unescaped `'` escaped.

### 14. Directive arguments

Directives take the same value grammar today (`crates/isograph_compiler/src/directive_set.rs:91-120`). Held: they take the iso value grammar, and `DirectiveDeserializer` reads only what a directive takes today: strings, booleans, and integers. An integer reads as the exact `Number` that it writes, by the iso `Number` rule of `iso_types::exact_number`, and an integer that the nearest `Number` differs from is `DirectiveSetError::InexactInteger(Span)`, which validation reports as `ValidationError::InexactInteger` at the integer. A list, a float, a variable and a constructed value deserialize as an error, because no directive takes one. The alternative, a second value grammar for directives, keeps a grammar alive only for directives.

### 15. TypeScript checks of literal arguments

Decided: literal arguments in iso syntax are checked in Rust, and the TypeScript checks are removed. `iso.ts` checks each literal argument against the parameters type today (`ArgumentMismatch`, `CheckedArguments`, `crates/typescript_artifacts/src/iso.rs:205-299`, `libs/isograph-runtime/src/isoTypes.ts:51-72`). PR 4 removes both runtime types and `push_argument_mismatches` in the same PR that makes the Rust check report every case they reported, because `push_argument_mismatches` compares the plain data of a checked value with the branded parameter type and rejects it: `'x'`, the data of `Cursor("x")`, is not a `Cursor` in TypeScript, and neither is a record without its brand. No PR of the stack holds the Rust check without the removal. Upstream checks arguments in Rust (`../isograph/crates/isograph_schema/src/validate_argument_types.rs:143`, `value_satisfies_type`).

### 16. Plugin-provided entities

mental-model.md: "Until the plugin interface exists, no plugin provides an entity or a selectable, and iso literals are the only definitions." `crates/graphql_schema_parser` has no dependent.

Held: the declarations and fields that the compiler hands to `iso_types` come from iso literals, through `source_iso_literal_items` (`crates/isograph_compiler/src/schema.rs:335-356`). The memos `iso_declarations` and `iso_fields` are the single place that would iterate sources when the source trait exists. This integration does not design that trait.

### 17. mental-model.md and the invariants

mental-model.md says that a type in iso is an entity name with no list or non-null wrapper, that a nullable type is an entity backed by `number | null`, that TypeScript checks a literal argument against the backing type, and that a selectable is identified by `(parent, name)`. The iso type system replaces all four. Held: E6 rewrites "Entity", "EntityDeclaration", "Selectable", "Arguments" and the examples of mental-model.md before any code.

"The framework is dumb" holds. The runtime and the generated code still know nothing about the values that fields return: a `to Option<T>` field's function returns what it wants, and `constructRecord` receives whatever the function passes, untouched. The compiler knows the shape of argument literals, which the framework itself writes into plans. "No network protocol" is untouched. "Generated artifacts are plain object literals and types" holds by question 10.

### 18. Demos

Decided: `demos/presidents` is the only demo. `entity String` becomes an error (`ReservedName`) in PR 1, so PR 1 deletes it. `entity Int` stays valid as an opaque entity until PR 3 replaces it with `Number`, below PR 4, which rejects a literal of an opaque entity. PR 3 makes the required changes, and PR 9, which reviewers can approve on its own, shows the new features: `struct Name(String)` in place of `entity Name`, and `field Root.neighbor(number: Number, side: Neighbor) to President` with `enum Neighbor { Predecessor, Successor }` in place of `Root.predecessor` and `Root.successor`, so that a plan carries an enum literal.

### 19. `IsographSemanticToken::BooleanOrNull`

Decided: the token is renamed `Boolean` (E4), directly after E3 makes `null` a variable, from which point the token covers `true` and `false` only.

## Decisions of the restructure

The user decided each of these questions, which come from moving the whole iso grammar into #1224.

- R. A reader outside the parser reports `ValidationError::UnsupportedIsoSyntax` for syntax that #1224 parses and no PR checks yet (#1224, "Syntax that no reader checks yet"). Each later PR removes the variants of `IsoSyntax` it checks, and PR 8 removes the error. No syntax is ignored silently.
- V. `validate_declarations` takes the names of the declarations that did not convert, `invalid_names: &[EntityName]`, and a type that names one gets `TypeProblem::InvalidDeclaration`, as for a declaration with a validation error (question 3).
- T. The parser records `Type(Reference)` for every name in a type, because it does not resolve names (AGENTS.md, "Validate on demand"), so a type parameter reference is colored as a type.
- W. `written` returns `None` for a node with any parse error under it, including a slot that parsed with leftover `extra`, so that no check reads text that the user did not write.
- P. #1224 is below #1203. The parser PR has its own passing tests: the tests of the parser of the previous stack, per-slot recovery, trailing commas, `ResolvePosition`, semantic tokens and formatting. #1203 holds the tests of the iso type crates, which parse their fixtures through #1224. Neither PR has a stub.
- B. `EntityDeclaration` holds its payload as `body: Option<WithSpan<EntityBody>>`. `None` is the absent body of an opaque entity. The `ResolvePosition` derive supports only enum variants with one unnamed field (`crates/resolve_position_macros/src/resolve_position_macro.rs:363-373`).
- O. mental-model.md orders the definitions of a name by path text, then position (E1).
- F. The changes to the iso type crates that the integration needs (`Fields` without a borrow, validation that returns the valid part, `Redeclared` on later declarations only, keys for pico and the parent key, structured TypeScript and `javascript_value`) are part of #1205 to #1207, and iso-types.md describes them there.

Decisions on PR 1:

- An entrypoint keeps `ValidationError::UnknownEntity` and `UnknownSelectable` until PR 8, because no iso type check resolves an entrypoint before PR 8. PR 8 removes both, because entrypoints then resolve through `iso_types`.
- `validate_fields` takes the names of the field declarations that did not convert, `invalid_names: &[FieldName]`, as decision V does for declarations (#1203 and #1206). `iso_fields` passes the names of the field headers with a parse error and of the fields with `UnsupportedIsoSyntax`, so that a selection of one has `SelectionError::InvalidField`.
- The message of `FieldOverlap` holds no index. The compiler maps `other` to the earlier declaration's location and shows it as related information of the diagnostic. For fields, the later of two fields whose parents overlap gets `Overlap` (question 4).
- `module.rs` gains generic type aliases in PR 1, because `types.ts` prints `Option<T>`, `Result<T, E>` and the generic structs.
- `RecordPlanKey.entity` stays an `EntityName`, the outermost name of the type after `to`, until a type parameter can be that type (PR 8), because nothing produces `$any` before then.
- A `struct` or `enum` literal has an `iso()` overload keyed by its header, `'struct Cursor'` or `'enum Size'`, that returns `void`.
- A field's parent may be any type, a built-in type such as `String` included, with no special case: `field String.uppercase to String` in the demo is valid, and the LSP reads a built-in name as a record type for hover, go to definition and completion. Isograph ships no fields on the built-in types.

## Extracted PRs

Each extracted PR is one commit that reviewers can approve without the rest of the stack. They are at the bottom of the stack, in this order, below #1224:

1. E1: the first definition of a name wins.
2. E2: `<` and `>` are a bracket kind.
3. E3: `null` is an ordinary variable name.
4. E4: `IsographSemanticToken::BooleanOrNull` is `Boolean`.
5. E5: an integer value holds its text, and its range check moves from the parser to validation.
6. E6: mental-model.md describes the iso types.
7. E7: every entrypoint's artifacts are in `{Type}/entrypoints/{name}`.

E8 and E9 are directly above #1224, in this order, because each reads nodes that #1224 adds:

8. E8: find references lists every name in a type annotation and in an entity declaration.
9. E9: `isograph_parser` writes the canonical header of a field declaration.

Two candidates stay inside the PR that needs them. `TypeParameterName` and `VariantName` in `common_lang_types` have no reader before #1224, and "We do not have anything we do not use" rules out a PR that adds them alone, so #1224 adds them. Removing `ArgumentMismatch` and `CheckedArguments` would leave literal arguments unchecked until the iso value check exists, so PR 4, which adds that check, removes them (question 15).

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

pub fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<Definitions<Entity>>;

pub fn selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    selectable_name: SelectableName,
) -> Option<Definitions<Selectable>>;
```

Both become `pub`, because go to definition in `isograph_lsp` lists every definition.

`DefinitionsError` and `unique_definition` are removed. `entity_named` and `selectable_named` keep their signatures and return the first definition, or the `UnknownEntityError` or `UnknownSelectableError` diagnostic when there is none. `duplicate_entity_error` and the duplicate check of `selectable_declaration_errors` (`crates/isograph_compiler/src/validation.rs:204-245`) report `DuplicateDefinition` on a declaration whose `DefinitionLocation` is in `later`, and on no other. Each other match on `DefinitionsError` (`validation.rs:326`, `:342`, `:353`, `:426`, `:443`, `crates/isograph_compiler/src/field_declaration.rs:71`) reads the first definition where it read `Ok`, and has no `Duplicated` arm. `field_declaration` returns `Option<FieldDeclaration<_>>` in place of `Result<_, DefinitionsError>`, `field_declaration_diagnostic` takes only the field, and `selectables_for_entity` returns `DiagnosticResult<Vec<Selectable>>`, the first definition of each name, in place of a `Result` per selectable. Completion offers each field once, with its first definition, and the completion item of a duplicated field is removed.

Source order is the order of `source_iso_literal_items`, which walks `source_file_paths` and, in each file, the literals in the order of `extract_iso_literals`. `source_file_paths` keeps its `BTreeSet<RelativePathToSourceFile>`, which orders by the text of each path, because an interned path compares by its text.

`DefinitionLocation` gains one constructor, which the entity, the selectable and the check of a later definition use:

```rust
// from crates/isograph_compiler/src/schema.rs, after E1
impl DefinitionLocation {
    /// The location of the name of a definition in an iso literal.
    pub(crate) fn of_name(
        path: RelativePathToSourceFile,
        literal_start: IsoLiteralStartIndex,
        name: span::Span,
    ) -> Self;
}
```

`field_argument_definitions` (`crates/isograph_compiler/src/field_declaration.rs`) returns the first argument definition of each name, and `reader_selection_set` keeps the first selection of each alias. `DuplicateArgumentDefinition` and `DuplicateResponseName` stay validation errors on each later one. `ReaderSelectionSetError::DuplicateAlias` and `DuplicateAliasError` are removed.

The argument count check of validation reads `field_argument_definitions`, the list that the plan reads, in place of the declaration's slots:

```rust
// from crates/isograph_compiler/src/validation.rs
fn field_argument_errors<'a>(
    field: SelectableKey,
    declaration: &'a SelectableDeclaration,
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a;

fn missing_field_arguments<'a>(
    field: SelectableKey,
    declaration: &'a SelectableDeclaration,
    selection: &'a Selection,
) -> impl Iterator<Item = MissingFieldArgument> + 'a;
```

```rust
// from crates/isograph_compiler/src/validation.rs, after E1
fn field_argument_errors<'a>(
    field: SelectableKey,
    declared: &'a DiagnosticResult<Vec<ArgumentDefinition>>,
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a;

fn argument_count_errors<'a>(
    field: SelectableKey,
    declared: &'a [ArgumentDefinition],
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<ValidationError>> + 'a;

fn missing_field_arguments<'a>(
    field: SelectableKey,
    declared: &'a [ArgumentDefinition],
    selection: &'a Selection,
) -> impl Iterator<Item = MissingFieldArgument> + 'a;
```

When `field_argument_definitions` returns `Err`, `field_argument_errors` reports no count error, and the error of the declaration is reported at the declaration. `declared_variables` and `definition_slots` are removed.

LSP. `EntityOrSelectable` keeps `definition` (`crates/isograph_lsp/src/entity_or_selectable.rs:17`), which `crates/isograph_lsp/src/references.rs:61` reads, and gains `definitions(&self, db, client) -> Vec<DefinitionLocation>`, which returns the locations of `entity_definitions` or `selectable_definitions` of the name in source order. `definition_at_lsp_position` returns `Vec<DefinitionLocation>`, and `crates/isograph_cli/src/adapter.rs:69-72` answers `GotoDefinitionResponse::Array` with one location per definition. Hover shows the first definition. Upstream returns one location (`../isograph/crates/isograph_lsp/src/goto_definition.rs:211-213`) because its first definition is the only one it keeps.

The tests `a_duplicated_entity_is_an_error_on_every_definition` and `a_duplicated_field_is_an_error_on_every_definition` (`crates/isograph_lsp/src/file_diagnostics.rs:645`, `:672`) become `a_duplicated_entity_is_an_error_on_each_later_definition` and `a_duplicated_field_is_an_error_on_each_later_definition`. In one file, each asserts that the error starts at the second definition's name. Across files, each asserts that the definitions in `src/b.ts` have no error and that each definition in `src/z.ts`, whose path text sorts later, has the error.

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

`IsographLangTokenKind` gains `#[token("<")] LessThan` and `#[token(">")] GreaterThan`, which `SplitToken::from` maps to `BracketToken::Open(BracketKind::Angle)` and `BracketToken::Close(BracketKind::Angle)`. `BracketKind::opening` and `closing` return `"'<'"` and `"'>'"`. `LessThan` and `GreaterThan` have no display string, because no error names a bracket token kind. No grammar function reads an angle group yet, so a literal that writes `<T>` reports the existing "Expected ..." error, spanning the group. An unmatched `<` or `>` is a bracket error, and a leftover `<` or `>` is colored as a bracket instead of an error. Upstream has no angle brackets (question 2).

Directly below E2, a separate commit removes the display strings of the six existing bracket variants of `IsographLangTokenKind`, which nothing reads, and the test that read two of them.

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

`NonConstantValue::Null`, `NullValue`, `NullValuePath`, `IsographResolutionNode::NullValue`, `ArgumentValue::Null` (`crates/isograph_compiler/src/field_declaration.rs`) and the `null` of the runtime's `Literal` value (`libs/isograph-runtime/src/executionPlan.ts:104-114`) are removed. `LiteralArgumentName` (`crates/isograph_compiler/src/validation.rs:46`, `:309`) rejects `true` and `false` and accepts `null`, and its message is "Naming variables `true` or `false` is not allowed." `DirectiveDeserializer` (`crates/isograph_compiler/src/directive_set.rs:163`) loses its `visit_none` arm. `Expectation::Value` reads "a value, like foo, 42, \"bar\", true, false, or an object literal". mental-model.md, "Arguments", drops `Null` from `ArgumentValue` and states that `null` in value position is a variable name and that `true` and `false` are the only literal names.

### E4: `IsographSemanticToken::BooleanOrNull` is `Boolean`

A rename, with no other change: `crates/isograph_parser/src/semantic_token.rs`, `arguments.rs`, the LSP mapping in `crates/isograph_lsp/src/semantic_tokens.rs`, and the tests that name the token in `crates/isograph_parser/src/selections.rs`, `crates/isograph_parser/src/parse_iso_literal.rs` and `crates/isograph_lsp/src/semantic_tokens.rs`. `graphql_schema_parser` keeps `BooleanOrNullKeyword`, because `null` is a GraphQL keyword.

### E5: an integer value holds its text

The parser records an integer as `prelude::IntegerLiteral`, the text with its sign and the nearest `f64`, and validation, which answers whether the value fits the plan's integer, reports the range error.

```rust
// from crates/isograph_parser/src/arguments.rs
pub struct IntegerValue(pub i64);
```

```rust
// from crates/isograph_parser/src/arguments.rs, after E5
pub struct IntegerValue(pub IntegerLiteral);
```

```rust
// from crates/prelude/src/number_literal.rs, new in E5
/// A number without a fraction and without an exponent, as written with its
/// sign, `5`, `-0` or `9007199254740992`, and the `f64` nearest to it.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct IntegerLiteral {
    text: String,
    /// The bits of the `f64`, so that the literal derives `Eq`.
    value: u64,
}

impl IntegerLiteral {
    /// `None` when `text` is not an optional `-` and digits without a
    /// leading zero.
    pub fn new(text: String) -> Option<IntegerLiteral>;
    pub fn text(&self) -> &str;
    pub fn value(&self) -> f64;
}
```

`IntegerLiteral::new` is the only constructor, and `common_lang_types` gains nothing. `parse_integer_value` calls it and reports `AstError::NotANumber` ("This is not a number.") at a token whose text it rejects, which the isograph lexer never produces. `AstError::IntegerDoesNotFitI64` is removed, and `ValidationError` gains `IntegerDoesNotFitI64` with the same message, reported at the integer by the literal walk of `crates/isograph_compiler/src/validation.rs:520-540`. The walk parses the text as an `i64`, because an `f64` cannot answer whether an integer fits an `i64` exactly. `ArgumentValue::Integer` holds the `IntegerLiteral`, which `argument_value` copies from the parse. `Expression::Integer` and `TypeScriptType::IntegerLiteral` (`crates/typescript_artifacts/src/module.rs`) hold it too, and swc prints a number literal whose value is the literal's value and whose raw text is the literal's text, so nothing parses the text again. `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:204`) prints `-0` as unary minus applied to `0`. `push_argument_value_text` and `write_value` write the text. `DirectiveDeserializer` parses the text with `i64::from_str`. Its error type becomes `DirectiveSetError`, which implements `serde::de::Error` and gains `IntegerDoesNotFitI64(Span)`, the span of the integer that does not fit, and validation reports it as `ValidationError::IntegerDoesNotFitI64` at that span. PR 4 replaces `ValidationError::IntegerDoesNotFitI64` with the iso check (`InexactInteger`).

### E6: mental-model.md describes the iso types

A doc change that ships without review. It describes `entity`, `struct` and `enum` declarations, a selectable whose parent and target are iso types, arguments as iso values checked by Isograph, and the identity of question 6. It rewrites "Entity", "EntityDeclaration", "Selectable", "Arguments" and the examples (question 17).

### E7: every entrypoint's artifacts are in `{Type}/entrypoints/{name}`

The user writes `entrypoint Root.GalleryPage` and sees its `entrypoint.ts` and `execution_plan.ts` in `__isograph/Root/entrypoints/GalleryPage/`, in place of `__isograph/Root/fields/GalleryPage/`. The field's own artifacts (`param_type.ts`, `parameters_type.ts`, `output_type.ts`) stay in `Root/fields/GalleryPage/`.

```rust
// from crates/typescript_artifacts/src/names.rs, after E7
/// An artifact in the folder `{Type}/fields/{name}` of a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::enum_variant_names,
    reason = "each variant is named after the artifact file that it stands for"
)]
pub(crate) enum FieldArtifact {
    ParamType,
    ParametersType,
    OutputType,
}

impl FieldArtifact {
    fn stem(self) -> &'static str {
        match self {
            FieldArtifact::ParamType => "param_type",
            FieldArtifact::ParametersType => "parameters_type",
            FieldArtifact::OutputType => "output_type",
        }
    }
}

/// An artifact in the folder `{Type}/entrypoints/{name}` of an entrypoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntrypointArtifact {
    Entrypoint,
    ExecutionPlan,
}

impl EntrypointArtifact {
    fn stem(self) -> &'static str {
        match self {
            EntrypointArtifact::Entrypoint => "entrypoint",
            EntrypointArtifact::ExecutionPlan => "execution_plan",
        }
    }
}

/// The path is relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, artifact: FieldArtifact) -> String {
    format!("{}.ts", artifact_module(key, artifact))
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn artifact_module(key: SelectableKey, artifact: FieldArtifact) -> String {
    module_in_folder(key, "fields", artifact.stem())
}

/// The path is relative to the artifact folder.
pub(crate) fn entrypoint_artifact_path(key: SelectableKey, artifact: EntrypointArtifact) -> String {
    format!("{}.ts", entrypoint_artifact_module(key, artifact))
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn entrypoint_artifact_module(
    key: SelectableKey,
    artifact: EntrypointArtifact,
) -> String {
    module_in_folder(key, "entrypoints", artifact.stem())
}

/// `{Type}/{folder}/{name}/{stem}`, relative to the artifact folder.
fn module_in_folder(key: SelectableKey, folder: &str, stem: &str) -> String {
    format!("{}/{folder}/{}/{stem}", key.entity, key.selectable)
}
```

The constants `PARAM_TYPE`, `PARAMETERS_TYPE`, `OUTPUT_TYPE`, `EXECUTION_PLAN_FILE` and `ENTRYPOINT` and the function `field_folder` are removed. `artifact_path` and `artifact_module` took a `stem: &str` before E7, so `artifact_path(key, ENTRYPOINT)` compiled. They now take only a `FieldArtifact`, and the writers of `param_type.rs`, `parameters_type.rs` and `output_type.rs` pass one.


`crates/typescript_artifacts/src/entrypoint.rs:112` and `execution_plan.rs:55` write with `entrypoint_artifact_path`, and the imports of an entrypoint's files (`imports.rs:386`, `:391`) read from `entrypoint_artifact_module`. The babel plugin (`libs/isograph-babel-plugin/compileTag.js:136`) builds `/__isograph/${type}/entrypoints/${field}/${artifactType}.ts`, and the swc plugin (`crates/swc_isograph_plugin/src/lib.rs:317-322`) builds `{}/{}/entrypoints/{}/entrypoint.ts`. The generated files of `demos/presidents/src/__isograph` move, and every import of them in the demo follows. The expectations of `libs/isograph-swc-plugin/__test__/wasm.test.ts`, the artifact paths in the tests of `crates/isograph_cli/src/write_artifacts.rs` and `crates/isograph_compiler/src/artifacts.rs`, and the paths in `docs-website/docs/faq.md`, `how-isograph-works/generated-artifacts.md`, `how-isograph-works/runtime.md` and `index.md` use the new folder.

## #1224, E8, E9 and #1203

### #1224: `isograph_parser` parses the iso syntax

The user writes every literal of iso-types-examples.md, and `parse_iso_literal` returns its AST, every parse error, and its semantic tokens. #1224 adds `crates/iso_types` with its names (`names.rs`), its written forms (`written.rs`: `WrittenType`, `WrittenValueType`, `EntityDeclaration`, `FieldDeclaration`, `Selection` and their parts) and its values (`Value` and its parts), as data with no check; #1203 adds the checks. At #1224 they derive `Clone, Debug, PartialEq, Eq`, and `BooleanLiteral` also `Copy`; the PR that first orders, hashes or displays one of them adds that derive or `Display`. `isograph_parser` depends on `iso_types`. A number in a value is the type in which the parser records it: an integer is E5's `prelude::IntegerLiteral`, and a float is `prelude::FloatLiteral`, which #1224 adds next to it:

```rust
// from crates/prelude/src/number_literal.rs, after #1224
/// A number with a fraction, an exponent or both, as written with its sign,
/// `1.5`, `-0.25`, `1e10` or `-2E+4`, and the `f64` nearest to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FloatLiteral {
    text: String,
    /// The bits of the `f64`, so that the literal derives `Eq`.
    value: u64,
}

impl FloatLiteral {
    /// `None` when `text` has a character other than a digit, `.`, `e`,
    /// `E`, `+` and `-`, or is not a number.
    pub fn new(text: String) -> Option<FloatLiteral>;
    pub fn text(&self) -> &str;
    pub fn value(&self) -> f64;
}
```

A malformed item of a list is an `Err` slot, and the other items of the list parse. `written` converts the AST to the written forms of `iso_types`. The parser resolves no name and checks no arity: `Option`, `Page<Number, String>` and `Foo<Bar>` all parse.

#### Lists

One rule covers every list: the chunker (`crates/isograph_parser/src/chunk.rs:33-51`) splits the interior of a group into chunks at each separator. A separator is a comma, one or more line breaks, or a comma together with line breaks. A trailing separator at the end of the group is allowed, and a comma with no item before it is `CommaWithoutItem`. The chunker reports each `CommaWithoutItem` as an error and records it on its level, and each list node that `written` reads keeps the commas of its group (below). With `<` and `>` as the `Angle` bracket kind (E2), the rule covers type arguments and type parameters, the variants of an enum, the keys of a record declaration, the entries of a record value, the items of a list value, the arguments of a selection and of a directive, the parameters of a field, and the selections of a selection set. Each of these lists has a test that accepts a trailing comma.

A type argument list and a type parameter list have at least one item. Every other list may be empty.

#### Grammar

```text
// from crates/isograph_parser/src, the grammar of an iso literal after #1224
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
// from crates/isograph_parser/src/parse_iso_literal.rs, after #1224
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

```rust
// from crates/isograph_parser/src/chunk.rs, after #1224
/// The chunks of a group's interior, in order. Line breaks at the start of the
/// interior are dropped. A comma with no item before it is reported as a
/// `CommaWithoutItem` error and is not part of a chunk.
pub struct ChunkedLevel {
    #[resolve_field]
    pub chunks: Vec<WithSpan<Chunk>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}
```

`chunk_level` pushes each `CommaWithoutItem` to the error list, as today, and to the level. A list node that `written` reads holds its slots in `slots` and copies `children.item.commas_without_item` of its group into `commas_without_item`: `TypeArgumentList`, `TypeParameterList`, `RecordDeclaration`, `VariantList`, `WrappedType`, `WrappedValue`, `ListItems`, `ObjectLiteral`, `ArgumentList` and `VariableDeclarationList`. `SelectionSet` keeps its shape, because no reader asks whether a selection set has a comma without an item. Every reader of one of these lists reads `.slots` where it read `.0`.

The variants of `EntityBody` pass `EntityDeclarationPath` to their payloads: `WrappedType` wraps it in `WrappedTypeParent::Struct`, and `RecordDeclaration` and `VariantList` take it as their parent.

```rust
// from crates/isograph_parser/src/types.rs, new in #1224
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
    pub arguments: Option<WithSpan<Box<TypeArgumentList>>>,
}

/// `<Number, String>`
#[resolve_position(parent_type = TypeArgumentListParent<'a>)]
pub struct TypeArgumentList {
    #[resolve_field]
    pub slots: NonEmpty<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

/// `<T, E>`
#[resolve_position(parent_type = TypeParameterListParent<'a>)]
pub struct TypeParameterList {
    #[resolve_field]
    pub slots: NonEmpty<
        WithSpan<Result<Slot<TypeParameterNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>,
    >,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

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
    pub commas_without_item: Vec<CommaWithoutItem>,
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
pub struct RecordDeclaration {
    #[resolve_field]
    pub slots: Vec<WithSpan<Result<Slot<RecordKeyDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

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
pub struct VariantList {
    #[resolve_field]
    pub slots: Vec<WithSpan<Result<Slot<VariantDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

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
    TypeAnnotation(Box<TypeAnnotationPath<'a>>),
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
// from crates/isograph_parser/src/arguments.rs, after #1224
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
    Entity(Box<EntityValue>),
    /// `Size.Compact` or `Option.Some(5)`
    Variant(Box<VariantValue>),
}

#[resolve_position(parent_type = NonConstantValueParent<'a>)]
pub struct FloatValue(pub FloatLiteral);

/// The type that a list or a constructed value writes before its payload.
#[resolve_position(parent_type = ValueTypeParent<'a>)]
pub struct ValueType {
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(ValueType)]
    pub arguments: Option<WithSpan<Box<TypeArgumentList>>>,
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
pub struct ListItems {
    #[resolve_field]
    pub slots: Vec<WithSpan<Result<Slot<ListLiteralValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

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
    Wrapped(#[parent_variant(Entity)] Box<WrappedValue>),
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
    pub commas_without_item: Vec<CommaWithoutItem>,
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

`ConstructorPayload::Wrapped` boxes its `WrappedValue`, which is larger than an `ObjectLiteral` by more than clippy's `large_enum_variant` allows. `ArgumentList`, `ObjectLiteral` and `VariableDeclarationList` become structs with `slots` and `commas_without_item`, as `ListItems` above.

`ListLiteral`, `EntityValue` and `VariantValue` take `NonConstantValueParent<'a>` as their parent, as `ListLiteral` and `ObjectLiteral` do today, because the `ResolvePosition` derive of an enum passes the enum's parent to each payload. `ObjectLiteral` and `ObjectEntry` keep their names and are the record payload; `ObjectLiteral` takes `EntityValuePath<'a>` as its parent in place of `NonConstantValueParent<'a>`. `ObjectEntry` and `ListLiteralValue` are unchanged. The paths `ListLiteralPath`, `ListItemsPath`, `EntityValuePath`, `WrappedValuePath`, `PayloadValueSlotPath`, `PayloadValuePath`, `VariantValuePath`, `ValueTypePath` and `FloatValuePath` follow the pattern above.

The other changed nodes:

```rust
// from crates/isograph_parser/src/variables.rs, after #1224
pub struct VariableDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariableNameWrapper>,
    #[resolve_field]
    #[parent_variant(VariableDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
}

// from crates/isograph_parser/src/selections.rs, after #1224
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

// from crates/isograph_parser/src/parse_iso_literal.rs, after #1224
#[derive(Debug)]
pub enum EntityNameWrapperParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    TypeAnnotation(TypeAnnotationPath<'a>),
    ValueType(ValueTypePath<'a>),
}

// from crates/isograph_parser/src/arguments.rs, after #1224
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

The error types stay `ParseError` (`Ast`, `Bracket`, `Comma`) with `WithSpan`, relative to the literal (`crates/isograph_parser/src/parse_error.rs`). `AstError` keeps the variants of E5. The parser calls `FloatLiteral::new` for a float token and reports `AstError::NotANumber` at a token whose text it rejects, as it does for an integer since E5. `Expectation` gains the variants of the iso syntax:

```rust
// from crates/isograph_parser/src/parse_error.rs, after #1224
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
// from crates/isograph_parser/src/parse_error.rs, after #1224
pub const DECLARATION_KEYWORD: Expectation = Expectation::OneOf(&[
    Expectation::Keyword("entity"),
    Expectation::Keyword("struct"),
    Expectation::Keyword("enum"),
    Expectation::Keyword("entrypoint"),
    Expectation::Keyword("field"),
]);
```

#### Semantic tokens

The parser records `Keyword` for `struct` and `enum`, `Type(Declaration)` for a declared name, `TypeParameter` for each name in a type parameter list, `Type(Reference)` for each name in a type or a value type, `EnumMember(Declaration)` for a variant in an enum and `EnumMember(Reference)` for a variant in a value, `ObjectKey` for a record key, `Float` for a float, and `AngleBracket`, which #1224 adds, for `<` and `>`. A name in a type that refers to a type parameter is recorded as `Type(Reference)`, because the parser does not resolve names.

```rust
// from crates/isograph_parser/src/semantic_token.rs, after #1224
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

`format_recorded` (`crates/isograph_parser/src/format.rs`) writes an angle group and a wrapped group on the line of its opening bracket, with no space inside it: `Page<Number>`, `Result<A, B>`, `field<T> Page<T>.contains<U>`, `struct Cursor(String)`, `Between(Range)`, `Cursor("a")`, `Option.Some(5)`. A list, which is a `{`, a `[` or the `(` of arguments or parameters, keeps one item per line. `Formatted` keeps the layouts of the open groups in place of a depth count, and `Previous` loses `InlineComma`:

```rust
// from crates/isograph_parser/src/format.rs, after #1224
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
    /// `{`, `[` and the `(` of a list: one item per line.
    Lines,
    /// `<` and the `(` of a wrapped type or value: every item on the line of
    /// the opening bracket. Holds the token before the opening bracket, which
    /// is the previous token again after the closing bracket.
    Inline(Previous),
}

/// `role` does not distinguish an opening bracket from a closing bracket, so
/// `side` records which one the token was.
#[derive(Copy, Clone)]
struct PreviousToken {
    role: IsographSemanticToken,
    side: BracketSide,
}

/// Which bracket of a group a token is.
#[derive(Copy, Clone)]
enum BracketSide {
    Opening,
    Closing,
    Neither,
}

/// The layout of the group that an opening bracket of `role` starts after
/// `previous`. A parenthesis after a type or a variant wraps one type or
/// value.
fn group_layout(previous: Previous, role: IsographSemanticToken) -> GroupLayout;
```

- An opening `<` is `Inline`. An opening `(` is `Inline` when the previous token is a `Type` or an `EnumMember`; after a closing `>` the previous token is the one before its `<`, so `Page<Number>(1)` and `struct Cursor<T>(T)` are wrapped groups and `contains<U>(item: U)` and `user<Number>(1)` are lists. Every other opening bracket is `Lines`.
- Only a `Lines` group changes the indent. A comma marker in a `Lines` group writes `,` and the next token starts a line. A comma marker in an `Inline` group writes nothing; the next token writes `, ` unless it closes the group, so the last item has no comma.
- `gap` returns `Gap::None` after the opening bracket and before the closing bracket of an `Inline` group, and before an opening `<`. After the closing bracket of an `Inline` group, the gap is the gap after the token before its opening bracket.

#### Conversion

```rust
// from crates/isograph_parser/src/written.rs
/// `None` when a node of the declaration other than its directive list has a
/// parse error.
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

fn written_type(annotation: &TypeAnnotation) -> Option<iso_types::WrittenType>;
fn written_value_type(value_type: &ValueType) -> Option<iso_types::WrittenValueType>;
fn written_value(value: &NonConstantValue) -> Option<iso_types::Value>;
fn written_wrapped_type(wrapped: &WrappedType) -> Option<iso_types::WrittenType>;
fn written_wrapped_value(wrapped: &WrappedValue) -> Option<iso_types::Value>;
fn written_arguments(list: &ArgumentList) -> Option<Vec<iso_types::Value>>;

/// The item of a slot that parsed with no leftover.
fn parsed<T>(slot: &Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>) -> Option<&T>;

/// The items of every slot of a list, or `None` when the list has a comma
/// without an item or a slot has a parse error.
fn every_parsed<'a, T>(
    slots: &'a [Parsed<T>],
    commas_without_item: &[CommaWithoutItem],
) -> Option<impl Iterator<Item = &'a T>>;
```

- A node converts when it and every node under it parsed with no error: no `Err` slot, no slot with `extra`, no `WrappedType` or `WrappedValue` with `extra`, and no list node with a `commas_without_item` entry. Otherwise the result is `None`, and the parse errors are in `ParsedIsoLiteral::errors`.
- No conversion reads the directives, because an `iso_types` declaration, field header and selection hold none. A declaration whose directive arguments have a parse error, `struct A(Number) @foo(x: )`, converts, and its parse error is in `ParsedIsoLiteral::errors`.
- A name converts to the `String` newtype of `iso_types` from `lookup()`: `EntityName(name.item.0.lookup().to_string())`, and the same for `TypeParameterName`, `VariantName`, `RecordKey` (from `ValueKeyName`), `FieldName` (from `SelectableName` and `SelectionName`) and `VariableName`.
- `EntityBody::Wrapper` is `DeclarationBody::Payload(PayloadDeclaration::Wrapper(..))`, `Record` is `PayloadDeclaration::Record(..)` with the keys in source order, `Enum` is `DeclarationBody::Enum(..)`, and `body: None` is `DeclarationBody::Opaque`.
- `ValueType::arguments` converts to `Option<NonEmpty<WrittenType>>` and `TypeAnnotation::arguments` to `Vec<WrittenType>` (empty when not written).
- A string is `StringLiteral(text)`, the text between the quotes as written. An integer and a float are the `prelude::IntegerLiteral` and `prelude::FloatLiteral` that the parser recorded, which hold the text and the nearest `f64`. The parser, not `written`, calls their constructors. `ConstructorPayload::Record` is `ConstructorPayload::Record` with the entries in source order, duplicates kept.
- `written_field_declaration` reads `parent_type_parameters`, `parent_type`, `name`, `type_parameters`, `variable_definitions` (an absent list is no parameters) and `target_type`. `written_selection` reads `name`, `type_arguments` and `arguments` (an absent list is no arguments).

#### Readers of the changed nodes outside the parser

The compiler, the LSP and `isograph_extract_typescript` read `VariableDeclaration::type_`, `SelectableDeclaration::parent_type` and `target_type`, `EntrypointDeclaration::parent_type` and `NonConstantValue` (`crates/isograph_compiler/src/field_declaration.rs:141-156`, `:276-282`, `validation.rs:247-256`, `:520-540`, `directive_set.rs:157-171`, `plan_error.rs:219-238`, `references.rs:90-94`, `schema.rs:190-235`, `:397`, `crates/isograph_lsp/src/completion.rs`, `entity_or_selectable.rs`, `crates/isograph_extract_typescript/src/lib.rs:138-170`). Before PR 1 these readers have no iso type check behind them. What each does with the syntax that #1224 adds until the PR that checks it is in "Syntax that no reader checks yet" below. Every reader of a type reads `annotation.name` where it read the `EntityNameWrapper`. Every reader matches the new `IsographResolutionNode` variants and the new semantic tokens exhaustively: the LSP maps `TypeParameter` to `typeParameter` with the declaration modifier, `EnumMember` to `enumMember`, `Float` to `number` and `AngleBracket` to `operator`. `MissingEntityExport` in `isograph_extract_typescript` applies only to an `entity` declaration, whose `body` is `None`.

An untyped object literal is no longer a value, so `ValidationError::DuplicateObjectKey` and `DuplicateObjectKeyError` are removed in #1224, and `ArgumentValue::Object` has no producer until PR 4. `value_at_step` (`crates/isograph_compiler/src/plan_error.rs`) returns `None` for every step into a constructed value, and PR 4 adds the descent into a record or a wrapped value. The six compiler tests that pass an object literal pass a record value and assert `UnsupportedIsoSyntax` until PR 4 restores them (see "Syntax that no reader checks yet"). A test that passed several literals passes them in one list. `a_step_prints_each_kind_of_argument_value` in `crates/typescript_artifacts/tests/generate_artifacts.rs` passes a list in place of an object and is renamed `a_step_prints_literal_list_and_variable_argument_values`; PR 4 restores the `Object` kind in it. `ChunkedLevel::parse_first_chunk` returns `Option<FirstChunk<P>>`, where `FirstChunk<P>` is the slot of the first chunk and each later chunk, unparsed.

#### Tests

Every test of the parser of the previous #1204 is a unit test of `isograph_parser` in one module, `crates/isograph_parser/src/iso_syntax_tests.rs`, listed below with its new fixture and, for an error, the error it asserts now. The headings below group the tests by the code they cover. A success test asserts the written form that `written` returns; an error test asserts `ParsedIsoLiteral::errors`. Each test parses one literal: a type inside `field Root.t(x: ...)`, a value inside `field Root.t { t(...) }`, a declaration as the whole literal. The helper functions (`written`, `named`, `wrapper`, `record`, `enumeration`, `unit_variant`, `payload_variant`, `variable`, `integer`, `string`, `named_value_type`, `applied_value_type`, `list`, `float_value`, `entries`, `wrapped`, `record_value`, `qualified`, `unit_variant_value`, `wrapped_variant_value`, `expected`, and `item_of`, `entity_of`, `selectable_of`, `selection_of` and `node_of`) are in `iso_syntax_tests.rs` too.

Covering `crates/isograph_parser/src/written.rs`, each fixture inside `field Root.t(x: ...)`:

- `a_name_parses_as_a_type`
- `type_arguments_parse_in_order`
- `adjacent_closing_angle_brackets_close_nested_type_arguments`
- `spaces_around_angle_brackets_are_ignored`
- `a_trailing_comma_in_type_arguments_parses`
- `true_parses_as_a_type_name`

Covering `crates/isograph_parser/src/types.rs`, each fixture inside `field Root.t(x: ...)`:

- `empty_type_arguments_are_an_error`: `Array<>`: Expected a type, found nothing more, at the interior of `<>`.
- `type_arguments_without_a_separator_are_an_error`: `Result<Number String>`: Expected a comma, a line break, or '>', found identifier, at `String`, the slot's `extra`.
- `unclosed_type_arguments_are_an_error`: `Option<Number` in `field Root.t(x: Option<Number)`: `BracketError::UnmatchedOpen` at `<`, because the `)` closes the parameter list.
- `a_doubled_comma_in_type_arguments_is_an_error`: `CommaWithoutItem` at the second comma, as before.
- `an_empty_type_is_an_error`: `field Root.t(x: )`: Expected a type, found nothing more.
- `a_qualified_variant_is_not_a_type`: `Size.Compact`: Expected a comma, a line break, or ')', found period ('.'), at the period.
- `a_name_after_a_type_is_an_error`: `Number String`: Expected a comma, a line break, or ')', found identifier.

Covering `crates/isograph_parser/src/parse_iso_literal.rs`, each fixture as one literal:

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
- `an_unclosed_parenthesis_is_an_error`: `BracketError::UnmatchedOpen` at `(`, and Expected a payload, found nothing more, because the level after an unclosed group yields no items.
- `an_extra_closing_parenthesis_is_an_error`: `BracketError::UnmatchedClose` at the second `)`.
- `a_doubled_comma_in_a_record_declaration_is_an_error`: `CommaWithoutItem`, as before.
- `a_comma_before_the_first_record_key_is_an_error`: `CommaWithoutItem`, as before.

Covering `crates/isograph_parser/src/written.rs`, each fixture as one literal:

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
- `leading_and_trailing_line_breaks_around_a_declaration_are_ignored`, in place of `declarations_on_separate_lines_parse_in_order`: `\nstruct A(Number)\n\n`
- `an_entity_named_entity_parses`
- `an_enum_without_variants_parses`

Covering `crates/isograph_parser/src/written.rs`, each fixture inside `field Root.t { t(...) }`:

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

Covering `crates/isograph_parser/src/arguments.rs`, each fixture inside `field Root.t { t(...) }`:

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

New tests in #1224:

- A trailing comma parses in each list: type arguments, type parameters after a declared name, after `field` and after a field's name, the variants of an enum, the keys of a record declaration, the entries of a record value, the items of a list value, the arguments of a selection and of a directive, the parameters of a field, and the selections of a selection set. The lists that exist before #1224 already have such a test where one exists; each list without one gains one.
- Per-slot recovery: in `field Root.t(a: Option<>, b: Cursor)`, the slot of `a` is `Err` and the slot of `b` parses; in `enum Size { Compact Full, Large }`, `Compact` parses with `Full` as its `extra` and `Large` parses; in `t(Size., 2)`, the first argument is `Err` and `2` parses. Each asserts the errors and the slots, and none asserts what `written` returns.
- `ResolvePosition`, one test each, matching the parent chain: `Number` in `field Root.t(x: Option<Page<Number>>)` is an `EntityNameWrapper` under `TypeAnnotationParent::TypeArgumentSlot`; `E` in `entity Pair<T, E>` is a `TypeParameterNameWrapper` under `TypeParameterListParent::EntityDeclaration`; `Compact` in `t(Size.Compact)` is a `VariantNameWrapper` under `VariantNameWrapperParent::Value`; `from` in `t(Range { from: 1 })` is a `ValueKeyNameWrapper` under `ValueKeyNameWrapperParent::ObjectEntry`; `Compact` in `enum Size { Compact }` is a `VariantNameWrapper` under `VariantNameWrapperParent::Declaration`.
- Semantic tokens, with `assert_semantic_tokens`: `enum Option<T> { Some(T), None }`, `struct Range<T> { from: T }` (the `struct` keyword and an `ObjectKey` record key), and `t(Size.Compact, 1.5)`.
- The formatter writes `field<T>  Page< T >.contains< U , V >( item : Result< T , U > )` as `field<T> Page<T>.contains<U, V>(` and `item: Result<T, U>,` on its own line, then `)`. The tests of `format.rs` write `struct Cursor( String )` as `struct Cursor(String)`, `enum Size { Compact, Between( Range ) }` with `Between(Range),` on one line, and `user(Cursor( "a" ))` and `user(Option.Some( 5 ))` with `Cursor("a"),` and `Option.Some(5),` on one line.
- `written` returns `None`, one test each: a declaration with an `Err` slot (`enum Size { 1, Full }`), with a slot `extra` (`enum Size { Compact Full, Large }`), with a wrapped group `extra` (`struct Cursor(String, Number)`) and with a doubled comma (`enum Size { Compact,, Full }`); a field header with an `Err` slot (`field Root.t(a: Option<>, b: Cursor)`), with a slot `extra` (`field Root.t(a: Number String)`) and with a doubled comma (`field Root.t(a: Number,, b: Number)`); a selection with an `Err` slot (`t(Size., 2)`), with a slot `extra` (`t(1 2)`), with a wrapped group `extra` (`t(Cursor(1, 2))`) and with a doubled comma (`t(1,, 2)`).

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
- An empty argument list is a selection without arguments, so `an_empty_value_is_an_error` becomes `an_empty_argument_list_has_no_arguments`.

#### Syntax that no reader checks yet

#1224 parses type arguments, type parameters, a parent with type arguments, an entrypoint with type arguments, `struct` and `enum` declarations, floats, constructed values and typed lists, and it reads a brace group only as the payload of a record value. The compiler checks each of them only from the PR that brings it, after #1205 to #1207 exist. Until then, the reader that meets the syntax reports `ValidationError::UnsupportedIsoSyntax` at its span and treats the item as it treats an item with a validation error. No syntax is ignored silently.

```rust
// from crates/isograph_compiler/src/validation.rs, after #1224
pub enum ValidationError {
    // the variants of today, then:
    #[error("Isograph does not check {0} yet.")]
    UnsupportedIsoSyntax(IsoSyntax),
}

/// The iso syntax that the parser reads and the compiler does not check yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "a struct declaration")]
    Struct,
    #[strum(to_string = "an enum declaration")]
    Enum,
    #[strum(to_string = "the type parameters of an entity")]
    EntityTypeParameters,
    #[strum(to_string = "type arguments")]
    TypeArguments,
    #[strum(to_string = "a float")]
    Float,
    #[strum(to_string = "a constructed value")]
    ConstructedValue,
    #[strum(to_string = "a list that writes its type")]
    TypedList,
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "the type parameters of a field")]
    FieldTypeParameters,
    #[strum(to_string = "the type arguments of a selection")]
    SelectionTypeArguments,
    #[strum(to_string = "the type arguments of an entrypoint")]
    EntrypointTypeArguments,
}
```

- PR 1 removes `Struct`, `Enum` and `EntityTypeParameters`.
- PR 2 removes `TypeArguments`, which covers a parameter type and the type after `to`.
- PR 4 removes `Float`, `ConstructedValue` and `TypedList`.

`IsoSyntax` is in `crates/isograph_compiler/src/validation.rs`. The selection walk of a reader selection set returns `ReaderSelectionSetError::UnsupportedIsoSyntax(IsoSyntax)` for a float, a constructed value and a typed list, and the directive deserializer returns a deserialization error for a float and a constructed value.
- PR 6 removes `ParentTypeArguments`.
- PR 8 removes `FieldTypeParameters`, `SelectionTypeArguments` and `EntrypointTypeArguments`, then `IsoSyntax` and `ValidationError::UnsupportedIsoSyntax`.

The tests that passed an untyped object literal write it as a record value, which reports `UnsupportedIsoSyntax` until PR 4, so they assert that error until PR 4 restores them: `execution_plan.rs` `two_records_with_the_same_entries_in_another_order_are_unsupported_iso_syntax` (was `two_objects_with_the_same_entries_in_another_order_are_one_step`), `a_field_that_reaches_itself_through_a_record_is_unsupported_iso_syntax` (was `a_field_that_reaches_itself_through_another_field_with_a_larger_argument_is_an_error`) and `an_undeclared_variable_inside_a_record_is_unsupported_iso_syntax` (was `an_undeclared_variable_inside_an_object_is_placed_at_its_entry`); `field_declaration.rs` `a_record_argument_in_any_entry_order_is_unsupported_iso_syntax` (was `the_entries_of_an_object_argument_are_sorted_by_key`) and `two_entries_of_a_record_argument_with_one_key_are_unsupported_iso_syntax` (was `two_entries_of_an_object_argument_with_one_key_are_an_error`); `plan_error.rs` `a_variable_inside_a_list_inside_a_record_is_unsupported_iso_syntax_at_the_record` (was `a_variable_inside_a_list_inside_an_object_is_at_the_variable`); and `directive_set.rs` `a_variable_a_constructed_value_or_a_list_argument_is_an_error`, which passes `Range { a: 1 }`.

### E8: find references lists every name in a type annotation and in an entity declaration

The user runs find references on `Cursor` and sees every use of the name in a type, at any depth of type arguments: `Cursor` in `field Option<Cursor>.after`, in `field Root.pages(after: Option<Cursor>)`, in `field Root.first to Page<Cursor>`, in `entrypoint Option<Cursor>.after`, in `struct Page { next: Option<Cursor> }`, in `struct Wrapper(Option<Cursor>)` and in `enum Position { At(Cursor) }`.

`references_in_file` (`crates/isograph_compiler/src/references.rs`) gains:

```rust
// from crates/isograph_compiler/src/references.rs, after E8
/// In `struct S(T<A>)`, `struct S { k: T<A> }` and `enum S { V(T<A>) }`,
/// returns `T` and then `A`, for each type in source order.
fn entity_declaration_references(declaration: &EntityDeclaration) -> ReferenceIter<'_>;

fn wrapped_type_references(wrapped: &WrappedType) -> ReferenceIter<'_>;

/// The name of `annotation`, then each name in its type arguments, in
/// source order.
fn type_references(annotation: &TypeAnnotation) -> ReferenceIter<'_>;
```

- A field header contributes every name of its parent, of each parameter type and of the type after `to`, each with its type arguments, through `type_references`. Before E8 it contributed the outermost name of each.
- An entrypoint contributes every name of its parent with the parent's type arguments, then the field. `entrypoint_references` returns a `ReferenceIter<'_>`.
- An entity declaration contributes every name in the wrapped type of a struct, in the key types of a record struct and in the payload types of the variants of an enum. Before E8 it contributed nothing.
- A type, a record key, a variant or a type argument whose slot did not parse contributes nothing, and its parsed siblings still contribute.
- A name in a type that refers to a type parameter is a `ReferenceTarget::Entity`, because hover and go to definition resolve a name in a type by its text today, and a type parameter is an `EntityNameWrapper` in the parse (decision T).

`items_that_parsed` (`crates/isograph_parser/src/chunk.rs`) takes any iterator of slots, so a `NonEmpty` list of type arguments and the single slot of a `WrappedType` use it:

```rust
// from crates/isograph_parser/src/chunk.rs
pub fn items_that_parsed<T, E>(
    slots: &[WithSpan<Result<Slot<T, E>, E>>],
) -> impl Iterator<Item = &WithSpan<T>>;
```

```rust
// from crates/isograph_parser/src/chunk.rs, after E8
pub fn items_that_parsed<'a, T: 'a, E: 'a>(
    slots: impl IntoIterator<Item = &'a WithSpan<Result<Slot<T, E>, E>>>,
) -> impl Iterator<Item = &'a WithSpan<T>>;
```

`references.rs` reads every parsed slot through `items_that_parsed`.

### E9: `isograph_parser` writes the canonical header of a field declaration

```rust
// from crates/isograph_parser/src/format.rs, after E9
/// The header of `declaration` up to its name, in the spacing that the
/// formatter writes: `field<T> Page<T>.contains`. A slot that did not parse is
/// left out.
pub fn canonical_header(declaration: &SelectableDeclaration) -> String;
```

`canonical_header` writes `field`, the parent's type parameters in angle brackets separated by `, `, a space, the parent type with its type arguments separated by `, `, a period and the name. `isograph_parser` exports it. Its readers are the hover of a field (PR 1) and the `iso()` overload key of a field (PR 6, question 7). Two unit tests in `format.rs` assert that `canonical_header` equals the header line that `format_recorded` writes, one for `field<T> Result< T ,T >.x` and one for `field Option<Option<Cursor>>.flat`.

### #1203: the iso type crates and their tests

#1203 adds to `crates/iso_types` the declarations, the value check, the fields and the selections, adds `crates/iso_types_typescript` and `crates/iso_types_tests`, as iso-types.md describes them, with `todo!()` bodies. None of them has a grammar. Each test of #1203 that reaches a `todo!()` body is marked `#[should_panic(expected = "not yet implemented")]`, and each implementing commit, #1205, #1206 and #1207, removes the mark from exactly the tests that its code makes pass, so every commit of the stack passes `cargo test --workspace` and CI. The fit tests that need `validate_fields` keep the mark until #1206.

`iso_types_tests` depends on `isograph_parser` and parses every fixture as source text through `parse_iso_literal` and the `written` functions. A type or a value is parsed in the place where an iso literal writes one:

```rust
// from crates/iso_types_tests/src/tests/mod.rs
/// The item of `literal`, which parses without an error.
fn item(literal: &str) -> IsoLiteralItem;

/// Each non-empty line of `source` is one literal, and the declaration at
/// index `i` is the literal on the `i`-th non-empty line.
fn compile(source: &str) -> ValidatedDeclarations;

/// The declaration of each non-empty line of `source`, in order.
fn item_declarations(source: &str) -> Vec<EntityDeclaration>;

/// The declarations of `source`, which has no error.
fn compiled(source: &str) -> Declarations;

/// The header of the `field` literal `literal`:
/// `field("field<T> T.asOk<E> to Result<T, E>")`.
fn field(literal: &str) -> FieldDeclaration;

/// The type of the parameter in `field Root.t(x: {type_})`.
fn written(type_: &str) -> WrittenType;

/// `written(type_)` with its arguments as a `WrittenValueType`. A type
/// without type arguments has none written.
fn value_type(type_: &str) -> WrittenValueType;

/// The argument of the selection in `field Root.t { t({value}) }`.
fn value(value: &str) -> Value;

/// The fields of the `field` literals `fields` against the declarations of
/// the examples.
fn validate_fields(declarations: &Declarations, fields: &[&str]) -> ValidatedFields;

/// The fields of the `field` literals `fields`, which have no error.
fn valid_fields(declarations: &Declarations, fields: &[&str]) -> Fields;

/// The type `source`, written where no type parameter is in scope.
fn resolved(declarations: &Declarations, source: &str) -> IsoType;

/// The type `source`, written where `scope` is in scope.
fn resolved_in(declarations: &Declarations, scope: &Scope, source: &str) -> IsoType;

fn declaration_errors(errors: Vec<(usize, DeclarationProblem)>) -> Vec<DeclarationError>;
```

`field` parses a `field` literal through `item` and converts its header with `written_field_declaration`, so a field fixture is written as the examples write it. A type parameter of the enclosing field comes from `Field::scope` of a field fixture, as `field<T> T.t`. The selection tests build a `Selection` from a name, written type arguments and values, and the record under a selection of a field with `to`, such as `names` on a `Root`, is the record of the nested selection.

`CompileError` is removed, because no fixture has a parse error: the parse errors are the tests of #1224. A compile test asserts `compile(source).errors`, a field test asserts the `errors` of `validate_fields`, and tests next to them assert the valid part: the first of two declarations of one name is in the lookup, a declaration and a field with an error leave the others valid, a type that names a declaration with an error or a name that did not convert has `InvalidDeclaration`, a selection of a name whose fields have errors has `InvalidField`, the kinds of a parent key, and the structure of a converted type and value. Each helper reads the fixture with `expect`, whose message names the invariant that the test's fixtures parse. A fixture that declares several types writes one declaration per line, and each line is its own literal. Every test is an example of iso-types-examples.md.

## The PRs

Each PR is stacked on the previous one, and PR 1 is stacked on #1207. PRs 1, 2, 4, 6 and 8 each bring one part of the syntax, which the parser reads since #1224, into the compiler, the artifacts, the plugins and the LSP. PR 4 also removes the TypeScript checks of literal arguments that its Rust check replaces. PR 5 renames the artifact printer's integer expression, PR 7 gives the `iso()` overload of every field one shape, and PRs 3 and 9 change the demo. PR 3 needs only PR 1. It is below PR 4, because from PR 4 on a literal does not fit the opaque `entity Int`, and the demo passes `president(1)` to a parameter of type `Int`.

### PR 1: entity, struct and enum declarations

The user writes:

```text
iso(`struct Cursor(String)`);
iso(`struct Range { from: Number, to: Number }`);
iso(`enum Size { Compact, Full }`);
export const Clock = iso(`entity Clock`)<number>();
field Root.paint(size: Size) to Cursor
```

and sees each declaration error of iso-types-examples.md at its span, `types.ts` with each alias, and `size: Size` as `readonly [size: Size]` in the parameters type. A type in a field header is still a bare name in this PR: `Number`, `String`, `Boolean`, a declared entity, or a built-in enum, which names without arguments are an `ArgumentCount` error for `Option` and `Result`. PR 2 checks type arguments in field headers; until then they are `UnsupportedIsoSyntax` (open question R).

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
/// the declarations. A field whose header did not convert, or holds
/// syntax that Isograph does not check yet, is a field with an error. The
/// first declaration of a key wins even when it did not convert: each later
/// declaration of that key is left out and is in `redeclared`.
#[memo]
pub(crate) fn iso_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> IsoFields;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct IsoFields {
    /// The literal of each field, at the index that `iso_types` uses.
    pub sources: Vec<LiteralSource>,
    /// The index in `sources` of each literal.
    pub indices: BTreeMap<LiteralSource, usize>,
    pub validated: ValidatedFields,
    pub redeclared: Vec<RedeclaredField>,
}

/// A field declaration whose key an earlier declaration that did not
/// convert declares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct RedeclaredField {
    pub declaration: LiteralSource,
    pub earlier: LiteralSource,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LiteralSource {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
}

/// The check of each selection of the selection set of the field that
/// `source` declares. `None` when that declaration has an error or no
/// selection set.
#[memo]
pub(crate) fn field_selection_checks<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> Option<SelectionChecks>;

/// The check of each selection of a selection set, at the index of the
/// selection's slot: the field that the selection resolves to, or each
/// error of its resolution. A selection whose slot did not parse, that did
/// not convert, that writes type arguments, or whose field has a type
/// parameter as its parent has no check.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelectionChecks(
    pub Vec<Option<Result<SelectionResolution, NonEmpty<SelectionError>>>>,
);

impl SelectionChecks {
    /// The check of the selection in the slot at `index`.
    pub fn get(
        &self,
        index: usize,
    ) -> Option<&Result<SelectionResolution, NonEmpty<SelectionError>>>;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelectionResolution {
    pub field: SelectableKey,
    /// `None` when the selection has no selection set. `Err` when it has
    /// one and its field has no `to`.
    pub selection_set: Option<Result<SelectionChecks, SelectionSetOnFieldWithoutTargetError>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The declaration of field `{0}` has an error.")]
pub(crate) struct InvalidFieldError(pub SelectableKey);

/// The field of the declaration in `source`. `None` when the declaration
/// has an error.
pub(crate) fn iso_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> Option<&Field>;

/// The item of the literal of `source`, when it parsed.
pub(crate) fn literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> Option<&IsoLiteralItem>;
```

`IsoLiteralStartIndex` derives `PartialOrd`, `Ord` and `Hash`, which the key of `indices` and the memo key of `field_selection_checks` need. The first declaration of a field's key wins even when it did not convert: each later declaration of that key is left out of `validated` and gets `IsoTypeError::RedeclaredField`, "An earlier declaration declares this field.", with the earlier declaration as related information. A selection is checked by its position: each selection, a later selection of a repeated alias included, has its own entry, and no lookup goes by alias. A selection that does not resolve has no check of its nested selection set, because it has no record type. `SelectionResolution` gains `argument_errors: Vec<ArgumentListError>` in PR 4, which calls `check_arguments`, and `resolved: ResolvedSelection` in PR 8, whose hover and readers read the type arguments. Nothing reads either before.

`field_selection_checks` calls `Fields::resolve_selection` for each selection with the enclosing field's `Field::scope` and the record type (the field's parent, then each returned `record`), then `Declarations::check_arguments`. Each selection is read through `written_selection`. In PR 1, `check_arguments` is not called and the old argument checks stay; PR 4 calls it. A field declaration that is invalid in `iso_fields` gets its own error and no selection checks, and a lookup of its key gives `InvalidFieldError`. `isograph_compiler` re-exports only `declared_iso_field` and `iso_declarations` from its `iso_types` module; every other item of the module is `pub(crate)`.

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
// from crates/isograph_compiler/src/schema.rs, after PR 1
pub enum SelectableKind {
    Opaque,
    /// The type after `to`, as `iso_types` resolved it.
    To(IsoType),
    /// The field is declared with `to`, and its declaration has an error.
    UnresolvedTo,
}
```

`UnresolvedTo` keeps a definition whose `to` does not resolve a `Selectable`, so that go to definition and hover still find it, and hover shows its header alone. `SelectableKind` loses `Copy`, and `selection_set_target` keeps its return type, `DiagnosticResult<EntityName>`: the name that the type after `to` is written with, or an error for a field without `to`, a type parameter after `to` or a declaration with an error (`InvalidFieldError`).

The semantic tokens need only whether a field is declared with `to`, so they read it from the syntax of the declaration and do not depend on `iso_declarations`:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after PR 1
/// What a `field` literal points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredFieldTarget {
    /// The field is declared without `to`.
    Opaque,
    /// The first entity that the type after `to` names.
    To(EntityName),
}

// from crates/isograph_compiler/src/selectable_kinds.rs, after PR 1
/// Whether the field at each selectable name of the literal that resolves is
/// declared with `to`, in source order. Spans are relative to the literal.
#[memo]
pub fn selectable_kinds_in_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> Vec<WithSpan<DeclaredFieldTarget>>;
```

A field declared with `to` has the token of `To` whether or not its declaration has an error.

 In PR 1 the planner and `selectable_reader_selection_set` still build `SelectableKey { entity, selectable: selection.name }` (`crates/isograph_compiler/src/execution_plan.rs:290-297`), because every resolution of PR 1 gives that key: a parent is a bare name. PR 6, where keys start to differ, makes the planner read the resolved key. `RecordPlanKey.entity` (`execution_plan.rs:83-88`) stays an `EntityName`, the outermost name of the type after `to` ("Decisions on PR 1"). It names the record plan's folder only; two keys with equal selection sets are equal plans.

PR 1 reads `iso_types::is_built_in` and `Declarations::entities`, which #1205 adds, and adds these public items, each read by the compiler, the LSP or the artifacts:

```rust
// from crates/isograph_compiler/src/schema.rs, after PR 1
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub name: SelectableName,
    pub parent_entity: EntityName,
    /// The header of the declaration up to the field's name, in the
    /// canonical spacing: `field Root.president`.
    pub header: String,
    pub description: Option<DescriptionValue>,
    pub definition: DefinitionLocation,
    pub kind: SelectableKind,
}

/// What a name in a type refers to when it is not a type parameter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedType {
    /// `String`, `Boolean`, `Number`, `Array`, `Option`, `Result` or
    /// `Never`.
    BuiltIn(EntityName),
    Entity(Entity),
}

/// The built-in type or the first declaration that `name` names.
#[memo]
pub fn named_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> DiagnosticResult<NamedType>;

/// The keyword of a declaration of an entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum EntityKeyword {
    #[strum(to_string = "entity")]
    Entity,
    #[strum(to_string = "struct")]
    Struct,
    #[strum(to_string = "enum")]
    Enum,
}

/// The keyword of the first declaration of `entity_name`.
#[memo]
pub fn entity_keyword<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<EntityKeyword>;
```

```rust
// from crates/isograph_compiler/src/iso_types.rs, after PR 1
/// The field of the first declaration of `field`. `Err` when no literal
/// declares it or when that declaration has an error.
pub fn declared_iso_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<&Field>;
```

`named_type` lets a built-in name be a record type with no special case, so `field String.uppercase to String` selects and hovers as any field. `entity_keyword` gives the key of the `iso()` overload of a `struct` or `enum` literal. `Selectable::header` is `canonical_header` of the declaration (E9). `EntityOrSelectable` (`crates/isograph_lsp/src/entity_or_selectable.rs`) gains `BuiltIn` and `TypeParameter`, and references read the narrower type of the items that a literal declares:

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, after PR 1
pub(crate) enum EntityOrSelectable {
    Entity(Entity),
    Selectable(Selectable),
    /// A built-in type, which no literal declares.
    BuiltIn(EntityName),
    /// A type parameter, at the span of its declaration in the literal of
    /// the name.
    TypeParameter(LiteralSpan),
}

/// An item that a literal declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Declared<'a> {
    Entity(&'a Entity),
    Selectable(&'a Selectable),
}

impl EntityOrSelectable {
    /// `None` for an item that no literal declares by name.
    pub(crate) fn declared(&self) -> Option<Declared<'_>>;
}
```

In `typescript_artifacts`, `module.rs` gains `TypeAlias::type_params`, `TypeScriptType::Object(Vec<ObjectMember>)` in place of `Object(BTreeMap<PropertyName, TypeScriptType>)`, whose members keep the order of the list so that `kind` comes first, `MemberKey::Nominal` for `[nominal]`, `TypeScriptType::Function`, and the keywords `Number`, `Boolean` and `Void`. `imports.rs` gains `AliasOrigin`, which says whether a converted alias is imported from `types.ts` or declared in the module itself. `ModuleImports::entity_type` is removed, and `ModuleImports::iso_type(&IsoType)` replaces it: the record type of an entrypoint is the converted parent of its field, so an entrypoint on a struct or an enum generates as one on an opaque entity does.

Errors. `iso_type_errors_in_file(db, client, path) -> Option<Vec<WithFileSpan<IsoTypeError>>>`, a memo, collects the errors of `iso_declarations`, `iso_fields` and `field_selection_checks` whose literal is in `path`, with the span that a plain function finds in the literal's parse:

```rust
// from crates/isograph_compiler/src/iso_type_errors.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum IsoTypeError {
    #[error("{0}")]
    Declaration(DeclarationError),
    #[error("{0}")]
    Field(FieldProblem),
    #[error("{0}")]
    Selection(SelectionError),
    /// The declaration's key is the key of the earlier declaration in the
    /// literal of the payload, which has an error.
    #[error("An earlier declaration declares this field.")]
    RedeclaredField(LiteralSource),
}

impl IsoTypeError {
    /// The name of the earlier declaration that the error refers to: the
    /// first declaration of a redeclared name, and the earlier field of an
    /// overlap.
    pub fn related_definition<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Option<DefinitionLocation>;
}

/// The span of the name at the end of the path of `error` in `annotation`,
/// or of the whole annotation for an `ArgumentCount`. Each index of the path
/// selects a type argument. `None` when a slot on the way did not parse.
fn type_error_span(annotation: &WithSpan<TypeAnnotation>, error: &TypeError) -> Option<Span>;

/// The span of the name, type parameter, key or variant that `error` is
/// on, or of the declaration's name when that node did not parse.
fn declaration_error_span(declaration: &EntityDeclaration, error: &DeclarationError) -> Span;

/// The span of the name, type parameter, parameter or type that `error` is
/// on, or of the field's name when that node did not parse.
fn field_error_span(declaration: &SelectableDeclaration, error: &FieldError) -> Span;
```

A selection error is at the selection's name, or at the type argument that has it. An error whose node did not parse falls back to the name of the declaration or of the selection, so no error is dropped. `related_definition` gives the first declaration of the name for `Redeclared`, the earlier field for `Overlap`, and the earlier declaration for `RedeclaredField`.

`ReservedName` and `Redeclared` are on the name. `DuplicateTypeParameter`, `DuplicateKey`, `DuplicateVariant` and `DuplicateParameter` are on each later occurrence, at its own position, which the index of `Duplicate` selects, so `struct Triple<A, A, A>` has an error on the second `A` and one on the third. `ShadowingTypeParameter` is on the first occurrence of the parameter, `KindKey` on the first key named `kind`, and `Type` on the name at the end of its path. `ArgumentCount` is on the whole annotation. `CompilerError` (`crates/isograph_compiler/src/compiler_errors.rs:12-22`) gains `IsoType(IsoTypeError)` and a `related_definition` method, and `compiler_errors_in_file` chains `iso_type_errors_in_file`. `IsoTypeError::Argument(ArgumentListError)` comes in PR 4 with `check_arguments`, and `IsoTypeError::Type(TypeProblem)`, an error in the record type of an entrypoint, in PR 8. `lsp_diagnostics_for_file` and its markdown variant (`crates/isograph_lsp/src/file_diagnostics.rs`) return `FileDiagnostic { diagnostic: lsp_types::Diagnostic, related_definition: Option<DefinitionLocation> }`, and `document_diagnostics` in `isograph_cli` turns `related_definition` into the LSP related information "The earlier declaration.", because only `isograph_cli` builds file URIs. `DuplicateDefinition` for entities and selectables and `DuplicateArgumentDefinition` are removed, because `Redeclared`, `Overlap` and `DuplicateParameter` report them. `ValidationError::UnknownEntity` and `UnknownSelectable` stay only for entrypoints, until PR 8; in a field declaration and a selection, `TypeProblem::UnknownName` and `SelectionError::UnknownField` report them. Upstream reports a diagnostic with an embedded location (`../isograph/crates/common_lang_types/src/location.rs:30-35`).

Artifacts. `__isograph/types.ts` (question 11) holds `typescript_declaration` of every entity of `iso_declarations` and of `Option`, `Result` and `Never`, mapped to `module.rs`'s `TypeScriptType`. `module.rs` gains a computed member key for `[nominal]` and imports `type { nominal }` from `@isograph/runtime`. `ModuleImports::iso_type` (`crates/typescript_artifacts/src/imports.rs`) converts an `IsoType` and imports each alias from `types.ts`. The aliases are in name order, and the tuple of a brand prints as a readonly tuple, `readonly [nominal]: readonly ['Cursor']`, with the node that `module.rs` already has. `self` is the converted parent, `parameters` is the converted parameter tuple, and the record type of `IdentityWithInputTo` is the converted type after `to`.

```ts
// generated by crates/typescript_artifacts/src/types.rs
import type { nominal } from '@isograph/runtime';
import type { Clock as Clock__entity } from '../data-layer/entities';

export type Clock = typeof Clock__entity;
export type Cursor = string & { readonly [nominal]: readonly ['Cursor'] };
export type Never = { readonly kind: 'Never'; readonly value: never };
export type Option<T> = ({ readonly kind: 'Option.Some'; readonly value: T } | { readonly kind: 'Option.None' }) & { readonly [nominal]: readonly ['Option', (value: T) => T] };
export type Range = { readonly kind: 'Range'; readonly from: number; readonly to: number } & { readonly [nominal]: readonly ['Range'] };
export type Result<T, E> = ({ readonly kind: 'Result.Ok'; readonly value: T } | { readonly kind: 'Result.Err'; readonly value: E }) & { readonly [nominal]: readonly ['Result', (value: T) => T, (value: E) => E] };
export type Size = { readonly kind: 'Size.Compact' } | { readonly kind: 'Size.Full' };
```

Runtime. `libs/isograph-runtime/src/isoTypes.ts` exports `nominal`, `Unbranded` and `brand`:

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after PR 1
export declare const nominal: unique symbol;

type Branded = { readonly [nominal]: ReadonlyArray<unknown> };

/** `T` without its brand: the value that `brand` takes. */
export type Unbranded<T> = T extends string
  ? string
  : T extends number
    ? number
    : T extends boolean
      ? boolean
      : T extends unknown
        ? Omit<T, typeof nominal>
        : never;

/** The value with its brand, which exists only in the type. */
export function brand<T extends Branded>(value: Unbranded<T>): T {
  return value as unknown as T;
}
```

`brand` is the identity at run time (question 10). tsc 5.6.3 accepts `brand<Cursor>('abc')`, `brand<Range>({ kind: 'Range', from: 1, to: 2 })` and `brand<Option<number>>({ kind: 'Option.None' })`, rejects `brand<Option<number>>({ kind: 'Option.Some', value: 'a' })` and `brand<Cursor>(new String('x'))`, because the unbranded form of a branded primitive is the primitive itself, and rejects an `Option<number>` where an `Option<string>` is expected and an `Option<Cursor>` where an `Option<string>` is expected, because the brand is invariant in `T`, with `nominal` imported by `import type`.

Plugins. The babel plugin (`libs/isograph-babel-plugin/compileTag.js:62`) and the swc plugin (`crates/swc_isograph_plugin/src/lib.rs:29-30`) match `^\s*(entity|struct|enum)\s+\S`. An `entity` call is replaced with `undefined` as today, and a `struct` or `enum` statement is removed. A `struct` or `enum` statement that is the body of another statement, as in `if (x) iso(`struct A(String)`);`, becomes an empty block in both plugins, and each plugin has a test of it.

LSP. The semantic tokens are the parser's (#1224). Hover on an `EntityNameWrapper` in any `TypeAnnotation`, after `to` included, shows the entity (`crates/isograph_lsp/src/entity_or_selectable.rs:42-48`). A built-in type hovers like any other type wherever it appears: `Option`, `Result` and `Never` show the text that a declared enum shows, and `String`, `Number`, `Boolean` and `Array` show the form of an opaque entity's hover with "built-in" where the declared entity names its declaration. Go to definition on a type name leads to its declarations (question 4), on a type parameter to its declaration in the list, and on a built-in name to no location, with no error. A type parameter has no hover. Hover on a field is a code span of its header and the type after `to`, `` `field Option<Cursor>.after to Page<Number>` ``, followed by its description; a field marked `UnresolvedTo` shows its header alone. Completion shows the type after `to` in the same form. Upstream jumps from a type annotation to its entity (`../isograph/crates/isograph_lsp/src/goto_definition.rs:211-213`) and returns no hover for one (`../isograph/crates/isograph_lsp/src/hover.rs:158-159`).

Demo. `demos/presidents/src/data-layer/entities.ts:19` deletes `StringEntity`, because `String` is built in. `field String.uppercase to String` and `field Name.asString to String` keep their text; their parent and record type are the built-in `String`, which converts to `string`, the type that `StringEntity` was backed by.

### PR 2: type arguments in field headers

The user writes `field Root.pages(after: Option<Cursor>) to Page<Number>` and `field User.ids(ids: Array<Id<User>>)`. The parser has read them since #1224. `iso_fields` reads each parameter type and the type after `to` with their arguments through `written_field_declaration`, and `IsoSyntax::TypeArguments` is removed. A field's parent stays a bare name, and type arguments on it are `IsoSyntax::ParentTypeArguments` until PR 6. Errors map through `type_error_span` with a non-empty path: an error inside the type arguments is at the name at the end of its path, and an `ArgumentCount` is at the whole type that has the wrong count, `Result<Number>` in `Array<Result<Number>>`. Hover and go to definition work on each name inside the arguments from PR 1 on, because each is a `TypeAnnotation` node.

Each argument definition of a field is the parameter that `iso_types` validated, read through `declared_iso_field`, so a field whose declaration has any error has no argument definitions, and the planner reports "The declaration of field `Query.user` has an error." for a selection of it:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: EntityName,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 2
/// One parameter of a field, in the position of its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    /// The parameter's type, as `iso_types` resolved it.
    pub type_: IsoType,
}
```

`VariableTypeMismatch` (`crates/isograph_compiler/src/execution_plan.rs`) holds `variable_type: IsoType` and `expected: IsoType`, compares the full types, type arguments included, and prints both: a variable of type `Option<Number>` does not fill a position of type `Option<Cursor>`. `IsoType`, `TypeKind`, `EntityType`, `EntityName` and `TypeParameterName` derive `Hash`, which the plan errors that hold the types need. PR 4 removes `VariableTypeMismatch`, because `check_value` reports `VariableMismatch`.

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs
export type Root__pages__parameters = readonly [after: Option<Cursor>];
```

### PR 3: the presidents demo uses the built-in types

PR 3 needs only PR 1. It is below PR 4, because from PR 4 on a literal does not fit the opaque `entity Int`, and the demo passes `president(1)` to a parameter of type `Int`.

```ts
// from demos/presidents/src/data-layer/entities.ts
export const Int = iso(`entity Int`)<number>();
```

The line is deleted. In `demos/presidents/src/data-layer/fields.ts`, `field President.number to Int` becomes `to Number`, and `(number: Int)` becomes `(number: Number)` in `Root.president`, `Root.predecessor` and `Root.successor` (`fields.ts:59`, `:74`, `:89`), and in `Root.GalleryPage`, `Root.LineagePage` and `Root.Stepper` (`application/pages/GalleryPage.tsx:10`, `application/pages/LineagePage.tsx:8`, `application/components/Stepper.tsx:8`). The generated parameters type is `readonly [number: number]`, the type that `typeof Int__entity` was, so no function changes.

### PR 4: iso values

The user writes `paint(Size.Compact)`, `page(Option.Some(Cursor("a")))`, `range(Range { from: 1, to: 16 })`, `ids(Array[id])`, and sees each value error of iso-types-examples.md at the value that has it. `iso.ts` no longer checks literal arguments in TypeScript (question 15).

Compiler. `field_selection_checks` calls `check_arguments` with the parameters that `resolve_selection` returned, and `SelectionResolution` gains the result:

```rust
// from crates/isograph_compiler/src/iso_types.rs, after PR 4
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SelectionResolution {
    pub field: SelectableKey,
    /// `None` when the selection has no selection set. `Err` when it has
    /// one and its field has no `to`.
    pub selection_set: Option<Result<SelectionChecks, SelectionSetOnFieldWithoutTargetError>>,
    /// Each error of the selection's arguments against the field's
    /// parameters.
    pub argument_errors: Vec<ArgumentListError>,
}
```

`IsoTypeError` gains `Argument(ArgumentListError)`. A value error is at the value at the end of its path, a repeated key of a record value at the key of each later entry, a `MissingArgument` at the argument list, or at the selection's name when the list is not written, and an `ArgumentCount` at the first extra argument.

`selectable_reader_selection_set` reads `field_selection_checks` and lowers the arguments of a selection through `written_selection` and `javascript_value` only when its check has no `argument_errors`, or when the selection did not resolve and passes no argument. Otherwise the reader selection set of the declaration is `UncheckedArgumentsError`, which the planner reports as `InvalidDeclarationError::Lookup`, so no unchecked value is lowered:

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub enum ArgumentValue<TVariable> {
    Variable(TVariable),
    String(StringLiteralValue),
    Integer(IntegerLiteral),
    Boolean(Boolean),
    Object(BTreeMap<ValueKeyName, ArgumentValue<TVariable>>),
    List(Vec<ArgumentValue<TVariable>>),
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 4
pub type ArgumentValue<TVariable> = JavaScriptValue<TVariable>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the declaration of `{0}` passes arguments that have an error.")]
pub(crate) struct UncheckedArgumentsError(pub SelectableKey);
```

A record is an object of its `kind` and its keys in the order of its declaration, so two records that write their entries in another order are one step. `compose_selection` (`crates/isograph_compiler/src/execution_plan.rs:284`) replaces each `Variable` with the entrypoint's value through its own walk, `compose_value`, which stays fallible: a variable that the field does not declare is `UndeclaredVariableError`, which the planner reports as `InvalidDeclarationError::UndeclaredVariable`, and the check of the selection's arguments reports `UnknownVariable` at the variable. `JavaScriptValue::map_variables` replaces each variable where the replacement cannot fail. `VariableTypeMismatch` is removed, because `check_value` reports `VariableMismatch` on the declaration, and `AddressedPlanError` loses `UndeclaredVariable` and `VariableTypeMismatch`. `GrowingArgumentError` stays. Its walk follows the iso `Value` of each argument, so its address follows the payload of every wrapper and variant to the variable, and its message says the variable is "inside a list, a record or a payload". `ValueStep` (`crates/isograph_compiler/src/plan_error.rs:68-74`) gains `Payload`, and `ArgumentAddress` addresses an iso `ValueError` path: `Item(i)` is `Item(i)`, `Key(k)` is `Entry(k)` of the first entry with that key, and `Payload` is the wrapped value. `value_at_step` descends into a record value through `Entry` and into a wrapped value or a variant's payload through `Payload`, and `record_entry` gives the entry at an index of a record value; both are `pub(crate)`, because the spans of the iso type errors read them. `ValidationError::MissingFieldArgument` and `TooManyFieldArguments` are removed, because `ArgumentListError` reports them; `ValueProblem::DuplicateKey` reports what `DuplicateObjectKey` reported before #1224. The tests that #1224 rewrote as `UnsupportedIsoSyntax` tests assert their original behavior with record values, and `a_step_prints_literal_list_and_variable_argument_values` passes a record value and asserts the `Object` kind.

Numbers. `prelude` gains `NumberLiteral`, and `JavaScriptValue::Number` holds one in place of the text:

```rust
// from crates/prelude/src/number_literal.rs, after PR 4
/// A number as written, with or without a fraction or an exponent.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum NumberLiteral {
    Integer(IntegerLiteral),
    Float(FloatLiteral),
}

impl NumberLiteral {
    pub fn text(&self) -> &str;
    pub fn value(&self) -> f64;
}
```

```rust
// from crates/iso_types/src/check.rs, after PR 4
/// The `Number` that `literal` writes. `None` when the nearest `Number`
/// differs from the integer.
pub fn exact_number(literal: &IntegerLiteral) -> Option<f64>;
```

`FloatLiteral` derives `Hash`, `PartialOrd` and `Ord`, and `JavaScriptValue`, `Kind`, `StringLiteral` and `BooleanLiteral` derive `PartialOrd`, `Ord` and `Hash`, because `ReaderSelection`, which holds the arguments of a selection as `ArgumentValue`s, derives them. `Kind::text` gives the characters of a `kind` string, `Range` or `Size.Compact`. `ValidationError::IntegerDoesNotFitI64` (E5) is removed and `ValidationError::InexactInteger` is added, because the iso check, `ValueProblem::InexactInteger`, reports an integer that `Number` does not hold exactly; a directive argument reports `InexactInteger` (question 14). `IsoSyntax` loses `Float`, `ConstructedValue` and `TypedList`.

Artifacts. `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:204`) prints `JavaScriptValue::Object` and `Array` as the data kinds `Object` and `List`, and a literal and a `Kind` as `Literal`, with a number as E5 prints it and a `Kind` as its string. The record-plan hash text (`crates/typescript_artifacts/src/names.rs`, `push_argument_value_text`) prints the new kinds.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, for paint(Size.Compact)
args: [
  {
    kind: 'Object',
    value: [['kind', { kind: 'Literal', value: 'Size.Compact' }]],
  },
],
```

The TypeScript checks of literal arguments are removed (question 15), and the overload of a field is its identity type:

- `push_argument_mismatches`, `argument_type`, `write_selection`, `write_value` and `write_separated` (`crates/typescript_artifacts/src/iso.rs:205-345`).
- `RuntimeTypeName::ArgumentMismatch` and `RuntimeTypeName::CheckedArguments`.
- `TypeScriptType::IntegerLiteral` and `TypeScriptType::BooleanLiteral` (`crates/typescript_artifacts/src/module.rs`), which only that check printed, and their arms in `crates/typescript_artifacts/src/swc.rs`.
- `ArgumentMismatch` and `CheckedArguments` (`libs/isograph-runtime/src/isoTypes.ts:51-72`) and their exports from `@isograph/runtime`.
- The import of `Root__president__parameters` in the demo's `__isograph/iso.ts`, which only the removed checks read.
- The test `the_overload_of_a_field_that_passes_a_literal_is_its_identity` in `crates/typescript_artifacts/tests/generate_artifacts.rs`, whose assertion another test of the file already makes.

LSP. Hover and go to definition on a variant and on a key of a record value find the declaration through the type name that the value writes, `Size` in `Size.Compact`. Hover on a variant shows its enum and the declared type of its payload, "variant **Some** of `Option<T>`, with a payload of type `T`", which is the decided format: the declared types, with no instantiation. Hover on a key of a record value shows its struct and its declared type, "key **from** of `Range`, of type `Number`". Go to definition on a variant leads to the variant in its enum, on a key in a record value to the key in its struct, and on a value's type name to its declaration. A built-in type in a value, `Option` in `Option.Some(1)` and `Array` in `Array[1]`, hovers as it does in a type (PR 1), and a variant of a built-in enum, `Some`, hovers as a variant of a declared enum does. Go to definition on a built-in type or a built-in variant returns no location, with no error. The compiler gains the lookup:

```rust
// from crates/isograph_compiler/src/schema.rs, after PR 4
/// A variant of an enum, or a key of a struct, that a value names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct EntityMember {
    pub entity: EntityName,
    pub member: MemberName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MemberName {
    Variant(VariantName),
    Key(ValueKeyName),
}

/// The location of the name of the variant or of the key in each
/// declaration of its entity that declares it, in source order.
#[memo]
pub fn member_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Vec<DefinitionLocation>;
```

`EntityOrSelectable` gains `Member(EntityMember)`, and `isograph_lsp` depends on `iso_types`. A directive argument reads only what a directive takes today (question 14).

### PR 5: the artifact printer's integer expression is named `NumberLiteral`

From PR 4 on, `Expression::Integer` holds a `prelude::NumberLiteral`, an integer or a float that a plan passes as an argument, so this PR renames it `Expression::NumberLiteral`. `Expression::Number(usize)` already names an index. `TypeScriptType::IntegerLiteral` needs no rename, because PR 4 removes it. The generated files do not change.

```rust
// from crates/typescript_artifacts/src/module.rs, after PR 4
pub(crate) enum Expression {
    Identifier(Identifier),
    String(String),
    Number(usize),
    /// `-` prints as unary minus applied to the digits after it, so `-0` is
    /// negative zero.
    Integer(NumberLiteral),
    // the other variants of today
}
```

```rust
// from crates/typescript_artifacts/src/module.rs, after PR 5
pub(crate) enum Expression {
    Identifier(Identifier),
    String(String),
    Number(usize),
    /// `-` prints as unary minus applied to the digits after it, so `-0` is
    /// negative zero.
    NumberLiteral(NumberLiteral),
    // the other variants of today
}
```

`argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs`) builds `Expression::NumberLiteral`, and `expr` (`crates/typescript_artifacts/src/swc.rs`) prints it.

### PR 6: a field's parent is a type, and the field's identity

The user writes `field Page<Number>.sum`, `field Option<Cursor>.after` and `field Option<Range>.after` and selects `sum` on a `Page<Number>` record. This PR changes `SelectableKey` (question 6) and has no type parameters yet. `iso_fields` reads the parent with its arguments, and `IsoSyntax::TypeArguments` is removed for a parent.

Compiler:

```rust
// from crates/isograph_compiler/src/iso_types.rs
/// The key of `field`: the name that its parent is written with, and its
/// name.
pub fn field_key(field: &Field) -> SelectableKey;
```

```rust
// from crates/isograph_compiler/src/iso_types.rs, after PR 6
/// The key of `field`, from `Field::parent_key`.
pub fn field_key(field: &Field) -> SelectableKey;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoFields {
    /// The literal of each field, at the index that `iso_types` uses.
    pub sources: Vec<LiteralSource>,
    pub validated: ValidatedFields,
    /// The index of each field without an error, by its key.
    pub keys: BTreeMap<SelectableKey, usize>,
}
```

`field_key` keeps its name from PR 1 and reads `Field::parent_key`. `Selectable` gains `key: Option<SelectableKey>`, `None` for a declaration with an error. `selectable_definitions` and `selectable_named` take a key; the definitions of a key are its declaration, then each later declaration that has `Overlap` with it, so go to definition lists both. The planner reads the resolved key: `ReaderSelection.name` holds the `SelectableKey` that the selection resolves to, in place of the selection's name, and a selection that does not resolve fails its reader selection set with `UnresolvedSelectionError(SelectableKey)`. `selection_set_target` is removed, because nothing reads it once the planner reads resolved keys.

Callers: `iso_fields` (to key `field_selection_checks`), `field_selection_checks` (each `SelectionResolution::field`), `declared_field_keys` (`crates/isograph_compiler/src/schema.rs:198`), which lists every key from `iso_fields`. `field_declaration` (`crates/isograph_compiler/src/field_declaration.rs:34`) is keyed by `SelectableKey` in place of `EntityNameAndSelectableName`, and so are `field_argument_definitions`, `selectable_reader_selection_set`, `field_directive_set`, `selectable_kind` and `selection_set_target`. `source_selectable_definitions` matches by key.

Artifacts. `field_folder`, `artifact_path` and the name functions of `crates/typescript_artifacts/src/names.rs:31-69` read the key: `{E}/fields/{name}` and `{E}__{name}` for `ParentPattern::General`, `{E}/fields/{name}{arguments}` and `{E}__{name}{arguments}` with the encoded arguments for `Specific`, `$any/...` for `FieldOwner::EveryType` (question 6). The overload key is the canonical header (question 7):

```rust
// from crates/typescript_artifacts/src/iso.rs:193
literal: format!("field {}.{}", key.entity, key.selectable),
```

```rust
// from crates/typescript_artifacts/src/iso.rs, after PR 6
literal: canonical_header(declaration),
```

`canonical_header(&SelectableDeclaration) -> String` in `isograph_parser::format` prints the header up to the name in the formatter's spacing. `overload_order` (`iso.rs:383`) keeps a longer key ahead of any key that is its prefix. Go to definition and hover on a selection read `SelectionResolution::field` from `field_selection_checks`, so `after` on an `Option<Cursor>` leads to `field Option<Cursor>.after`.

### PR 7: the `iso()` overload of every field has one shape

The overload of every field, declared with `to` or without, generic or not, takes a function of the generic signature of question 12, so that the artifacts have one shape. The runtime's `IdentityWithInput`, `DisposableIdentityWithInput`, `IdentityWithInputTo` and `DisposableIdentityWithInputTo` (`libs/isograph-runtime/src/isoTypes.ts`) are removed.

### PR 8: type parameters and entrypoints with type arguments

The user writes every field declaration and selection of iso-types-examples.md and `entrypoint Page<Number>.sum`.

The parser has read type parameters, selection type arguments and entrypoint type arguments since #1224. `iso_fields` reads both type parameter lists, `field_selection_checks` passes each selection's type arguments to `resolve_selection`, and `UnsupportedIsoSyntax` is removed with its last variants. An entrypoint resolves through `Declarations::resolve_type` and `Fields::resolve_selection` (question 8), so `ValidationError::UnknownEntity` and `UnknownSelectable` are removed, and the entrypoint's errors are `IsoTypeError`s.

Compiler. `entrypoint_execution_plan` (`crates/isograph_compiler/src/execution_plan.rs:105`) is keyed by an `EntrypointKey` built from the entrypoint's resolution:

```rust
// from crates/isograph_compiler/src/iso_types.rs, after PR 8
pub struct EntrypointKey {
    pub record: IsoType,
    pub field: SelectableKey,
    /// The field's type arguments, the parent's first, as in
    /// `ResolvedSelection::type_arguments`.
    pub type_arguments: Vec<IsoType>,
}

pub enum EntrypointError {
    /// The record type does not resolve.
    Record(NonEmpty<TypeError>),
    /// The field does not resolve on the record type.
    Selection(NonEmpty<SelectionError>),
}
```

`type_arguments` tell `entrypoint Root.printId<User>` from `entrypoint Root.printId<Post>`, which question 8 gives different folders and question 12 different output types. An error in the entrypoint's record type is `IsoTypeError::Type(TypeProblem)`. `SelectionResolution` gains `resolved: ResolvedSelection`, which the readers and the hover read. `IsoType`, `TypeKind`, `EntityType` and `TypeParameterName` gain `Ord`, which the key needs, next to the `Hash` that PR 2 adds.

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

`module.rs` gains generic type aliases, generic declared functions, and function types with type parameters. The babel and swc plugins match `field` followed by `<` or whitespace, and compute an entrypoint's path by question 8, with the encoding of question 6. Hover on a selection shows the field, the record type and each type argument: ``field **Page.first**: **Option<Number>**`` followed by `` `T` is `Number` ``.

The output type of every field declared with `to` declares three generic functions over the field's type parameters, so that the artifacts have one shape (question 12): `{E}__{name}__read`, the reader type of a selection with a selection set; `{E}__{name}__no_selection_set`, the type of a selection without one; and `{E}__{name}__constructed_field`, which keeps the check of the merged and reader selection sets that the output type made before:

```ts
// generated by crates/typescript_artifacts/src/output_type.rs, for field Root.president to President
export declare function Root__president__constructed_field(
  constructedField: ReturnType<typeof resolver>[0],
): CheckedConstructedField<
  typeof constructedField,
  typeof constructedField.mergedSelectionSet<ConstructedOnRecord>,
  typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>
>;
export declare function Root__president__read<TRead extends object>(
  constructedField: ReturnType<typeof resolver>[0],
): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;
export declare function Root__president__no_selection_set(
  constructedField: ReturnType<typeof resolver>[0],
): ReturnType<typeof constructedField.noSelectionSet>;
```

The readers are built from the selection checks, so that they apply the type arguments. A generic field without `to` has the overload `<F extends <T>(input: P<T>) => unknown>(field: F) => F`. The type parameter of a read function is named `TRead`, so a field type parameter named `TRead` clashes with it. The runtime's `IdentityWithInputTo` and `DisposableIdentityWithInputTo` (`libs/isograph-runtime/src/isoTypes.ts`) are removed, because the overload of every field with `to` is the generic signature above.

### PR 9: the presidents demo shows structs, enums and literal arguments

```ts
// from demos/presidents/src/data-layer/entities.ts, after PR 9
iso(`struct Name(String)`);
iso(`enum Neighbor { Predecessor, Successor }`);
```

`President`'s backing type has `readonly name: Name`, which the field function that receives the server's body builds with `brand<Name>(body.name)`, the reader of `brand` (question 10), and `field President.name to Name` returns `applyDirectly(self.name, self.name)` unchanged. `Root.predecessor` and `Root.successor` become one field:

```ts
// from demos/presidents/src/data-layer/fields.ts, after PR 9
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
