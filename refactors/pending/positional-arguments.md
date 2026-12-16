# Arguments are positional arguments of regular functions

This doc is under discussion. Nothing here is implemented, and this doc changes no code. Each numbered section is one question, with the options, what each option changes, costs and breaks, and the option this doc holds. The owner can answer the sections one by one. The code this doc reads is `0a1cf7f72`.

The owner set the direction in these words: "I don't want us to do arguments like GraphQL does. I want to think about positional arguments. I want to support that. I think it just makes more sense to think of these as just regular functions." About selection sets the owner said: "there is a namespace, and that namespace is the aliases. Duplicating something within a selection set is not allowed, and then in the merge selection set, the namespace is the field name plus some sort of serialized arguments." Two rules stand from earlier. Everything the compiler writes is in alphabetic order, and the iso literal keeps its written order ([sorted-selection-sets.md](sorted-selection-sets.md)). The framework has no network protocol and does not know GraphQL (`AGENTS.md`, "Invariants").

[execution-plan-arguments.md](execution-plan-arguments.md) plans arguments with names and `$variables`, as GraphQL has them. It was written before this direction and before record plan files. [runtime/parameters.md](runtime/parameters.md) holds the owner's decisions D1 to D3. Section 9 lists what this doc does to both. This doc edits neither.

## Words

This doc uses the words of `docs-website/docs/design-docs/mental-model.md` ("Arguments") and renames no type.

- An argument definition is a name, a type and an optional default that a `field` literal declares. The parser's type is `VariableDeclaration`.
- An argument is what a selection passes to one argument definition.
- A variable is a value that names an argument definition of the `field` literal in which the selection is written. The parser's type is `VariableUse`.
- `parameters` is the property through which a field's function receives its arguments today.

Every example keeps today's type annotations, in which `Int!` cannot be null and `Int` can. [language/iso-type-annotations.md](language/iso-type-annotations.md) plans other annotations, and nothing here depends on that choice.

## Today

The parser reads an argument as a name, a colon and a value. It reads a variable as `$` and a name.

```rust
// from crates/isograph_parser/src/arguments.rs
pub struct Argument {
    #[resolve_field]
    pub name: WithSpan<ArgumentNameWrapper>,
    #[resolve_field]
    #[parent_variant(Argument)]
    pub value: WithSpan<NonConstantValue>,
}
```

An identifier in value position is `true`, `false` or `null`. Any other identifier is an error.

```rust
// from crates/isograph_parser/src/arguments.rs
    match span.text() {
        "true" => NonConstantValue::Boolean(BooleanValue(Boolean::True)).wrap_ok(),
        "false" => NonConstantValue::Boolean(BooleanValue(Boolean::False)).wrap_ok(),
        "null" => NonConstantValue::Null(NullValue).wrap_ok(),
        _ => AstError::expected(
            Expectation::Value,
            Found::Token(NonBracketTokenKind::Identifier),
        )
        .with_span(span.location)
        .wrap_err(),
    }
```

`field E.f($a: T = v)` holds a `VariableDeclarationList` of `VariableDeclaration { name, type_, default_value }` (`crates/isograph_parser/src/variables.rs`). The parser accepts a variable inside a default. A directive holds the same `ArgumentList` that a selection holds (`crates/isograph_parser/src/directives.rs`), and `directive_set` in `crates/isograph_compiler/src/directive_set.rs` deserializes it by name. The semantic tokens are `Argument` for an argument's name and `Variable` for `$` and for the variable's name. `IsographResolutionNode` has a node for each of `ArgumentList`, `Argument`, `ArgumentNameWrapper`, `VariableUse`, `VariableDeclaration` and `VariableNameWrapper`, and no LSP handler does anything specific with one of them (`crates/isograph_lsp/src/completion.rs` lists them as positions without completions).

Validation (`crates/isograph_compiler/src/validation.rs`) matches arguments to argument definitions by name. It reports `UnknownFieldArgument`, `MissingFieldArgument` for each definition without a default that the selection does not pass, `UndefinedVariable`, `VariableTypeMismatch` and `NullForNonNull`. It checks no string, integer, boolean or object literal against a type. It does not report two argument definitions with one name. It reports two selections with one alias in one selection set.

```rust
// from crates/isograph_compiler/src/validation.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("A field with name or alias `{0}` has already been defined")]
pub struct DuplicateResponseName(pub SelectionName);
```

The planner rejects a field that declares variables and a selection that passes arguments (`declared_field_without_variables` and `insert_selection_set` in `crates/isograph_compiler/src/execution_plan.rs`). The steps of one record's plan are keyed by `SelectableKey` alone. A reader's selection holds the names of its arguments and no values.

```rust
// from crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelection {
    /// The reader reads the value under this name, which is the selection's
    /// alias or else its name.
    pub alias: SelectionName,
    pub name: SelectableName,
    pub arguments: Vec<ArgumentName>,
    pub selection_set: Option<ReaderSelectionSet>,
}
```

