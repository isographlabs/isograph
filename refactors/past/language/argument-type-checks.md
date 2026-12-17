# Argument type checks

A selection passes one value to each parameter of the field it selects. Three checks compare the values with the parameters, and each runs when artifacts are generated, never in validation:

- The number of arguments. The planner compares it with the number of argument definitions (`ArgumentCountError` in `insert_selection_set`, `crates/isograph_compiler/src/execution_plan.rs`). This doc does not change it.
- A variable. When `composed_selection_set` replaces a variable of a field with the value that the field received, it compares the variable's declared type with the declared type of the position that the variable fills. A mismatch is a `Diagnostic` of the plan.
- A literal. The compiler does not judge a literal, because it does not know which values the backing type of an entity such as `Int` has. The overload of `iso` for a `field` literal asks TypeScript whether each literal argument in its selection set is assignable to the parameters type of the selected field. A mismatch is a TypeScript error at the field's function in the user's file.

Hover, semantic tokens, formatting and validation do not run these checks, so a literal with a wrong argument still has every editor feature.

## Upstream

Upstream checks every argument of every selection during validation, in `isograph/crates/isograph_schema/src/validate_argument_types.rs`. `value_satisfies_type` (`:143`) compares a variable's type with `variable_type_satisfies_argument_type` (`:54`) and reports "Mismatched type. Received ${name}, with type {type}, expected {expected}" (`:162`). It checks a scalar literal against the entity by name (`Int`, `Float`, `ID`, `String`, `Boolean`).

This doc deviates in two ways, for two stated reasons:

- The checks run when a plan or `iso.ts` is generated, because the owner decided that a selection's arguments are checked during artifact generation.
- A literal is checked by TypeScript against the backing type of the parameter's entity, because the framework does not know what `Int` means (AGENTS.md, Invariants: the framework is dumb).

The comparison of a variable's type with a position's type is upstream's relation restricted to the types that `VariableType` represents: equal entity names, equal list nesting, and a nullable value does not fill a non-null position.

## What the user sees

A variable whose declared type does not fit:

```text
// from a project's source file
field Query.leaf(c: Int!)
field Query.Outer(a: Int) { leaf(a) }
field Query.Page { Outer(7) }
entrypoint Query.Page
```

```text
// from crates/isograph_compiler/src/execution_plan.rs, the error of the plan of Query.Page
`Query.Outer` passes the variable `a`, of type `Int`, to `Query.leaf` at a position of type `Int!`.
```

The error has no location. `isograph compile` reports it with the other errors of artifact generation. Showing it on the selection `leaf(a)` needs a plan error to carry a span.

A literal that the backing type does not accept:

```tsx
// from demos/construction/src/application/pages/MountRushmorePage.tsx, with president("x") in place of president(1)
export const MountRushmorePage = iso(`
  field Query.MountRushmorePage {
    washington: president("x") {
      number
      Card
    }
    jefferson: president(3) {
      number
      Card
    }
    roosevelt: president(26) {
      number
      Card
    }
    lincoln: president(16) {
      number
      Card
    }
  }
`)(({ data }) => {
```

```text
// from the output of pnpm --filter construction-demo typecheck
src/application/pages/MountRushmorePage.tsx(34,4): error TS2345: Argument of type '({ data }: Query__MountRushmorePage__param) => ({ selected, onSelect, }: PageProps) => Element' is not assignable to parameter of type '((input: Query__MountRushmorePage__param) => unknown) & { readonly "president(\"x\"): \"x\" does not fit number": never; }'.
  Type '({ data }: Query__MountRushmorePage__param) => ({ selected, onSelect, }: PageProps) => Element' is not assignable to type '{ readonly "president(\"x\"): \"x\" does not fit number": never; }'.
```

- The first error is at the field's function in the file of the literal, and it carries one message for each argument that does not fit: `<selection>: <argument> does not fit <parameter>`. `<selection>` is the selected field's name with its arguments as the literal writes them.
- The field's function is still contextually typed, so `data` and the parameters have their types inside it.
- The type of the `iso` call is `never` while the error stands. A file that reads the value of that call, such as a component that renders the field, has a second error. TypeScript gives a failed call with an unannotated arrow function `unknown` type arguments, so no form of the overload keeps the field's type through the error. No file reads the value of `MountRushmorePage`'s `iso` call, because `App.tsx` constructs it through its entrypoint, so the error above is the only one.

