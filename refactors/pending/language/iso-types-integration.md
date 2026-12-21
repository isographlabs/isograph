# Iso types integration

[Declaration validity](declaration-validity.md) specifies how a lookup distinguishes missing and malformed definitions. [Generic declaration readers](iso-types-interim-readers.md) specifies how steps 16, 18 and 20 retain arity, parameter positions and fields with invalid targets. These amendments supersede the corresponding signatures and staging below.

[The TypeScript conversion](core-host-boundary.md) gives the production excerpts for PR 7 and the primitive import change in PR 10. PR 4 supplies the language definitions. `typescript_artifacts` maps each canonical `BuiltIn` to a `TypeScriptForm` and uses `Primitive::keyword` for primitive types.

Isograph checks every type and value in an iso literal with the iso type system of [iso-types.md](iso-types.md) ([iso-types-examples.md](iso-types-examples.md), [iso-types-algorithms.md](iso-types-algorithms.md)), generates TypeScript from the iso types, and the presidents demo uses the built-in entities. This doc holds the design questions, the extracted PRs, the parser of the iso syntax, and the PRs that build the iso types, each with one purpose.

The stack is sliced by feature. A feature PR adds one syntax to the parser, or the checks, the generated output and the editor support of one feature, and nothing else. "The PRs" lists them, bottom first: the prefactors, the core PRs of `iso_types`, of the iso type conversion in `typescript_artifacts` and of the plan's data, then a parser PR and an integration PR for each feature, then the formatter. The extracted PRs E1 to E7 are on i2. The code of the earlier stack, which was sliced by layer (#1224, #1203 and #1205 to #1207, and the integration PRs above them), is the source that each PR extracts its code from.

The decisions of the iso type stack that this doc takes as settled, in addition to iso-types.md:

- Every struct and every generic enum carries a required brand, `readonly [nominal]: readonly ['Name', (value: T1) => T1, ..., (value: Tn) => Tn]`, which is invariant in each type argument. A non-generic enum has no brand. Each variant has a qualified `kind` and a required `value`. A unit variant has `value: null`. An empty enum has `value: never`.
- A wrapper declared with `String`, `Number` or `Boolean` uses the branded primitive. Other wrappers have only `value` and the brand. A record has its declared keys and the brand. The TypeScript host accepts a key named `kind`.
- No generated file follows declaration order (AGENTS.md, "Coding standards"): the aliases of `types.ts`, the keys of a record type and of a record value, the members of an enum's union and the entries of a plan object are ordered by name, so reordering them in a literal changes no generated file. The orders that stay as written are positional, because the run time reads them by position: a field's parameters and a selection's arguments, a declaration's type parameters and the type arguments of its brand, and the items of a list.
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
- Hover on a type name shows its entity: its keyword and name, and the description of a built-in entity's entry. Hover on a selection shows the field it resolved to and the type of the record under it. Go to definition leads from a type name, a variant, a record key, a type parameter or a selection to its declaration, and to every declaration when the name is declared more than once. Semantic tokens color type names, type parameters, variants, keys, numbers and the keywords `entity`, `struct`, `enum` and `to`.
- `__isograph/types.ts` exports a TypeScript alias for every entity whose TypeScript form is an alias: every declared entity, and `Option`, `Result` and `Never`, which it finds by iterating the definitions of every entity name. A field's `parameters`, `self` and record types use them. A function builds a value of a branded type with `brand`.
- `iso.ts` no longer checks literal arguments in TypeScript. The iso type check has decided before TypeScript runs.

## Design questions

Each question states its decision, with the options it was decided against where they explain it. A decision follows, in this order of authority, the owner's rulings, AGENTS.md, i2's existing pattern and upstream's pattern. Upstream paths are in `../isograph` (commit `262ee53df`). A question that the user decided says so and keeps only the decision.

### 1. Which parser reads the types, values and declarations inside an iso literal