The printer writes `args: []` on every step and `readonly parameters: Record<PropertyKey, never>;` in every `param_type.ts`. The text that is hashed into a record plan's file name holds the names of the arguments (`push_selection_set_text` in `crates/typescript_artifacts/src/names.rs`). The generated entrypoint takes the record and passes an empty variables object.

```ts
// from demos/construction/src/__isograph/Query/fields/HomePage/entrypoint.ts
export default (record: typeof Query__entity) =>
  executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<
    Query__HomePage__output_type
  >;
```

The runtime already substitutes. A step's `args` are pairs of a name and a value. `substitute` builds an object keyed by argument name from them and from the one `variables` object that `executeEntrypoint` receives and `runPlan` passes down to every record plan. The field's function receives that object as `parameters`.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
type FieldInput = {
  readonly data: { readonly [alias: SelectionName]: unknown } | null;
  readonly parameters: FieldParameters;
  readonly self: unknown;
};
```

## What the user writes under the held options

```tsx
// from demos/construction/src/HomePage.tsx, an example; the demo is not changed by this doc
export const Int = iso(`entity Int`)<number>();

export const Avatar = iso(`
  field User.Avatar(size: Int!) {
    name
  }
`)(({ data }, size) => avatar(data.name, size));

export const HomePage = iso(`
  field Query.HomePage(friendSize: Int! = 32) {
    user {
      large: Avatar(48)
      small: Avatar(32)
      friends {
        Avatar(friendSize)
      }
    }
  }
`)(({ data }) => page(data));

const loadHomePage = iso(`entrypoint Query.HomePage`);
loadHomePage(null);
loadHomePage(null, 64);
```

`data.user.large` and `data.user.small` are two values of `User.Avatar` on one record, and their steps call `Avatar`'s function with 48 and with 32. The first call of `loadHomePage` gives `Avatar` under `friends` the size 32, and the second gives it 64. The compiler would write the following, among the other files.

```ts
// generated by crates/typescript_artifacts/src/param_type.rs: src/__isograph/User/fields/Avatar/param_type.ts, the type without its imports
export type User__Avatar__param = {
  readonly data: {
    readonly name: ReturnType<typeof User__name__constructed_field.noSelectionSet>;
  };
  readonly self: typeof User__entity;
};
```

```ts
// generated by crates/typescript_artifacts/src/parameters_type.rs, the module that execution-plan-arguments.md plans: src/__isograph/User/fields/Avatar/parameters_type.ts
import type { Int as Int__entity } from '../../../../HomePage';

export type User__Avatar__parameters = readonly [size: typeof Int__entity];
```

```ts
// generated by crates/typescript_artifacts/src/iso.rs: the overload of `iso` for User.Avatar
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field User.Avatar', T>,
): IdentityWithInput<User__Avatar__param, User__Avatar__parameters>;
```

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs: the `args` of the three steps of User.Avatar
args: [{ kind: 'Literal', value: 48 }],
args: [{ kind: 'Literal', value: 32 }],
args: [{ kind: 'Variable', index: 0 }],
```

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs: src/__isograph/Query/fields/HomePage/entrypoint.ts, the default export
export default (record: typeof Query__entity, friendSize: typeof Int__entity = 32) =>
  executeEntrypoint(executionPlan(), [friendSize], record) as ItemCleanupPair<Query__HomePage__output_type>;