## The variable check

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before this change
#[memo]
pub fn composed_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
    arguments: Vec<ArgumentValue<PlanVariable>>,
) -> DiagnosticResult<Option<ReaderSelectionSet<PlanVariable>>> {
    let definitions = field_argument_definitions(db, client, entity, selectable).clone_err()?;
    let values = definitions
        .iter()
        .map(|definition| definition.name)
        .zip(arguments.iter())
        .collect::<BTreeMap<_, _>>();
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()?
        .as_ref()
        .map(|selection_set| compose_selection_set(selection_set, values.reference()))
        .transpose()
        .map_err(|UndeclaredVariable(variable)| {
            let field = SelectableKey { entity, selectable };
            Diagnostic::new(
                format!("`{field}` uses the variable `{variable}`, which it does not declare."),
                None,
            )
        })
}

struct UndeclaredVariable(VariableName);

type ArgumentsByName<'a> = BTreeMap<VariableName, &'a ArgumentValue<PlanVariable>>;
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after this change
/// Returns the declaration selection set of `field entity.selectable` with
/// every variable, at any depth, replaced by the item of `arguments` at the
/// position of the variable's definition. `Err` when the declared type of a
/// variable does not fit the position that the variable fills in a
/// selection that the planner plans.
#[memo]
pub fn composed_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
    arguments: Vec<ArgumentValue<PlanVariable>>,
) -> DiagnosticResult<Option<ReaderSelectionSet<PlanVariable>>> {
    let field = SelectableKey { entity, selectable };
    let definitions = field_argument_definitions(db, client, entity, selectable).clone_err()?;
    let composition = Composition {
        db,
        client,
        field,
        received: definitions
            .iter()
            .zip(arguments.iter())
            .map(|(definition, value)| {
                (
                    definition.name,
                    Received {
                        type_: definition.type_.reference(),
                        value,
                    },
                )
            })
            .collect(),
    };
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()?
        .as_ref()
        .map(|selection_set| {
            compose_selection_set(
                composition.reference(),
                VariableCheck::On(entity),
                selection_set,
            )
        })
        .transpose()
        .map_err(|error| match error {
            ComposeError::UndeclaredVariable(variable) => Diagnostic::new(
                format!("`{field}` uses the variable `{variable}`, which it does not declare."),
                None,
            ),
            ComposeError::VariableTypeMismatch(mismatch) => {
                Diagnostic::new(mismatch.to_string(), None)
            }
            ComposeError::Lookup(diagnostic) => diagnostic,
        })
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` passes the variable `{variable}`, of type `{}`, to `{selected}` at a position of type `{}`.",
    print_variable_type(.variable_type),
    print_variable_type(.expected)
)]
struct VariableTypeMismatch {
    field: SelectableKey,
    variable: VariableName,
    variable_type: VariableType,
    selected: SelectableKey,
    expected: VariableType,
}

enum ComposeError {
    UndeclaredVariable(VariableName),
    VariableTypeMismatch(Box<VariableTypeMismatch>),
    /// The declaration of a selected field did not derive.
    Lookup(Diagnostic),
}

/// The field whose declaration selection set is composed, and the value and
/// declared type of each of its variables.
struct Composition<'a, TProfile: CompilationProfile> {
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    received: BTreeMap<VariableName, Received<'a>>,
}

struct Received<'a> {
    type_: &'a VariableType,
    value: &'a ArgumentValue<PlanVariable>,
}

/// Whether the variables that the selections of a selection set pass are
/// compared with the types of the positions that they fill.
#[derive(Clone, Copy)]
enum VariableCheck {
    /// The selection set is on this entity.
    On(EntityName),
    /// The selection set passes no variable, or it is under a field without
    /// `to` and the planner reads none of its selections.
    Skipped,
}

/// A field that a selection passes a variable to, and its argument
/// definitions.
#[derive(Clone, Copy)]
struct Callee<'a> {
    selected: SelectableKey,
    definitions: &'a [ArgumentDefinition],
}

/// The type of the position that a value fills in the arguments of a
/// selection of `selected`.
#[derive(Clone, Copy)]
struct Expected<'a> {
    selected: SelectableKey,
    type_: &'a VariableType,
}
```

- `UndeclaredVariable` and `ArgumentsByName` are replaced by `ComposeError::UndeclaredVariable` and `Composition::received`. The text of the undeclared-variable error is unchanged.
- `compose_selection_set(composition, check, selection_set)` maps each selection with `compose_selection` and keeps the map by alias, as before.
- `compose_selection(composition, check, selection) -> Result<ReaderSelection<PlanVariable>, ComposeError>`. With `VariableCheck::On(entity)`, it reads `field_argument_definitions` of the selected field only when an argument holds a variable (`first_variable`), and it reads `declared_field` of the selected field only when the nested selection set holds a variable (`selection_set_first_variable`). A target `To(e)` checks the nested set with `On(e)`, and `Opaque` with `Skipped`. A lookup that fails is `ComposeError::Lookup`; the planner would fail with the same `Diagnostic` when it plans that selection.
- `Callee::expected(position) -> Option<Expected>` is `None` when the field declares no argument at `position`. The argument count error stays the planner's.
- `compose_value(composition, value, expected: Option<Expected>) -> Result<ArgumentValue<PlanVariable>, ComposeError>`. A variable with an `expected` type that `variable_type_satisfies` rejects is `ComposeError::VariableTypeMismatch`. An item of a list literal is compared with the item type of a list position, and nothing inside an object literal is compared, because an entry has no declared type.

```rust
// from crates/isograph_compiler/src/variable_type.rs, after this change; the body is the function that #1151 removed from validation.rs
/// Whether a value of type `supplied` can fill a position of type `expected`:
/// the entity names are equal, the lists nest alike, and a nullable value
/// does not fill a non-null position.
pub(crate) fn variable_type_satisfies(supplied: &VariableType, expected: &VariableType) -> bool {
    match (supplied, expected) {
        (VariableType::Nullable(_), VariableType::NonNull(_)) => false,
        (
            VariableType::NonNull(supplied) | VariableType::Nullable(supplied),
            VariableType::NonNull(expected) | VariableType::Nullable(expected),
        ) => match (supplied, expected) {
            (NonNullVariableType::Named(supplied), NonNullVariableType::Named(expected)) => {
                supplied == expected
            }
            (NonNullVariableType::List(supplied), NonNullVariableType::List(expected)) => {
                variable_type_satisfies(supplied, expected)
            }
            (NonNullVariableType::Named(_), NonNullVariableType::List(_))
            | (NonNullVariableType::List(_), NonNullVariableType::Named(_)) => false,
        },
    }
}
```

## The literal check

The runtime exports two types:

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after this change
/**
 * `TMessage` when `TArgument`, the type of an argument that a selection
 * passes, is not assignable to `TParameter`, the type of the parameter that
 * the argument fills, and `never` otherwise.
 */
export type ArgumentMismatch<TArgument, TParameter, TMessage extends string> = [
  TArgument,
] extends [TParameter]
  ? never
  : TMessage;

/**
 * `TIso` when `TMismatch` is `never`. Otherwise a function whose parameter
 * also requires a property named by each message of `TMismatch`, so that
 * passing the field's function to it is an error that names the messages.
 */
export type CheckedArguments<TIso, TMismatch extends string> = [
  TMismatch,
] extends [never]
  ? TIso
  : TIso extends (field: infer TField) => unknown
    ? (field: TField & { readonly [TKey in TMismatch]: never }) => never
    : never;
```

- `[TArgument] extends [TParameter]` is not distributive, so a union or `never` argument is compared as a whole.
- `infer TField` on a generic identity type gives the field's function type with the type parameter at its constraint, which types the input of the user's function, `data` and `parameters` included.

The overload of a `field` literal whose selection set passes a literal wraps its identity type:

```ts
// generated by crates/typescript_artifacts/src/iso.rs: demos/construction/src/__isograph/iso.ts, before this change
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.MountRushmorePage', T>,
): IdentityWithInput<Query__MountRushmorePage__param>;
```

```ts
// generated by crates/typescript_artifacts/src/iso.rs: demos/construction/src/__isograph/iso.ts, after this change
import type { Query__president__parameters } from './Query/fields/president/parameters_type';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.MountRushmorePage', T>,
): CheckedArguments<
  IdentityWithInput<Query__MountRushmorePage__param>,
  | ArgumentMismatch<
    3,
    Query__president__parameters[0],
    'president(3): 3 does not fit number'
  >
  | ArgumentMismatch<
    16,
    Query__president__parameters[0],
    'president(16): 16 does not fit number'
  >
  | ArgumentMismatch<
    26,
    Query__president__parameters[0],
    'president(26): 26 does not fit number'
  >
  | ArgumentMismatch<
    1,
    Query__president__parameters[0],
    'president(1): 1 does not fit number'
  >