Decided: `isograph_parser` parses the types, values and `entity`, `struct` and `enum` declarations of an iso literal with its own grammar functions over the chunk tree, into spanned AST nodes that derive `ResolvePosition` and record semantic tokens (#1224). The iso type checks in `isograph_compiler` read that AST directly (iso-types.md, "Where the checks run"). No other parser of the iso syntax exists, and the iso type crates have no grammar and do not depend on the parser.

Upstream has one parser too. The iso literal parser parses type annotations (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-874`) and values (`parse_iso_literal.rs:593-688`) itself, and the semantic tokens come from that parser (`../isograph/crates/isograph_lang_parser/src/peekable_lexer.rs:73-74`).

### 2. `<` and `>`

Decided: `<` and `>` are a fourth `BracketKind`, `Angle` (E2). `>>` lexes as two `>` tokens and closes two groups. A comma inside `<...>` is inside the group, so the chunker (`crates/isograph_parser/src/chunk.rs:33-42`) does not split `Result<A, B>` in `field Root.Pairs(r: Result<A, B>)`. A type argument list and a type parameter list are chunked levels with the recovery that every other list has. An unclosed `<` is a bracket error. Upstream lexes neither character: both are `Error` tokens (`../isograph/crates/isograph_lang_parser/src/token_kind.rs:7-89`), and upstream has no generics. Nothing else in the iso grammar uses `<` or `>`, so the bracket reading has no conflict.

### 3. One invalid declaration and the rest of the project

A whole-project validation that returns `Result<Declarations, NonEmpty<DeclarationError>>` means that one invalid `struct` anywhere stops every field, value and selection check in the project and every artifact.

AGENTS.md ("Validate on demand"): invalid input does not break anything that does not depend on the invalid part. Upstream reports a duplicate field as a diagnostic and keeps going (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`).

Decided: each question is a memo keyed by the name that answers it, as i2 keys its schema memos (iso-types.md, "Where the checks run"). A declaration with an error makes `entity_validity` of its name `Invalid`, a type that names it gets `NameProblem::InvalidDeclaration`, and a selection whose only fields of that name have errors gets `ValidationError::InvalidSelectable`, so the reader learns the cause and not "no type is named". Every other declaration and field stays valid. A declaration with a parse error in a part is a definition of its name and is invalid, so a type that names it gets `InvalidDeclaration` too.

### 4. A name declared twice

Decided: the first declaration of a name wins, and each later declaration of the name gets the error. Go to definition on a use of the name returns every declaration. The rule holds for every definition in i2: an entity, a field, and an `entity`, `struct` or `enum` declaration of the iso types. Two fields of one name whose parents overlap follow it too: the first wins, and the later one gets `DuplicateDefinition`, which names the record type that both parents match when they differ, with the earlier declaration as related information. The rule covers the argument definitions of a field and the aliases of a selection set too: the reader uses the first argument definition or selection of a name, and validation reports the error on each later one. Validation counts the arguments of a selection against the same first argument definitions that the plan reads, so `field Query.a(size: Int, size: ID)` takes one argument, and `a(1, 2)` passes too many in validation and in the plan.

First is source order: the paths of the source files ordered by their text, then the start of the literal in its file, which `IsoLiteralStartIndex` gives. Both are deterministic. `source_file_paths` (`crates/isograph_compiler/src/database.rs:148-164`) returns a `BTreeSet<RelativePathToSourceFile>`, and an interned path compares by its text: `StringId`'s `Ord` compares `as_str` (`relay-crates/intern/src/string.rs:136-140`). The set already orders the paths by their text, and E1 does not change it.

Upstream keeps the first entity on an occupied entry and emits a nonfatal diagnostic (`../isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:14-35`). It also keeps the first client field (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`). E1 on i2 keeps `Definitions::first` for lookup and `later` for diagnostics and navigation (`crates/isograph_compiler/src/schema.rs:78-136`).

A built-in entity is a definition of its name too. The definitions of an entity name come from two sources, in this order: `BUILT_INS`, then the declarations in literals in source order, and `source_entity_definitions` lists them (iso-types.md, "The definitions of an entity name"). Upstream's `parse_nested_schema` inserts its built-in scalars before the parsed items through one insertion function, and a redefinition of `String` gets the ordinary "Multiple definitions of `String` were found." (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:36-47`, `../isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:63-71`). First wins across the two sources: a literal that declares `Option` is a later definition of `Option`, whose first definition is the built-in entity, so it gets "Entity `Option` is defined more than once." at its name, with no related location because the first definition has none. No separate check of built-in names exists. Go to definition lists every definition that has a location, so on `Option` it lists nothing when no literal declares `Option`, and it lists the declaration when one does. A reader of a definition does not branch on its source.

### 5. No aggregate of declarations or fields

pico stores a memo's owned result, so a memo cannot return a value that borrows another memo's result (pico.md, "Memos return owned values; borrows are plain functions"). An aggregate `Fields` that borrowed an aggregate `Declarations` could not be a memo.

Decided: neither aggregate exists. Each part of a declaration or a field is a memo keyed by its name or its key (`entity_shape`, `fields_named`, `field_argument_definitions`, `field_scope`), `ResolvedSelection` holds the key of its field, and a function whose result borrows a memo's result is a plain function (iso-types.md, "Where the checks run").

### 6. The identity of a field

A `SelectableKey { entity, selectable }` (`crates/isograph_compiler/src/validation.rs:132`) names one declaration today. After the iso type stack, `field Option<Cursor>.after` and `field Option<Range>.after` are two declarations. The key names the step of a plan (`StepKey`, `crates/isograph_compiler/src/execution_plan.rs:56-60`), the artifact folder `{entity}/fields/{name}` (`crates/typescript_artifacts/src/names.rs:62-69`), the TypeScript names `{entity}__{name}__param` (`names.rs:31-56`), the `iso()` overload key `field {entity}.{name}` (`crates/typescript_artifacts/src/iso.rs:193`), the entrypoint import that the babel and swc plugins build, and go to definition.

Upstream keys a selectable by `(EntityName, SelectableName)` (`../isograph/crates/common_lang_types/src/entity_and_selectable_name.rs:6-9`). Its artifact path is `Type/field/file` (`../isograph/crates/common_lang_types/src/path_and_content.rs:31`), and the plugins compute `/__isograph/${type}/${field}/${artifactType}.ts` from the literal (`../isograph/libs/isograph-babel-plugin/compileTag.js:125`). Upstream has no case to disambiguate.

Decided: the key adds the parent as written, made canonical, and the folder and the TypeScript names spell the canonical parent arguments in a readable encoding.

- Each parent type parameter is replaced by its position, `$0`, `$1`. The encoding reads `iso_types::parent_key` of the parent that `fields_named` resolved, a `ParentKey` whose `Position` variant is a parent type parameter, and writes `$` followed by the position; it reads no text of a type parameter. The overlap check guarantees that two fields of one name on one entity have different canonical parents, so the key is unique.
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
// from crates/isograph_compiler/src/validation.rs, after PR 39
/// Names one field declaration. Two declarations with one name on one
/// entity have parents that cannot match one record type, so their
/// canonical parents differ.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
#[display("{entity}.{selectable}")]
pub struct SelectableKey {
    entity: FieldOwner,
    pub selectable: SelectableName,
    parent: ParentPattern,
}

impl SelectableKey {
    pub fn bare(entity: EntityName, selectable: SelectableName) -> Self;
    pub fn entity(self) -> FieldOwner;
    pub fn parent(self) -> ParentPattern;
}

pub(crate) fn field_key(selectable: SelectableName, parent: &IsoType) -> SelectableKey;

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

The two constructors keep `EveryType` paired with `General`. Only an entity can have a specific argument pattern. `field_key` derives the owner and pattern from the same parent. `bare` accepts an entity name for a general field. Diagnostics display the owner and field name. File names and record plan hashes include the pattern.

`CanonicalTypeArguments` is a `string_key_newtype!` in `common_lang_types` that holds the encoded text, so `SelectableKey` stays `Copy`. The folder is `{entity}/fields/{selectable}{parent}` and each name is `{entity}__{selectable}{parent}__{suffix}`. The field `entity` keeps its name and holds `FieldOwner`, because a field on every type has no entity. A different field name is a rename, which needs the user's approval.

### 7. The `iso()` overload key of a header that has `<`

The `iso()` overload matches the text at the start of a literal after leading whitespace: `MatchesWhitespaceAndString<'field Root.president', T>` (`libs/isograph-runtime/src/isoTypes.ts:9-14`). Upstream does the same (`../isograph/crates/artifact_content/src/iso_overload_file.rs:170-194`), and orders a name before any name that is its prefix (`iso_overload_file.rs:446-467`).

Decided: the key is the header up to the field's name in its canonical spacing, `field<T> Page<T>.contains`, with the type parameter names as written. The formatter (`crates/isograph_parser/src/format.rs`) writes headers in the canonical spacing (#1224), and nothing else reports a header that is not canonical. A literal written `field<T> Page< T >.contains` matches no overload until it is formatted, as `field  Root.president` with two spaces does today and as upstream does.

### 8. Entrypoints of generic fields

`entrypoint Root.GalleryPage` names an entity and a field. The record type of an entrypoint is the entity (iso-types-algorithms.md step 5). An entrypoint of `field Page<Number>.sum` or `field Root.printId<T>(id: Id<T>)` needs a full record type and the field's own type arguments.

Decided: an entrypoint writes a type for its record and the field's own type arguments, like a selection: `entrypoint Page<Number>.sum`, `entrypoint Root.printId<User>`. Resolution is `entrypoint_resolution`, which resolves the record type and calls `resolve_selection` with it, and checks no argument. Every entrypoint's artifacts are in one folder with one rule: `{Type}/entrypoints/{name}{arguments}`, where `{Type}` is the name of the record type and `{arguments}` encodes the record type's arguments and then the field's own type arguments as question 6 does (each type is `$` followed by its name, then its arguments). An entrypoint has no type parameters, so no `$0` appears.

```text
// the folder of each entrypoint's entrypoint.ts and execution_plan.ts
entrypoint Root.GalleryPage      -> Root/entrypoints/GalleryPage
entrypoint Page<Number>.sum      -> Page/entrypoints/sum$Number
entrypoint Root.printId<User>    -> Root/entrypoints/printId$User
entrypoint Option<Cursor>.after  -> Option/entrypoints/after$Cursor
entrypoint Number.describe       -> Number/entrypoints/describe
```

The compiler and the babel and swc plugins compute the folder from the text of the literal, the same way: the first name of the header is `{Type}`, the name after the period is `{name}`, and every other name of the header, in order, is written as `$` followed by the name. The encoding of a valid entrypoint is injective, because the entity's arity says how many of the encoded types are the record's. The folder does not depend on which field declaration the entrypoint resolves to, which the plugins cannot know. E7 moved today's entrypoints to `{Type}/entrypoints/{name}`; PR 46 adds the arguments.

### 9. Where the TypeScript conversion lives

`typescript_artifacts` builds a TypeScript AST (`crates/typescript_artifacts/src/module.rs:94-139`), prints it with swc (`crates/typescript_artifacts/src/swc.rs:184`), and derives each import from the names the AST references (`crates/typescript_artifacts/src/imports.rs`).

Decided: the conversion of an `IsoType`, a `NamedEntity` and a field's parameters lives in `typescript_artifacts` (`iso_type.rs`, PR 7) and produces `module.rs` nodes, which `module.rs` extends where it lacks one (iso-types.md, "TypeScript"). There is one TypeScript AST, one printer (swc) and one copy of the rules, and no type of the conversion has a `Display`. `typescript_artifacts` already depends on `isograph_compiler`, and it depends on `iso_types` from PR 7. A separate crate that returned its own `TypeScriptType` would hold a second type with the name of `module.rs:99`, and a mapping between the two. Upstream prints TypeScript types as strings (`../isograph/crates/artifact_content/src/format_parameter_type.rs:5-66`); i2 deviates because its artifacts are an AST printed by swc.

### 10. Literal arguments in an execution plan

Upstream stores argument data in `isograph/libs/isograph-react/src/core/util.ts:13–33` and materializes objects in `isograph/libs/isograph-react/src/core/read.ts:475–485`. The i2 runtime substitutes variables and builds objects from the plan's entries in `libs/isograph-runtime/src/executionPlan.ts:336–350`. The [TypeScript printer](typescript-value-shapes.md) writes a primitive wrapper as its payload, another wrapper as `{ value }`, a record as just its declared entries, and a variant as `{ kind, value }`. A unit variant needs a literal `null` for `value`. This generated literal does not change the iso grammar, where `null` is a variable name.

The plan's literal data is i2's `ArgumentValue` (`crates/isograph_compiler/src/field_declaration.rs:84-93`), which gains a record's entity and the variants `Number`, `Wrapper` and `Variant` (PR 8), and which `check_value` returns for a value that it checked without a problem (PR 24), so no unchecked value is lowered. `ArgumentValue` holds the value at the iso level, and `typescript_artifacts` determines its JavaScript representation. `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:203-268`) writes each record as `Object` with only its declared entries by name. The record's name distinguishes constructors during plan comparisons and in plan names. `push_argument_value_text` (`crates/typescript_artifacts/src/names.rs:181-212`) writes the text of a record plan's hash. Those are the two printers of a plan value, and no third exists. No generated file calls `brand`. `brand`, `Unbranded` and `nominal` stay in `libs/isograph-runtime/src/isoTypes.ts`: `brand` and `Unbranded` are read by TypeScript that a user writes, such as `brand<Name>(body.name)` in a field function of the demo (PR 47), and `nominal` by every generated brand. The value lines of the TypeScript section of iso-types-examples.md print that data (`Cursor("abc") -> 'abc'`).

### 11. Where the TypeScript aliases live, and what a `struct` literal is

Decided: `__isograph/types.ts` exports every alias: `type Cursor = string & { ... }`, `type Option<T> = ...`, `type Root = typeof Root__entity` (importing the const from the user's file). A `struct` or `enum` literal is a statement, ``iso(`struct Cursor(String)`);``, whose overload returns `void`, and the plugins remove it. A user imports `import type { Cursor } from './__isograph/types'`. Upstream has no declared types; its scalars map to `string`, `number` or `boolean` (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:50-136`), and it generates no enum types (`parse_nested_server_schema.rs:607-619`).

An opaque entity keeps its form: `export const Clock = iso(`entity Clock`)<number>();`, and `type Clock = typeof Clock__entity`. A generic opaque entity gives a generic function type as its backing type, `export const Handle = iso(`entity Handle<T>`)<<T>() => HandleImpl<T>>();`, and `type Handle<T> = ReturnType<typeof Handle__entity<T>>`, which is the conversion of PR 7.

### 12. The function of a generic field in TypeScript

The function of `field<T> Page<T>.first to Option<T>` must work for every `T`, and its output type must be `ReturnType<typeof resolver<number>>` for a `Page<Number>`. The existing output types instantiate the methods of a constant (`typeof constructedField.readerSelectionSet<ConstructedOnRecord, object>`, `demos/presidents/src/__isograph/Root/fields/president/output_type.ts`), and a constant cannot depend on the type parameter of an alias.

- Option A: the `iso()` overload of a generic field constrains the function to a generic signature: `<F extends <T>(input: Page__first__param<T>) => ConstructedField<Option<T>>>(field: F) => F`. TypeScript contextually types an unannotated input, but a resolver that ignores its input can retain a non-generic signature. The output type is `ReturnType<typeof resolver<T>>`. The reader type of a selection with a selection set is a declared generic function per field declared with `to`, `declare function Page__first__read<T, TRead extends object>(constructedField: ReturnType<typeof resolver<T>>): ReturnType<typeof constructedField.readerSelectionSet<unknown, TRead>>;`, and a reader writes `ReturnType<typeof Page__first__read<T, { readonly isSome: ... }>>`. tsc 5.6.3 accepts this, including inside a generic alias.
- Option B: the overload instantiates `T` as `unknown`. The output of `contains` on a `Page<Number>` is then the output on a `Page<unknown>`.

Decided: A, for every field with `to`, generic or not, so that the artifacts have one shape. Upstream has no generics.

A resolver such as `() => 1` satisfies a generic constraint without itself accepting any type arguments. TypeScript rejects the direct instantiation in the previous output.

```ts
// generated by crates/typescript_artifacts/src/output_type.rs, before
export type Page__size__output_type<T> = ReturnType<typeof resolver<T>>;
```

The output module of a generic field gives the resolver a private declaration with a fallback signature. Instantiating the intersection discards signatures that cannot take the supplied arguments. `ReturnType` chooses the last applicable signature, so the resolver's own generic signature comes last. The fallback preserves the inferred result of a non-generic resolver. The declaration generates no JavaScript.

```ts
// generated by crates/typescript_artifacts/src/output_type.rs, after
declare const typed: (<T>() => ReturnType<typeof resolver>) & typeof resolver;
export type Page__size__output_type<T> = ReturnType<typeof typed<T>>;
```

`output_type_module` passes the field's type parameters to `resolver_return_type`. The function returns the declaration when the parameter list is nonempty and the result type for the field. The disposable case projects element zero after instantiation. The same type supplies each reader of a field with a target. The printer parenthesizes a function operand of an intersection.

```rust
// from crates/typescript_artifacts/src/output_type.rs, after
fn resolver_return_type(
    field: SelectableKey,
    type_params: &[TypeParam],
    directive_set: SelectableDeclarationDirectiveSet,
    imports: &mut ModuleImports,
) -> Result<(Option<TypedName>, TypeScriptType), IdentifierError>;
```

### 13. `null`, object literals and block strings

Today a value is a variable, a string or block string, an `i64` integer, `true`, `false`, `null`, an object `{ k: v }` or a list `[a, b]` (`crates/isograph_parser/src/arguments.rs:69-78`), as upstream's (`../isograph/crates/isograph_lang_types/src/declarations/selection_argument.rs:49-59`). In the iso grammar, a record writes its type (`Range { from: 1 }`), a list is written without a type prefix (`[1, 2]`), a block string is not a value (iso-types.md, "Values"), and a number is its text, checked against `Number`; integer text is emitted unchanged and nonfinite floats report `NotFinite`.

Decided: `null` is an ordinary variable name (E3), and `true` and `false` stay lowercase booleans. The rest is the iso grammar, and PR 23 removes the untyped object literal. The integer range check left the parser in E5 (`ValidationError::IntegerDoesNotFitI64`), and PR 24 replaces it with the iso check. `ValidationError::LiteralArgumentName` keeps rejecting a parameter named `true` or `false` and accepts one named `null` (E3). The deviation from upstream is the iso type design.

The escapes of a string are the isograph lexer's (`\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t`, `\uXXXX`, `crates/isograph_parser/src/token_kind.rs:113-133`). Each of them is also an escape of a JavaScript single-quoted string, so the text between the quotes converts unchanged, with each unescaped `'` escaped.

### 14. Directive arguments

Directives take the same value grammar today (`crates/isograph_compiler/src/directive_set.rs:91-120`). Decided: they take the iso value grammar, and `DirectiveDeserializer` reads only what a directive takes today: strings, booleans, and integers. Integer deserialization retains the existing Rust consumer's numeric conversion and range requirements, without an additional JavaScript exactness restriction. A list, a float, a variable and a constructed value deserialize as an error, because no directive takes one. The alternative, a second value grammar for directives, keeps a grammar alive only for directives.

### 15. TypeScript checks of literal arguments

Decided: literal arguments in iso syntax are checked in Rust, and the TypeScript checks are removed. `iso.ts` checks each literal argument against the parameters type today (`ArgumentMismatch`, `CheckedArguments`, `crates/typescript_artifacts/src/iso.rs:205-299`, `libs/isograph-runtime/src/isoTypes.ts:51-72`). PR 24 removes both runtime types and `push_argument_mismatches` in the same PR that makes the Rust check report every case they reported, because `push_argument_mismatches` compares the plain data of a checked value with the branded parameter type and rejects it: `'x'`, the data of `Cursor("x")`, is not a `Cursor` in TypeScript, and neither is a record without its brand. No PR of the stack holds the Rust check without the removal. Upstream checks arguments in Rust (`../isograph/crates/isograph_schema/src/validate_argument_types.rs:143`, `value_satisfies_type`).

### 16. Plugin-provided entities

mental-model.md: "Until the plugin interface exists, no plugin provides an entity or a selectable, and iso literals are the only definitions." `crates/graphql_schema_parser` has no dependent.

Decided: the definitions of an entity name come from two sources, `BUILT_INS` and the iso literals, which `source_entity_definitions` chains in that order (iso-types.md, "The definitions of an entity name"), and the fields come from iso literals, through `source_iso_literal_items` (`crates/isograph_compiler/src/schema.rs:388-408`). `source_entity_definitions` and `source_iso_literal_items` are the places where the iso type memos iterate sources, and the source trait would extend them. This integration does not design that trait.

### 17. mental-model.md and the invariants

mental-model.md says that a type in iso is an entity name with no list or non-null wrapper, that a nullable type is an entity backed by `number | null`, that TypeScript checks a literal argument against the backing type, and that a selectable is identified by `(parent, name)`. The iso type system replaces all four. Decided: E6 rewrites "Entity", "EntityDeclaration", "Selectable", "Arguments" and the examples of mental-model.md before any code.

"The framework is dumb" holds. The runtime and the generated code still know nothing about the values that fields return: a `to Option<T>` field's function returns what it wants, and `constructRecord` receives whatever the function passes, untouched. The compiler knows the shape of argument literals, which the framework itself writes into plans. "No network protocol" is untouched. "Generated artifacts are plain object literals and types" holds by question 10.

### 18. Demos

Decided: `demos/presidents` is the only demo. Its `entity` declarations change as follows. `entity String` (`StringEntity`) is deleted in PR 10, which makes the entries of `BUILT_INS` the first definitions of their names: it would be a later definition of `String`, and `field String.uppercase` and every `to String` read the built-in `String`, whose TypeScript is `string`, the type that `StringEntity` was backed by. `entity Int` stays valid as an opaque entity until PR 22 replaces it with `Number`, directly below PRs 23 and 24, from which a literal does not fit an opaque entity. `entity Name` becomes `struct Name(String)` in PR 47. `entity Root` and `entity President` stay opaque entities. PRs 47, 48 and 49, which reviewers can approve one by one, show the new features: `struct Name(String)` in place of `entity Name`, `struct Term { start: Number, end: Number }` in place of the string `yearsInOffice`, and `field Root.neighbor(number: Number, side: Neighbor) to President` with `enum Neighbor { Predecessor, Successor }` in place of `Root.predecessor` and `Root.successor`, so that a plan carries an enum literal.

### 19. `IsographSemanticToken::BooleanOrNull`

Decided: the token is renamed `Boolean` (E4), directly after E3 makes `null` a variable, from which point the token covers `true` and `false` only.

## Decisions of the restructure

The user decided each of these questions.

- R. The stack is sliced by feature, and each PR has one purpose. The core PRs land first, with unit tests as their only reader, and a core item or a compiler item may land before the PR that reads it. A parser PR is directly below the integration PR of its syntax, and between the two the compiler reports the new syntax as `ValidationError::UnsupportedIsoSyntax` ("The PRs", "Interim errors"). No syntax is ignored silently, and PR 46 removes the error.
- V. A declaration whose literal's item parsed is a definition of its name, whatever the parse errors under the name, and it is invalid when a part of it did not parse, so a type that names it gets `NameProblem::InvalidDeclaration`, as for a declaration with a validation error (question 3). No list of names that did not convert exists.
- T. The parser records `Type(Reference)` for every name in a type, because it does not resolve names (AGENTS.md, "Validate on demand"), so a type parameter reference is colored as a type.
- W. No check reads text that the user did not write. The unit is one type annotation, which is `CheckFailure::Unparsed` when a slot under it did not parse (an `Err` slot or a slot with leftover `extra`), and one value slot, which the value check skips (iso-types.md, "Behaviors that the per-name memos change").
- P. Each test is in the PR that adds what it asserts: a unit test of a core function in its core PR, a parser test in the parser PR of its syntax, and a test of the iso type checks, which builds a test database from source text, in the integration PR of its feature. No PR has a stub or a `todo!()`.
- B. `EntityDeclaration` holds its payload as `body: Option<WithSpan<EntityBody>>`. `None` is the absent body of an opaque entity. The `ResolvePosition` derive supports only enum variants with one unnamed field (`crates/resolve_position_macros/src/resolve_position_macro.rs:363-373`).
- O. mental-model.md orders the definitions of a name by path text, then position (E1).
- F. The memos keyed by name in place of whole-project validation, `DuplicateDefinition` on later definitions only, keys for pico and the parent key, the TypeScript conversion to `module.rs` nodes, and the plan's `ArgumentValue` returned by the value check are iso-types.md, and its "The PRs" says which PR adds each.
- L. The formatter keeps its layout until PR 50: an angle group and a wrapped group are written one item per line, as every group is today, and PR 50 writes them on one line.

Decisions on the integration PRs:

- An entrypoint keeps `ValidationError::UnknownEntity` and `UnknownSelectable` until PR 46, because no iso type check resolves an entrypoint before PR 46. PR 46 removes both, because entrypoints then resolve through `iso_types`.
- A field declaration whose header has a parse error is in `fields_named` of its name, with its key when its parent parsed, and `field_validity` of that key is `Invalid`, so that a selection of it has `InvalidSelectable`. A field whose parent did not parse has no key and makes a selection of its name `InvalidSelectable` too. A field that holds syntax with `UnsupportedIsoSyntax` is `Invalid` in the same way until the integration PR of the syntax.
- The message of `DuplicateSelectableError` holds no index. `DuplicateSelectableError::earlier` is the location of the earlier declaration's name, which the diagnostic shows as related information. For fields, the later of two fields whose parents overlap gets `DuplicateDefinition` (question 4).
- `module.rs` gains generic type aliases in PR 7, because the conversion of `Option<T>` and `Result<T, E>` declares them and PR 7's tests assert them.
- `RecordPlanKey.entity` stays an `EntityName`, the outermost name of the type after `to`, until a type parameter can be that type (PR 42), because nothing produces `$any` before then.
- A `struct` or `enum` literal has an `iso()` overload keyed by its header, `'struct Cursor'` or `'enum Size'`, that returns `void`.
- A field's parent may be any type, a built-in entity such as `String` included, with no special case: `field String.uppercase to String` in the demo is valid, and the LSP reads a built-in name as a record type for hover, go to definition and completion. Isograph ships no fields on the built-in entities.

## Extracted PRs

Each extracted PR is one commit that reviewers can approve without the rest of the stack. E1 to E7 are on i2:

- E1: the first definition of a name wins.
- E2: `<` and `>` are a bracket kind.
- E3: `null` is an ordinary variable name.
- E4: `IsographSemanticToken::BooleanOrNull` is `Boolean`.
- E5: an integer value holds its text, and its range check moves from the parser to validation.
- E6: mental-model.md describes the iso types.
- E7: every entrypoint's artifacts are in `{Type}/entrypoints/{name}`.

E8 and E9 read nodes that the parser PRs add, so each lands in the integration PR that first has its nodes. The references of E8 land in PR 10 (the payload of a wrapper), PR 12 (the key types of a record), PR 14 (the payload types of variants), PR 17 (type arguments), PR 19 (parameter types), PR 21 (the type after `to`), PR 39 (the parent) and PR 46 (an entrypoint), and `items_that_parsed` takes any iterator of slots from PR 16. `canonical_header` of E9 lands in PR 39, its first reader.

## The parser of the iso syntax

This section is the parser of the earlier #1224 (`origin/iso-types/parser`), which the parser PRs of "The PRs" add one syntax at a time. After PR 45, the user writes every literal of iso-types-examples.md, and `parse_iso_literal` returns its AST, every parse error, and its semantic tokens. `isograph_parser` reads the names through `common_lang_types`, which re-exports them from `iso_types` (PR 2). PR 13 adds `VariantName` to the re-export and PR 16 adds `TypeParameterName`. PR 33 represents every number as a `NumberValue` containing the original `NumberLiteralText`.

A malformed item of a list is an `Err` slot, and the other items of the list parse. The parser resolves no name and checks no arity: `Option`, `Page<Number, String>` and `Foo<Bar>` all parse.

#### Lists

One rule covers every list: the chunker (`crates/isograph_parser/src/chunk.rs:33-51`) splits the interior of a group into chunks at each separator. A separator is a comma, one or more line breaks, or a comma together with line breaks. A trailing separator at the end of the group is allowed, and a comma with no item before it is `CommaWithoutItem`. The chunker reports each `CommaWithoutItem` as an error, as today, and no node records it, because every check reads only the items that parsed. With `<` and `>` as the `Angle` bracket kind (E2), the rule covers type arguments and type parameters, the variants of an enum, the keys of a record declaration, the entries of a record value, the items of a list value, the arguments of a selection and of a directive, the parameters of a field, and the selections of a selection set. Each of these lists has a test that accepts a trailing comma.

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
wrapped-type    = "(" , list( type ) , ")" ;
record-keys     = "{" , list( name , ":" , type ) , "}" ;
variant         = name , [ wrapped-type ] ;
parameter       = name , ":" , type ;
selection-set   = "{" , list( selection ) , "}" ;
selection       = [ name , ":" ] , name , [ type-arguments ] , [ "(" , list( value ) , ")" ] ,
                  directives , [ selection-set ] ;
value           = name | string | number
                | "[" , list( value ) , "]"
                | value-type , "(" , list( value ) , ")"
                | value-type , "{" , list( name , ":" , value ) , "}"
                | value-type , "." , name , [ "(" , list( value ) , ")" ] ;
value-type      = name , [ type-arguments ] ;
list( x )       = [ x , { separator , x } , [ separator ] ] ;
list1( x )      = x , { separator , x } , [ separator ] ;
```

- Each literal holds exactly one declaration. Content after it is `Expected the end of the declaration` at the first item after it, and is the slot's `extra`.
- Keywords are contextual: `entity entity` is an opaque entity named `entity`.
- A name as a value is a variable, except `true` and `false`, which are booleans. `null` is a variable (E3).
- A square bracket group starts a list. A name followed directly by an angle group, a parenthesis group, a brace group or a period starts a constructed value. After a value type with type arguments, the value continues with `(`, `{` or `.`. Otherwise the parser reports `Expected '(', '{' or '.' after the type of a value`. A brace group alone is not a value: a record writes its type.
- A wrapped type and a wrapped value are lists, parsed as an argument list is, so `()` and `(Number, String)` parse. That a wrapped type holds exactly one type is a check of the declaration, `DeclarationProblem::WrappedTypeCount` (PR 10 for a struct, PR 14 for a variant), and that a wrapped value holds exactly one value is a check of the value, `ConstructorShapeMismatch::Wrapper` (PR 28 for a wrapper value, PR 32 for a variant value).
- A block string is not a value (iso-types.md, "Values"). A string keeps its text between the quotes, with the escapes of the isograph lexer (question 13).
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

/// The payload of a `struct` and the variants of an `enum`.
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

`ChunkedLevel` keeps its shape. A list node is a tuple struct of its slots, as `ListLiteral` and `ArgumentList` are on i2, and its readers read `.0`: `TypeArgumentList`, `TypeParameterList`, `WrappedType`, `RecordDeclaration`, `VariantList` and `WrappedValue`. `WrappedType` and `WrappedValue` are `Vec`s, as `ArgumentList` is, so that `()` parses.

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
pub struct WrappedType(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<WrappedTypeItem, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// The type in a `WrappedType`. It is a slot item of its own, as `Argument`
/// and `ListLiteralValue` are, because the `ResolvePosition` derive of `Slot`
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

The derive of `Slot` (`crates/isograph_parser/src/chunk.rs:185-196`) gains the pairs `(<TypeAnnotation, UnparsedChunkItems>, TypeArgumentListPath<'a>)`, `(<TypeParameterNameWrapper, UnparsedChunkItems>, TypeParameterListPath<'a>)`, `(<WrappedTypeItem, UnparsedChunkItems>, WrappedTypePath<'a>)`, `(<RecordKeyDeclaration, UnparsedChunkItems>, RecordDeclarationPath<'a>)`, `(<VariantDeclaration, UnparsedChunkItems>, VariantListPath<'a>)` and `(<PayloadValue, UnparsedChunkItems>, WrappedValuePath<'a>)`, and its `ListLiteralValue` pair retains `ListLiteralPath<'a>`. `UnparsedChunkItemsParent` gains a variant for each new list path and slot path, as it has `ArgumentList` and `ArgumentSlot`: `WrappedType` and `WrappedTypeItemSlot` in PR 9, and the others in the parser PR of each list. `IsographResolutionNode` gains a variant for each new path, with `#[from]` on each slot path, as today.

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
    Number(NumberValue),
    Boolean(BooleanValue),
    /// The expected type supplies the element type of a list such as `[1, 2]`.
    List(ListLiteral),
    /// `Cursor("a")` or `Range { from: 1 }`
    Entity(Box<EntityValue>),
    /// `Size.Compact` or `Option.Some(5)`
    Variant(Box<VariantValue>),
}

#[resolve_position(parent_type = NonConstantValueParent<'a>)]
pub struct NumberValue(pub common_lang_types::NumberLiteralText);

/// The type that a constructed value writes before its payload.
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
pub struct ListLiteral(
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
pub struct WrappedValue(
    #[resolve_field]
    pub Vec<WithSpan<Result<Slot<PayloadValue, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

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

`ConstructorPayload::Wrapped` holds its `WrappedValue` unboxed, because a `WrappedValue` and an `ObjectLiteral` are each one `Vec`.

`ListLiteral`, `EntityValue` and `VariantValue` take `NonConstantValueParent<'a>` as their parent, as `ListLiteral` and `ObjectLiteral` do today, because the `ResolvePosition` derive of an enum passes the enum's parent to each payload. `ObjectLiteral` and `ObjectEntry` keep their names and are the record payload; `ObjectLiteral` takes `EntityValuePath<'a>` as its parent in place of `NonConstantValueParent<'a>`. `ObjectEntry` and `ListLiteralValue` are unchanged. The paths `ListLiteralPath`, `EntityValuePath`, `WrappedValuePath`, `PayloadValueSlotPath`, `PayloadValuePath`, `VariantValuePath`, `ValueTypePath` and `NumberValuePath` follow the pattern above.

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

`EntityNameWrapperParent` loses `EntrypointDeclaration`, `SelectableDeclaration` and `VariableDeclaration`, because each of those holds a `TypeAnnotation`. `ValueKeyNameWrapper` takes `ValueKeyNameWrapperParent<'a>` in place of `ObjectEntryPath<'a>`. `common_lang_types` re-exports `TypeParameterName` and `VariantName` from `iso_types`.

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

pub(crate) fn consume_wrapped_type(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<WrappedType>>;

pub(crate) fn parse_record_declaration(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
) -> RecordDeclaration;

fn parse_record_key_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<RecordKeyDeclaration, WithSpan<AstError>>;

pub(crate) fn parse_variant_list(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
) -> VariantList;

fn parse_variant_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<VariantDeclaration, WithSpan<AstError>>;

// from crates/isograph_parser/src/parse_iso_literal.rs
/// An `entity`, `struct` or `enum` declaration, whose body the keyword's
/// arm reads with `parse_body`: no body for `entity`, `parse_struct_body`
/// for `struct` and `parse_enum_body` for `enum`.
fn parse_entity(
    cursor: &mut ItemCursor<'_>,
    parse_body: impl FnOnce(
        &mut ItemCursor<'_>,
    ) -> Result<Option<WithSpan<EntityBody>>, WithSpan<AstError>>,
) -> Result<EntityDeclaration, WithSpan<AstError>>;

fn parse_struct_body(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<EntityBody>, WithSpan<AstError>>;

fn parse_enum_body(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<EntityBody>, WithSpan<AstError>>;

// from crates/isograph_parser/src/arguments.rs
fn parse_constructed_value(
    cursor: &mut ItemCursor<'_>,
) -> Result<NonConstantValue, WithSpan<AstError>>;

fn consume_wrapped_value(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<WrappedValue>>;
```

`consume_wrapped_type` parses its group as `consume_argument_list` (`crates/isograph_parser/src/arguments.rs:203-215`) does. `consume_wrapped_value` parses its group the same way, and each slot reads a `NonConstantValue` with `parse_non_constant_value` and wraps it in `PayloadValue`:

```rust
// from crates/isograph_parser/src/types.rs, in PR 9
pub(crate) fn consume_wrapped_type(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<WrappedType>> {
    cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| {
            WrappedType(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Parenthesis),
                |cursor| parse_type_annotation(cursor).map(WrappedTypeItem),
            ))
        },
    )
}
```

`chunk.rs` keeps `parse_each_chunk` and `parse_stream` as they are on i2. It gains only the `UnparsedChunkItemsParent` variants and the `Slot` pairs of the new lists.

- `consume_type_argument_list` and `consume_type_parameter_list` return `Ok(None)` when no angle group is next, and the error `Expected a type` or `Expected a type parameter`, found nothing more, at the group's interior when the group is empty.
- The grammar of a type, of a wrapped type, of record keys and of variants is in `types.rs`. `parse_entity_body` reads the brace group of a `struct` with `parse_record_declaration` and of an `enum` with `parse_variant_list`.
- `consume_wrapped_type` and `consume_wrapped_value` return `None` when no parenthesis group is next. Each chunk of the group is a slot, so `()` is an empty list, `(Number, String)` is two slots, and two items without a separator are `Expected a comma, a line break, or ')'` at the second item, the slot's `extra`. `parse_each_chunk` records the comma marker after each slot that parsed, so the formatter writes a wrapped group one item per line until PR 50.
- `parse_iso_literal_item` dispatches on `entity`, `struct`, `enum`, `entrypoint` and `field`. `parse_entity` (`parse_iso_literal.rs:265`) becomes the parse of all three declaration keywords, with `parse_entity_body`. `parse_type_dot_name` (`parse_iso_literal.rs:239`) reads a `TypeAnnotation` before the period and the type parameters or type arguments after the name. `parse_selectable_declaration` reads the type parameters after `field`. `consume_to_target` reads a `TypeAnnotation`. `parse_selection` reads type arguments after the name.
- `parse_non_constant_value` (`arguments.rs:326`) reads a number, and calls `parse_constructed_value` when an identifier is followed by an angle group, a parenthesis group, a brace group or a period (`ItemCursor::peek_kind_after_next`).

#### Parse errors

The error types stay `ParseError` (`Ast`, `Bracket`, `Comma`) with `WithSpan`, relative to the literal (`crates/isograph_parser/src/parse_error.rs`). `AstError` keeps the variants of E5. The parser records the text of every number as `NumberLiteralText`. `Expectation` gains the variants of the iso syntax:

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
}
```

```rust
// from crates/isograph_parser/src/parse_error.rs, the new and changed
// arms of Display for Expectation
Expectation::Value => write!(
    f,
    "a value, like foo, 42, \"bar\", true, Size.Compact, Cursor(\"a\") or [1]"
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
    write!(f, "'(', '{{' or '.' after the type of a value")
}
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

The parser records `Keyword` for `struct` and `enum`, `Type(Declaration)` for a declared name, `TypeParameter` for each name in a type parameter list, `Type(Reference)` for each name in a type or a value type, `EnumMember(Declaration)` for a variant in an enum and `EnumMember(Reference)` for a variant in a value, `ObjectKey(Declaration)` for a record key in a declaration and `ObjectKey(Reference)` for a key in a record value, `Number` for a number, and `AngleBracket`, which #1224 adds, for `<` and `>`. A name in a type that refers to a type parameter is recorded as `Type(Reference)`, because the parser does not resolve names.

```rust
// from crates/isograph_parser/src/semantic_token.rs, after #1224
pub enum IsographSemanticToken {
    Keyword,
    Type(DeclarationOrReference),
    /// A name in a type parameter list.
    TypeParameter,
    EnumMember(DeclarationOrReference),
    FieldName(DeclarationOrReference),
    ObjectKey(DeclarationOrReference),
    DirectiveName,
    Variable(DeclarationOrReference),
    Number,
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

`leftover_token` maps `NumberLiteral` to `Number`. `crates/isograph_lsp/src/semantic_tokens.rs:292-343` maps `TypeParameter` to the LSP type `typeParameter` with the `declaration` modifier, `EnumMember` to `enumMember` (with `declaration` for `Declaration`), and `Number` to `number`.

#### Formatter

Upstream formats a parsed literal using the line and indentation behavior on its tokens in `isograph/crates/isograph_lsp/src/format.rs:94–135`. In i2 the semantic tokens give each bracket its role. The formatter needs the preceding name to distinguish a wrapper from a parameter list. Step 50 keeps this decision in `crates/isograph_parser/src/format.rs`, so the parser does not depend on layout.

Before step 50, every group breaks across lines and every comma marker writes a trailing comma. After step 50, `format_recorded` keeps angle groups and wrapped types and values inline, as in `Page<Number>`, `Result<A, B>`, `field<T> Page<T>.contains<U>`, `struct Cursor(String)`, `Between(Range)`, `Cursor("a")` and `Option.Some(5)`. Braces, square brackets, argument lists and parameter lists keep one item per line, including when a wrapper contains a list. A later header reader uses the same formatting rules.

```rust
// from crates/isograph_parser/src/format.rs, before
struct Formatted {
    out: String,
    indent: usize,
    previous: Previous,
}

struct PreviousToken {
    role: IsographSemanticToken,
    list: ListIndent,
}

fn gap(previous: Previous, role: IsographSemanticToken, lexeme: &str) -> Gap;
```

```rust
// from crates/isograph_parser/src/format.rs, after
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
/// `list` records which one the token was.
#[derive(Copy, Clone)]
struct PreviousToken {
    role: IsographSemanticToken,
    list: ListIndent,
}

/// Which bracket of a group a token is.
#[derive(Copy, Clone)]
enum ListIndent {
    Open,
    Close,
    Neither,
}

/// The layout of the group that an opening bracket of `role` starts after
/// `previous`. A parenthesis after a type or a variant starts a wrapped type
/// or a wrapped value.
fn group_layout(previous: Previous, role: IsographSemanticToken) -> GroupLayout;
fn gap(previous: Previous, role: IsographSemanticToken, lexeme: &str, group: Option<GroupLayout>) -> Gap;
```

- An opening `<` is `Inline`. An opening `(` is `Inline` when the previous token is a `Type` or an `EnumMember`; after a closing `>` the previous token is the one before its `<`, so `Page<Number>(1)` and `struct Cursor<T>(T)` are wrapped groups and `contains<U>(item: U)` and `user<Number>(1)` are lists. Every other opening bracket is `Lines`.
- Only a `Lines` group changes the indent. A comma marker in a `Lines` group writes `,` and the next token starts a line. A comma marker in an `Inline` group writes nothing; the next token writes `, ` unless it closes the group, so the last item has no comma.
- `gap` returns `Gap::None` after the opening bracket and before the closing bracket of an `Inline` group, and before an opening `<`. After the closing bracket of an `Inline` group, the gap is the gap after the token before its opening bracket.

#### Readers of the changed nodes outside the parser

The compiler, the LSP and `isograph_extract_typescript` read `VariableDeclaration::type_`, `SelectableDeclaration::parent_type` and `target_type`, `EntrypointDeclaration::parent_type` and `NonConstantValue` (`crates/isograph_compiler/src/field_declaration.rs:141-156`, `:276-282`, `validation.rs:247-256`, `:520-540`, `directive_set.rs:157-171`, `plan_error.rs:219-238`, `references.rs:90-94`, `schema.rs:190-235`, `:397`, `crates/isograph_lsp/src/completion.rs`, `entity_or_selectable.rs`, `crates/isograph_extract_typescript/src/lib.rs:138-170`). Between a parser PR and its integration PR, the reader that meets the new syntax reports it ("The PRs", "Interim errors"). Every reader of a type reads `annotation.name` where it read the `EntityNameWrapper`. Every reader matches the new `IsographResolutionNode` variants and the new semantic tokens exhaustively: the LSP maps `TypeParameter` to `typeParameter` with the declaration modifier, `EnumMember` to `enumMember`, `Number` to `number` and `AngleBracket` to `operator`. `MissingEntityExport` in `isograph_extract_typescript` applies only to an `entity` declaration, whose `body` is `None`.

An untyped object literal is no longer a value from PR 23 on, which states what that changes.

#### Tests

Every test of the parser of the previous #1204 is a unit test of `isograph_parser` in one module, in the parser PR of the syntax that it covers, `crates/isograph_parser/src/iso_syntax_tests.rs`, listed below with its new fixture and, for an error, the error it asserts now. The headings below group the tests by the code they cover. A success test asserts the parsed tree through `item_of`, `entity_of`, `selectable_of`, `selection_of` and `node_of`, as i2's parser tests do; an error test asserts `ParsedIsoLiteral::errors`. Each test parses one literal: a type inside `field Root.t(x: ...)`, a value inside `field Root.t { t(...) }`, a declaration as the whole literal. The helper functions (`expected`, `item_of`, `entity_of`, `selectable_of`, `selection_of` and `node_of`) are in `iso_syntax_tests.rs` too.

Covering the grammar of a type (`crates/isograph_parser/src/types.rs`), each fixture inside `field Root.t(x: ...)`:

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
- `a_variant_that_is_not_a_name_is_an_error`: `enum Size { 5 }`: Expected a variant, found number, at `5`.
- `a_record_key_in_an_enum_is_an_error`: Expected a comma, a line break, or '}', found colon (':').
- `a_record_variant_declaration_is_an_error`: Expected a comma, a line break, or '}', found a group opened by '{'.
- `a_variant_declaration_payload_in_square_brackets_is_an_error`: Expected a comma, a line break, or '}', found a group opened by '['.
- `a_record_key_without_a_type_is_an_error`: `struct User { name, age: Number }`: Expected colon, found nothing more, at the end of `name` (before: at the `}`); the slot of `name` is `Err`, and the slot of `age` is `age: Number`.
- `a_record_key_that_is_not_a_name_is_an_error`: `struct User { 5: Number }`: Expected a record key, found number, at `5`.
- `a_record_key_with_a_colon_and_no_type_is_an_error`: Expected a type, found nothing more (before: found the `}`).
- `an_unclosed_parenthesis_is_an_error`: `BracketError::UnmatchedOpen` at `(`, and Expected a payload, found nothing more, because the level after an unclosed group yields no items.
- `an_extra_closing_parenthesis_is_an_error`: `BracketError::UnmatchedClose` at the second `)`.
- `a_doubled_comma_in_a_record_declaration_is_an_error`: `CommaWithoutItem`, as before.
- `a_comma_before_the_first_record_key_is_an_error`: `CommaWithoutItem`, as before.

Covering the grammar of a declaration (`crates/isograph_parser/src/parse_iso_literal.rs`), each fixture as one literal:

- `an_opaque_declaration_parses`
- `type_parameters_parse_in_order`
- `a_wrapper_declaration_parses`
- `a_payload_of_two_types_parses_as_two_slots`: `struct Pair(Number, String)` has no error, and its payload's slots are `Number` and `String`.
- `an_empty_payload_parses_as_no_slots`: `struct Cursor()` has no error, and its payload has no slot.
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

Covering the grammar of a value (`crates/isograph_parser/src/arguments.rs`), each fixture inside `field Root.t { t(...) }`:

- `a_name_parses_as_a_variable`
- `true_and_false_parse_as_booleans_and_not_as_variables`
- `a_string_parses_as_its_characters`
- `an_empty_string_parses`
- `brackets_inside_a_string_are_not_structural`
- `an_escaped_quote_does_not_end_a_string`
- `an_integer_keeps_its_text_whatever_its_size`
- `negative_zero_keeps_its_sign`
- `a_number_keeps_its_fraction_and_exponent`
- `a_bare_list_parses_in_order`
- `an_empty_list_parses`
- `a_list_of_only_a_line_break_is_empty`
- `nested_lists_parse`
- `a_trailing_comma_in_a_list_parses`
- `list_items_may_be_separated_by_line_breaks`
- `a_comma_and_a_line_break_between_list_items_are_one_separator`
- `a_wrapper_value_parses`
- `a_payload_of_two_values_parses_as_two_slots`: `Cursor(1, 2)` has no error, and its payload's slots are `1` and `2`.
- `an_empty_payload_value_parses_as_no_slots`: `Cursor()` has no error, and its payload has no slot.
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

Covering `crates/isograph_parser/src/arguments.rs`, each fixture inside `field Root.t { t(...) }`:

- `a_leading_zero_is_an_error`: `01`: Expected a value, found unsupported number literal (`ErrorNumberLiteralLeadingZero`).
- `a_negative_leading_zero_is_an_error`: `-01`: the same.
- `a_malformed_number_is_not_a_value` covers both `.5` and `1.`.
- `a_letter_after_a_number_is_an_error`: `1a`: Expected a value, found unsupported number literal (`ErrorNumberLiteralTrailingInvalid`).
- `a_period_after_a_number_is_an_error`: `1.`: the same.
- `a_minus_sign_apart_from_its_number_is_an_error`: `- 1`: Expected a value, found error, at `-`; the `1` is the slot's `extra`.
- `a_dollar_sign_is_an_error`: `$x`: Expected a value, found error, at `$`.
- `an_unterminated_string_is_an_error`: `"abc` on its own line inside `t(` and `)`: Expected a value, found unterminated string.
- `an_empty_value_is_an_error`, renamed `an_empty_argument_list_has_no_arguments`: `t()` is a selection with no arguments, which parses, and the check reports `MissingFieldArgument` for each parameter.
- `a_second_value_is_an_error`: `t(1 2)`: Expected a comma, a line break, or ')', found number.
- `a_parenthesized_value_is_an_error`: `t((1))`: Expected a value, found a group opened by '('.
- `a_doubled_comma_in_a_list_is_an_error`: `CommaWithoutItem`, as before.
- `a_comma_before_the_first_list_item_is_an_error`: `CommaWithoutItem`, as before.
- `list_items_without_a_separator_are_an_error`: `[1 2]`: Expected a comma, a line break, or ']', found number.
- `an_unclosed_list_is_an_error`: `t([1)`: `BracketError::UnmatchedOpen` at `[`.
- `a_closing_square_bracket_without_an_opening_one_is_an_error`: `t(1])`: `BracketError::UnmatchedClose` at `]`.
- `a_list_closed_by_a_parenthesis_is_an_error`: `t([1))`: `BracketError::UnmatchedOpen` at `[`, then `BracketError::UnmatchedClose` at the last `)` (before: one error at the `)`).
- `a_record_entry_without_a_value_is_an_error`: `Range { from }`: Expected colon, found nothing more.
- `a_record_entry_with_a_colon_and_no_value_is_an_error`: `Range { from: }`: Expected a value, found nothing more.
- `a_type_without_a_constructor_is_an_error`: `Option<Number>`: Expected '(', '{' or '.' after the type of a value, found nothing more.
- `a_variant_value_with_its_payload_in_braces_is_an_error`: `Option.Some { value: 5 }`: Expected a comma, a line break, or ')', found a group opened by '{'.
- `a_line_break_after_the_period_of_a_variant_is_an_error`: `Size.` then a line break then `Compact`: the line break is a separator, so `Size.` is Expected a variant, found nothing more, and `Compact` is a second argument, a variable.
- `a_period_without_a_variant_name_is_an_error`: `Size.`: Expected a variant, found nothing more.
- `a_second_period_after_a_variant_is_an_error`: `Size.Compact.Full`: Expected a comma, a line break, or ')', found period ('.').
- `a_variant_value_payload_in_square_brackets_is_an_error`: `Option.Some[5]`: Expected a comma, a line break, or ')', found a group opened by '['.
- `empty_type_arguments_of_a_value_are_an_error`: `Option<>.None`: Expected a type, found nothing more, at the interior of `<>`.

New tests in #1224:

- A trailing comma parses in each list: type arguments, type parameters after a declared name, after `field` and after a field's name, the variants of an enum, the keys of a record declaration, the entries of a record value, the items of a list value, the arguments of a selection and of a directive, the parameters of a field, and the selections of a selection set. The lists that exist before #1224 already have such a test where one exists; each list without one gains one.
- Per-slot recovery: in `field Root.t(a: Option<>, b: Cursor)`, the slot of `a` is `Err` and the slot of `b` parses; in `enum Size { Compact Full, Large }`, `Compact` parses with `Full` as its `extra` and `Large` parses; in `t(Size., 2)`, the first argument is `Err` and `2` parses. Each asserts the errors and the slots.
- `ResolvePosition`, one test each, matching the parent chain: `Number` in `field Root.t(x: Option<Page<Number>>)` is an `EntityNameWrapper` under `TypeAnnotationParent::TypeArgumentSlot`; `E` in `entity Pair<T, E>` is a `TypeParameterNameWrapper` under `TypeParameterListParent::EntityDeclaration`; `Compact` in `t(Size.Compact)` is a `VariantNameWrapper` under `VariantNameWrapperParent::Value`; `from` in `t(Range { from: 1 })` is a `ValueKeyNameWrapper` under `ValueKeyNameWrapperParent::ObjectEntry`; `Compact` in `enum Size { Compact }` is a `VariantNameWrapper` under `VariantNameWrapperParent::Declaration`.
- Semantic tokens, with `assert_semantic_tokens`: `enum Option<T> { Some(T), None }`, `struct Range<T> { from: T }` (the `struct` keyword and an `ObjectKey(Declaration)` record key), and `t(Size.Compact, 1.5)`.
- PR 50: the formatter writes `field<T>  Page< T >.contains< U , V >( item : Result< T , U > )` as `field<T> Page<T>.contains<U, V>(` and `item: Result<T, U>,` on its own line, then `)`. The tests of `format.rs` write `struct Cursor( String )` as `struct Cursor(String)`, `enum Size { Compact, Between( Range ) }` with `Between(Range),` on one line, and `user(Cursor( "a" ))` and `user(Option.Some( 5 ))` with `Cursor("a"),` and `Option.Some(5),` on one line.

#### Changes from the parser of the previous #1204

The previous version of the stack had `crates/iso_types_parser` in #1203 and #1204, a second lexer and grammar of the same syntax. The restructured stack has no such crate, and `isograph_parser` parses the syntax with these differences from it:

- A literal holds one declaration. Line breaks do not separate declarations, and two declarations in one literal are `Expected the end of the declaration` whatever separates them. `parse_declarations`, `parse_type` and `parse_value` do not exist: a type and a value are parsed only where a literal writes them.
- Every error is reported, not the first one: bracket errors, comma errors and one grammar error per slot, in `ParsedIsoLiteral::errors`. A malformed item of a list is an `Err` slot, and the other items parse. This answers open question 3 of the previous iso-types.md ("A parse returns its first error, with no recovery").
- `<` and `>` are brackets. An unclosed `<` is `BracketError::UnmatchedOpen` at the `<`, and the matcher's recovery applies (a closer of an enclosing kind closes that group, and the level after an unclosed group yields no items). Before, an unclosed type argument list was `Expected TypeArgumentSeparator` at the end of the input.
- Two items without a separator are the slot's `extra`, `Expected a comma, a line break, or '>'`, where before they were `Expected TypeArgumentSeparator` or `ItemSeparator`.
- A wrapped payload is a list, so `(Number, String)` and `()` parse, and the check of the declaration or of the value reports that the payload does not hold one item, where before a second item was `Expected EndOfGroup` at the comma. A missing value or type before a closing bracket is found as "nothing more" at the end of the chunk, where before it was found as the closing bracket.
- A line break inside a group is a separator, so a line break after the period of a variant splits the value in two items.
- The lexer is the isograph lexer. A string accepts only the escapes `\"`, `\\`, `\/`, `\b`, `\f`, `\n`, `\r`, `\t` and `\uXXXX`; before, any character after `\` was accepted. A rejected number (`01`, `1a`, `1.`, `.5`) and an unsupported character (`-` apart from its number, `$`) are tokens that the grammar reports as `Expected a value, found ...`, where before they were the lexical errors `LeadingZero`, `TrailingCharacters`, `MissingIntegerPart` and `UnsupportedCharacter`. A block string lexes and is `Expected a value, found block string`.
- An error's span is relative to the literal, as `WithSpan`, in place of a `Range<usize>` into a source.
- An empty argument list is a selection without arguments, so `an_empty_value_is_an_error` becomes `an_empty_argument_list_has_no_arguments`.

### E8: find references lists every name in a type annotation and in an entity declaration

E8 lands in parts, in the integration PRs that "Extracted PRs" names.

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

`items_that_parsed` (`crates/isograph_parser/src/chunk.rs`) takes any iterator of slots, so a `NonEmpty` list of type arguments uses it as a `Vec` of slots does:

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

In the layout of PR 50, `canonical_header` writes `field`, the parent's type parameters in angle brackets separated by `, `, a space, the parent type with its type arguments separated by `, `, a period and the name. `isograph_parser` exports it. It lands in PR 39, and its readers are the hover of a field and the `iso()` overload key of a field (question 7). Until PR 50, `canonical_header` writes an angle group one item per line, as `format_recorded` does, and PR 50 changes both. Two unit tests in `format.rs` assert that `canonical_header` equals the header that `format_recorded` writes, one for `field<T> Result< T ,T >.x` and one for `field Option<Option<Cursor>>.flat`.

## The PRs

The stack, bottom first: three prefactors, then five core PRs, then the feature PRs, then the formatter PR. Each PR has one purpose, which its heading states, and passes `cargo test --workspace` and CI, and the demo builds at each PR.

- A core PR adds the plain functions and types of `iso_types`, of the iso type conversion of `typescript_artifacts`, of the plan's `ArgumentValue` or of the compiler's number check for one concern, with that concern's unit tests in the crate. The unit tests are its only reader until the integration PR that calls it. It reads no parse and no database.
- A feature is a parser PR followed directly by its integration PR. The parser PR adds the grammar, the nodes, the semantic tokens and the parser tests of one syntax, from the parser of the earlier #1224 ("The parser of the iso syntax" above). The compiler reports the new nodes as `UnsupportedIsoSyntax` ("Interim errors" below) until the integration PR above it.
- An integration PR adds the compiler memos and functions of iso-types.md that its feature reads, the generated output, the LSP behavior, the plugins and the compiler tests of the feature. It adds no core logic: a feature that needs core logic that is missing gets it in a core PR below it.
- A function lands with the signature that iso-types.md gives it. A `pub(crate)` item whose reader is a later PR carries `#[expect(dead_code, reason = "...")]`, which names that PR, and that PR removes it.
- A formatter test of a parser PR asserts the layout that `format_recorded` writes for every group today, one item per line, as in `struct Page<` then `T,` then `>`. Only PR 50 changes the layout.
- The code of each PR is extracted from the earlier stack: the parser of `origin/iso-types/parser`, the bodies of `03-declarations-and-values`, `04-fields-and-selections` and `05-typescript`, the tests of `01-failing-tests`, and the integration of `i1-declarations` to `i8-demo-showcase`. iso-types.md, "The PRs", states each change from that code.

A size is the lines of code without tests, then the lines of tests, estimated from that code.

The PRs, each with what the user can do after it that they could not do before:

- PR 1, #1228: nothing new for the user; the artifact printer's integer expression and type are named `NumberLiteral`.
- PR 2: nothing new; the interned names live in `iso_types`.
- PR 3, #1227: `twice(1, 2)` on `field Owner.twice(a: Int, a: Int)` reports one argument too many in validation, as the plan does.
- PR 4 to PR 8: nothing new; the core of the iso types and its unit tests.
- PRs 9 and 10: `` iso(`struct Cursor(String)`); `` declares a branded wrapper, with its errors, hover and go to definition, and `String`, `Number`, `Boolean`, `Array`, `Option`, `Result` and `Never` are built in.
- PRs 11 and 12: `` iso(`struct Range { from: Number, to: Number }`); `` declares a record.
- PRs 13 and 14: `` iso(`enum Size { Compact, Full }`); `` declares an enum.
- PR 15: `import type { Cursor, Size } from './__isograph/types'` and `brand<Cursor>('abc')` in TypeScript.
- PRs 16 and 17: `struct Page<T> { items: Array<T>, next: Option<Cursor> }`, with generic aliases in `types.ts`.
- PRs 18 and 19: `field Root.pages(after: Option<Cursor>)`, with `readonly [after: Option<Cursor>]` as its parameters type.
- PRs 20 and 21: `field Root.first to Page<Number>`.
- PR 22: the presidents demo passes `Number`s.
- PRs 23 and 24: every literal and variable argument is checked in Rust against its parameter's iso type, and `iso.ts` no longer checks arguments.
- PRs 27 and 28: `page(Cursor("a"))`.
- PRs 29 and 30: `range(Range { from: 1, to: 16 })`.
- PRs 31 and 32: `paint(Size.Compact)` and `page(Option.Some(5))`.
- PRs 33 and 34: `scale(1.5)`.
- PRs 35 and 36: `page(Option<Number>.Some(5))`.
- PRs 37 and 38: a selection resolves to the field whose parent its record matches, with `ParentMismatch`, `InvalidSelectable` and `DuplicateDefinition` of overlapping fields.
- PR 39: `field Page<Number>.sum`, and `field Option<Cursor>.after` next to `field Option<Range>.after`.
- PR 40: nothing new; the `iso()` overload of every field has the shape of question 12.
- PRs 41 and 42: `field<T> Page<T>.first to Option<T>` and `field<T> T.describe`.
- PRs 43 and 44: `field Root.printId<T>(id: Id<T>)` and the selection `printId<User>(user)`.
- PRs 45 and 46: `entrypoint Page<Number>.sum` and `entrypoint Root.printId<User>`.
- PRs 47, 48 and 49: the presidents demo shows a wrapper, a record and an enum.
- PR 50: `Page<Number>` and `struct Cursor(String)` format on one line.

### Interim errors

A parser PR makes the compiler see a node that its integration PR checks. Until then, the reader that meets the node reports `ValidationError::UnsupportedIsoSyntax` at its span and treats the item as it treats an item with a validation error, the selection walk of a reader selection set returns `ReaderSelectionSetError::UnsupportedIsoSyntax`, and the directive deserializer returns a deserialization error. No syntax is ignored silently.

```rust
// new in crates/isograph_compiler/src/validation.rs, in PR 9
pub enum ValidationError {
    // the variants of today, then:
    #[error("Isograph does not support {0} yet.")]
    UnsupportedIsoSyntax(IsoSyntax),
}

/// The iso syntax that the parser reads and the compiler does not support yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "a struct declaration")]
    StructWrapper,
    #[strum(to_string = "a struct, an enum or an entity with type parameters named in a field or an entrypoint")]
    StructOrEnumReference,
    #[strum(to_string = "a record struct declaration")]
    StructRecord,
    #[strum(to_string = "an enum declaration")]
    Enum,
    #[strum(to_string = "the type parameters of a declaration")]
    DeclarationTypeParameters,
    #[strum(to_string = "type arguments in a declaration")]
    DeclarationTypeArguments,
    #[strum(to_string = "type arguments in a parameter type")]
    ParameterTypeArguments,
    #[strum(to_string = "type arguments after `to`")]
    TargetTypeArguments,
    #[strum(to_string = "a wrapper value")]
    WrapperValue,
    #[strum(to_string = "a record value")]
    RecordValue,
    #[strum(to_string = "a variant value")]
    VariantValue,
    #[strum(to_string = "a number with a fraction or exponent")]
    FractionOrExponent,
    #[strum(to_string = "the type arguments of a value")]
    ValueTypeArguments,
    #[strum(to_string = "type arguments of a field's parent")]
    ParentTypeArguments,
    #[strum(to_string = "the type parameters after `field`")]
    ParentTypeParameters,
    #[strum(to_string = "the type parameters of a field")]
    FieldTypeParameters,
    #[strum(to_string = "the type arguments of a selection")]
    SelectionTypeArguments,
    #[strum(to_string = "the type arguments of an entrypoint")]
    EntrypointTypeArguments,
}
```

The snippet lists every variant that the stack uses, and at each PR the enum holds only the variants whose range below includes it. A parser PR adds `IsoSyntax` and `ValidationError::UnsupportedIsoSyntax` when they do not exist, and the PR that removes the last variant removes both.

- `StructWrapper`: PR 9 to PR 10, at a `struct` declaration.
- `StructOrEnumReference`: PR 9 to PR 38. From PR 9 a `struct` or `enum` declaration is an entity declaration, and the readers of a field header and of an entrypoint that today look an entity up by name would generate `typeof Cursor__entity` for it, an export that does not exist. So each name in a field header or an entrypoint whose first definition has the keyword `Struct` or `Enum`, or from PR 10 a head with an arity above 0 (`Array`, `Option`, a generic opaque entity), reports it. PR 19 stops reporting it for a parameter type, PR 21 for the type after `to`, and PR 38 for a field's parent and an entrypoint's parent, which converts them, and removes it.
- `StructRecord`: PR 11 to PR 12. `Enum`: PR 13 to PR 14.
- `DeclarationTypeParameters` and `DeclarationTypeArguments`: PR 16 to PR 17.
- `ParameterTypeArguments`: PR 18 to PR 19. `TargetTypeArguments`: PR 20 to PR 21.
- `WrapperValue`: PR 27 to PR 28. `RecordValue`: PR 29 to PR 30. `VariantValue`: PR 31 to PR 32. `FractionOrExponent`: PR 33 to PR 34. `ValueTypeArguments`: PR 35 to PR 36.
- `ParentTypeArguments`: PR 37 to PR 39. PR 38 resolves the parent, but only PR 39 gives two fields with specific parents of one entity different keys.
- `ParentTypeParameters`: PR 41 to PR 42.
- `FieldTypeParameters` and `SelectionTypeArguments`: PR 43 to PR 44.
- `EntrypointTypeArguments`: PR 45 to PR 46, which removes `IsoSyntax` and `ValidationError::UnsupportedIsoSyntax`.

The compiler tests that a parser PR changes assert `UnsupportedIsoSyntax` until its integration PR, which asserts the checked behavior.

Two interim states are not errors. Until PR 37 a field's parent is a name, which validation looks up as an entity as today, PR 37 parses it as a type, and PR 38 resolves it as one. From PR 24 to PR 38 the argument check finds the parameters of a selection's field by the name of its record type and the name of the selection, as validation does today, and PR 38 moves the check into `selection_checks_of`.

### PR 1: the artifact printer's integer expression is named `NumberLiteral`

Landed on i2 as #1228.

### PR 2: `iso_types` holds the interned names

Landed on i2 as #1230 (`eecce5202`).

### PR 3: validation counts a selection's arguments against the first definition of each name

Landed on i2 as #1227.

### PR 4: resolved types, shapes and the built-in entities

Upstream uses an enum for the type annotation (`../isograph/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs:26-30`) and inserts default entities before parsed items (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:36-47`). The two alternatives in a resolved iso type are an entity application and a parameter. Only an entity application has arguments. A declaration can refer to itself, so checking an application reads the parameter list independently of the shape.

```rust
// from crates/iso_types/src/iso_type.rs
pub enum IsoType {
    Entity(EntityType),
    Parameter(TypeParameterName),
}

pub struct EntityType {
    name: EntityName,
    arguments: Vec<IsoType>,
}

pub struct EntityHead {
    name: EntityName,
    arity: usize,
}

impl EntityHead {
    pub fn resolve<'a>(name: EntityName, declared: impl FnOnce() -> Option<&'a indexmap::set::Slice<TypeParameterName>>) -> Option<Self>;
    pub fn apply(self, arguments: Vec<IsoType>) -> Result<EntityType, TypeArgumentCountError>;
}

impl EntityType {
    pub fn name(&self) -> EntityName;
    pub fn arguments(&self) -> &[IsoType];
}
```

The first definition supplies the ordered parameters. `resolve` reads the built-in entry first and consults the declaration only for a name absent from the table. Only `apply` accepts a fresh argument list. Substitution maps each existing argument once and preserves the application. A type parameter has no argument list. The type resolver uses the head for arity checks, the value checker substitutes into shapes and the field resolver substitutes into generic targets.

Upstream stores descriptions under the `DescriptionValue` role (`../isograph/crates/isograph_schema/src/client_schema.rs:58-66`). The existing role moves beside `EntityName` and keeps its re-export. The built-in table has one immutable entry per definition and shares the mental model's `NamedEntity`, `Shape` and `Payload` with source declarations.

```rust
// from crates/iso_types/src/built_in.rs
#[non_exhaustive]
pub struct BuiltIn {
    pub name: EntityName,
    pub description: DescriptionValue,
    pub entity: NamedEntity,
}
pub static BUILT_INS: std::sync::LazyLock<[BuiltIn; 7]>;
pub fn built_in(name: EntityName) -> Option<&'static BuiltIn>;
```

The declaration provider reads the name, shape and parameters. Hover reads the description. The value checker maps every numeric literal to the `Number` entity. Each entry supplies one description.

```text
// from crates/iso_types/src/built_in.rs, the description of each entry of BUILT_INS
String   The built-in type of text.
Number   The built-in number type, an IEEE double.
Boolean  The built-in type of `true` and `false`.
Array    The built-in list of items of type `T`.
Option   The built-in enum of `Some(T)` and `None`.
Result   The built-in enum of `Ok(T)` and `Err(E)`.
Never    The built-in enum without variants, which has no values.
```

A single `LazyLock` initializes the seven definitions with interned entity, description, parameter and variant names. The host owns rendering. The shape operation checks the argument count before substitution and borrows replacements until a parameter occurs in the result.

### PR 5: closed

The exact-integer restriction and #1237 are removed. Integer text is emitted unchanged and ordinary JavaScript rounding applies. PR 34 retains the finite-float check.

### PR 6: parent keys, one-way matching and unification of parents

`iso_types` gains `matching.rs`: `match_parent`, `common_record`, `parent_key`, `ParentKey` with `Entity` and `Position`, `ParentKeyEntity` and `ParentKeyKind`, whose `Specific` borrows a `ParentKeyEntity`. `ParentKey` mirrors `IsoType`, so it has no variant per built-in entity, and `parent_key` writes each entity's name once, from its `EntityType`. `common_record(earlier, later)` uses [disjoint parameter indices](scoped-parameter-indices.md) for the two parents. The parent key of `Result<B, A>` uses positions 0 and 1. `field<T> Result<T, T>.z` does not match `Result<String, Foo>`, and `Result<T, Option<T>>` and `Result<Option<U>, U>` do not unify. The common record of `field<T, U> Result<T, U>.x` and `field<T, V> Result<V, Option<T>>.x` is `Result<T0, Option<T1>>`.

### PR 7: the TypeScript conversion of types, declarations and parameters

`typescript_artifacts` depends on `iso_types`. [The host conversion](core-host-boundary.md) shows the changes to the AST, imports and SWC output. `iso_types` exposes `Parameter` in `src/lib.rs`. `typescript_parameters` converts resolved parameters to a labeled tuple. `typescript_type` converts references and calls a closure for alias names. `wrapper_form` uses the declared payload to choose the wrapper representation.

`iso_type_alias(name, entity, imports)` takes an `EntityName`, a borrowed `NamedEntity` and the module’s mutable `ModuleImports`. It returns `Result<TypeScriptItem, IdentifierError>` and builds an exported type alias with its ordered type parameters. `ModuleImports::nominal` records `RuntimeTypeName::Nominal` and returns the identifier for `MemberKey::Computed`. The printer uses `MemberKey::Named` for both `kind` and `value`, which sort in that order. The SWC printer puts parentheses around a union inside an intersection and emits a function type for each type parameter in the brand. `ModuleImports::entity_type` accepts type arguments for a generic opaque export. Readers with only a bare name pass an empty vector.

PR 8 reads `wrapper_form`. PR 15 reads `iso_type_alias` for `types.ts`. PR 19 reads `typescript_parameters` for field parameter tuples. The latter two functions carry `#[cfg_attr(not(test), expect(dead_code, reason = "..."))]` until their first production readers. The tests use the public constructors from `iso_types` and check the printed aliases and tuples against [the examples](iso-types-examples.md).

### PR 8: the plan's data of wrapper and variant values

`ArgumentValue` (`crates/isograph_compiler/src/field_declaration.rs:84-93`) uses `Number(NumberLiteralText)` for both numeric syntaxes and gains `Wrapper(Box<WrapperArgumentValue<_>>)` and `Variant(Box<VariantArgumentValue<_>>)` (iso-types.md, "Values"). `Object` keeps its payload until PR 30, because the untyped object literal produces it until PR 23 and it has no entity. `IsoType` and `EntityType` derive `Hash`, `PartialOrd` and `Ord` because `WrapperArgumentValue::declared_payload` is an `IsoType` and `ArgumentValue` derives them. `string_key_newtype!` already derives all three for `EntityName` and `TypeParameterName` (`crates/string_key_newtype/src/lib.rs:7`). `argument_value_expression` writes a primitive wrapper as its payload and an object wrapper as one `value` entry. It writes a variant with `kind` and `value`, using a literal `null` for the value of a unit variant. `push_argument_value_text` includes the constructor name for plan identity.

`compose_value` substitutes variables in wrapper and variant payloads. `wrapped_variable`, `first_variable_at` and `first_variable` descend into the same payloads to detect growing arguments. A number and a unit variant contain no variables. `ValueStep::Payload` records the step into either payload. The parser has no payload syntax yet, so `value_at_step` returns `None` for that step until PRs 28 and 32 add the corresponding syntax to the lookup.

Until PR 24 removes the TypeScript argument checks, `argument_type` converts the same data that the plan prints. A primitive wrapper has the type of its payload. Other wrappers have only `value`. Variants have a literal `kind` and a `value` whose type is the payload type or `null` for a unit variant. `write_value` prints each constructor with its name and arguments. Both readers use the original text of a number.

### PR 9: the parser reads `struct` wrapper declarations

Landed on i2 as #1241 (`016c3c2d7`).

### PR 10: `struct` wrapper declarations are checked, and the built-in entities are the first source of definitions

About 1,300 lines and 450 lines of tests. The user writes `` iso(`struct Cursor(String)`); `` and `` iso(`struct UserId(Clock)`); `` and sees each declaration error at its span; `types.ts` comes in PR 15. `String`, `Number`, `Boolean`, `Array`, `Option`, `Result` and `Never` are defined in every project, and a declaration of one of their names is "Entity `String` is defined more than once."

- Upstream inserts its built-in scalars before parsed items (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:36-66`). `source_entity_definitions` calls `Definitions::of` on the entry of `BUILT_INS` followed by the declarations in source order. The memo owns the result, `entity_definitions` borrows it and `entity_named` copies `first.entity` (iso-types.md, "The definitions of an entity name"). `Entity` gains `keyword` and `description`, and `definition` becomes `Option<DefinitionLocation>`, `None` for a built-in entity.
- `EntityDefinition` holds the metadata and `EntityContent`. Each `EntityLiteral` holds the parse, `LiteralSite` and host context of one declaration. PR 10 makes `LiteralSite` available within the compiler so that a member's span in any definition can be placed in its file. `entity_declaration` and `entity_literal_context` borrow from `first`. `entity_export` takes both the path and exported name from that literal, so a later declaration cannot supply either. `entity_names` includes every name for `types.ts`. `iso.ts` continues to enumerate `declared_entity_names` (`crates/typescript_artifacts/src/iso.rs:77-81`) because only literals need overloads.
- The memo `entity_keyword` (`crates/isograph_compiler/src/schema.rs:262-292`, landed with #1241 to #1243) and `keyword_of` are removed: the keyword is the field `Entity::keyword`, which `source_entity_definitions` sets from the same item, and the one reader of `entity_keyword`, the interim check of `StructOrEnumReference` (`crates/isograph_compiler/src/validation.rs:240-251`), reads `entity_named(..)` and its `keyword`. `EntityKeyword::Entity` is renamed `Opaque`, because an entity declared with `entity` is an opaque entity in Rust, and `EntityKeyword` derives `strum::Display`, which writes `entity`, `struct` and `enum`. A built-in entity's keyword is `Opaque` or `Enum`, from its `Shape`.
- `named_type_head` reads `first`. A declaration takes zero arguments until PR 17. `EntityHead::resolve` gives each entry's arity. `resolve_type` has an empty type parameter scope and calls `EntityHead::apply` with no arguments, so `struct A(Array)` reports `TypeArgumentCount`. `TypeProblem` has `Name(NameProblem)` and `TypeArgumentCount(TypeArgumentCountError)` at this step.
- `entity_dependencies` passes `declared_type_lookup` to `entity_declaration_check`, mapping its sole error, `UnknownEntityError`, to `NameProblem::UnknownEntity` at the call. `entity_validity` walks those dependencies. For diagnostics, `type_lookup_without` uses `entity_validity_without` to skip the declaration under check. `entity_shape` resolves a valid declaration through `type_lookup` (iso-types.md, "The memos of an entity").
- `entity_declaration_check` returns `DeclarationCheck` with `PartsParse` and the problems `DeclarationProblem::WrappedTypeCount` and `Type`. An `Err` slot or a slot with `extra` makes the declaration `Unparsed` and its dependencies `OwnError`. The check resolves each intact sibling. Only a completely parsed outer payload list gets a count check, at the second type or the empty parentheses. `struct Pair(Number, Missing)` reports both `WrappedTypeCount` and `UnknownEntity`. `struct Pair(5, Missing)` reports the parse error and `UnknownEntity`.
- Errors (iso-types.md, "Errors"): `ValidationError` gains `InvalidDeclaration`, `TypeArgumentCount` and `WrappedTypeCount`, and derives `derive_more::From` for its payload structs, and `NameProblem`, `TypeProblem` and `DeclarationProblem` convert into it. `item_validation_errors` reports the problems of `entity_declaration_check` for a declaration that is the first definition of its name, so there is no second error channel. `DuplicateDefinitionError::Entity` holds `DuplicateEntityError { name, earlier }`, and `DuplicateSelectableError` gains `earlier`; `duplicate_entity_error` fills `earlier` from `Definitions::first`, so a declaration of `Option` gets the existing message with no related location and a second declaration of `Cursor` gets it with the first as related location. `ValidationError::related_definition` reads `earlier`, and `CompilerError::related_definition` returns it for `CompilerError::Validation`. `lsp_diagnostics_for_file` and its markdown variant (`crates/isograph_lsp/src/file_diagnostics.rs`) return `FileDiagnostic { diagnostic: lsp_types::Diagnostic, related_definition: Option<DefinitionLocation> }`, and `document_diagnostics` in `isograph_cli` turns `related_definition` into the related information "The earlier declaration.", because only `isograph_cli` builds file URIs.
- Removing `StringEntity` leaves no export for `String`. `ModuleImports::entity_type` and `typescript_type` share `Primitive::keyword` (iso-types.md, "TypeScript"), so `field String.uppercase to String` still produces `string` on both sides. A declared opaque entity still imports its export. `StructOrEnumReference` checks the first definition's keyword and arity. It covers `Struct`, `Enum` (including `Never` at arity zero) and any positive arity (including `Array`). `struct Empty(Never)` is valid because a payload already resolves through `resolve_type`. No field or entrypoint imports `Never__entity`.
- Demo: `demos/presidents/src/data-layer/entities.ts` deletes `StringEntity` (`export const StringEntity = iso(`entity String`)<string>();`), because it would be a later definition of `String`, and nothing needs it: `field String.uppercase`, `field Name.asString to String` and the four fields `to String` of `President` read the built-in `String`. `entity Int` stays until PR 22, `entity Name` until PR 47, and `entity Root` and `entity President` stay.
- `iso()`: a `struct` literal has an overload keyed by `'struct Cursor'` that returns `void`, from `entity_named(..).keyword`, and `module.rs` gains the keyword `Void`. The babel plugin (`libs/isograph-babel-plugin/compileTag.js:62`) and the swc plugin (`crates/swc_isograph_plugin/src/lib.rs:29-30`) match `^\s*(entity|struct)\s+\S`, replace an `entity` call with `undefined` as today, and remove a `struct` statement. A `struct` statement that is the body of another statement, as in `` if (x) iso(`struct A(String)`); ``, becomes an empty block, and each plugin has a test of it.
- LSP: one hover path formats every entity, as upstream's does (`../isograph/crates/isograph_lsp/src/hover.rs:72-78`, `:345-353`): its keyword and name, then its `description` when it has one, so hover on `String` or `Option` shows the description of its entry and hover on a declared entity shows its declaration. Go to definition lists the `definition` of every definition of the name that has one, and drops the `None` of a built-in entity, as upstream reads `Option<EmbeddedLocation>` (`../isograph/crates/isograph_lsp/src/goto_definition.rs:229-243`): on `String` it lists nothing when no literal declares `String`, and it lists the declaration when one does. `EntityOrSelectable::definition` returns `Option<DefinitionLocation>`, and `References::declaration` (`crates/isograph_lsp/src/references.rs`) is `Option<DefinitionLocation>`, `None` for a built-in entity. No reader branches on where a definition came from. Find references lists the names in the payload (`entity_declaration_references`, `wrapped_type_references` and `type_references` of E8).
- Tests: the declaration examples of iso-types-examples.md that a wrapper reaches, through `iso_literal_validation_errors_in_file` with each error's text, `DuplicateDefinition` on `struct Option(String)` with no related location and on a second `struct Cursor(String)` with one, `WrappedTypeCount` at `String` in `struct Pair(Number, String)` and at `()` in `struct Cursor()`, the two `Pair` cases above, `struct Cursor(5)` with only a parse error, `struct Cursor(String String)` with `extra`, the generated primitive types without imports, `Never` as a payload and as a field target, go to definition and hover on `Option` with and without a declaration of `Option`, `InvalidDeclaration` through a chain of wrappers and through a cycle, the overload and the plugin tests above.
- PR 10 removes `IsoSyntax::StructWrapper`. The parser already accepts records and enums. `entity_body_error` (`crates/isograph_compiler/src/validation.rs:229-238`) retains `UnsupportedIsoSyntax` at a record or enum body until PR 12 or 14 respectively. `entity_dependencies` treats each such declaration as `OwnError`, so `entity_shape` cannot produce a partial shape. The check applies to the literal body. The enum entries of `BUILT_INS` already have complete shapes.

The memo that PR 10 replaces with `Entity::keyword` (iso-types.md, "The definitions of an entity name"):

```rust
// from crates/isograph_compiler/src/schema.rs
/// The keyword of a declaration of an entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKeyword {
    Entity,
    Struct,
    Enum,
}

/// The keyword of the first declaration of `entity_name`, or `None` when no
/// literal declares it.
#[memo]
pub fn entity_keyword<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<EntityKeyword>;
```

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, after PR 10
pub(crate) enum EntityOrSelectable {
    Entity(Entity),
    Selectable(Selectable),
}

impl EntityOrSelectable {
    /// `None` for a built-in entity.
    pub(crate) fn definition(&self) -> Option<DefinitionLocation>;

    /// Every definition of the item's name that has a location, in source
    /// order.
    pub(crate) fn definitions<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Vec<DefinitionLocation>;
}
```

`EntityOrSelectable` has no variant for a built-in entity, because a built-in entity is an `Entity` whose `definition` is `None`, and no `Declared` view or `NamedType`, because nothing reads the source of a definition.

### PR 11: the parser reads `struct` record declarations

Landed on i2 as #1242 (`259f1c6b1`).

### PR 12: `struct` record declarations are checked

About 200 lines and 150 lines of tests. The user writes `` iso(`struct Range { from: Number, to: Number }`); ``. PR 12 replaces `IsoSyntax::StructRecord` with the record checks. `entity_declaration_check` reports `DuplicateRecordKey` on each later key through `insert_into_set_if_unique` and resolves the type of each intact key. An unparsed slot makes the declaration `OwnError`. In `struct User { name, age: Missing }`, the first key has a parse error and `age` still reports `UnknownEntity` at `Missing`. `ValidationError` gains `DuplicateRecordKey` for declarations. A repeated key in a value keeps `DuplicateObjectKey`. `entity_shape` gives `Payload::Record`.

The TypeScript host accepts every declared record key, including `kind`. In `struct User { kind: String, kind: Number }` only the second `kind` produces `DuplicateRecordKey`. Find references lists the names in the key types. The overload and plugin rule of PR 10 cover a record struct.

### PR 13: the parser reads `enum` declarations

Landed on i2 as #1243 (`468a52497`).

### PR 14: `enum` declarations are checked

About 250 lines and 200 lines of tests. The user writes `` iso(`enum Size { Compact, Between(Range) }`); `` and `enum Void {}`, and names `Never` in a payload; `Option` and `Result` take type arguments, which PR 17 checks, so a bare `Option` is a `TypeArgumentCount` error. `Option`, `Result` and `Never` are entries of `BUILT_INS` from PR 10, so this PR adds nothing for them.

- `entity_declaration_check` reports `DuplicateVariant` on each later variant through `insert_into_set_if_unique`. A unit variant has no payload check. A payload in parentheses uses PR 10's wrapper check, including slot recovery and `WrappedTypeCount`. An unparsed variant or payload makes the declaration `OwnError`. Other intact variants and payload types still receive their checks. `ValidationError` gains `DuplicateVariant` and `entity_shape` gives `Shape::Enum`.
- `iso()` overload keyed by `'enum Size'` that returns `void`. The plugins match `^\s*(entity|struct|enum)\s+\S` and remove an `enum` statement, with the empty-block test.
- LSP: hover on a declared enum shows it through the one hover path of PR 10. Find references lists the names in the payload types of the variants.
- Tests: the enum examples, `enum Void {}` and `Never` as different entities, a repeated variant, `enum Shape { Pair(Number, String), Empty() }` with `WrappedTypeCount` at `String` and at `()`, and `enum Shape { Pair(5), Other(Missing) }` with a parse error and `UnknownEntity`. PR 14 removes `IsoSyntax::Enum` and the last arm of `entity_body_error`.

### PR 15: `types.ts` exports the TypeScript alias of every entity

About 450 lines and 150 lines of tests. The user imports `import type { Cursor, Range, Size, Never } from './__isograph/types'` and builds a branded value with `brand<Cursor>('abc')`.

- `__isograph/types.ts` (question 11) emits aliases in name order. The generator walks `entity_names`, including the entries of `BUILT_INS`. It selects valid entities of the form `Alias` whose declarations pass the host checks. For each one it calls `iso_type_alias` with the name, borrowed entity and module imports. The returned `TypeScriptItem` goes directly into the module. `Option`, `Result` and `Never` receive aliases through the same conversion. Generic aliases preserve the type parameter order. An opaque alias imports its export from the user’s file.
- `ModuleImports::iso_type` records each alias import as `ImportedName::IsoTypeAlias` and uses `typescript_type` with crate visibility. The generator imports `type { nominal }` from `@isograph/runtime` through `RuntimeTypeName::Nominal`. The first production call to `iso_type_alias` removes its dead-code lint attribute.
- Runtime: `libs/isograph-runtime/src/isoTypes.ts` exports `nominal`, `Unbranded` and `brand` (below), and `index.ts` exports them.
- Demo: `demos/presidents/src/__isograph/types.ts` is generated, with the aliases of the demo's entities.
- Tests: the generated `types.ts` of a project with a wrapper, a record, an enum and an opaque entity, which holds `Never`, `Option` and `Result` and no alias of `String`, and `brand` in the runtime's type tests.

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after PR 15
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

`brand` is the identity at run time (question 10). tsc 5.6.3 accepts `brand<Cursor>('abc')`, `brand<Range>({ from: 1, to: 2 })` and `brand<Option<number>>({ kind: 'Option.None', value: null })`, rejects `brand<Option<number>>({ kind: 'Option.Some', value: 'a' })` and `brand<Cursor>(new String('x'))`, because the unbranded form of a branded primitive is the primitive itself, and rejects an `Option<number>` where an `Option<string>` is expected and an `Option<Cursor>` where an `Option<string>` is expected, because the brand is invariant in `T`, with `nominal` imported by `import type`.

### PR 16: the parser reads type parameters and type arguments in declarations

About 350 lines and 350 lines of tests.

- Grammar: `type-parameters` after the name of an `entity`, a `struct` and an `enum`, and `type = name , [ type-arguments ] ;` in a payload, a record key and a variant's payload.
- Nodes: `EntityDeclaration::type_parameters`, `TypeParameterList`, `TypeParameterNameWrapper` over `common_lang_types::TypeParameterName`, which `common_lang_types` re-exports from `iso_types` from PR 16, `TypeParameterListParent::EntityDeclaration`, `TypeAnnotation::arguments`, `TypeArgumentList`, `TypeArgumentListParent::TypeAnnotation`, `TypeAnnotationParent::TypeArgumentSlot`, their paths and `Slot` pairs. `consume_type_parameter_list` and `consume_type_argument_list`. `items_that_parsed` takes any iterator of slots (E8), so the `NonEmpty` slots of a type argument list use it. `Expectation` gains `TypeParameter`, and `TypeAnnotation` reads "a type, like 'Number' or 'Option<Cursor>'".
- Tokens: `TypeParameter` for a name in a type parameter list, and `AngleBracket` for `<` and `>`.
- Tests: the type grammar tests of "The parser of the iso syntax", "Tests" (`a_name_parses_as_a_type` to `a_name_after_a_type_is_an_error`), each with its fixture in a record key, `struct S { x: ... }`, `type_parameters_parse_in_order`, `an_entity_named_entity_parses`, a trailing comma in a type parameter list and in a type argument list, the `ResolvePosition` of `E` in `entity Pair<T, E>` and of `Number` in `struct S { x: Option<Page<Number>> }`, the semantic tokens of `enum Option<T> { Some(T), None }` and `struct Range<T> { from: T }`, and the formatting of `struct Page<T> { items: Array<T> }` in the layout of today.
- Interim diagnostics use `DeclarationTypeParameters` and `DeclarationTypeArguments`. A declaration with a type parameter list reports the list and skips resolution of its body until PR 17 provides the type parameter scope. Each intact annotation with an argument list reports the list instead of checking arity with zero arguments.
- PR 16 changes `EntityContent::Declaration(EntityLiteral<TLiteralContext>)` to `EntityContent::Declaration(Box<EntityLiteral<TLiteralContext>>)`. The type parameter list increases the inline variant to at least 256 bytes. The built-in variant holds one reference. Boxing the literal keeps both variants the size of a pointer plus the discriminant.

### PR 17: type parameters and type arguments in declarations are checked, and `types.ts` has generic aliases

The generator preserves public iso names and chooses legal local TypeScript identifiers as described in [Local TypeScript names](contextual-type-names.md). [Bare references and entity exports](opaque-export-imports.md) describes the separate checks for a bare reference and a generic export.

About 400 lines and 250 lines of tests. The user writes `` iso(`struct Page<T> { items: Array<T>, next: Option<Cursor> }`); `` and `` export const Handle = iso(`entity Handle<T>`)<<T>() => HandleImpl<T>>(); ``.

- Diagnostics count the written slots of the declaration's type parameter list, including erroneous slots. A malformed or duplicated parameter list cannot produce a resolved head. `named_type_head` uses the ordered, unique parameters of a valid header. A body error does not invalidate the header. `entity_declaration_check` checks each later occurrence of a name with `insert_into_set_if_unique` and checks the first occurrence against the entity namespace. `ValidationError` gains `DuplicateTypeParameter` and `ShadowingTypeParameter`. A malformed slot makes the declaration `OwnError`. The parsed parameters are in scope in the body.
- PR 16 supplies `TypeArgumentList`. PR 17 adds `resolve_type_arguments`, `TypeProblem::TypeParameterArguments` and `ValidationError::TypeParameterArguments`. `resolve_type` resolves nested arguments in the same scope and reports `TypeArgumentCount` or `TypeParameterArguments` at the whole annotation. A failed slot or leftover `extra` inside one annotation makes that annotation `CheckFailure::Unparsed`. Intact sibling annotations still resolve.
- `types.ts` uses `iso_type_alias` for generic declared entities. A brand includes each type parameter as a function type. For a generic opaque alias, `iso_type_alias` passes the parameters as type arguments to `ModuleImports::entity_type` and wraps the query in `ReturnType`, giving `type Handle<T> = ReturnType<typeof Handle__entity<T>>`. An opaque alias with no parameters keeps `typeof Clock__entity`. Each reader of a bare name passes `Vec::new()` until it converts resolved types. PR 19 changes `crates/typescript_artifacts/src/parameters_type.rs:64`, PR 21 changes `iso.rs:181` and PR 38 changes `param_type.rs:64` and `entrypoint.rs:56`. PR 38 removes the primitive branch of `entity_type` when the last two readers switch to `iso_type`.
- LSP: go to definition on a type parameter in a payload leads to its declaration in the list, and a type parameter has no hover. Find references lists every name in the type arguments.
- Tests: the generic declaration examples, `struct Triple<A, A, A>` with `DuplicateTypeParameter` on the second and on the third `A`, `struct Box<String, String>(String)`, `Array` and `Result<Number>` type argument counts, `T<Number>` as `TypeParameterArguments`, and the generated generic aliases below.
- PR 17 removes `DeclarationTypeParameters` and `DeclarationTypeArguments`.

Upstream resolves entity names through the schema (`../isograph/crates/isograph_lsp/src/goto_definition.rs:69-70,211-214`, `../isograph/crates/isograph_lsp/src/hover.rs:72-78`). Its GraphQL type syntax starts with an entity name or a list (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794`). In i2, the parameter list of `struct Page<T> { items: Array<T>, next: Option<Page<T>> }` introduces a second possible meaning for a name in the payload. Go to definition on either use of `T` leads to the first parsed `T` in the parameter list. Hover on the parameter declaration or a use gives no result. Find references from any of the three names lists the two uses, with the declaration reported separately. Another declaration's `T` and a schema entity named `T` each have their own references.

Before PR 17, the compiler records the outer name of each type in a payload, parameter or field target. The editor resolves each name through the schema.

```rust
// from crates/isograph_compiler/src/references.rs
fn entity_declaration_references(declaration: &EntityDeclaration) -> ReferenceIter<'_>;
fn wrapped_type_references(
    wrapped: &WrappedType,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>>;
```

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
pub(crate) fn entity_or_selectable_of_node<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &IsographResolutionNode<'_>,
) -> Option<DiagnosticResult<EntityOrSelectable>>;
```

```rust
// from crates/isograph_lsp/src/references.rs
fn entity_or_selectable_at<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literal_id: LiteralId,
    cursor: LiteralSpan,
) -> Option<EntityOrSelectable>;
```

PR 17 replaces E8's interim treatment of a parameter as an entity. `type_references` yields the written name and then each parsed argument's names in source order. `selectable_declaration_references` uses the walk for variable types and targets. `payload_type_names` uses it for record keys and through `wrapped_type_references` for wrappers and enum variants. `entity_declaration_references` contributes only names outside the local scope to `references_in_file`. A malformed sibling, duplicate name, extra token or shadowing diagnostic leaves each parsed parameter in scope. The first parsed slot of that name wins.

```rust
// from crates/isograph_compiler/src/references.rs, after PR 17
pub struct DeclaredTypeParameter<'a> {
    declaration: &'a EntityDeclaration,
    parameter: &'a WithSpan<TypeParameterNameWrapper>,
}

impl<'a> DeclaredTypeParameter<'a> {
    pub fn named(declaration: &'a EntityDeclaration, name: TypeParameterName) -> Option<Self>;
    pub fn definition(&self, path: RelativePathToSourceFile, start: IsoLiteralStartIndex) -> DefinitionLocation;
    pub fn references(&self) -> impl Iterator<Item = LiteralSpan>;
}

type TypeNameIter<'a> = Box<dyn Iterator<Item = WithSpan<EntityNameWrapper>> + 'a>;

fn entity_declaration_references(declaration: &EntityDeclaration) -> ReferenceIter<'_>;
fn payload_type_names(declaration: &EntityDeclaration) -> TypeNameIter<'_>;
fn wrapped_type_references(wrapped: &WrappedType) -> impl Iterator<Item = WithSpan<EntityNameWrapper>>;
fn type_references(annotation: &TypeAnnotation) -> TypeNameIter<'_>;
```

`isograph_compiler` exports `DeclaredTypeParameter`. The editor borrows the declaration and parameter from the resolved path for one request. `payload_declaration` follows the enclosing annotations through any number of type argument slots to the wrapper, record key or enum payload. A field type has no enclosing entity declaration. A declaration name such as `Page` remains a schema name.

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs, after PR 17
pub(crate) enum NavigationTarget<'a> {
    Schema(DiagnosticResult<EntityOrSelectable>),
    TypeParameter(DeclaredTypeParameter<'a>),
}

pub(crate) fn entity_or_selectable_of_node<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    node: &IsographResolutionNode<'a>,
) -> Option<NavigationTarget<'a>>;

fn payload_declaration<'a>(annotation: &TypeAnnotationPath<'a>) -> Option<&'a EntityDeclaration>;
```

`hover_markdown`, `definition_at_lsp_position` and `entity_or_selectable_at` distinguish the two targets. Only a schema lookup can return a diagnostic. Only an `EntityOrSelectable` can supply a key for a project-wide reference search. A local parameter supplies its declaration span for go to definition and the same span plus its uses for find references. The editor translates the spans from the current literal, including in a Markdown code block.

```rust
// from crates/isograph_lsp/src/references.rs, after PR 17
fn entity_or_selectable_at<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literal_id: LiteralId,
    cursor: LiteralSpan,
) -> Option<NavigationTarget<'_>>;

fn type_parameter_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
    parameter: DeclaredTypeParameter<'_>,
) -> Option<References>;
```

```ts
// generated by crates/typescript_artifacts/src/types.rs
import type { nominal } from '@isograph/runtime';
import type { Clock as Clock__entity } from '../data-layer/entities';

export type Clock = typeof Clock__entity;
export type Cursor = string & { readonly [nominal]: readonly ['Cursor'] };
export type Never = { readonly kind: 'Never'; readonly value: never };
export type Option<T> = ({ readonly kind: 'Option.None'; readonly value: null } | { readonly kind: 'Option.Some'; readonly value: T }) & { readonly [nominal]: readonly ['Option', (value: T) => T] };
export type Range = { readonly from: number; readonly to: number } & { readonly [nominal]: readonly ['Range'] };
export type Result<T, E> = ({ readonly kind: 'Result.Err'; readonly value: E } | { readonly kind: 'Result.Ok'; readonly value: T }) & { readonly [nominal]: readonly ['Result', (value: T) => T, (value: E) => E] };
export type Size = { readonly kind: 'Size.Compact'; readonly value: null } | { readonly kind: 'Size.Full'; readonly value: null };
```

### PR 18: the parser reads type arguments in parameter types

About 60 lines and 120 lines of tests. `VariableDeclaration::type_` becomes `WithSpan<TypeAnnotation>`, parsed with `parse_type_annotation`, which becomes `pub(crate)`, and `TypeAnnotationParent` gains `VariableDeclaration`; `EntityNameWrapperParent` loses `VariableDeclaration`. Every reader of a parameter type reads `annotation.name`. Tests: the type grammar tests of PR 16 with their fixtures inside `field Root.t(x: ...)`, `unclosed_type_arguments_are_an_error`, and the per-slot recovery of `field Root.t(a: Option<>, b: Cursor)`. Interim: `ParameterTypeArguments`.

### PR 19: a field's parameter types are iso types

About 700 lines and 200 lines of tests. The user writes `field Root.pages(after: Option<Cursor>)` and `field User.ids(ids: Array<Id<User>>)` and `field Root.paint(size: Size)`, and sees `readonly [after: Option<Cursor>]` as the parameters type.

- `field_argument_definitions` resolves each parameter type through `resolve_type` with `type_lookup`, so `ArgumentDefinition::type_` holds the resolved type (below). `field_header_check` reports `FieldProblem::Type` for a parameter type and `FieldProblem::DuplicateArgumentDefinition`, which i2's `duplicate_argument_definition_errors` reported, with the same `ValidationError::DuplicateArgumentDefinition` and message. `item_validation_errors` reports the problems of `field_header_check`. A parameter type that names an opaque entity resolves as the entity, and an unknown name in a parameter type is the existing `ValidationError::UnknownEntity`.
- `VariableTypeMismatch` (`crates/isograph_compiler/src/execution_plan.rs`) holds `variable_type: IsoType` and `expected: IsoType`, compares the full types, type arguments included, and prints both: a variable of type `Option<Number>` does not fill a position of type `Option<Cursor>`. PR 24 moves `VariableTypeMismatch` to `ValidationError`.
- Output: `ModuleImports::iso_type(SelectableKey, &IsoType)` (`crates/typescript_artifacts/src/imports.rs`) converts an `IsoType` with `typescript_type` and imports each alias from `types.ts`, and the parameters type is `typescript_parameters` of the field's parameters.
- LSP: hover and go to definition on each name of a parameter type and its type arguments, and find references lists them (`type_references` of E8).
- Tests: the parameter type examples, the error inside type arguments at the name that has it and a `TypeArgumentCount` at the whole type (`Result<Number>` in `Array<Result<Number>>`), the full-type variable mismatch, and the generated parameters type.
- PR 19 removes `ParameterTypeArguments` and stops reporting `StructOrEnumReference` for a parameter type.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: EntityName,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 19
/// One parameter of a field, in the position of its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: Result<IsoType, CheckFailure<TypeProblem>>,
}
```

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs
export type Root__pages__parameters = readonly [after: Option<Cursor>];
```

### PR 20: the parser reads type arguments after `to`

About 40 lines and 60 lines of tests. `SelectableDeclaration::target_type` becomes `Option<WithSpan<TypeAnnotation>>`, which `consume_to_target` reads with `parse_type_annotation`, and `TypeAnnotationParent` gains `SelectableDeclaration`. `parse_entity_name`, which no reader calls after this change, is deleted. Tests: `field Root.first to Page<Number>` parses, and `field User.x to Size.Compact` is an error at the period. Interim: `TargetTypeArguments`.

### PR 21: the type after `to` is an iso type

About 400 lines and 150 lines of tests. The user writes `field Root.first to Page<Number>` and `field Root.president(number: Number) to President`.

- `selectable_kind` resolves the type after `to` through `resolve_type`, and `SelectableKind` changes (below). `field_header_check` reports its `FieldProblem::Type`. `selection_set_target` keeps its return type, `DiagnosticResult<EntityName>`: the name that the type after `to` is written with, or an error for a field without `to`, a type parameter after `to` or a type after `to` that does not resolve. A selection under the field resolves by that name until PR 38.
- The semantic tokens read only whether a field is declared with `to`, from the syntax: `selectable_kinds_in_literal` returns `DeclaredFieldTarget`s (below), and a field declared with `to` has the token of `To` whether or not its declaration has an error.
- Output: the record type of `IdentityWithInputTo` is `ModuleImports::iso_type` of the type after `to`.
- LSP: hover on a field shows the type after `to`, `` field **Root.first**: **Page<Number>** ``, and a field marked `UnresolvedTo` shows its name alone. Completion shows the type after `to` in the same form. Hover, go to definition and references on the names after `to`.
- Demo: `to Number` and `to String` in the demo resolve to the built-in entities, and the generated output types convert them.
- Tests: the `to` examples, a field whose `to` does not resolve keeps its definition and hovers, and the generated record type.
- PR 21 removes `TargetTypeArguments` and stops reporting `StructOrEnumReference` for the type after `to`.

```rust
// from crates/isograph_compiler/src/schema.rs
pub enum SelectableKind {
    Opaque,
    /// The entity that the type after `to` names.
    To(EntityName),
}
```

```rust
// from crates/isograph_compiler/src/schema.rs, after PR 21
pub enum SelectableKind {
    Opaque,
    /// The type after `to`, resolved.
    To(IsoType),
    /// The field is declared with `to`, and the type after `to` does not
    /// resolve.
    UnresolvedTo,
}
```

`UnresolvedTo` keeps a definition whose `to` does not resolve a `Selectable`, so that go to definition and hover still find it. `SelectableKind` loses `Copy`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after PR 21
/// What a `field` literal points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredFieldTarget {
    /// The field is declared without `to`.
    Opaque,
    /// The first entity that the type after `to` names.
    To(EntityName),
}

// from crates/isograph_compiler/src/selectable_kinds.rs, after PR 21
/// Whether the field at each selectable name of the literal that resolves is
/// declared with `to`, in source order. Spans are relative to the literal.
#[memo]
pub fn selectable_kinds_in_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> Vec<WithSpan<DeclaredFieldTarget>>;
```

### PR 22: the presidents demo uses the built-in `Number`

About 40 lines and the regenerated files. From PR 24 on a literal does not fit the opaque `entity Int`, and the demo passes `president(1)` to a parameter of type `Int`, so this PR is directly below PR 23.

```ts
// from demos/presidents/src/data-layer/entities.ts
export const Int = iso(`entity Int`)<number>();
```

The line is deleted. In `demos/presidents/src/data-layer/fields.ts`, `field President.number to Int` becomes `to Number`, and `(number: Int)` becomes `(number: Number)` in `Root.president`, `Root.predecessor` and `Root.successor`, and in `Root.GalleryPage`, `Root.LineagePage` and `Root.Stepper` (`application/pages/GalleryPage.tsx`, `application/pages/LineagePage.tsx`, `application/components/Stepper.tsx`). The generated parameters type is `readonly [number: number]`, the type that `typeof Int__entity` was, so no function changes, and `types.ts` loses `Int`.

### PR 23: the parser no longer reads an untyped object literal as a value

About 150 lines removed and 100 lines of tests changed. A brace group alone is not a value (question 13): `t({ a: 1 })` is `Expected a value, found a group opened by '{'`. `NonConstantValue::Object` is removed. `ObjectLiteral` and `ObjectEntry` stay, unread until PR 29 makes them the payload of a record value. `ValidationError::DuplicateObjectKey` and `DuplicateObjectKeyError` are removed, and `ArgumentValue::Object` has no producer until PR 30. The compiler tests whose fixture passes an object literal are removed, and PR 30 adds each of them back with a record value: `two_objects_with_the_same_entries_in_another_order_are_one_step`, `a_field_that_reaches_itself_through_another_field_with_a_larger_argument_is_an_error` and `an_undeclared_variable_inside_an_object_is_placed_at_its_entry` (`execution_plan.rs`), `the_entries_of_an_object_argument_are_sorted_by_key` and `two_entries_of_an_object_argument_with_one_key_are_an_error` (`field_declaration.rs`), and `a_variable_inside_a_list_inside_an_object_is_at_the_variable` (`plan_error.rs`). A test that passed several literals passes them in one list. `a_step_prints_each_kind_of_argument_value` passes a list in place of an object and is renamed `a_step_prints_literal_list_and_variable_argument_values`.

### PR 24: arguments are checked against their parameters' iso types in Rust

About 1,000 lines, of which 240 are removed, and 300 lines of tests. The user passes a string, a number, a boolean or a variable and sees each value error of iso-types-examples.md that these values reach at the value that has it. `iso.ts` no longer checks literal arguments (question 15).

- Memos and functions: `Scope` with its `field`, `field_scope` keyed by the `SelectableKey { entity, selectable }` of today, `check_value` for a variable, a string, an integer, a boolean and a bare list, which returns the plan's `ArgumentValue` of a value without a problem, `ValueProblem` with the variants that these reach, `LiteralMismatch`, and `check_arguments` with `ArgumentListError`, which returns the values or `CheckFailure<ArgumentListError>`. `ValidationError` gains `LiteralMismatch`, and `ValueProblem` and `ArgumentListError` convert into it. Validation's selection walk calls `check_arguments` with the parameters of `field_argument_definitions` whose type resolves, by the name of the record type and the selection, until PR 38.
- Numbers lower to `ArgumentValue::Number`, which retains the source text including the sign. Integer arguments are emitted unchanged, without exactness or integer-range rejection. `ValidationError::IntegerDoesNotFitI64` (E5) is removed from ordinary argument validation. `DirectiveDeserializer` takes the iso values and preserves numeric conversion errors required by its Rust consumer; it imposes no JavaScript precision check. A list and a variable deserialize as an error (question 14).
- `ValidationError::MissingFieldArgument` and `TooManyFieldArguments` stay, with their messages, and `ArgumentListError` reports them where `field_argument_errors` reported them. `VariableTypeMismatch` and `UndeclaredVariableError` move from the plan (`crates/isograph_compiler/src/execution_plan.rs:198-216`) to `ValidationError`, with their messages, because `check_value` reports them, and `AddressedPlanError` loses `UndeclaredVariable` and `VariableTypeMismatch`. `GrowingArgumentError` stays.
- Plan: `selectable_reader_selection_set` reads the arguments of a selection from its check, `Ok` of `check_arguments`, or passes none when the selection does not resolve and passes no argument. Otherwise the reader selection set of the declaration is `UncheckedArgumentsError`, which the planner reports as `InvalidDeclarationError::Lookup`, so no unchecked value reaches a plan. `argument_value` and `object_entries` (`crates/isograph_compiler/src/field_declaration.rs:238-270`) are removed, because `check_value` builds each value. `compose_selection` (`crates/isograph_compiler/src/execution_plan.rs`) replaces each `Variable` with the entrypoint's value through its own walk, `compose_value`, which no longer fails: it takes the composition and the value, loses its `place`, `steps` and `expected` parameters, which only its two errors read, and returns `ArgumentValue<PlanVariable>`. It reads each variable with `expect("check_value accepts only a variable that the field declares, and only checked arguments reach a plan")`, as the owner ruled for an impossible state: `check_value` reports an undeclared variable and a variable of another type, a selection set with an argument that has a problem is `UncheckedArgumentsError` and is never composed, and `received` holds the first parameter of each name, as `Scope::variables` does. `argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs`) prints a literal as the data kind `Literal`, a number as E5 prints it, and `push_argument_value_text` (`names.rs`) prints the same values.
- The TypeScript checks of literal arguments are removed: `push_argument_mismatches`, `argument_type`, `write_selection`, `write_value` and `write_separated` (`crates/typescript_artifacts/src/iso.rs`); `RuntimeTypeName::ArgumentMismatch` and `CheckedArguments`; `TypeScriptType::NumberLiteral` (PR 1) and `TypeScriptType::BooleanLiteral` with their arms in `swc.rs`; `ArgumentMismatch` and `CheckedArguments` in `libs/isograph-runtime/src/isoTypes.ts` and their exports; the import of `Root__president__parameters` in the demo's `__isograph/iso.ts`; and the test `the_overload_of_a_field_that_passes_a_literal_is_its_identity`, whose assertion another test of the file already makes. The overload of a field is its identity type.
- Tests: the literal and variable examples of iso-types-examples.md, as `field Root.takes(x: <expected>)` and `field Root.Value { takes(<value>) }`, `MissingFieldArgument`, `TooManyFieldArguments`, acceptance of `9007199254740993`, a directive integer within its Rust consumer's range, and an unchecked argument that is not lowered.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 24
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A selection in the declaration of `{0}` passes arguments that have an error.")]
pub(crate) struct UncheckedArgumentsError(pub SelectableKey);
```

`ArgumentValue` keeps the shape of PR 8, and `check_value` is its producer.

The user passes `ids([id])`. The parser retains the existing `ListLiteral` slots for `[a, b]` and `[]`. `check_value` receives the expected type, verifies it is the built-in `Array` applied to one element type, and recursively checks every parsed item against that element type. Empty lists succeed against the same expected array type. For any other expected type, `check_value` reports `LiteralMismatch` at the list. The plan emits `ArgumentValue::List` as a JavaScript array. Tests cover empty and nested lists, valid and mismatched elements, malformed slots with valid siblings, and lists against non-array types. Existing parser tests continue asserting bare list syntax.

### PR 27: the parser reads wrapper values

About 200 lines and 150 lines of tests. `value = ... | value-type , "(" , list( value ) , ")"`. `NonConstantValue::Entity(Box<EntityValue>)`, `EntityValue` with `ConstructorPayload::Wrapped`, `WrappedValue`, `PayloadValue`, `ValueTypeParent::Entity`, `WrappedValueParent::Entity`, `NonConstantValueParent::Payload`, their paths and `Slot` pair, the `UnparsedChunkItemsParent` variants `WrappedValue` and `PayloadValueSlot`, `consume_wrapped_value` and `parse_constructed_value`. `WrappedValue` is the list of its slots, which `consume_wrapped_value` parses with `parse_each_chunk`, as `consume_wrapped_type` does. `Expectation` gains `Constructor`. Tests: `a_wrapper_value_parses`, `a_payload_of_two_values_parses_as_two_slots`, `an_empty_payload_value_parses_as_no_slots`, `a_parenthesized_value_is_an_error`, `a_type_without_a_constructor_is_an_error`, and the formatting of `user(Cursor("a"))` in the layout of today. Interim: `WrapperValue`, which covers a payload of no value or of more than one value until PR 28 checks it.

### PR 28: wrapper values are checked

About 300 lines and 150 lines of tests. The user passes `page(Cursor("a"))` and `box(Box(1))`. `check_value` reads `entity_shape` of the value's type name and `NamedEntity::applied_shape`, and checks each value of the payload against the wrapper's type: `ConstructorShape` for a wrapper of a record, an enum, an opaque entity, `String`, `Number`, `Boolean` and `Array` included, or a type parameter, and `ConstructorShapeMismatch::Wrapper` for a payload that does not hold exactly one value, at its second value, or at its parentheses when it holds none. `check_value` returns `ArgumentValue::Wrapper` with the struct's declared payload type, and the plan prints the payload for a branded primitive and `{ value }` otherwise, through `wrapper_form` (PR 8). `value_at_step` follows `ValueStep::Payload` to the parsed wrapper payload. `GrowingArgumentError` reports that location and says the variable is "inside a list, a record or a payload". Hover and go to definition on the value's type name. Tests: the wrapper examples, and `Cursor("a", "b")` with `ConstructorShapeMismatch::Wrapper` at `"b"` and `Cursor()` at `()`. PR 28 removes `WrapperValue`.

### PR 29: the parser reads record values

About 150 lines and 150 lines of tests. `value = ... | value-type , "{" , list( name , ":" , value ) , "}"`. `ConstructorPayload::Record(ObjectLiteral)`, `ObjectLiteral` with `EntityValuePath<'a>` as its parent, and `ValueKeyNameWrapperParent::ObjectEntry`. Tests: `an_empty_record_value_parses`, `a_record_value_parses_in_source_order`, `record_value_entries_may_be_separated_by_line_breaks`, `a_record_value_with_a_duplicate_key_parses`, `a_record_entry_without_a_value_is_an_error`, `a_record_entry_with_a_colon_and_no_value_is_an_error`, and the `ResolvePosition` of `from` in `t(Range { from: 1 })`. Interim: `RecordValue`.

### PR 30: record values are checked

About 300 lines and 250 lines of tests. The user passes `range(Range { from: 1, to: 16 })`.

- `check_value` checks each entry against the key's type: `MissingKey` at the record, `UnknownKey` and `DuplicateObjectKey` at the key of the entry, found with `insert_into_set_if_unique`, and no `MissingKey` when an entry did not parse. `ValidationError` gains `MissingKey` and `UnknownKey`, and `DuplicateObjectKey` comes back with its name and message of i2, which PR 23 removed with its last producer.
- `check_value` returns `ArgumentValue::Object` with the entity and the entries by key. The entity distinguishes records with identical entries in plan comparisons and in the names that `push_argument_value_text` builds, such as `Range{from:1 to:2}`. `argument_value_expression` emits just the sorted entries. `value_at_step` descends into a record through `Entry`.
- LSP: hover on a key of a record value shows its struct and its declared type, "key **from** of `Range`, of type `Number`", and go to definition leads to the key in its struct, through `member_definitions` with `MemberName::Key` (below, without `Variant` until PR 32). A key is not a field, by the owner's current ruling (iso-types.md, "Field declarations"), so it has this lookup next to `selectable_definitions`. `isograph_lsp` depends on `iso_types`.
- Tests: the record examples, and the tests that PR 23 removed, with record values: `two_records_with_the_same_entries_in_another_order_are_one_step`, `a_field_that_reaches_itself_through_a_record_with_a_larger_argument_is_an_error`, `an_undeclared_variable_inside_a_record_is_placed_at_its_entry`, `the_entries_of_a_record_argument_are_sorted_by_key`, `two_entries_of_a_record_argument_with_one_key_are_an_error` and `a_variable_inside_a_list_inside_a_record_is_at_the_variable`; `a_step_prints_literal_list_and_variable_argument_values` passes a record value and asserts the `Object` kind.
- PR 30 removes `RecordValue`.

### PR 31: the parser reads variant values

About 150 lines and 200 lines of tests. `value = ... | value-type , "." , name , [ "(" , value , ")" ]`. `NonConstantValue::Variant(Box<VariantValue>)`, `VariantValue`, `ValueTypeParent::Variant`, `WrappedValueParent::Variant` and `VariantNameWrapperParent::Value`. A variant's payload is a `WrappedValue`, which `consume_wrapped_value` parses. `Expectation` gains `Variant`. Tokens: `EnumMember(Reference)`. Tests: `a_qualified_unit_variant_parses`, `spaces_inside_a_qualified_variant_are_ignored`, `a_wrapper_variant_parses`, `a_value_may_start_with_a_type`, the variant errors of "The parser of the iso syntax", "Tests", the per-slot recovery of `t(Size., 2)`, the `ResolvePosition` of `Compact` in `t(Size.Compact)`, and the semantic tokens of `t(Size.Compact)`. Interim: `VariantValue`, which covers a payload of no value or of more than one value until PR 32 checks it.

### PR 32: variant values are checked

About 300 lines and 200 lines of tests. The user passes `paint(Size.Compact)` and `page(Option.Some(5))`.

- `check_value` checks a variant: `UnknownVariant` at the variant's name, `ConstructorShape::Unit`, `Wrapper` and `Enum`, and each value of the payload against the variant's type. A payload that does not hold exactly one value is `ConstructorShapeMismatch::Wrapper` at its second value, or at its parentheses when it holds none. `check_value` returns `ArgumentValue::Variant`, which the plan prints as `{ kind, value }`. The value is `null` for a unit variant. `ValidationError` gains `UnknownVariant`.
- LSP: hover on a variant shows its enum and the declared type of its payload, "variant **Some** of `Option<T>`, with a payload of type `T`", with no instantiation, and go to definition leads to the variant in its enum. A variant of a built-in enum hovers as one of a declared enum does, through the same path, and go to definition on it returns no location, with no error, because its definition in `member_definitions` has none. `MemberName` gains `Variant`.
- Tests: the variant examples, `Option.Some(1, 2)` with `ConstructorShapeMismatch::Wrapper` at `2` and `Option.Some()` at `()`, and the plan below. PR 32 removes `VariantValue`.

```rust
// from crates/isograph_compiler/src/schema.rs, after PR 32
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

/// A definition of a member: the name of the variant or of the key in a
/// definition of its entity that declares it. `None` for a variant of an
/// entry of `BUILT_INS`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntityMemberDefinition {
    pub member: EntityMember,
    pub definition: Option<DefinitionLocation>,
}

/// Each definition of the entity of `member` that declares `member`, in
/// the order of `entity_definitions`. `None` when none does.
pub fn member_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<Definitions<EntityMemberDefinition>>;
```

`member_definitions` calls `Definitions::of` on the matching members in `entity_definitions` order. `DefinitionLocation::of_name` combines each member's own span with its enclosing declaration's `LiteralSite` from PR 10. A member without a literal has no location. `EntityOrSelectable` gains `Member(EntityMember)`, whose `definitions` drop the `None`s as an entity's do.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, for paint(Size.Compact)
args: [
  {
    kind: 'Object',
    value: [
      ['kind', { kind: 'Literal', value: 'Size.Compact' }],
      ['value', { kind: 'Literal', value: null }],
    ],
  },
],
```

### PR 33: the parser reads numbers

[Number arguments](float-values.md) defines one `NumberLiteral` token, one `NonConstantValue::Number(NumberValue)` and one `IsographSemanticToken::Number`. The parser keeps the original text including its sign, fraction and exponent. The directive reader only accepts numbers written as integers that fit in `i64`. Until PR 34 a selection with a fraction or exponent reports `IsoSyntax::FractionOrExponent`.

### PR 34: the compiler checks finiteness

`finite_number(number: NumberValue) -> Result<(), NotFinite>` checks a number containing a fraction or exponent. A selection such as `scale(1.5)` passes the original text to the plan. `scale(1e309)` reports `NotFinite`. The existing integer policy stays unchanged. The check replaces `IsoSyntax::FractionOrExponent`.

### PR 35: the parser reads the type arguments of a value

About 60 lines and 100 lines of tests. `ValueType::arguments`, with `TypeArgumentListParent::ValueType`. Tests: `a_wrapper_value_with_type_arguments_parses`, `a_record_value_with_type_arguments_parses`, `a_value_that_leaves_its_type_arguments_out_writes_none`, and `empty_type_arguments_of_a_value_are_an_error`. Interim: `ValueTypeArguments`.

### PR 36: the type arguments of a value are checked

About 150 lines and 100 lines of tests. The user passes `page(Option<Number>.Some(5))`. `check_value` resolves the written type with `resolve_type_arguments`: `WrittenTypeMismatch` when it resolves to another type than the expected type, and `Type` for `Result<Option<Number>>.Ok(...)`. `WrittenValueType::arguments` holds the resolved arguments. Tests: the examples that write type arguments on a value. PR 36 removes `ValueTypeArguments`.

### PR 37: the parser reads a field's parent as a type

About 60 lines and 80 lines of tests. `SelectableDeclaration::parent_type` becomes `WithSpan<TypeAnnotation>`, and `parse_type_dot_name` reads a `TypeAnnotation` before the period. `EntityNameWrapperParent` loses `SelectableDeclaration`. Tests: `field Page<Number>.sum` and `field Option<Option<Cursor>>.flat` parse. Interim: `ParentTypeArguments`.

### PR 38: selections resolve by matching the field's parent against the record type

Before using `common_record` for diagnostics, address [exponential expansion of finite records](scoped-parameter-indices.md#integration-limit-for-step-38). Verify that a large finite overlap produces a diagnostic and that a pair requiring an infinite type does not.

About 1,400 lines and 500 lines of tests. The user sees `ParentMismatch`, `UnknownSelectable` and `InvalidSelectable` at the selection's name, sees `DuplicateDefinition` on the later of two fields of one name whose parents one record type matches, with that record type and the earlier as related information, and hovers a selection to its field.

- Memos and functions: `fields_named` with `FieldOfName` and `KeyedField`, whose overlaps are `DuplicateSelectableError`s, which gains `record`, `LiteralSite` from PR 10, `field_key(name, parent: EntityName)` (below), `field_declaration`, `field_argument_definitions`, `selectable_kind`, `field_validity` and `field_scope` keyed by `SelectableKey { entity, selectable }`, `resolve_selection` with `ResolvedSelection`, `UnresolvedSelection`, `SelectionError` with `UnknownSelectable`, `ParentMismatch` and `InvalidSelectable`, `field_selection_checks`, `literal_field`, `LiteralField`, `selection_checks_of`, `SelectionChecks` and `SelectionResolution`. `ValidationError` gains `ParentMismatch` and `InvalidSelectable`, and `SelectionError` converts into it. `UnknownSelectableError` holds the record type and the selection's name in place of a `SelectableKey`, because a record type can be a type parameter or a type with arguments, and keeps its message. A field's parent resolves through `resolve_type`, and `ParentTypeArguments` stays until PR 39, because two specific parents of one entity have one key until then. The argument check moves into `selection_checks_of`, which calls `check_arguments` with the parameters of `resolve_selection`.
- The planner reads `field_selection_checks(key)` for the selections of a field and `field_validity(key)` for the field, and a lookup of a key whose `field_validity` is `Invalid` gives `InvalidFieldError` (below). A selection is checked by its position: each selection, a later selection of a repeated alias included, has its own entry in `SelectionChecks`, and no lookup goes by alias. A selection that does not resolve has no check of its nested selection set.
- `ValidationError::DuplicateDefinition` of a field is reported from the overlaps of `fields_named`, which cover two declarations of one parent and two parents that one record type matches, in place of `selectable_definitions` by entity and name. An unknown name in a field's parent is `UnknownEntity` through `resolve_type`, and an unknown field is `UnknownSelectable` through `resolve_selection`, the variants of i2 with their messages. An entrypoint, whose record is a name until PR 45, resolves that name with `named_type_head` and `EntityHead::apply` with no arguments, so `entrypoint Option.x` reports `TypeArgumentCount`.
- `entity_named` of a built-in name is its built-in entity from PR 10, so a field's parent and a record type that name a built-in entity resolve with no special case: `field String.uppercase to String` selects and hovers as any field, and the LSP reads a built-in name as a record type for hover, go to definition and completion.
- Output: `self` is the converted parent, and the record type of an entrypoint is the converted parent of its field, so an entrypoint on a struct or an enum generates as one on an opaque entity does. `ModuleImports::entity_type` keeps one reader, the alias of an opaque entity in `types.ts`, and its conversion of a `Primitive` name (PR 10) is removed, because every other reader converts an `IsoType` through `ModuleImports::iso_type`.
- LSP: hover, go to definition, references and semantic tokens read `literal_field` of the literal's text, which works for a literal that no source file holds, and `UnresolvedSelection::declaration` of a selection that does not resolve.
- Tests: the selection examples without type parameters, the overlap of two equal parents with the message of today and of two different parents with the record type, `InvalidSelectable` of a field whose header has an error, and a selection on a built-in record type.
- PR 38 stops reporting `StructOrEnumReference` for a field's parent and an entrypoint's parent, and removes it.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after PR 38
/// The key of a field named `name` whose parent is written with the name
/// `parent`.
pub(crate) fn field_key(name: SelectableName, parent: EntityName) -> SelectableKey;
```

```rust
// from crates/isograph_compiler/src/validation.rs, after PR 38
/// The canonical header of a field declaration that has an error.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The declaration of field `{0}` has an error.")]
pub(crate) struct InvalidFieldError(pub SelectableKey);
```


### PR 39: a field is keyed by its parent pattern

About 900 lines and 250 lines of tests. The user declares `field Option<Cursor>.after` and `field Option<Range>.after`, selects `after` on an `Option<Range>` record, and go to definition leads to `field Option<Range>.after`.

- `SelectableKey` is the key of question 6, with `FieldOwner::Entity` and `ParentPattern`, and `CanonicalTypeArguments`, a `string_key_newtype!` in `common_lang_types`. `FieldOwner::EveryType` is PR 42. `field_key` derives the owner and parent pattern from the same resolved type.
- Each resolved `Selectable` stores the selected key. Its name comes from `key.selectable`. The written parent name remains available for a declaration such as `field<T> T.describe`, whose owner is `EveryType`. The separate `field_header` memo formats the header on demand. `selectable_definitions` and `selectable_named` take a key; the definitions of a key are its declaration, then each later declaration of `fields_named` whose overlaps name it, so go to definition lists both. `ReaderSelection.name` holds the `SelectableKey` that the selection resolves to, in place of the selection's name, and a selection that does not resolve fails its reader selection set with `UnresolvedSelectionError(SelectableKey)`. `selection_set_target` is removed, because nothing reads it once the planner reads resolved keys. `field_declaration`, `field_argument_definitions`, `field_validity`, `field_scope`, `field_selection_checks`, `selectable_reader_selection_set`, `field_directive_set` and `selectable_kind` take the new key, and `source_selectable_definitions` matches by key.
- Output: `artifact_path` and the name functions of `crates/typescript_artifacts/src/names.rs` read the key: `{E}/fields/{name}` and `{E}__{name}` for `ParentPattern::General`, and `{E}/fields/{name}{arguments}` and `{E}__{name}{arguments}` with the encoded arguments for `Specific` (question 6). The overload key is the canonical header (question 7, below). `overload_order` keeps a longer key ahead of any key that is its prefix. The record-plan hash text holds the encoded parent of each selection.
- LSP: hover on a field is a code span of its header and the type after `to`, followed by its description. Go to definition and hover on a selection read `SelectionResolution::field`.
- Tests: the specific-parent examples, the artifact folders and names of question 6 without `$0`, and the overload key of a specific parent.
- PR 39 removes `ParentTypeArguments`.

```rust
// from crates/isograph_compiler/src/field_key.rs, after PR 39
pub(crate) fn field_key(selectable: SelectableName, parent: &IsoType) -> SelectableKey;
```

The compiler keeps the location even when a field parent fails to resolve. The internal lookup returns the error with that candidate. A complete key exists only on success.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs
pub(crate) struct FieldOfName {
    pub definition: DefinitionLocation,
    pub parent: DiagnosticResult<KeyedField>,
}

pub(crate) struct KeyedField {
    pub key: SelectableKey,
    pub parent: IsoType,
    pub overlaps: Vec<DuplicateSelectableError>,
}
```

The planner visits resolved keys even when another declaration fails. Artifact generation calls `checked` so that an incomplete set cannot silently produce incomplete output.

```rust
// from crates/isograph_compiler/src/schema.rs
pub struct DeclarationKeys<K> {
    pub(crate) keys: BTreeSet<K>,
    error: Option<Diagnostic>,
}

impl<K: Ord> DeclarationKeys<K> {
    pub fn checked(&self) -> DiagnosticResult<&BTreeSet<K>>;
}
```

```rust
// from crates/isograph_compiler/src/schema.rs, after PR 39
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub parent_entity: EntityName,
    pub key: SelectableKey,
    pub description: Option<DescriptionValue>,
    pub definition: DefinitionLocation,
    pub kind: SelectableKind,
}
```

```rust
// from crates/typescript_artifacts/src/iso.rs
literal: format!("field {}.{}", key.entity, key.selectable),
```

```rust
// from crates/typescript_artifacts/src/iso.rs, after PR 39
literal: canonical_header(declaration),
```

### PR 40: the `iso()` overload of every field has one shape

About 700 lines and 150 lines of tests, and the regenerated demo files. The user sees no change in behavior; the artifacts of a field without type parameters take the generic shape of question 12, so that PRs 42 and 44 add type parameters to it.

The overload of every field declared with `to` takes a function of the generic signature of question 12 and returns it, and its output type declares three functions: `{E}__{name}__read`, the reader type of a selection with a selection set; `{E}__{name}__no_selection_set`, the type of a selection without one; and `{E}__{name}__constructed_field`, which keeps the check of the merged and reader selection sets that the output type made before. The readers are built from the selection checks. The type parameter of a read function is named `TRead`. `module.rs` gains generic declared functions and function types with type parameters. The runtime's `IdentityWithInputTo` and `DisposableIdentityWithInputTo` (`libs/isograph-runtime/src/isoTypes.ts`) are removed, and `IdentityWithInput` and `DisposableIdentityWithInput` stay for a field without `to`.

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

### PR 41: the parser reads the type parameters after `field`

About 50 lines and 80 lines of tests. `SelectableDeclaration::parent_type_parameters` and `TypeParameterListParent::SelectableDeclaration`; `parse_selectable_declaration` reads a type parameter list after `field`. Tests: `field<T> Page<T>.contains(item: T)` and `field<T> T.describe` parse, and a trailing comma after `field<`. Interim: `ParentTypeParameters`.

### PR 42: a field's parent type parameters are checked

About 700 lines and 300 lines of tests. The user declares `field<T> Page<T>.first to Option<T>`, `field<T> Result<T, T>.either` and `field<T> T.describe`, and selects `first` on a `Page<Number>`.

- `field_type_parameters` with `FieldTypeParameters` (the parent list), `Scope::type_parameters`, the parent resolved with the parent type parameters in scope, `FieldProblem::ShadowingTypeParameter`, `DuplicateTypeParameter` and `ParentTypeParameterNotInParent`, the last of which `ValidationError` gains, the overlap of parents with type parameters (`common_record` renames them apart), and `resolve_selection` binding the parent type parameters through `match_parent`. `FieldOwner::EveryType` keys `field<T> T.describe` as `$any`, and a parent type parameter of a specific parent is encoded `$$0`.
- `RecordPlanKey.entity` is a `FieldOwner`, and a record plan under a field whose type after `to` is a type parameter is in `$any/record_plans`.
- Output: every type of the field is generic over its parent type parameters, in the order of `ResolvedSelection::type_arguments` (question 12), and the overload of a generic field takes `<F extends <T>(input: Page__first__param<T>) => ConstructedField<Option<T>>>(field: F) => F`. A reader applies the read functions of PR 40 to the type arguments of its selection. A generic field without `to` has the overload `<F extends <T>(input: P<T>) => unknown>(field: F) => F`. The babel and swc plugins match `field` followed by `<` or whitespace.
- LSP: go to definition on a parent type parameter leads to its declaration.
- Tests: the parent type parameter examples, the overlaps of iso-types.md, "Field declarations", the folders `$any/fields/describe` and `Result/fields/either$$0$$0`, and the generated generic types below.
- PR 42 removes `ParentTypeParameters`.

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

The overload key is the canonical header, which writes `<T>` and `Page<T>` in the layout of the formatter, one item per line until PR 50. A field type parameter named `TRead` clashes with the type parameter of a read function.

### PR 43: the parser reads a field's own type parameters and a selection's type arguments

About 100 lines and 120 lines of tests. `SelectableDeclaration::type_parameters` after the name, `Selection::type_arguments`, and `TypeArgumentListParent::Selection`; `parse_type_dot_name` reads type parameters after the name, and `parse_selection` reads type arguments after the name. Tests: `field Root.printId<T>(id: Id<T>)` and `printId<User>(user)` parse, and a trailing comma in each list. Interim: `FieldTypeParameters` and `SelectionTypeArguments`.

### PR 44: a field's own type parameters and a selection's type arguments are checked

About 600 lines and 300 lines of tests. The user declares `field Root.printId<T>(id: Id<T>)` and `field<T> T.asOk<E> to Result<T, E>` and selects `printId<User>(user)` and `asOk<String>`.

- `FieldTypeParameters::own`, `FieldProblem::UnusedTypeParameter` with its `ValidationError` variant, the own type parameters in scope of the parameter types and the type after `to`, and `resolve_selection` resolving the selection's type arguments in the enclosing scope: `SelectionError::SelectionTypeArgumentCount` with `SelectionTypeArgumentCountError` at the selection's name, which `ValidationError` gains, and `TypeArgument` at the span that `resolve_type` gives. `ResolvedSelection::type_arguments` holds the parent's then the own type arguments.
- Output: every type of the field is generic over its own type parameters after the parent's.
- LSP: hover on a selection shows the field, the record type and each type argument, ``field **Page.first**: **Option<Number>**`` followed by `` `T` is `Number` ``. Go to definition on an own type parameter leads to its declaration.
- Tests: the own type parameter and selection type argument examples.
- PR 44 removes `FieldTypeParameters` and `SelectionTypeArguments`.

### PR 45: the parser reads an entrypoint's record type and type arguments

About 60 lines and 60 lines of tests. `EntrypointDeclaration::parent_type` becomes `WithSpan<TypeAnnotation>`, `EntrypointDeclaration::type_arguments` is added, and `TypeAnnotationParent::EntrypointDeclaration` and `TypeArgumentListParent::EntrypointDeclaration`. Tests: `entrypoint Page<Number>.sum` and `entrypoint Root.printId<User>` parse. Interim: `EntrypointTypeArguments`.

### PR 46: entrypoints with type arguments are checked

About 700 lines and 200 lines of tests. The user writes `entrypoint Page<Number>.sum`, `entrypoint Option<Cursor>.after` and `entrypoint Root.printId<User>`.

- `entrypoint_resolution`, `EntrypointError` and `EntrypointKey` (below). An error of the record type is the `ValidationError` of its `TypeProblem`, and an unresolved field the one of its `SelectionError`, through `item_validation_errors`: `UnknownEntity` and `UnknownSelectable` stay, with their messages. `entrypoint_execution_plan` (`crates/isograph_compiler/src/execution_plan.rs`) keeps its `SelectableKey` parameter. Both the plan walk and the module writer pass `entrypoint.field`. Type arguments affect artifact paths and signatures, while all applications of one field share the runtime plan.
- Output: the artifacts of an entrypoint are in `{Type}/entrypoints/{name}{arguments}` (question 8), and the babel and swc plugins compute that folder from the text of the literal with the encoding of question 6. The record type of `entrypoint.ts` is the converted record type.
- LSP: hover and go to definition on an entrypoint's field read its resolution.
- Tests: the entrypoint folders of question 8, the plugin tests of a folder with arguments, and the errors of an entrypoint.
- PR 46 removes `EntrypointTypeArguments`, and with it `IsoSyntax` and `ValidationError::UnsupportedIsoSyntax`.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after PR 46
pub struct EntrypointKey {
    pub record: EntityType,
    pub field: SelectableKey,
    /// The field's type arguments, the parent's first, as in
    /// `ResolvedSelection::type_arguments`.
    pub type_arguments: Vec<IsoType>,
}
```

`type_arguments` tell `entrypoint Root.printId<User>` from `entrypoint Root.printId<Post>`, which question 8 gives different folders and question 12 different output types.

### PR 47: the presidents demo declares `Name` as a struct

About 30 lines and the regenerated files. `struct Name(String)` replaces `entity Name`. `President`'s backing type has `readonly name: Name`, which the field function that receives the server's body builds with `brand<Name>(body.name)`, the reader of `brand` (question 10), and `field President.name to Name` returns `applyDirectly(self.name, self.name)` unchanged. The docs' description of the demo (`docs-website/docs/presidents-demo.md`) follows.

### PR 48: the presidents demo shows a record struct, `Term`

About 100 lines and the regenerated files.

```ts
// from demos/presidents/src/data-layer/entities.ts, after PR 48
iso(`struct Term { start: Number, end: Number }`);
```

`Term` replaces the string `yearsInOffice`. `FakePresident` in `demos/presidents/src/data-layer/fakeEndpoint.ts` holds `readonly term: { readonly start: number; readonly end: number }` in place of `readonly yearsInOffice: string`, with each range written as its two years (`'1789–1797'` becomes `{ start: 1789, end: 1797 }`, and a single year such as `'1841'` becomes `{ start: 1841, end: 1841 }`). `President`'s backing type holds `readonly term: Term`, which the field function that receives the server's body builds with `brand<Term>(body.term)`. `field President.yearsInOffice to String` becomes `field President.term to Term`, which returns `applyDirectly(self.term, self.term)`. `Card.tsx` and `Nameplate.tsx` select `term` in place of `yearsInOffice` and print `start–end`, or the one year when `start` equals `end`, which is the text that the demo prints today.

### PR 49: the presidents demo passes an enum literal, `Neighbor`

The gallery and stepper keep their current buttons, cards, request URLs and cancellation behavior. The two relationships on `Root` share the same resolver and differ only in which path the user selects. The unparameterized field on `President` still reads its number from the record. `` iso(`enum Neighbor { Predecessor, Successor }`); `` is declared, and `Root.predecessor` and `Root.successor` become one field:

```ts
// from demos/presidents/src/data-layer/fields.ts, after PR 49
export const neighbor = iso(`
  field Root.neighbor(number: Number, side: Neighbor) to President @disposable
`)(({ parameters: [number, side] }) => {
  const path = side.kind === 'Neighbor.Predecessor' ? 'predecessor' : 'successor';
  const [wrapper, cancel] = fetchPresident(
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

`Root.GalleryPage` selects `predecessor: neighbor(number, Neighbor.Predecessor)` and `successor: neighbor(number, Neighbor.Successor)`, and `Root.Stepper` selects `previous: neighbor(number, Neighbor.Predecessor)` and `next: neighbor(number, Neighbor.Successor)`. The aliases keep the names that the functions read, and the plans carry the literals `{ kind: 'Neighbor.Predecessor', value: null }` and `{ kind: 'Neighbor.Successor', value: null }`. The existing CLI demo assertion expects `Root/fields/neighbor/parameters_type.ts` in place of the two earlier tuple files. The resolver uses the same typed `fetchPresident` conversion as the other fields so `Term` retains its brand.

### PR 50: angle brackets and wrapped groups format on one line

The [formatter change](#formatter) keeps `struct Cursor(String)`, `Page<Number>` and `user(Cursor("a"))` inline within their surrounding lists. Existing formatting assertions change with the layout. The header reader introduced with field keys uses the same rules for `iso()` overloads.