```

The TypeScript shapes of this section and of section 4 were compiled with `tsc --strict` 5.9.3 outside the repository. That includes a function that takes fewer parameters than its field declares, and a step that stores its field as `(input: never, ...parameters: never) => unknown`.

## 1. What a field declares

Upstream declares `($name: Type = default)`. The `$` is required and the list is ordered (`../isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:732-765`, the `$` at `:738`). The order has no meaning to a selection, because a selection passes names. i2 parses the same form today.

A field's declaration is already an ordered list of names with types, as a function signature is. Under positional arguments the order becomes data. The list itself needs no change. The question is the `$`.

- Option (a) keeps `$` on argument definitions and on variables, as `field User.Avatar($size: Int!)` and `Avatar($size)`. It changes nothing in the parser's declarations, tokens or messages.
- Option (b) removes `$` from both, as `field User.Avatar(size: Int!)` and `Avatar(size)`. `parse_variable_declaration` requires an identifier where it requires `$` and an identifier today. In value position an identifier that is not `true`, `false` or `null` is a variable where it is an error today. `Dollar` has no reader left in `IsographLangTokenKind` and `NonBracketTokenKind`, so it is deleted and `$` becomes an error token. The semantic token `Variable` covers the name only, and the parser chooses between `BooleanOrNull` and `Variable` from the identifier's text. The messages of `MissingFieldArgument`, `UnknownFieldArgument`, `UndefinedVariable`, `VariableTypeMismatch` and `Expectation::VariableDeclaration` lose their `$`. The Babel and swc transforms do not read the list (section 6). The generated `iso.ts` matches a literal by the prefix `field User.Avatar`, which is unchanged.
- Option (c) removes `$` from definitions and keeps it on variables. A reader of `Avatar($size)` then looks for a `$size` that no declaration writes. This doc does not consider it further.

Option (b) breaks every literal that has a `$`. No demo has one, and the fixtures of the parser's and the compiler's tests do. Under (b) an argument definition named `true`, `false` or `null` can never be passed on as a variable, so validation reports such a definition. i2 has no enum literal and plans none, so a bare name in value position has no other reading.

Under every option, two argument definitions of one field with the same name need a validation error, which does not exist today. A default stays a constant, as upstream requires at parse time (`parse_iso_literal.rs:767-792`). i2's parser accepts a variable in a default and validation does not report it; that gap is the one [execution-plan-arguments.md](execution-plan-arguments.md) lists, and it is unchanged here.

This doc holds (b). The one function of `$` in GraphQL is to tell a variable from an enum value. i2 has no enum literal and plans none, `mental-model.md` already says "The `$` is syntax", and without it the declaration reads as the signature that the owner describes. The cost is the three reserved names.

## 2. What a selection passes

Upstream passes `name: value` pairs and nothing else (`parse_argument`, `parse_iso_literal.rs:576-591`). The values are a variable, a string, an integer, a boolean, `null` and an object (`:593-688`). i2 parses the same pairs, with a list literal in addition.

- Option (a) makes a selection's arguments a list of values, matched to the argument definitions by position: `Avatar(48)`, `Avatar(size)`, `page(10, cursor)`. Names are not written. An object literal is already a value, so a field that wants named, unordered inputs declares one argument definition and its selections pass one object: `users({ first: 10, after: cursor })`. This needs no grammar of its own.
- Option (b) is (a) plus named arguments after the positional ones, as Python has them: `Avatar(48, shape: "round")`.
- Option (c) keeps names only, as today.

The grammar change of (a) is exactly this.

```text
// from crates/isograph_parser/src/arguments.rs, the grammar that this file implements, before and after
before:  arguments := "(" [ argument { separator argument } ] ")"
         argument  := identifier ":" value
         value     := "$" identifier | string | integer | "true" | "false" | "null" | object | list
after:   arguments := "(" [ value { separator value } ] ")"
         value     := identifier | string | integer | object | list
         object    := "{" [ identifier ":" value { separator identifier ":" value } ] "}"     (unchanged)
```

A separator is a comma or a line break, as today. In the `after` grammar the identifiers `true`, `false` and `null` are the boolean and null literals and every other identifier is a variable (section 1). With `$` kept, `value` keeps `"$" identifier` and only the `argument` rule goes.

A bare name in argument position is ambiguous with no existing literal other than those three words. Today's parser reports every other identifier in value position as an error that expects a value. An object key is an identifier too, but it stands before a colon inside braces, and a variable never does. Braces inside the parentheses are an object literal and braces after them are the selection set, so `users({ first: 10 }) { name }` has one reading. Under (b) one token of lookahead, the colon, tells `shape: "round"` from `shape`. `Avatar()` passes no argument and is the same selection as `Avatar`, as today.

Under (a) the parser gives `Selection.arguments` a list of values, of the shape that `ListLiteral` has for brackets. A directive's `arguments` holds the same list of values (see "Directives" below). `Argument` and `ArgumentNameWrapper`, their resolve nodes and the semantic token `Argument` then have no reader, and they are deleted.

Validation under (a) pairs arguments with definitions by position. `UnknownFieldArgument` goes, and a new error reports a selection that passes more arguments than the field declares ("`User.Avatar` declares 1 argument, and this selection passes 2."). `MissingFieldArgument` stays for each definition that has no default and that the selection does not reach. `UndefinedVariable`, `VariableTypeMismatch` and `NullForNonNull` are unchanged. Nothing can pass one definition twice, so that error of [execution-plan-arguments.md](execution-plan-arguments.md) has no case.

`ReaderSelection.arguments` holds the values in position where it holds names today, and the planner, the printer and the runtime follow sections 4, 5 and 7.

Option (a) costs the name at the call site. `Connection(10, null, "abc")` does not say what `null` is. A wrong name is an error today, and a wrong position is an error only when the types differ and are checked. Validation checks the type of a variable and of `null`, and of no other literal, so `Card("48", 32)` against `(size: Int!, label: String!)` passes validation. Literal types are open question 7 of [execution-plan-arguments.md](execution-plan-arguments.md). A check of literal types is a separate change. No change in this doc depends on it, and it depends on none of them. Inside an object literal nothing is checked at all, so the named form of (a) has no unknown-key and no missing-key error until literals have types.

Option (b) keeps both forms, keeps `Argument` in a selection, and adds the errors "a positional argument follows a named one" and "this selection passes `size` twice". Option (c) is not the owner's direction.

This doc holds (a). A function in TypeScript has positional parameters and takes an object for named ones, and one form of call gives one form of step key. A directive's arguments are positional in the same way. This is open question 1.

### Directives

Upstream's directive arguments are named, and serde reads them by name. `@loadable(lazyLoadArtifact: true)` fills `LoadableDirectiveParameters { lazy_load_artifact }` (`../isograph/crates/isograph_lang_types/src/selection_directive_set.rs:39-44`, and the map of name to value at `../isograph/crates/isograph_lang_types/src/isograph_directives.rs:45`). This doc deviates. A directive's arguments are values in position, as a selection's are, so the language has one form of argument list.

In i2 the one directive that validation accepts is `@disposable`, and it takes no argument. No literal outside the tests changes.

- The parser gives `IsographFieldDirective.arguments` the same list of values that a selection holds.
- `DirectiveDeserializer::deserialize_any` in `crates/isograph_compiler/src/directive_set.rs` gives serde a sequence, through `serde::de::value::SeqDeserializer`, where it gives serde a map of name to value today. serde's derived `Deserialize` for a struct with named fields accepts a sequence and fills the fields in the order of their declaration.
- The order of the fields of a directive's parameters struct becomes the directive's interface, and `rename_all = "camelCase"` on a parameters struct has no reader. The directive set structs keep it, because the directives on one declaration stay a map from directive name to arguments.
- A trailing field with `#[serde(default)]` is an argument that a literal can omit, which is the rule of section 3.
- `SeqDeserializer::deserialize_any` reports the elements that the visitor did not take, so one argument too many is an error, as an unknown name is today under `deny_unknown_fields`. `@disposable(1)` is rejected as `@disposable(x: 1)` is today.
- serde's messages for a sequence count the arguments. They do not name the parameter that is missing or that is one too many. This is open question 8.
- `ValueDeserializer` rejects a variable, an object and a list, and that does not change. A directive with named options takes one object argument, as a selection does under (a), and `ValueDeserializer` then has to give serde a map for an object. No directive in i2 takes an argument, so nothing reads that, and this doc does not add it. Upstream's `@loadable(lazyLoadArtifact: true)` is `@loadable(true)` or `@loadable({ lazyLoadArtifact: true })` under this rule, and the change that adds such a directive chooses.