>;
```

- One `ArgumentMismatch` per argument that is not a variable, of each selection at any depth, joined by `|`. A variable argument has no `ArgumentMismatch`, because the planner checks it.
- The argument type writes the value: a string, integer or boolean literal type, `null`, `{ readonly <key>: <type> }` for an object, and `readonly [<type>, ...]` for a list. A variable inside a list or an object is `never`, which every type accepts, so only the literal parts are compared.
- The parameter type is `<E>__<f>__parameters[<position>]`, and `iso.ts` imports it from the selected field's `parameters_type.ts`.
- A field whose selection set passes no literal keeps its identity type unchanged.

```ts
// generated by crates/typescript_artifacts/src/iso.rs: the overload of Query.Page for field Query.a(size: Int!, tags: [Int!]!) and field Query.Page(n: Int!) { a(n, [n, "x"]) }
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Query.Page', T>,
): CheckedArguments<
  IdentityWithInput<Query__Page__param>,
  ArgumentMismatch<
    readonly [never, 'x'],
    Query__a__parameters[1],
    'a(n, [n, "x"]): [n, "x"] does not fit tags'
  >
>;
```

### Printer

```rust
// from crates/typescript_artifacts/src/module.rs, after this change; the three variants are added to TypeScriptType
    /// A decimal integer, with `-` before a negative one.
    IntegerLiteral(i64),
    /// `true` or `false`
    BooleanLiteral(BooleanLiteral),
    /// `readonly [<type>, ...]`
    UnlabelledTuple(Vec<TypeScriptType>),