## 3. Optional arguments and defaults

Upstream lets a selection omit any argument whose definition has a default or a nullable type (`../isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:380-381`). An omitted argument is the default, else `Null` (`../isograph/crates/isograph_schema/src/variable_context.rs:54-61`). Omitting any one is possible because arguments have names. i2's validation requires every definition without a default, nullable or not (`missing_field_arguments`).

- Option (a) is TypeScript's rule for trailing parameters. A selection passes the first `n` arguments. Each definition after those must have a default, and the omitted argument is that default. The compiler writes it into the step as a constant, so `Avatar` and `Avatar(48)` are one step when the default is 48 (decision 5 of [execution-plan-arguments.md](execution-plan-arguments.md)). A nullable definition without a default cannot be omitted; `(size: Int = null)` says so in the declaration. A definition without a default after one with a default is a new validation error on the declaration, because no selection could ever use that default.
- Option (b) is (a) with upstream's addition that a nullable definition without a default can be omitted and is then `null`.
- Option (c) allows a hole, `Card(, "x")`, or a word that stands for the default in any position. The chunker reports a comma without an item today (`CommaWithoutItem`), and a word needs a new literal.
- Option (d) has no omission. Every selection passes every argument, and `= value` remains only for the entrypoint (section 6).

Under (a) and (b) an omitted argument is never `undefined` in the field's function. The function receives a value at every declared position. Under (b) a definition has two ways to be omittable, and `(a: Int, b: Int)` accepts zero, one or two arguments.

This doc holds (a). It has one rule, which is that an omitted argument is the declared default, and that is the rule i2's validation already has. This doc deviates from upstream's nullable rule for that reason. This is open question 3.

## 4. What the field's function receives

Upstream's function receives one object, `{ data, parameters, startUpdate }` (`../isograph/libs/isograph-react/src/core/reader.ts:53-55`). `parameters` is keyed by name and typed by the generated `<E>__<f>__parameters` (`../isograph/crates/artifact_content/src/eager_reader_artifact.rs:167-191` and `:572-589`). A component's function has a second TypeScript parameter, which holds the props that the component is rendered with (`reader.ts:46-49`). i2's function receives `{ data, parameters, self }`.