```

`ts_type` in `crates/typescript_artifacts/src/swc.rs` prints `IntegerLiteral` as a `TsLit::Number` whose `raw` holds the digits and sign (`integer_literal`), `BooleanLiteral` as `TsLit::Bool` (`boolean`, which `expr` also uses for `Expression::Boolean`), and `UnlabelledTuple` as `readonly` over a `TsTupleType` without labels. `RuntimeTypeName` gains `ArgumentMismatch` and `CheckedArguments`.

```rust
// from crates/typescript_artifacts/src/iso.rs, after this change
/// `mismatches` holds one `ArgumentMismatch` for each argument in the
/// declaration selection set of the field that is not a variable. When it
/// holds one, the overload returns `CheckedArguments<<identity>, <mismatches>>`.
fn field_overload(
    key: SelectableKey,
    declared: &DeclaredField,
    mismatches: Vec<TypeScriptType>,
    imports: &mut ModuleImports,
) -> Overload

/// Pushes `ArgumentMismatch<<argument>, <parameter>, <message>>` for each
/// argument that is not a variable, of each selection of `selection_set`, a
/// selection set on `entity`, at any depth. `<argument>` is the type of the
/// value, with `never` for a variable inside a list or an object, which
/// every type accepts. `<parameter>` is the type of the parameter that the
/// argument fills.
fn push_argument_mismatches<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selection_set: &ReaderSelectionSet<VariableName>,
    imports: &mut ModuleImports,
    mismatches: &mut Vec<TypeScriptType>,
) -> DiagnosticResult<()>

fn argument_type(value: &ArgumentValue<VariableName>) -> TypeScriptType

/// `<name>(<argument>, ...)`, or `<name>` without arguments.
fn write_selection(selection: &ReaderSelection<VariableName>, out: &mut String)

/// The value as an iso literal writes it.
fn write_value(value: &ArgumentValue<VariableName>, out: &mut String)

fn write_separated<T>(
    items: impl Iterator<Item = T>,
    out: &mut String,
    mut write: impl FnMut(T, &mut String),
)
```

- `iso_module` calls `push_argument_mismatches` for each declared field with its `selectable_reader_selection_set` on the field's entity, then `field_overload`.
- `push_argument_mismatches` reads `field_argument_definitions` of a selected field only when the selection passes an argument that is not a variable, and zips the arguments with the definitions, so a position beyond the definitions has no check and the argument count error stays the planner's. A nested selection set is on `selection_set_target` of its field, as in `param_type.rs`; its `Err` is the `Err` of `iso.ts`, as it is of `param_type.ts`.

## Constructs that AGENTS.md asks to be raised

- `variable_type_satisfies` returns `bool`. It is the function that #1151 removed, restored with its body unchanged, and its one caller negates it in an `if let ... &&` condition. The two cases are "fits" and "does not fit".
- `compose_value` takes `Option<Expected>`. `None` is a position with no declared type: an entry of an object literal, a position beyond the field's definitions, or a selection set that `VariableCheck::Skipped` covers.
- No `panic!`, `unwrap`, `expect`, `unreachable!`, shared state, interior mutability or trait is added.

## Tests

- `a_variable_whose_type_does_not_fit_the_position_it_fills_is_an_error` (`crates/isograph_compiler/src/execution_plan.rs`): `Outer(a: Int)` and `Outer(a: String!)` selecting `leaf(a)` for `leaf(c: Int!)` make the plan of `Query.Page` `Err` with the message above, and `Outer(a: Int!)` plans.
- `the_overload_of_a_field_that_passes_a_literal_checks_it_against_the_parameter` (`crates/typescript_artifacts/tests/generate_artifacts.rs`): the overload of `Query.Page` above, with a variable at a top-level position (no check) and a variable inside a list literal (`never`).
- The construction demo: `president(1)`, `president(3)`, `president(26)` and `president(16)` on the Mount Rushmore page type-check, and `president("x")` in place of `president(1)` fails `pnpm --filter construction-demo typecheck` with the error above.