- Option (a) keeps `parameters` as an object that the runtime builds from the declared names: `({ data, parameters }) => avatar(data.name, parameters.size)`. The generated type is `{ readonly size: typeof Int__entity }`. A step's `args` stay pairs of a name and a value, and `substitute` is unchanged. Position exists in iso literals only. Reordering the definitions of a field changes every selection of it and leaves its function unchanged.
- Option (b) makes `parameters` a tuple typed from the declaration: `({ data, parameters: [size] }) => avatar(data.name, size)`. The generated type is `readonly [size: typeof Int__entity]`. A step's `args` are values without names, `substitute` returns an array, and the brand `ArgumentName` has no reader left in the runtime.
- Option (c) passes the arguments as the function's own parameters after the object: `({ data }, size) => avatar(data.name, size)`. The tuple type of (b) is generated under the name `<E>__<f>__parameters`. `param_type.ts` has no `parameters` property. `IdentityWithInput`, `DisposableIdentityWithInput`, `IdentityWithInputTo` and `DisposableIdentityWithInputTo` in `libs/isograph-runtime/src/isoTypes.ts` gain a second type parameter with the default `readonly []`, and the field becomes `(input: TInput, ...parameters: TParameters) => TValue`. The generated overload names the tuple type only for a field that declares arguments, so the overloads of every other field are unchanged. `FieldInput` loses `parameters`, the four step types store `(input: never, ...parameters: never) => ...`, and `runPlan` calls `step.field(input, ...substitute(step.args, variables))`.

Option (c) is the closest to "regular functions". The declared signature `Avatar(size: Int!)` is the parameter list of the function after its first parameter, and the function names its parameters itself. A function that reads no argument writes none. Option (b) is one property type away from today and keeps one object. Option (a) keeps names in the plan and gives the declared order no counterpart in the function.

Under (c), `context` and `item`, which [runtime/parameters.md](runtime/parameters.md) plans as properties of the object, stay properties of the object. The Babel and swc transforms replace `iso(...)(fn)` with `fn` and are not affected. Every generated `param_type.ts` changes by the removed line, and no function in `demos/construction` reads `parameters`.

This doc holds (c). This is open question 2.

## 5. The identity of a step, and aliases

Upstream keys a merged selection by the field's name and its arguments after substitution, in written order (`NameAndArguments`, `../isograph/crates/isograph_schema/src/isograph_schema.rs:29-33`). At run time the key of a field in a store record is the name followed by each argument's name and value (`getParentRecordKey`, `../isograph/libs/isograph-react/src/core/cache.ts:454-479`), with the keys of an object value sorted (`:512-521`). Upstream reports two selections with one name or alias in one selection set (`../isograph/crates/isograph_schema/src/validate_selection_sets.rs:76-87`).

The owner's two namespaces already have their places in i2.

- In a reader's selection set the namespace is the alias, or the name when there is no alias. `Avatar(48)` and `Avatar(32)` in one selection set have the same key, `Avatar`. The error is today's `DuplicateResponseName`, "A field with name or alias `Avatar` has already been defined", at the second selection. The user writes `large: Avatar(48)` and `small: Avatar(32)`. `Avatar(48)` written twice is the same error. Nothing changes here.
- In the plan of one record the namespace is the field and its arguments. Today the walk's map and `ValuePositions` are keyed by `SelectableKey`. The key becomes the field and one value per argument definition, in declared position, with omitted arguments filled by their defaults and every variable replaced as section 7 holds. `Avatar(48)` in one reader, `x: Avatar(48)` in another and `Avatar` with the default 48 are one step. `Avatar(32)` is another step of the same field.

"Some sort of serialized arguments" is two things.

- The step key is the pair of the `SelectableKey` and the list of values. The planner compares it structurally and serializes nothing. The key derives `Ord`, so that `ValuePositions` keeps a `BTreeMap`. The entries of an object value are sorted by key in it, so `{ a: 1, b: 2 }` and `{ b: 2, a: 1 }` are one step, as upstream's store key has it. Two entries with one key in an object literal need a validation error. This is open question 7.
- The text that is hashed into a record plan's file name writes the values where it writes argument names today. After the selection's name it writes `(`, the values separated by one space, and `)`, when the field declares at least one argument. An integer is its decimal digits. A string is a JSON string literal. `true`, `false` and `null` are those words. A variable is `$` and its position in the entrypoint's field (section 7). An object is `{key:value key:value}` with its keys sorted, and a list is `[value value]`. The example's `user` selection set is `{friends{Avatar($0)} large:Avatar(48) small:Avatar(32)}`. Two different keys have different texts, because a string is quoted and escaped and `$` occurs nowhere else.

The selection sets in a `RecordPlanKey` are then the readers' selection sets with their arguments composed (section 7), as [execution-plan-arguments.md](execution-plan-arguments.md) plans with `ReaderSelectionSet<PlanArguments>`. `ReaderSelection` keeps its derived order, so a selection set is still sorted by alias first. The order of an argument list is the declared order. That order carries meaning, so the rule against source order does not apply to it.

## 6. The entrypoint

Upstream passes an entrypoint's variables as one object, typed by the field's `parameters` (`variables: ExtractParameters<TReadFromStore>`, `../isograph/libs/isograph-react/src/react/useLazyReference.ts:31`). [execution-plan-arguments.md](execution-plan-arguments.md) holds the same object as a second parameter (its decision 8).

- Option (a) makes the field's argument definitions the parameters of the generated function after `record`, with each default as the TypeScript default of its parameter: `loadHomePage(null, 64)`. The function passes its parameters to `executeEntrypoint` as an array. The printer writes a default as an expression in `entrypoint.ts`. The type `<E>__<f>__variables` is not generated.
- Option (b) keeps one object, `loadHomePage(null, { friendSize: 64 })`. The generated function destructures it with the defaults and builds the same array. A caller writes `{}` when every argument has a default. Names reach the application's code, and position reaches only iso literals.

The `entrypoint E.f` literal has no argument list under either option. Neither transform is affected. Each one finds the keyword, the entity and the field with a regular expression that stops at `(`, replaces the `iso` call of an entrypoint with an import of `entrypoint.ts`, and leaves a call of the result in place.

```js
// from libs/isograph-babel-plugin/compileTag.js
const parentObjectEntityNameAndSelectableNameRegex = new RegExp(
  '\\s*(entrypoint|field|pointer)\\s*([^\\.\\s]+)\\.([^\\s\\(]+)',
  'm',
);
```

`crates/swc_isograph_plugin/src/lib.rs` has the same expression in `OPERATION_REGEX`.

This doc holds (a). An entrypoint is the field called on a record, so it has the field's signature after `record`, as the field's function has it after its object under 4(c). An entrypoint on a field without arguments takes `record` only, as today. [runtime/parameters.md](runtime/parameters.md) P5 plans a `context` parameter after the variables object. Under (a) it would stand between `record` and the arguments, because optional parameters are last. This is open question 4.

## 7. Variables, and where arguments are composed

Upstream composes in two places. For the merged selection set the compiler builds a field's variables from the arguments that the selection passes and replaces each variable with the parent's value (`variable_context.rs:19-85` and `:143-184`). For readers the runtime maps arguments over the current variables at each field (`generateChildVariableMap`, `../isograph/libs/isograph-react/src/core/read.ts:464-487`).

- Option (a) composes in the compiler. The entrypoint's field has its argument definitions in order. When the walk enters a field through a selection, each variable in the selection's arguments is replaced by the value that the enclosing field's step has at that variable's position. Every variable left in any plan is then a position in the entrypoint's field, and the plan holds `{ kind: 'Variable', index: 0 }`. The runtime keeps one `variables` value for a whole execution, as today, and it is the array of the entrypoint's arguments. `VariableName` has no reader left in the runtime.
- Option (b) composes in the runtime. A variable in a step is a position in the arguments of the field in whose literal the selection is written. One record's plan holds steps from the selection sets of several readers, and a field's own selection set runs in the plan of the field's record, so `runPlan` needs one array of arguments per reader, and a `ConstructField` step has to pass one per entry of `selectionSets`. Two steps whose arguments are variables of different readers cannot be one step, because their equality is known only at run time. A field that fetches would then send two requests where (a) sends one.
- Under (a) the variable could instead keep the entrypoint's name for it, `{ kind: 'Variable', name: 'friendSize' }`. A record plan would then differ between two entrypoints that pass their first argument down under different names, and renaming an argument would change generated files.

Under (a) with a position, a record plan file is shared by every entrypoint in which the composed arguments are equal, which includes every plan without variables. Under section 3 and 6(a) the array has a value at every position, so a `Variable` has no default and no absent case.

Option (a) has one new cost. A field can select itself through a field with `to` ([../past/recursive-record-plans.md](../past/recursive-record-plans.md)), and each step holds the key of the record plan below it. A field that reaches itself with an argument that wraps its own variable, `field Node.Tree(path: Path!) { children { Tree({ parent: path }) } }`, composes to a new step key at every level, so the worklist of `record_plan_keys` would never run out of new keys. Constants and bare variables cannot grow this way; only an object or list literal that contains a variable can. This is open question 5.

This doc holds (a) with positions. That restates decision 1 of [execution-plan-arguments.md](execution-plan-arguments.md) for positional arguments. `runPlan` already has one `variables` value per execution, and steps with equal arguments merge only if the arguments are composed before the plan is written.

## 8. A lower layer that provides fields from a GraphQL schema

Upstream has one list of argument definitions for a field of the schema and for a client field (`arguments: Vec<VariableDeclaration>`, `../isograph/crates/isograph_schema/src/new_data_model/data_model_items.rs:87`), and both are selected with named arguments. A GraphQL field's arguments are named, unordered and mostly nullable.

`mental-model.md` ("Where entities and selectables come from") says that a plugin provides the selectables of a GraphQL schema and the functions that construct them, and lists as not designed the trait of a source and the form of the information that a provided selectable carries. No plugin exists. The core would know a provided selectable by its argument definitions only, so the question is which definitions a GraphQL plugin provides.

- Under 2(a) the plugin can provide one definition per GraphQL argument in the schema's order, each nullable one with the default `null`: `users(10, null, "abc")`. The order of arguments in a schema, which GraphQL lets a server change freely, becomes part of every selection.
- Under 2(a) the plugin can instead provide one definition whose value is an object: `users({ first: 10, after: cursor })`. This has GraphQL's names, no order and optional entries, and the core holds no GraphQL knowledge. The field's function receives the object and writes the request. The core checks nothing inside the object until literals have types (section 2), where upstream checks every GraphQL argument's name and type.
- Under 2(b) the selection is `users(first: 10, after: cursor)` and the core checks names as it does today. The named form then exists in the core for the sake of provided fields.

A GraphQL enum value has no literal in i2. i2 plans no enum literal, so it is a string, which the plugin's function writes without quotes.

This doc holds the object form under 2(a), because it is the only form that needs nothing from the core. This cannot be answered completely yet. It depends on the plugin interface, and on a rule that gives an object literal a type. This is open question 6.

## 9. What this does to the two earlier docs

The decisions of [execution-plan-arguments.md](execution-plan-arguments.md) change as follows.

- Decisions 1 (the compiler composes), 2 (variables reach a field only through arguments), 3 (a step is its field and its arguments), 5 (an omitted argument is the default, as a constant) and 9 (literal values) survive. Decision 5 applies to trailing positions only.
- Decision 4 (the order of a step's arguments) disappears as a question, because position is the data. Its content, one value per definition with defaults filled, is the step key of section 5.
- Decision 6 (a `Variable` carries a default for the absent case, and the outermost default wins) disappears. No variable is absent. `defaultValue` and the runtime's `ConstantValue` are not added. The Rust `ConstantValue` stays for defaults.
- Decision 7 (the parameters type) is replaced by the tuple of section 4. The file and the type's name survive. The three rules for optional properties disappear, because every position has a value.
- Decision 8 (the entrypoint's `variables` object and its type) is replaced by section 6.
- Its types change shape. `Argument<TVariable>` is not used for a selection. `SelectionArguments` and `PlanArguments` are lists of values. `PlanVariable` is a position. `plan_arguments` matches by position and has no "passes `a` more than once" error, and its unknown-argument error becomes the too-many-arguments error.
- Its code is written against `ReaderSelectionSet(Vec<_>)` and `<E>/<f>/` paths, and it has no record plan files. It needs a rewrite against `RecordPlanKey`, `nested_record_plan`, `record_plan_keys` and `text_for_hash` before it is implemented.

Its open questions change as follows.

- Questions 1 (where arguments are composed) and 4 (one generic `ReaderSelectionSet`) survive as held. Question 5 survives for the Rust type. Questions 9, 10 and 11 survive.
- Questions 2 (an absent variable) and 3 (the order of arguments) disappear.
- Question 6 loses its case (b), one argument passed twice. Its case (a), a variable inside an object literal that validation does not check, matters more, because an object is how named inputs are passed.
- Question 7 (literal types) survives and matters more (section 2).
- Question 8 (an omitted nullable variable without a default) changes shape. It is now whether a trailing nullable definition without a default can be omitted, and section 3 holds that it cannot.

The decisions of [runtime/parameters.md](runtime/parameters.md) change as follows.

- D1 survives, written as `Avatar(48)` and `Avatar(32)`. D2 survives. The compiler composes along each path into the entrypoint's positions, and the runtime substitutes the entrypoint's values. D3 survives. Under 4(c) the runtime passes the arguments, as it passes `data` and `self`.
- P1, P2, P3 and P13 survive. P13's list of checks changes as section 2 says.
- P4 (a default written into each `Variable`) disappears with decision 6.
- P5 to P10 (the context) are untouched, except that the entrypoint's signature in P5 has to place `context` (section 6).
- P11 (`item.variables` keyed by name) and P12 (under `@loadable`, omitted arguments become variables that `load` receives) change shape. An item plan's variables become a list by position. Under positions only trailing arguments can be left to `load`, which becomes `load(64)`, and the type of the remaining arguments is the rest of the tuple.

## 10. Upstream, in one place

Upstream has no positional arguments. Each section above opens with upstream's behavior and its `path:line`. The held options relate to upstream as follows.

- Section 1 deviates. Upstream requires `$` (`parse_iso_literal.rs:738` and `:599`).
- Section 2 deviates. Upstream's arguments are named (`parse_iso_literal.rs:576-591`), and upstream reports a missing and an extra argument by name (`validate_use_of_arguments.rs:366-433`). Upstream's directive arguments are named too (`isograph_directives.rs:45`).
- Section 3 deviates for a nullable definition without a default (`validate_use_of_arguments.rs:380-381`) and matches upstream for a default.
- Section 4 deviates. Upstream passes `parameters` by name in the one object (`reader.ts:53-55`). Upstream has a second function parameter for a component's props (`reader.ts:46-49`), which is the closest thing in upstream to 4(c).
- Section 5 matches upstream in both namespaces (`validate_selection_sets.rs:76-87`, `isograph_schema.rs:29-33`) and deviates in the content of the key, which upstream writes with names in written order.
- Section 6 deviates. Upstream takes a variables object (`useLazyReference.ts:31`).
- Section 7 matches upstream's compile-time composition (`variable_context.rs:19-85`) and has no counterpart of upstream's run-time composition (`read.ts:464-487`).
- Section 8 deviates. Upstream's schema fields take named arguments that the compiler checks (`data_model_items.rs:87`).

Upstream also requires that every declared variable is used by a selection (`validate_use_of_arguments.rs:300`). [runtime/parameters.md](runtime/parameters.md) P3 holds that i2 does not, and positions do not change that.

## Properties this changes

The language changes in these ways.

- An argument definition and a variable have no `$`. `$` is not a token.
- A selection's arguments are values in position, and a selection has no named arguments. A directive's arguments are values in position too. A selection and a directive still hold one type of argument list, as `mental-model.md` says they do.
- The order of the fields of a directive's parameters struct is the directive's interface. Today serde matches a directive's arguments to those fields by name.
- An identifier in value position other than `true`, `false` and `null` is a variable. Today it is a parse error.
- The order of a field's argument definitions is part of the field's interface. Reordering them changes the meaning of every selection of the field. Today the order has no effect.
- An argument can be omitted only when no later argument is passed. Today any argument whose definition has a default can be omitted.
- Validation gains five errors. They report more arguments than definitions, a definition without a default after one with a default, two definitions with one name, a definition named `true`, `false` or `null`, and two entries with one key in an object literal. `UnknownFieldArgument` is removed.

The generated files change in these ways.

- `param_type.ts` has no `parameters` property. A field that declares arguments has a `parameters_type.ts` with a tuple type, and its `iso.ts` overload names that type.
- A step's `args` are values without names, and a variable is `{ kind: 'Variable', index }`.
- An entrypoint's function has one parameter per argument definition after `record`.
- The text hashed into a record plan's file name holds argument values. The file name of a record plan is unchanged when its selection sets select no field that declares arguments, which is every record plan that exists today.

The runtime changes in these ways.

- A field's function is called with `(input, ...arguments)`. `FieldInput` has no `parameters`.
- `Args` is a list of values, `Variables` is a list, and `substitute` returns a list. `ArgumentName`, `VariableName` and `FieldParameters` are removed.
- The four `iso` types for fields in `isoTypes.ts` take a second type parameter.

## Open questions

1. Named arguments (section 2). This doc removes them from selections, and an object literal is the named form. The alternative keeps `name: value` after the positional arguments and keeps the core's checks of names.
2. What the function receives (section 4). This doc passes the arguments as the function's own parameters after the object. The alternatives are a tuple in `parameters` and today's object keyed by name.
3. Omission (section 3). This doc allows it for trailing arguments only, and only for a definition with a default, so a nullable definition needs `= null` to be omittable. Upstream lets a nullable definition be omitted.
4. The entrypoint (section 6). This doc gives it positional parameters after `record`. With a variables object the application names the arguments. Under the held option the planned `context` parameter has to stand before the arguments.
5. A recursive field whose argument wraps its own variable in a list or an object (section 7). The options are a planner error for a selection on a cycle whose composed argument contains the variable inside a literal, and run-time composition for such steps only. This doc holds the error and has not designed its exact condition.
6. Fields from a GraphQL schema (section 8). This doc holds one object argument. The answer is incomplete until the plugin interface exists and object literals have types.
7. Object entries in a step key (section 5). This doc sorts them by key, so the order of entries never makes two steps.
8. The text of a directive's argument errors (section 2, "Directives"). This doc holds serde's messages for a sequence, which count the arguments and do not name a parameter. The alternative is a check in `directive_set` before deserialization, which repeats what each parameters struct declares.

## Changes in order

Each item ships on its own. Items 1 to 3 are prefactors, and they do not depend on the answers to sections 4 to 8. A check of a literal's type against the type of its argument definition is not in this list. It ships separately, before or after any item.

1. Validation reports two argument definitions with one name.
2. The parser reads argument definitions and variables without `$`, the messages follow, and validation reports a definition named `true`, `false` or `null`. Arguments keep their names in this step.
3. A selection's arguments are a list of values. A directive's arguments are the same list, and `directive_set` gives serde a sequence. Validation matches by position, with the too-many-arguments error, the trailing-default error on a declaration and the error for two entries with one key in an object literal. `ReaderSelection.arguments` and the hashed text hold values. `mental-model.md` is updated in the same change. The planner still rejects arguments.
4. The runtime calls a field with `(input, ...arguments)`, the `iso` types take the tuple, and `param_type.ts` loses `parameters`. Every step still has `args: []`.
5. The planner keys steps by field and composed arguments, record plan keys hold composed selection sets, the printer writes `args` and `parameters_type.ts`, and the runtime reads a variable by position. This is [execution-plan-arguments.md](execution-plan-arguments.md), rewritten as section 9 says.
6. The entrypoint takes its field's arguments after `record`.
