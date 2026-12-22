# `@loadable` selections, missing arguments and entrypoints with bound arguments

A selection marked `@loadable` gives the parent the function of the selected field with the record bound, instead of the field's value. Calling the function executes the field on that record and returns `[value, cleanup]`, and the caller owns the cleanup. An entrypoint literal is the same function without the record bound: `` iso(`entrypoint Root.president`) `` takes the record and every argument, and `` iso(`entrypoint Root.president(1)`) `` takes the record only. An argument that a selection or an entrypoint literal does not supply becomes a parameter of the function, in the order of the field's parameters, with the type of that parameter after the record's type arguments and the selection's type arguments are substituted. A selection without `@loadable` that does not supply an argument is an error.

A written argument is an iso value. Isograph checks it in Rust with `Declarations::check_arguments` ([iso-types.md](../../past/language/iso-types.md), "Selections"), whether a selection or an entrypoint literal writes it, and reports the same errors at the same spans. The plan holds each checked value as plain data.

The first consumer is a "Reveal fun fact" button in the Gallery of the presidents demo. The field `President.funFact` sends its own request to the fake endpoint. The component field `President.FunFact` selects `funFact @loadable` and calls it when the button is clicked.

Upstream paths are under `../isograph` at `262ee53df`. [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md) defines entity, selectable, selection, field and entrypoint. The iso types are [iso-types.md](../../past/language/iso-types.md), [iso-types-algorithms.md](../../past/language/iso-types-algorithms.md) and [iso-types-examples.md](../../past/language/iso-types-examples.md), and [iso-types-integration.md](../../past/language/iso-types-integration.md) brings them into Isograph in PRs 1 to 8. This doc is stacked on PR 8. A path without a repository is at `d4cd55493` of the iso type stack, where PRs 1 to 4 are built. A snippet that shows a state that PRs 5 to 8 produce says which PR.

## The owner's decisions

These are decided and are not open.

1. A `@loadable` selection gives the parent the unapplied function of the field with the record bound.
2. An argument that a selection omits becomes a required parameter of the function. Missing arguments land first, as a prefactor that ships without `@loadable`.
3. Nothing restricts what can be marked `@loadable`. Any selection can carry it, whatever the field, with or without a selection set and with or without arguments.
4. An entrypoint and a loadable selection share one mechanism and one code generator. `entrypoint Root.president` takes the record and then every argument. `entrypoint Root.president(1)` binds the first argument and takes the record and then the remaining arguments. The record stays the first parameter of an entrypoint's function, `null` included ([react-api.md](../react-api.md)). A loadable selection's function has the record already bound.

The iso type stack decides these, and this doc follows them:

- A literal argument is an iso value (`Option.Some(1)`, `Range { from: 1 }`, `[1, 2]`, `Cursor("a")`), and Rust checks it. `null` is a variable name. TypeScript checks no literal argument, and `ArgumentMismatch`, `CheckedArguments`, `push_argument_mismatches` and `write_selection` do not exist.
- A plan holds each literal argument as plain data, with no `make`.
- `Number` is the one number type. `entity Int` does not exist.
- `struct` and `enum` declare types, and their TypeScript aliases are in `__isograph/types.ts`.
- Every entrypoint's artifacts are in `{Type}/entrypoints/{name}{arguments}`, where `{arguments}` encodes the record type's arguments and then the field's own type arguments.
- A field on a specific parent has `$` in its folder and its names, as in `Option/fields/after$Cursor` and `Option__after$Cursor__param`.
- A field's parent is a type, with generics, and a selection resolves by matching the parent against the record type.
- A field's `iso()` overload has one shape for every field: `<F extends (input: P) => ConstructedField<R>>(field: F) => F`. `IdentityWithInput` and its variants do not exist.
- The first definition of a name wins.

## What the user writes

```text
// from demos/presidents/src/application/components/FunFact.tsx, the iso literal
field President.FunFact {
  funFact @loadable
}
```

The function of `President.FunFact` receives `data.funFact: () => ItemCleanupPair<President__funFact__output_type>`, and `President__funFact__output_type` is `PromiseWrapper<string | null>`. `funFact` declares no parameter, so the function takes none.

A selection can supply some arguments and leave others to the call. `_` is a placeholder for an argument that the call supplies, and every position after the last written argument is missing too.

```text
// from an application's iso literals
struct Cursor(String)
field Root.presidentsAfter(after: Cursor, first: Number)
field Root.PresidentsList(first: Number) {
  nextPage: presidentsAfter(_, first) @loadable
}
```

`data.nextPage` is `(after: Cursor) => ItemCleanupPair<Root__presidentsAfter__output_type>`, with `Cursor` imported from `types.ts`. `first` is bound when the parent is constructed, and the caller passes `after`. The value that the caller passes is TypeScript, so TypeScript checks it against the alias `Cursor`, and the caller builds it with `make`.

```tsx
// from an application's source file
const [nextPage, disposeNextPage] = data.nextPage(make<Cursor>('c41'));
```

A missing parameter has its type after the record's type arguments and the selection's type arguments are substituted.

```text
// from an application's iso literals
struct Page<T> { items: Array<T>, next: Option<Cursor> }
struct Id<T>(String)
entity User
field<T> Page<T>.find(item: T, from: Number) to Option<T>
field Root.lookup<T>(id: Id<T>) to Option<T>

field Page<Number>.NumberSearch {
  find(_, 0) @loadable
}
field<T> Page<T>.AnySearch {
  find(_, 0) @loadable
}
field Root.Profile {
  lookupUser: lookup<User> @loadable
}
```

- In `NumberSearch`, the record is a `Page<Number>`, so `T` is `Number`, and `data.find` is `(item: number) => ItemCleanupPair<ReturnType<typeof Page__find__no_selection_set<number>>>`.
- In `AnySearch`, the record is a `Page<T>` of the enclosing field, and `data.find` is `(item: T) => ItemCleanupPair<ReturnType<typeof Page__find__no_selection_set<T>>>`, inside the generic `Page__AnySearch__param<T>`.
- In `Profile`, the selection writes the type argument `User`, and `data.lookupUser` is `(id: Id<User>) => ItemCleanupPair<ReturnType<typeof Root__lookup__no_selection_set<User>>>`. The call supplies arguments and never a type argument.

An entrypoint literal binds arguments the same way. The record is not bound, so it stays the first parameter.

```tsx
// from an application's source file
const loadPresident = iso(`entrypoint Root.president`);
// (record: Root, number: number) => ItemCleanupPair<...>
const loadFirstPresident = iso(`entrypoint Root.president(1)`);
// (record: Root) => ItemCleanupPair<...>
const loadPredecessor = iso(`entrypoint Root.neighbor(_, Neighbor.Predecessor)`);
// (record: Root, number: number) => ItemCleanupPair<...>
const findFromStart = iso(`entrypoint Page<Number>.find(_, 0)`);
// (record: Page<number>, item: number) => ItemCleanupPair<...>
const lookupFirstUser = iso(`entrypoint Root.lookup<User>(Id("u1"))`);
// (record: Root) => ItemCleanupPair<...>
```

Each error below is a diagnostic in the CLI and in the editor, at the text after `at`.

```text
// from an application's iso literals
field Root.Page {
  president(_)                              // "This selection does not pass `number`." at `_`
  president                                 // "This selection does not pass `number`." at `president`
  neighbor(1, _) @loadable                  // no error: the call supplies `side`
  neighbor("1", _) @loadable                // "A value of type `String` does not fit `Number`." at `"1"`
  lookup @loadable                          // "`lookup` takes 1 type argument, and this selection writes 0." at `lookup`
}
entrypoint Root.president("1")              // "A value of type `String` does not fit `Number`." at `"1"`
entrypoint Root.president(n)                // "No variable `n` is in scope." at `n`
entrypoint Root.president(1, 2)             // "The field takes 1 argument, and 2 are passed." at `2`
entrypoint Root.neighbor(_, Size.Compact)   // "A value of `Size` does not fit `Neighbor`." at `Size.Compact`
entrypoint Root.lookup<User>(Id<Post>("u1"))  // "A value of type `Id<Post>` does not fit `Id<User>`." at `Id<Post>("u1")`
entrypoint Root.lookup<User>(Id(_))         // "No variable `_` is in scope." at `_`
```

Each line that starts with `entrypoint` is its own literal. The message of an extra argument is open question 3.

## What the user of the demo sees

The Gallery shows a button labelled "Reveal fun fact" under the nameplate of the president on show. Opening `#/gallery/3` writes no request for a fun fact. The log has `constructing President.FunFact` once the president's record has arrived.

A click on the button writes `constructing President.number` and `request start /presidents/3/fun-fact`. The button is replaced by "Loading…", which pulses as the other pending texts do. Between 300 and 1000 ms later the log writes `request end /presidents/3/fun-fact`, and the text "Thomas Jefferson wrote his own epitaph, and it does not mention that he was president." replaces "Loading…".

A step to No. 4 destroys the Gallery page of No. 3, and its `FunFact` component unmounts. The log writes `destroying President.funFact` among the page's `destroying` entries, and also `request cancelled /presidents/3/fun-fact` when the step happens before the response. The Gallery of No. 4 shows the button again. This order was read from the code and was not observed in a browser.

## The mechanism

A field's function, with some of its arguments bound, is a plan and a binding.

- The plan is the plan of the field on one record, with one variable for each parameter of the field, in declared order. `function_execution_plan` plans it, and `execution_plan_module` writes it. An entrypoint runs it from `{Type}/entrypoints/{name}{arguments}/execution_plan.ts`, and a loadable selection runs it from the field's folder, `{E}/fields/{name}{parent}/execution_plan.ts` (decision 5).
- The binding has one item for each variable of the plan. An item is a value, which may be a variable of the enclosing plan, or the parameter of the call at an index.
- `bindField(plan, binding, variables)` in `@isograph/runtime` substitutes the values of the binding against `variables`, the variables of the enclosing execution, and returns `(record, ...parameters) => [value, cleanup]`. A call fills each `Parameter` item from `parameters` and runs the plan on `record`.

An entrypoint literal calls `bindField` in its generated module with the enclosing variables `[]`, because an entrypoint literal has no enclosing field. A loadable selection becomes a step whose value is the result of `bindField` with the step's record bound. Both take the binding from one compiler function, `binding`, which reads the checked arguments and the missing parameters that `check_arguments` returns, and both print it with one TypeScript generator function, `binding_expression`. Both type the call's parameters with one generator function, `call_parameters`, from those missing parameters.

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Root/entrypoints/president/entrypoint.ts
import { bindField } from '@isograph/runtime';
import type { Root__president__no_selection_set } from '../../../Root/fields/president/output_type';
import type { Root } from '../../../types';
import executionPlan from './execution_plan';

export default bindField<
  Root,
  readonly [number: number],
  ReturnType<typeof Root__president__no_selection_set>
>(executionPlan, [{ kind: 'Parameter', index: 0 }], []);

export const bound = {
  '(1)': bindField<
    Root,
    readonly [],
    ReturnType<typeof Root__president__no_selection_set>
  >(executionPlan, [{ kind: 'Literal', value: 1 }], []),
};
```

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Root/entrypoints/neighbor/entrypoint.ts
export const bound = {
  '(_, Neighbor.Predecessor)': bindField<
    Root,
    readonly [number: number],
    ReturnType<typeof Root__neighbor__no_selection_set>
  >(
    executionPlan,
    [
      { kind: 'Parameter', index: 0 },
      {
        kind: 'Object',
        value: [
          ['kind', { kind: 'Literal', value: 'Neighbor.Predecessor' }],
          ['value', { kind: 'Literal', value: null }],
        ],
      },
    ],
    [],
  ),
};
```

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, the step of `funFact @loadable` in the President record plan under Root.GalleryPage
{
  kind: 'LoadablySelectedField',
  plan: President__funFact__execution_plan,
  binding: [],
},
```

`President__funFact__execution_plan` is the default export of `President/fields/funFact/execution_plan.ts`, which `execution_plan_module` writes from `function_execution_plan`, the memo that also gives each entrypoint's `execution_plan.ts` its plan.

## Decisions traced

Each item states upstream's behavior first, then the options, what each changes, and the option this doc holds.

### 1. Step 0: the demo without compiler work

Upstream has no counterpart. Upstream's user would select `funFact @loadable` (`../isograph/docs-website/docs/loadable-fields.md:37-56`).

The demo could ship first without any compiler change. The component field `President.FunFact` would read `self`, keep `` iso(`entrypoint President.funFact`) `` and call it with `self` in the click handler. A component field's function receives `{ data, parameters, self }`, and `self` is the president's record (`libs/isograph-runtime/src/executionPlan.ts:226-230`). The entrypoint artifact generator takes the record type of any entrypoint (`crates/typescript_artifacts/src/entrypoint.rs:54`), and no assertion covers a generated entrypoint of a field on `President` (`crates/isograph_cli/src/compile.rs:801`).

- Option (a): step 0 ships first and `@loadable` replaces it. The demo gets the button before the compiler work, and change 4 shrinks to two lines. The code of step 0 is deleted one change later.
- Option (b), held: step 0 does not ship. Change 4 is the demo with `@loadable`. Its compile test asserts `President/fields/funFact/execution_plan.ts`, a plan of a field on an entity other than `Root`, which closes the gap that react-api.md question 6 names. Step 0 stays available if change 3 stalls.

The reason for (b) is that the owner ordered the demo last and step 0 has no reader once change 4 lands.

### 2. The value of a loadable selection and its type

Upstream gives a `LoadableField`, `(args, fetchOptions) => [StableId, Factory<FragmentReference>]` (`../isograph/libs/isograph-react/src/core/reader.ts:171-183`). The reader builds it from the record's id and the selection's arguments (`../isograph/libs/isograph-react/src/core/read.ts:308-340`). The param type is `LoadableField<<E>__<f>__param, <E>__<f>__output_type, Omit<...>>` (`../isograph/crates/artifact_content/src/generate_updatable_and_parameter_type.rs:616-650`).

i2 gives the function itself: `(<missing parameters>) => ItemCleanupPair<T>`. `T` is the type that the same selection without `@loadable` reads in the param type, with the type arguments applied as PR 7 applies them. This deviates from upstream for three reasons. The stable id exists for upstream's suspense cache, and react-api.md section 4 identifies an execution by its list of function and parameters, so the function's identity serves. `fetchOptions` configures a network request, and the core has none (mental-model.md, "Where entities and selectables come from"). The factory exists so that the hook decides when to execute, and the caller of the function decides that directly.

Each missing parameter of the function is named as the field's parameter and has its iso type after substitution, converted as every iso type converts (`typescript_type` of `iso_types_typescript`). The param type writes the function with `TypeScriptType::Function` of `crates/typescript_artifacts/src/module.rs:124`, which prints `(<params>) => <return_type>`.

```ts
// generated by crates/typescript_artifacts/src/param_type.rs, President/fields/FunFact/param_type.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { President__funFact__output_type } from '../../../President/fields/funFact/output_type';
import type { President } from '../../../types';

export type President__FunFact__param = {
  readonly data: {
    readonly funFact: () => ItemCleanupPair<President__funFact__output_type>;
  };
  readonly parameters: readonly [];
  readonly self: President;
};
```

`President__funFact__output_type` is `ReturnType<typeof resolver>[0]` for a field declared without `to` and with `@disposable` (`crates/typescript_artifacts/src/output_type.rs:80-102`), which is `PromiseWrapper<string | null>`.

The function is created once per execution of its step, so `data.funFact` has one identity for the life of the parent's execution.

### 3. Arguments

Upstream lets a loadable selection omit any argument by name (`../isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:161-164`, `../isograph/crates/isograph_schema/src/variable_context.rs:47-48`). The selection's arguments are bound, and the call supplies the others as an object (`../isograph/libs/isograph-react/src/core/read.ts:320-328`). i2's arguments are positional ([positional-arguments.md](../../past/positional-arguments.md) section 2), and every selection passes every argument (its section 3, decision (d); `check_arguments` reports each missing one). The owner's decision 2 replaces decision (d) for the selections whose value is a function. Which positions a selection can leave missing is the question. The pagination field `Root.presidentsAfter(after: Cursor, first: Number)` is the test case: `first` is bound in the selection and `after` comes from the call.

- Option (a): trailing omission only. A selection writes the first `k` arguments, and positions `k` and later are missing. `presidentsAfter(first)` cannot express the case, because `first` is in position 1. The field's author reorders the parameters to `(first: Number, after: Cursor)`, and every selection of the field changes. Two callers that bind different subsets, one binding `first` and another binding `after`, cannot both be served by one order. `Selection.arguments` stays `Vec<Value>`, and `check_arguments` compares counts as it does.
- Option (b), held: trailing omission and the placeholder `_`. `presidentsAfter(_, first) @loadable` binds `first` and leaves `after` to the call. Trailing omission is still needed, because the owner's `entrypoint Root.president` writes no argument list. `_` follows Scala's placeholder syntax for partial application (`f(_, 10)`) and the placeholders of lodash's `_.partial` and Ramda's `R.__`. Its costs are these. `_` becomes a reserved name, so a parameter named `_` is rejected as `true` and `false` are. The parser's `Argument` becomes an enum with a `Placeholder` variant. The written form of a selection's arguments in `iso_types` becomes a value or a placeholder at each position.
- Option (c): holes written as empty positions, `presidentsAfter(, first)`. The chunker reports a comma without an item (`CommaWithoutItem`), and a line break is also a separator, so an empty position has no visible form across lines.

(b) keeps upstream's ability to bind any subset under positional arguments. `president` and `president(_)` leave the same parameter missing, so they have one binding and one step key.

A selection can bind a variable of the enclosing field, as `first` above. The step substitutes it when the parent executes, so the function closes over its value. Upstream substitutes the same variables at call time from the reader's variables (`read.ts:324-328`). The variables of one execution do not change, so the two orders give the same values.

How the placeholder meets the iso syntax:

- `_` is the placeholder only as a whole argument. Inside a value, `_` is a variable name: `Option.Some(_)` and `Range { from: _, to: 1 }` name the variable `_`, and the check reports "No variable `_` is in scope.", because no parameter can be named `_`. `_(1)` and `_.Foo` start a constructed value of a type named `_`, as any name followed by a group or a period does, and the check reports "No type is named `_`."
- A placeholder is not a value, so a written value never has a placeholder in it, and `check_value` never meets one.
- A placeholder stands for an argument. It never stands for a type argument (decision 7).

### 4. A selection set on a loadable selection

Upstream accepts `@loadable` only on a scalar selection, and a scalar selection has no selection set. `ObjectSelectionDirectiveSet` has no `Loadable` variant (`../isograph/crates/isograph_lang_types/src/selection_directive_set.rs:7-20`). Upstream also rejects `@loadable` on a server field, an exposed field and a `__link` (`../isograph/crates/isograph_schema/src/validate_selection_sets.rs:170-220`). The owner's decision 3 removes every such restriction, and i2 has one kind of selection and no server fields.

A loadable selection with a selection set gives the function that executes the selection as a selection without `@loadable` with that selection set would, on the bound record. `president(number) @loadable { Card }` gives `() => ItemCleanupPair<T>`, where `T` is the type that `president(number) { Card }` reads in the param type.

The parent's literal writes the selection set, as for any selection. `field_selection_checks` resolves it against the type after the field's `to` with the type arguments substituted, as it resolves the selection set of any selection, so a selection inside it has the same errors with or without `@loadable` on the selection that holds it. The parent's plan calls none of the functions of the field's `ConstructedField` (`libs/isograph-runtime/src/executionPlan.ts:149-158`), because the parent's step only binds. The plan that the function runs has one step for the field, the last step of that plan. That step calls `mergedSelectionSet` with the record plan of the selection set and then `readerSelectionSet`, as `pushSelectionSetResults` does for any step with a selection set, and the function's value is the result of `readerSelectionSet`. Without a selection set, the step calls `noSelectionSet` for a field declared with `to`, and the value is its result. For a field declared without `to`, a selection set is an error (`SelectionSetOnFieldWithoutTarget`), as for any selection.

The plan of a loadable selection with a selection set is a plan of its own, because its last step differs from the plan without one. Its file is `{E}/fields/{name}{parent}/execution_plan_<hash>.ts`, where the hash is computed from the text of the selection set as for a record plan (`crates/typescript_artifacts/src/names.rs:128-172`).

A selection set under a loadable selection can use variables of the enclosing field: `president(_) @loadable { Card(size) }` inside `field Root.Page(size: Number)`. The plan of the function has the field's parameters as its first variables. The compiler renumbers each enclosing variable that the selection set uses to the positions after them, in order of first use, and appends one binding item for each, whose value is the enclosing variable. The function then closes over those values as it does over bound arguments.

### 5. The plan

Upstream writes a `LoadablySelectedField` node into the parent's reader AST (`../isograph/libs/isograph-react/src/core/reader.ts:144-159`, generated at `../isograph/crates/artifact_content/src/reader_ast.rs:542-655`). The node holds the field's entrypoint artifact (`reader_ast.rs:559-565`), and upstream generates that entrypoint for every field that some literal selects loadably (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:977-1008`, `../isograph/crates/artifact_content/src/generate_artifacts.rs:227-300`). The field's data is not part of the parent's query (`loadable-fields.md:7`).

i2 matches that structure.

- The step. A loadable selection becomes a step of kind `'LoadablySelectedField'`, upstream's name for the reader node. The step appends one value, the function. It does not call the field's function, and it does not read the field's declaration selection set, so the parent's plan constructs nothing that only the field needs.
- The plan that the function runs. It is the plan that an entrypoint of the field runs, from one memo, `function_execution_plan`, written by the same generator, `execution_plan_module` (`crates/typescript_artifacts/src/execution_plan.rs:44-65`). Its file is in the field's folder, `{E}/fields/{name}{parent}/execution_plan.ts`. The compiler writes it for each field that some reachable plan selects loadably.
- Deduplication. A loadable selection is never one step with a selection without `@loadable` of the same field, because the step key holds the kind of selection. Two loadable selections of one field on one record with equal bindings and equal selection sets are one step, and their aliases read the same function. Loadable selections with different bindings or different selection sets are different steps, and when they differ only in bindings they share the plan file. Each record gets its own function, because the record is bound.
- Cleanup. A call of the function returns `[value, cleanup]`, and the caller owns the cleanup. The cleanup of the parent's execution does not include it. The function holds the plan, the binding's values and the record, and it does not hold the parent's execution, so a call after the parent's cleanup still executes, and the destruction of the parent does not destroy executions that the function started.
- A field that selects itself loadably on the same record, `field President.X { X @loadable }`, is not a self-selection error. The step needs no value of `X`, and the plan of `X` is its own plan.

The model forces this folder. An entrypoint's `execution_plan.ts` is in `{Type}/entrypoints/{name}{arguments}`, which the record type's arguments and the field's own type arguments name, and a loadable step in a record plan knows its field and not its record type. The plan's content depends on the field alone, because type arguments are erased at run time, so the field's folder names the plan of a loadable selection. A field that has both an entrypoint literal and a loadable selection has the same plan in two files (open question 2).

### 6. Where each check runs

In the iso type stack, `field_selection_checks` (`crates/isograph_compiler/src/iso_types.rs:163-185`) resolves each selection of a field's selection set and calls `check_arguments`, which reports each argument that does not fit, each missing argument and an extra argument (`crates/iso_types/src/fields.rs:612-643`). `iso_type_errors_in_file` reports them at their spans (`crates/isograph_compiler/src/iso_type_errors.rs:333-416`), and `reader_selection` lowers a selection only when it has no argument error (`crates/isograph_compiler/src/field_declaration.rs:216-250`). Validation accepts nothing on a selection (`crates/isograph_compiler/src/validation.rs:312`).

For a selection whose value is executed, a missing argument is an error. For a loadable selection and for an entrypoint, a missing argument is a parameter of the function. The check answers the question that the three share, and each reader answers its own.

- `Declarations::check_arguments` returns an `ArgumentCheck`, which holds the errors of the written values and of an extra argument, and the parameters left missing, each with its position and its substituted type. It reports no missing argument as an error.
- `field_selection_checks` stores both on each `SelectionResolution`, as `argument_errors` and `missing_arguments`.
- `iso_type_errors_in_file` reports every `argument_errors`, and reports `missing_arguments` as `IsoTypeError::MissingArgument` for a selection without `@loadable`, at the placeholder or, after the last argument, at the argument list or the selection's name.
- `reader_selection` lowers a selection without `@loadable` when both lists are empty, into one value per parameter. It lowers a loadable selection when `argument_errors` is empty, into a binding built from the written values and `missing_arguments`.
- `entrypoint_check` is the memo that resolves an entrypoint literal (PR 7), and it calls `check_arguments` with `Scope::default()` and the field's parameters after the record type's arguments and the literal's type arguments are substituted. `Scope::default()` names no variable, so a variable in an entrypoint literal is `UnknownVariable` at the variable. `iso_type_errors_in_file` reports its `argument_errors` at the same spans as a selection's. Its `missing_arguments` are the parameters of the entrypoint's function and are never an error.
- `entrypoint_binding` lowers the arguments of an entrypoint literal when its `argument_errors` is empty.
- The directive set of a selection is read by `selection_directive_set`, a plain function over the parser's directive list, which `reader_selection`, `iso_type_errors_in_file` and `growing_argument_check` call. Validation reports an unknown directive on a selection at the directive list. A selection whose directive list is not a directive set fails `selectable_reader_selection_set` for the enclosing field, so that field's plan and param type report it, and has no missing-argument error. Hover, semantic tokens, formatting and go-to-definition read the parser's types and keep working.

The model places the missing-argument check in the iso check and not in the planner: PR 4 lowers a selection only when `check_arguments` reports no error, so the planner never receives a selection with a missing argument. The error of an entrypoint's bound literal is the error of a selection's literal, because one checker reads both.

Held: validation accepts `@loadable` or nothing on a selection, and nothing else changes in what is accepted where. `@loadable` takes no argument. Upstream's `LoadableDirectiveParameters` has `lazyLoadArtifact` (`selection_directive_set.rs:39-44`), which loads the field's JavaScript lazily. i2 has no reader for that flag, so the directive has no parameter until a change that lazy-loads artifacts adds it.

### 7. Type arguments and missing arguments

Upstream has no generics.

A selection's type arguments are of two kinds. The parent's type parameters come from matching the field's parent against the record type, and the field's own type parameters are written after the selection's name (iso-types.md, "Selections"). `resolve_selection` substitutes both into the parameter types, and `check_arguments` checks each written value against its parameter's substituted type and returns each missing parameter with that type.

- The parameters of a loadable selection's function have the substituted types. `find(_, 0) @loadable` on a `Page<Number>` gives `(item: number) => ...`. Inside `field<T> Page<T>.AnySearch`, the record is `Page<T>` and the call takes `(item: T)`, which the generic param type of `AnySearch` (PR 7) declares.
- A selection writes every one of the field's own type arguments, with `@loadable` or without it. `lookup @loadable` is `TypeArgumentCount`, as `lookup` is. The function is not generic in TypeScript, and the call supplies no type argument (open question 4).
- A bound value that leaves its type arguments out takes those of its parameter's substituted type. `find(Option.None, _) @loadable` on a `Page<Option<Number>>` checks `Option.None` against `Option<Number>`.
- An entrypoint of a generic field writes its record type in full and its own type arguments (PR 7). `entrypoint Page<Number>.find(_, 0)` checks `0` against `Number`, and its function takes `(record: Page<number>, item: number)`. Its artifacts are in `Page/entrypoints/find$Number`, and the folder does not depend on the bound arguments.
- The plan of a field does not depend on its type arguments, so `find` on a `Page<Number>` and on a `Page<T>` has one function plan, in `Page/fields/find/execution_plan.ts`.

### 8. Cleanup in components, hooks and Strict Mode

Upstream gives `useImperativeLoadableField` (`../isograph/libs/isograph-react/src/loadable-hooks/useImperativeLoadableField.ts:26-50`) and `useClientSideDefer` (`../isograph/libs/isograph-react/src/loadable-hooks/useClientSideDefer.ts:17-49`). The first keeps the fragment reference in `useUpdatableDisposableState`, and the second loads during render through the suspense cache.

Held: this doc adds no hook. The demo's component executes in the click handler, keeps the pair in state and calls the cleanup in an effect, which is the pattern of `demos/presidents/src/application/App.tsx`. The execution starts in an event handler, so no render executes it, nothing needs a temporary retain, and a discarded render cannot leave an execution without an owner.

Strict Mode is off in the demo (`demos/presidents/src/main.tsx:9-11`), and this pattern does not depend on it being off. React runs the mount effects twice under Strict Mode, and at mount the state is `null`, so the effect has no cleanup to run. The pair arrives in a later update, whose effect runs once. The click handler runs once, and it passes `setLoaded` a value, not an updater function, so React does not call anything twice. A future React that hides a subtree and runs its effects' cleanups while keeping its state, as `<Activity>` does, would destroy the execution while the pair stays in state. The demo does not use `<Activity>`.

The function has the type that react-api.md's hooks take: `entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>`. A function type with named parameters, `(after: Cursor) => ...`, is assignable to it, and TypeScript infers `TParameters` as `[after: Cursor]`. When react-api.md's change 3 lands, `useImperativeReference(data.funFact)` replaces the state and the effect of the demo with no change to either doc, and `useLazyReference(data.funFact)` is upstream's `useClientSideDefer`. The record is bound, so `TParameters` is the tuple of missing parameters.

### 9. The invariants

- The framework stays dumb. The step of a loadable selection appends a function and never calls it. `bindField` returns what the plan's last step returns, typed by the generated type argument, and never inspects it. A bound literal is plain data in the plan, and the runtime builds it as it builds every literal argument.
- Nothing about fetching enters the core. `President.funFact` sends its request inside its own function, and its cleanup cancels it. `@loadable` defers the execution of a field, and the core does not know whether the field fetches. The plan has no step kind for a request, and the step kind `LoadablySelectedField` holds a plan and a binding.
- Where a field comes from does not matter. A loadable selection of a field that a plugin provides binds that field's plan as it binds any other.
- The type check of an iso literal does not depend on the artifact language. A bound literal of an entrypoint and of a loadable selection is checked in Rust, and TypeScript checks only the values that TypeScript code passes to the function.

## Changes in order

Each change ships on its own, in this order, above PR 8 of iso-types-integration.md.

1. Prefactor: placeholders and missing arguments. No `@loadable` and no entrypoint arguments.
2. Entrypoints with bound arguments, `bindField`, and the shared generator.
3. `@loadable` selections.
4. The demo's "Reveal fun fact".

Change 1 needs PR 4. Changes 2 and 3 need PR 7, which resolves an entrypoint literal, keys an entrypoint by `EntrypointKey` and builds the readers of the param type from the selection checks. Change 2 needs change 1, change 3 needs changes 1 and 2, and change 4 needs change 3.

### 1. Prefactor: placeholders and missing arguments

After this change a selection can write `_` at any argument position, the check returns the missing parameters next to its errors, and every missing parameter of a selection is an error at the `_` or where PR 4 places it. No literal in the repository changes.

#### Grammar

```text
// from crates/isograph_parser/src, the grammar of a selection, before
selection = [ name , ":" ] , name , [ type-arguments ] , [ "(" , list( value ) , ")" ] ,
            directives , [ selection-set ] ;
```

```text
// from crates/isograph_parser/src, the grammar of a selection, after
selection = [ name , ":" ] , name , [ type-arguments ] , [ "(" , list( argument ) , ")" ] ,
            directives , [ selection-set ] ;
argument  = "_" | value ;
```

`_` is the placeholder when it is a whole argument and is not followed by a group or a period. A directive's argument list is an `ArgumentList` too, so `@disposable(_)` parses, and the directive deserializer rejects it.

#### Parser

```rust
// from crates/isograph_parser/src/arguments.rs, before
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ArgumentSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Argument(
    #[resolve_field]
    #[parent_variant(Argument)]
    pub WithSpan<NonConstantValue>,
);

fn parse_argument(cursor: &mut ItemCursor<'_>) -> Result<Argument, WithSpan<AstError>> {
    Argument(parse_non_constant_value(cursor)?).wrap_ok()
}
```

```rust
// from crates/isograph_parser/src/arguments.rs, after
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ArgumentSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum Argument {
    Value(#[parent_variant(Argument)] WithSpan<NonConstantValue>),
    Placeholder(WithSpan<Placeholder>),
}

/// `_`
#[derive(Clone, Copy, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = ArgumentSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Placeholder;

const PLACEHOLDER: &str = "_";

fn parse_argument(cursor: &mut ItemCursor<'_>) -> Result<Argument, WithSpan<AstError>> {
    let text = cursor.text();
    let next = cursor.peek().map(|peek| peek.view());
    let is_placeholder = next.is_some_and(|next| {
        matches!(
            next.item.reference(),
            ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Identifier))
        ) && &text[next.location.as_usize_range()] == PLACEHOLDER
    }) && !matches!(
        cursor.peek_kind_after_next(),
        Some(
            ChunkContentItem::Group(_)
                | ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::Period))
        )
    );
    if is_placeholder {
        let placeholder = cursor
            .require_token(NonBracketTokenKind::Identifier, IsographSemanticToken::Keyword)
            .map_err(|()| cursor.expected(Expectation::Value))?;
        return Argument::Placeholder(Placeholder.with_span(placeholder.location)).wrap_ok();
    }
    Argument::Value(parse_non_constant_value(cursor)?).wrap_ok()
}
```

The second condition is the condition under which `parse_non_constant_value` starts a constructed value (`arguments.rs:570-578`), so `_(1)` stays a constructed value of a type named `_`. The semantic token of `_` is `Keyword`. The formatter prints `_` as written.

The `ResolvePosition` derive passes an enum's parent to each payload, so the parents change with it:

```rust
// from crates/isograph_parser/src/arguments.rs, before
pub enum NonConstantValueParent<'a> {
    Argument(Box<ArgumentPath<'a>>),
    ObjectEntry(Box<ObjectEntryPath<'a>>),
    List(Box<ListLiteralValuePath<'a>>),
    Payload(Box<PayloadValuePath<'a>>),
}

pub type ArgumentPath<'a> = PositionResolutionPath<&'a Argument, ArgumentSlotPath<'a>>;
```

```rust
// from crates/isograph_parser/src/arguments.rs, after
pub enum NonConstantValueParent<'a> {
    Argument(Box<ArgumentSlotPath<'a>>),
    ObjectEntry(Box<ObjectEntryPath<'a>>),
    List(Box<ListLiteralValuePath<'a>>),
    Payload(Box<PayloadValuePath<'a>>),
}

pub type PlaceholderPath<'a> = PositionResolutionPath<&'a Placeholder, ArgumentSlotPath<'a>>;
```

`IsographResolutionNode` (`crates/isograph_parser/src/isograph_resolution_node.rs:52`) replaces `Argument(ArgumentPath<'a>)` with `Placeholder(PlaceholderPath<'a>)`. A position on `_` resolves to the `Placeholder`, and hover, completion and go-to-definition return nothing for it, as for a literal.

Every reader of the struct matches the two variants: `written_arguments` in `crates/isograph_parser/src/written.rs:111-115`, `argument_error_span` in `crates/isograph_compiler/src/iso_type_errors.rs:397-416`, `argument_value_span` in `crates/isograph_compiler/src/plan_error.rs:191-211` (a placeholder has no value span), `DirectiveDeserializer` in `crates/isograph_compiler/src/directive_set.rs:113-146`, and the arms on `IsographResolutionNode::Argument` in `crates/isograph_lsp/src/completion.rs:92` and `crates/isograph_lsp/src/entity_or_selectable.rs:185`.

#### The directive deserializer

```rust
// from crates/isograph_compiler/src/directive_set.rs, before
impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DirectiveSetError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DirectiveSetError> {
        SeqDeserializer::new(
            self.0
                .into_iter()
                .map(|argument| ValueDeserializer(argument.item.0.reference())),
        )
        .deserialize_any(visitor)
    }
```

```rust
// from crates/isograph_compiler/src/directive_set.rs, after
impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DirectiveSetError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DirectiveSetError> {
        SeqDeserializer::new(
            self.0
                .into_iter()
                .map(|argument| ArgumentDeserializer(argument.item.reference())),
        )
        .deserialize_any(visitor)
    }
```

```rust
// from crates/isograph_compiler/src/directive_set.rs, after
struct ArgumentDeserializer<'de>(&'de Argument);

impl<'de> IntoDeserializer<'de, DirectiveSetError> for ArgumentDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ArgumentDeserializer<'de> {
    type Error = DirectiveSetError;

    fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, DirectiveSetError> {
        match self.0 {
            Argument::Value(value) => ValueDeserializer(value).deserialize_any(visitor),
            Argument::Placeholder(_) => {
                DirectiveSetError::custom("A directive argument cannot be `_`.").wrap_err()
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DirectiveSetError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}
```

#### The written form

```rust
// from crates/iso_types/src/written.rs, before
pub struct Selection {
    pub field: FieldName,
    pub type_arguments: Vec<WrittenType>,
    pub arguments: Vec<Value>,
}
```

```rust
// from crates/iso_types/src/written.rs, after
/// A selection as written, without its alias, its directives and its
/// selection set. `asOk<String>(e)` selects `asOk` with the type argument
/// `String` and the argument `e`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub field: FieldName,
    pub type_arguments: Vec<WrittenType>,
    /// In the order of the field's parameters. A parameter after the last
    /// argument is missing, as a parameter at a placeholder is.
    pub arguments: Vec<WrittenArgument>,
}

/// One argument of a selection or of an entrypoint, as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WrittenArgument {
    Value(Value),
    /// `_`
    Placeholder,
}
```

```rust
// from crates/isograph_parser/src/written.rs, before
fn written_arguments(list: &ArgumentList) -> Option<Vec<Value>> {
    every_parsed(&list.slots, &list.commas_without_item)?
        .map(|argument| written_value(argument.0.item.reference()))
        .collect()
}
```

```rust
// from crates/isograph_parser/src/written.rs, after
fn written_arguments(list: &ArgumentList) -> Option<Vec<WrittenArgument>> {
    every_parsed(&list.slots, &list.commas_without_item)?
        .map(|argument| match argument {
            Argument::Value(value) => {
                written_value(value.item.reference()).map(WrittenArgument::Value)
            }
            Argument::Placeholder(_) => WrittenArgument::Placeholder.wrap_some(),
        })
        .collect()
}
```

#### The check

```rust
// from crates/iso_types/src/fields.rs, before
impl Declarations {
    /// An error for each of `arguments` that does not fit the parameter at
    /// its position in `parameters`, and for each argument that is missing
    /// or extra.
    pub fn check_arguments(
        &self,
        scope: &Scope,
        parameters: &[Parameter],
        arguments: &[Value],
    ) -> Vec<ArgumentListError> {
        let mismatches = parameters.iter().zip(arguments).enumerate().flat_map(
            |(argument, (parameter, value))| {
                self.check_value(scope, value, parameter.type_.reference())
                    .into_iter()
                    .map(move |error| {
                        ArgumentListError::Argument(ArgumentError { argument, error })
                    })
            },
        );
        let missing = parameters
            .iter()
            .skip(arguments.len())
            .map(|parameter| ArgumentListError::MissingArgument(parameter.name.clone()));
        let extra = (arguments.len() > parameters.len()).to_option().map(|()| {
            ArgumentListError::ArgumentCount(SelectionArgumentCountMismatch {
                expected: parameters.len(),
                written: arguments.len(),
            })
        });
        mismatches.chain(missing).chain(extra).collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArgumentListError {
    #[error("This selection does not pass `{0}`.")]
    MissingArgument(VariableName),
    #[error("{0}")]
    ArgumentCount(SelectionArgumentCountMismatch),
    #[error("{0}")]
    Argument(ArgumentError),
}
```

```rust
// from crates/iso_types/src/fields.rs, after
impl Declarations {
    /// An error for each written value of `arguments` that does not fit the
    /// parameter at its position in `parameters` and for arguments beyond
    /// the parameters, and each parameter that `arguments` leaves missing.
    pub fn check_arguments(
        &self,
        scope: &Scope,
        parameters: &[Parameter],
        arguments: &[WrittenArgument],
    ) -> ArgumentCheck {
        let mismatches = parameters.iter().zip(arguments).enumerate().flat_map(
            |(argument, (parameter, written))| {
                let errors = match written {
                    WrittenArgument::Value(value) => {
                        self.check_value(scope, value, parameter.type_.reference())
                    }
                    WrittenArgument::Placeholder => Vec::new(),
                };
                errors.into_iter().map(move |error| {
                    ArgumentListError::Argument(ArgumentError { argument, error })
                })
            },
        );
        let extra = (arguments.len() > parameters.len()).to_option().map(|()| {
            ArgumentListError::ArgumentCount(SelectionArgumentCountMismatch {
                expected: parameters.len(),
                written: arguments.len(),
            })
        });
        ArgumentCheck {
            errors: mismatches.chain(extra).collect(),
            missing: parameters
                .iter()
                .enumerate()
                .filter(|(position, _)| {
                    matches!(
                        arguments.get(position.dereference()),
                        None | Some(WrittenArgument::Placeholder)
                    )
                })
                .map(|(position, parameter)| MissingArgument {
                    position,
                    parameter: parameter.clone(),
                })
                .collect(),
        }
    }
}

/// What `check_arguments` finds in one argument list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentCheck {
    /// Each written value that does not fit, in order, then the error of
    /// the arguments beyond the parameters.
    pub errors: Vec<ArgumentListError>,
    /// Each parameter at a placeholder or after the last argument, in order.
    pub missing: Vec<MissingArgument>,
}

/// A parameter that an argument list leaves to the call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MissingArgument {
    /// The position of the parameter, which is the position of its
    /// placeholder when the list writes one.
    pub position: usize,
    /// The parameter, with both lists of type parameters replaced in its
    /// type.
    pub parameter: Parameter,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ArgumentListError {
    #[error("{0}")]
    ArgumentCount(SelectionArgumentCountMismatch),
    #[error("{0}")]
    Argument(ArgumentError),
}
```

`iso_types` exports `WrittenArgument`, `ArgumentCheck` and `MissingArgument`. iso-types.md, section "Selections", writes `check_arguments`, `ArgumentCheck` and `MissingArgument` as above, and its sentence "a missing argument and an extra argument are errors" becomes "an extra argument is an error, and the check returns each missing parameter with its type".

The message of `SelectionArgumentCountMismatch` changes, because an entrypoint reports it from change 2 on (open question 3):

```rust
// from crates/iso_types/src/fields.rs, before
#[error(
    "The field takes {}, and this selection passes {written}.",
    counted(*expected, "argument")
)]
pub struct SelectionArgumentCountMismatch {
```

```rust
// from crates/iso_types/src/fields.rs, after
#[error(
    "The field takes {}, and {written} are passed.",
    counted(*expected, "argument")
)]
pub struct SelectionArgumentCountMismatch {
```

A field without parameters and one argument give "The field takes 0 arguments, and 1 are passed." Open question 3 holds the wording.

#### The compiler's resolution and errors

```rust
// from crates/isograph_compiler/src/iso_types.rs, before
pub(crate) struct SelectionResolution {
    pub field: SelectableKey,
    /// Each error of the selection's arguments against the field's
    /// parameters.
    pub argument_errors: Vec<ArgumentListError>,
    /// `None` when the selection has no selection set. `Err` when it has
    /// one and its field has no `to`.
    pub selection_set: Option<Result<SelectionChecks, SelectionSetOnFieldWithoutTargetError>>,
}
```

```rust
// from crates/isograph_compiler/src/iso_types.rs, after
pub(crate) struct SelectionResolution {
    pub field: SelectableKey,
    /// Each error of the selection's written arguments against the field's
    /// parameters.
    pub argument_errors: Vec<ArgumentListError>,
    /// Each parameter that the selection leaves missing, with its type
    /// after substitution.
    pub missing_arguments: Vec<MissingArgument>,
    /// `None` when the selection has no selection set. `Err` when it has
    /// one and its field has no `to`.
    pub selection_set: Option<Result<SelectionChecks, SelectionSetOnFieldWithoutTargetError>>,
}
```

`SelectionCheckContext::resolution` (`iso_types.rs:358-382`) takes `arguments: &[iso_types::WrittenArgument]` and fills both fields from one call:

```rust
// from crates/isograph_compiler/src/iso_types.rs, after, inside SelectionCheckContext::resolution
        let check = self.declarations.check_arguments(
            self.scope.reference(),
            resolved.parameters.as_slice(),
            arguments,
        );
        SelectionResolution {
            field: key,
            argument_errors: check.errors,
            missing_arguments: check.missing,
            selection_set: selection.selection_set.as_ref().map(|nested| {
                match resolved.record.as_ref() {
                    Some(nested_record) => self
                        .selection_checks(nested_record, nested.item.reference())
                        .wrap_ok(),
                    None => SelectionSetOnFieldWithoutTargetError(key).wrap_err(),
                }
            }),
        }
        .wrap_some()
```

```rust
// from crates/isograph_compiler/src/iso_type_errors.rs, after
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
    #[error("{0}")]
    Argument(ArgumentListError),
    /// A selection without `@loadable` leaves this parameter missing.
    #[error("This selection does not pass `{}`.", .0.parameter.name)]
    MissingArgument(MissingArgument),
}
```

`push_selection_errors` (`iso_type_errors.rs:333-372`) pushes `IsoTypeError::MissingArgument` for each of `missing_arguments` after the `argument_errors`, at `missing_argument_span`. `argument_error_span` loses its `MissingArgument` arm and takes the argument list and the name in place of the selection, so that change 2 calls it for an entrypoint:

```rust
// from crates/isograph_compiler/src/iso_type_errors.rs, before
fn argument_error_span(selection: &Selection, error: &ArgumentListError) -> Span {
    let slots = selection
        .arguments
        .as_ref()
        .map(|list| list.item.slots.as_slice())
        .unwrap_or_default();
    match error {
        ArgumentListError::MissingArgument(_) => {
            selection.arguments.as_ref().map(|list| list.location)
        }
        ArgumentListError::ArgumentCount(count) => {
            slots.get(count.expected).map(|slot| slot.location)
        }
        ArgumentListError::Argument(argument) => parsed_slot(slots.get(argument.argument))
            .and_then(|value| value_error_span(value.item.0.reference(), &argument.error)),
    }
    .unwrap_or(selection.name.location)
}
```

```rust
// from crates/isograph_compiler/src/iso_type_errors.rs, after
/// The span of the first extra argument, of the later key of a repeated
/// key, and of the value at the end of the path of another value error, in
/// `arguments`, the argument list of a selection or of an entrypoint.
/// `name` when the list is not written or a slot on the way did not parse.
fn argument_error_span(
    arguments: Option<&WithSpan<ArgumentList>>,
    name: Span,
    error: &ArgumentListError,
) -> Span {
    let slots = arguments
        .map(|list| list.item.slots.as_slice())
        .unwrap_or_default();
    match error {
        ArgumentListError::ArgumentCount(count) => {
            slots.get(count.expected).map(|slot| slot.location)
        }
        ArgumentListError::Argument(argument) => parsed_slot(slots.get(argument.argument))
            .and_then(|written| match written.item.reference() {
                Argument::Value(value) => value_error_span(value, argument.error.reference()),
                Argument::Placeholder(_) => None,
            }),
    }
    .unwrap_or(name)
}

/// The span of the placeholder at the position of `missing`, else of the
/// argument list, else `name`.
fn missing_argument_span(
    arguments: Option<&WithSpan<ArgumentList>>,
    name: Span,
    missing: &MissingArgument,
) -> Span {
    arguments
        .map(|list| {
            match parsed_slot(list.item.slots.get(missing.position))
                .map(|written| written.item.reference())
            {
                Some(Argument::Placeholder(placeholder)) => placeholder.location,
                Some(Argument::Value(_)) | None => list.location,
            }
        })
        .unwrap_or(name)
}
```

#### Lowering

`reader_selection` lowers a selection when it has no argument error and no missing argument, as it lowers today when `check_arguments` reports nothing:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before, inside reader_selection
    let lowers = match resolution {
        Some(resolution) => resolution.argument_errors.is_empty(),
        None => written.arguments.is_empty(),
    };
    if !lowers {
        return ReaderSelectionSetError::UncheckedArguments.wrap_err();
    }
    ReaderSelection {
        name: selection.name.item.0.unchecked_conversion(),
        arguments: written
            .arguments
            .iter()
            .map(|argument| {
                javascript_value(declarations, argument)
                    .map_variables(&mut |name| name.0.as_str().intern().to())
            })
            .collect(),
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after change 1, inside reader_selection
    let lowers = match resolution {
        Some(resolution) => {
            resolution.argument_errors.is_empty() && resolution.missing_arguments.is_empty()
        }
        None => written.arguments.is_empty(),
    };
    if !lowers {
        return ReaderSelectionSetError::UncheckedArguments.wrap_err();
    }
    ReaderSelection {
        name: selection.name.item.0.unchecked_conversion(),
        arguments: written
            .arguments
            .iter()
            .map(|argument| match argument {
                WrittenArgument::Value(value) => javascript_value(declarations, value)
                    .map_variables(&mut |name| name.0.as_str().intern().to())
                    .wrap_ok(),
                WrittenArgument::Placeholder => {
                    ReaderSelectionSetError::UncheckedArguments.wrap_err()
                }
            })
            .collect::<Result<Vec<_>, _>>()?,
```

A placeholder is a missing argument, so `missing_arguments` is not empty when a placeholder is written, and the `Placeholder` arm returns the error that the gate returns. `ReaderSelection` keeps its shape in this change.

`wrapped_variable` (`crates/isograph_compiler/src/execution_plan.rs:815-830`) takes `&[WrittenArgument]` and skips a placeholder without changing positions.

#### Validation

`literal_argument_name_errors` (`crates/isograph_compiler/src/validation.rs:244-252`) adds `_` to the reserved names, because `president(_)` would otherwise not tell a placeholder from a parameter named `_`.

```rust
// from crates/isograph_compiler/src/validation.rs, after
    #[error("Naming variables `true`, `false` or `_` is not allowed.")]
    LiteralArgumentName,
```

#### mental-model.md

```text
// from docs-website/docs/design-docs/mental-model.md, section "Arguments", before
A parameter is a name and a type. ... A selection passes every argument that the selectable defines, in the order of the parameters.
```

```text
// from docs-website/docs/design-docs/mental-model.md, section "Arguments", after
A parameter is a name and a type. ... A selection passes arguments in the order of the parameters. At each position it writes a value or the placeholder `_`, and every position after the last one it writes is missing as well. `president` and `president(_)` leave the same parameter missing. A selection whose value is executed supplies every argument, and a missing argument is an error. `_` cannot name a parameter.
```

The `Selection` struct of the mental model changes `arguments: Vec<Value>` to `arguments: Vec<WrittenArgument>`, with `enum WrittenArgument { Value(Value), Placeholder }`.

#### Tests

- `crates/isograph_parser`, in `iso_syntax_tests.rs`: `t(_, 1)` parses to a placeholder and a value, and `_` has the semantic token `Keyword`. `t(Option.Some(_))` parses `_` as a variable. `t(_(1))` parses a constructed value of the type `_`.
- `crates/iso_types_tests`, in `selection.rs`: `president(_)` and `president` have `missing` with `number` at position 0 and no error, and `neighbor(_, Neighbor.Predecessor)` has `side` checked and `number` missing. In `fit.rs` nothing changes, because a placeholder is not a value.
- `crates/isograph_compiler`, in `iso_type_errors.rs`: `president(_)` reports `MissingArgument` at `_`, and `president` at `president`. A parameter named `_` reports `LiteralArgumentName`. `@disposable(_)` reports the directive error.

### 2. Entrypoints with bound arguments

After this change an entrypoint literal can bind arguments, Rust checks each bound value against the field's parameter, and every entrypoint's module calls `bindField`. The demo's three entrypoints write no argument list, and their modules change only in form.

#### Grammar and parser

```text
// from crates/isograph_parser/src, the grammar of an entrypoint, before
entrypoint = "entrypoint" , type , "." , name , [ type-arguments ] , directives ;
```

```text
// from crates/isograph_parser/src, the grammar of an entrypoint, after
entrypoint = "entrypoint" , type , "." , name , [ type-arguments ] ,
             [ "(" , list( argument ) , ")" ] , directives ;
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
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
    pub arguments: Option<WithSpan<ArgumentList>>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

`parse_entrypoint` (`parse_iso_literal.rs:352-366`) calls `consume_argument_list` after `consume_type_argument_list`, as the parse of a selection does. `ArgumentListParent` gains the variant `EntrypointDeclaration(EntrypointDeclarationPath<'a>)`. The formatter prints the list as it prints a selection's.

PR 7 converts an entrypoint literal to its record type and the selection that it makes on the record. This change adds the arguments to that selection:

```rust
// from crates/isograph_parser/src/written.rs, after
/// The record type of an entrypoint literal and the selection that it makes
/// on the record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WrittenEntrypoint {
    pub record: iso_types::WrittenType,
    pub selection: iso_types::Selection,
}

/// `None` when the record type, the name, the type arguments or the
/// arguments of `declaration` have a parse error. The directives are not
/// read.
pub fn written_entrypoint(declaration: &EntrypointDeclaration) -> Option<WrittenEntrypoint> {
    WrittenEntrypoint {
        record: written_type(declaration.parent_type.item.reference())?,
        selection: iso_types::Selection {
            field: FieldName(declaration.name.item.0.lookup().to_string()),
            type_arguments: written_type_arguments(declaration.type_arguments.as_ref())?,
            arguments: match declaration.arguments.as_ref() {
                None => Vec::new(),
                Some(list) => written_arguments(list.item.reference())?,
            },
        },
    }
    .wrap_some()
}
```

#### The check of an entrypoint

```rust
// from crates/isograph_compiler/src/iso_types.rs, after
/// The resolution of the entrypoint literal of `source` and the check of
/// the arguments that it binds. `None` when `source` is not an entrypoint
/// literal or did not convert.
#[memo]
pub fn entrypoint_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> Option<Result<EntrypointResolution, EntrypointError>> {
    let declaration = match literal_item(db, client, source)? {
        IsoLiteralItem::Entrypoint(declaration) => declaration,
        IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => return None,
    };
    let written = written_entrypoint(declaration)?;
    let declarations = iso_declarations(db, client)
        .validated
        .declarations
        .reference();
    let scope = Scope::default();
    let record = declarations
        .resolve_type(scope.reference(), written.record.reference())
        .map_err(EntrypointError::Record);
    record
        .and_then(|record| {
            let resolved = iso_fields(db, client)
                .validated
                .fields
                .resolve_selection(
                    declarations,
                    scope.reference(),
                    record.reference(),
                    written.selection.reference(),
                )
                .map_err(EntrypointError::Selection)?;
            let check = declarations.check_arguments(
                scope.reference(),
                resolved.parameters.as_slice(),
                written.selection.arguments.as_slice(),
            );
            EntrypointResolution {
                key: EntrypointKey {
                    record,
                    field: field_key(resolved.field),
                    type_arguments: resolved.type_arguments,
                },
                argument_errors: check.errors,
                missing_arguments: check.missing,
            }
            .wrap_ok()
        })
        .wrap_some()
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntrypointResolution {
    pub key: EntrypointKey,
    /// Each error of a bound argument against the field's parameters, with
    /// the record's and the literal's type arguments substituted.
    pub argument_errors: Vec<ArgumentListError>,
    /// Each parameter that the literal leaves to the call, in order, with
    /// its type after substitution. Every parameter of a literal without an
    /// argument list.
    pub missing_arguments: Vec<MissingArgument>,
}
```

`EntrypointKey`, `EntrypointError` and `field_key` are PR 7's and PR 6's (iso-types-integration.md, PR 7). PR 7 resolves an entrypoint literal without naming the memo, and this doc names it `entrypoint_check` and adds `argument_errors` and `missing_arguments` (open question 5). `Scope::default()` names no type parameter and no variable, because an entrypoint has no enclosing field. `entrypoint_check` and `EntrypointResolution` are `pub`, because `typescript_artifacts` reads them.

`iso_type_errors_in_file` pushes, for each entrypoint literal of the file whose `entrypoint_check` is `Ok`, each of `argument_errors` as `IsoTypeError::Argument` at `argument_error_span(declaration.arguments.as_ref(), declaration.name.location, error)`. It pushes nothing for `missing_arguments`. The errors of `EntrypointError` are PR 7's.

#### The binding

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// One parameter of a field's function: a value that the binding supplies,
/// or the parameter of the call at an index.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BoundArgument<TVariable> {
    Value(ArgumentValue<TVariable>),
    Parameter(ParameterIndex),
}

/// A position in the parameters of a call of a field's function, after the
/// record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParameterIndex(pub usize);

/// One item for each parameter, in order. A written value is its
/// JavaScript value, and the `i`-th of `missing` is the parameter of the
/// call at index `i`. `arguments` has no argument beyond the parameters, so
/// each position is a written value or one of `missing`.
pub(crate) fn binding(
    declarations: &Declarations,
    arguments: &[WrittenArgument],
    missing: &[MissingArgument],
) -> Vec<BoundArgument<VariableName>> {
    let values = arguments
        .iter()
        .enumerate()
        .filter_map(|(position, argument)| match argument {
            WrittenArgument::Value(value) => (
                position,
                BoundArgument::Value(
                    javascript_value(declarations, value)
                        .map_variables(&mut |name| name.0.as_str().intern().to()),
                ),
            )
                .wrap_some(),
            WrittenArgument::Placeholder => None,
        });
    let parameters = missing.iter().enumerate().map(|(index, missing)| {
        (
            missing.position,
            BoundArgument::Parameter(ParameterIndex(index)),
        )
    });
    values
        .chain(parameters)
        .collect::<BTreeMap<_, _>>()
        .into_values()
        .collect()
}
```

`binding` is the one function that turns checked arguments into a binding. Change 2 calls it for entrypoint literals and change 3 for loadable selections.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// The binding of the entrypoint literal of `source`. Its values hold no
/// variable, because an entrypoint has no enclosing field.
#[memo]
pub fn entrypoint_binding<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> DiagnosticResult<Vec<BoundArgument<Infallible>>> {
    let unchecked = || Diagnostic::new(UncheckedEntrypointArgumentsError.to_string(), None);
    let resolution = entrypoint_check(db, client, source)
        .as_ref()
        .and_then(|check| check.as_ref().ok())
        .filter(|resolution| resolution.argument_errors.is_empty())
        .ok_or_else(unchecked)?;
    let declaration = match literal_item(db, client, source) {
        Some(IsoLiteralItem::Entrypoint(declaration)) => declaration,
        Some(IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_)) | None => {
            return unchecked().wrap_err();
        }
    };
    let written = written_entrypoint(declaration).ok_or_else(unchecked)?;
    binding(
        iso_declarations(db, client)
            .validated
            .declarations
            .reference(),
        written.selection.arguments.as_slice(),
        resolution.missing_arguments.as_slice(),
    )
    .iter()
    .map(|argument| match argument {
        BoundArgument::Value(value) => literal_value(value).map(BoundArgument::Value),
        BoundArgument::Parameter(index) => BoundArgument::Parameter(index.dereference()).wrap_some(),
    })
    .collect::<Option<Vec<_>>>()
    .ok_or_else(unchecked)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The arguments of this entrypoint have an error.")]
pub struct UncheckedEntrypointArgumentsError;

/// A literal argument without variables.
fn literal_value(value: &ArgumentValue<VariableName>) -> Option<ArgumentValue<Infallible>> {
    match value {
        ArgumentValue::Variable(_) => None,
        ArgumentValue::String(text) => ArgumentValue::String(text.dereference()).wrap_some(),
        ArgumentValue::Number(text) => ArgumentValue::Number(text.dereference()).wrap_some(),
        ArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()).wrap_some(),
        ArgumentValue::Object(record) => ArgumentValue::Object(ObjectArgumentValue {
            entity: record.entity,
            entries: record
                .entries
                .iter()
                .map(|(key, entry)| (key.dereference(), literal_value(entry)?).wrap_some())
                .collect::<Option<_>>()?,
        })
        .wrap_some(),
        ArgumentValue::List(items) => {
            ArgumentValue::List(items.iter().map(literal_value).collect::<Option<_>>()?).wrap_some()
        }
        ArgumentValue::Wrapper(wrapper) => ArgumentValue::Wrapper(
            WrapperArgumentValue {
                entity: wrapper.entity,
                declared_payload: wrapper.declared_payload.clone(),
                payload: literal_value(wrapper.payload.reference())?,
            }
            .boxed(),
        )
        .wrap_some(),
        ArgumentValue::Variant(variant) => ArgumentValue::Variant(
            VariantArgumentValue {
                entity: variant.entity,
                variant: variant.variant,
                payload: match variant.payload.as_ref() {
                    Some(payload) => literal_value(payload)?.wrap_some(),
                    None => None,
                },
            }
            .boxed(),
        )
        .wrap_some(),
    }
}
```

`literal_value` follows `compose_value` (`crates/isograph_compiler/src/execution_plan.rs:234–273`). It returns `None` when a variable occurs. It keeps the entity of every record and the declared payload type of a wrapper. A unit variant retains its absent payload until the [TypeScript printer](../../past/language/typescript-value-shapes.md) writes a literal `null` for its `value` entry. A project with an error writes no artifacts, so the artifacts never read the `Err` of `entrypoint_binding`, as they never read the `Err` of `composed_selection_set`. `ArgumentValue<Infallible>` states that no variable occurs (open question 13).

`entrypoint_execution_plan` does not change. The plan of an entrypoint is the plan of its field with every parameter a variable, whatever the literals bind.

The literals of one entrypoint key share one `entrypoint.ts`, and each argument text of them is one function of that module:

```rust
// from crates/isograph_compiler/src/schema.rs, after
pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    /// The text of the literal, which the spans of `item` index.
    pub text: &'db str,
    pub item: &'db IsoLiteralItem,
    pub context: &'db TLiteralContext,
}
```

`source_iso_literal_items` fills `text` with `extraction.iso_literal_text` (`crates/isograph_compiler/src/host_language.rs:14`).

```rust
// from crates/isograph_compiler/src/iso_types.rs, after
/// The text of an entrypoint literal from the opening parenthesis of its
/// argument list to the end of the literal, without the whitespace around
/// it: `(1)` in `entrypoint Root.president(1)`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntrypointArgumentText(pub String);

/// The first entrypoint literal of `key` that writes each argument text.
/// `None` stands for the literals that write no argument list.
#[memo]
pub fn entrypoint_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: EntrypointKey,
) -> BTreeMap<Option<EntrypointArgumentText>, LiteralSource> {
    let mut literals = BTreeMap::new();
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entrypoint(declaration) => {
                let source = LiteralSource {
                    path: source_item.path,
                    literal_start: source_item.literal_start,
                };
                let resolution = entrypoint_check(db, client, source).as_ref()?.as_ref().ok()?;
                (resolution.key == key).to_option().map(|()| {
                    let text = declaration.arguments.as_ref().map(|list| {
                        EntrypointArgumentText(
                            source_item.text[list.location.start.as_usize()..]
                                .trim()
                                .to_owned(),
                        )
                    });
                    (text, source)
                })
            }
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .for_each(|(text, source)| {
            literals.entry(text).or_insert(source);
        });
    literals
}
```

Two literals with one argument text have one binding, so the first one stands for both, as the first definition of a name does.

#### The runtime

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/**
 * One item for each variable of the plan of a field's function: a value that
 * is substituted against the variables of the enclosing execution, or the
 * parameter of the call at `index`, after the record.
 */
export type Binding = ReadonlyArray<ArgumentValue | Parameter>;

type Parameter = { readonly kind: 'Parameter'; readonly index: number };

type BoundValue =
  | { readonly kind: 'Bound'; readonly value: unknown }
  | Parameter;

/**
 * Returns the function of the field whose plan is `plan`. A call runs the plan
 * on `record` with the variables that `binding` gives, and returns the value
 * of the plan's last step in a pair with the cleanup of the execution. The
 * values of `binding` are substituted against `variables` once, by this
 * call.
 */
export function bindField<
  TRecord,
  TParameters extends ReadonlyArray<unknown>,
  TValue,
>(
  plan: () => ExecutionPlan,
  binding: Binding,
  variables: Variables,
): (record: TRecord, ...parameters: TParameters) => ItemCleanupPair<TValue> {
  const bound = binding.map(
    (argument): BoundValue =>
      argument.kind === 'Parameter'
        ? argument
        : { kind: 'Bound', value: argumentValue(argument, variables) },
  );
  return (record, ...parameters) =>
    executeEntrypoint(
      plan(),
      bound.map((argument) =>
        argument.kind === 'Parameter' ? parameters[argument.index] : argument.value,
      ),
      record,
    ) as ItemCleanupPair<TValue>;
}
```

`executeEntrypoint` (`executionPlan.ts:204-211`) stays and is no longer exported. Its cast moves from every generated entrypoint into `bindField`. The comment of `ArgumentValue` (`executionPlan.ts:100-103`) says that the `index` of a `Variable` is a position in the variables that `bindField` passes. `libs/isograph-runtime/src/index.ts` exports `bindField` and `type Binding` in place of `executeEntrypoint`. `libs/isograph-runtime/test/executionPlan.test.ts` calls `bindField(() => plan, binding, [])` where it calls `executeEntrypoint`.

#### The shared generator

`crates/typescript_artifacts/src/bound_field.rs` is a new module with the functions that every function of a field is printed with.

```rust
// from crates/typescript_artifacts/src/bound_field.rs
/// `[{ kind: 'Literal', value: 1 }, { kind: 'Parameter', index: 0 }]`
pub(crate) fn binding_expression<TVariable>(
    binding: &[BoundArgument<TVariable>],
    variable: impl Fn(&TVariable) -> usize + Copy,
) -> Result<Expression, NotIdentifierNameError> {
    binding
        .iter()
        .map(|argument| match argument {
            BoundArgument::Value(value) => argument_value_expression(value, variable),
            BoundArgument::Parameter(index) => Expression::Object(vec![
                property("kind", Expression::String("Parameter".to_owned()))?,
                property("index", Expression::Number(index.0))?,
            ])
            .wrap_ok(),
        })
        .collect::<Result<Vec<_>, _>>()
        .map(Expression::Array)
}

/// One parameter for each of `missing`, in order, named as the field's
/// parameter and typed by its type after substitution.
pub(crate) fn call_parameters(
    missing: &[MissingArgument],
    imports: &mut ModuleImports,
) -> DiagnosticResult<Vec<TypedName>> {
    missing
        .iter()
        .map(|missing| {
            TypedName {
                name: Identifier::try_from(missing.parameter.name.0.as_str())?,
                type_: imports.iso_type(missing.parameter.type_.reference())?,
            }
            .wrap_ok()
        })
        .collect()
}
```

`argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:207-267`) gains the parameter `variable: impl Fn(&TVariable) -> usize + Copy`, which gives the index of a variable, becomes generic over `TVariable`, and moves to `bound_field.rs` with `property`. Plan steps pass `|variable: &PlanVariable| variable.0`, and entrypoints pass `|never: &Infallible| match *never {}`. `call_parameters` reads the same names that `parameters_type_module` labels its tuple with (`crates/typescript_artifacts/src/parameters_type.rs:52-66`), and maps an `Identifier` error to the diagnostic that `parameters_type_module` writes.

```rust
// from crates/typescript_artifacts/src/module.rs, before
pub(crate) struct CallExpression {
    pub callee: Expression,
    pub args: Vec<Expression>,
}
```

```rust
// from crates/typescript_artifacts/src/module.rs, after
pub(crate) struct CallExpression {
    pub callee: Expression,
    /// Printed as `<...>` after the callee when it is not empty.
    pub type_args: Vec<TypeScriptType>,
    pub args: Vec<Expression>,
}
```

Every existing construction passes `Vec::new()`. `TypeScriptItem` gains `ExportedConst(ExportedConst)`, printed as `export const <name> = <value>;`, with `struct ExportedConst { name: Identifier, value: Expression }`.

```rust
// from crates/typescript_artifacts/src/identifier.rs, before
pub(crate) struct PropertyName(String);
```

```rust
// from crates/typescript_artifacts/src/identifier.rs, after
/// The name of a property of an object literal or an object type.
pub(crate) enum PropertyName {
    /// An identifier name, printed as it is.
    IdentifierName(String),
    /// Any text, printed as a string literal: `'(1)'`.
    Quoted(String),
}
```

`TryFrom<&str>` and `TryFrom<String>` build `IdentifierName`, and `PropertyName::quoted(text: &str) -> PropertyName` builds `Quoted`. `as_str` returns the text of either. The printer writes `Quoted` as swc's `PropName::Str`.

```rust
// from crates/typescript_artifacts/src/module.rs, before
pub(crate) struct IndexedAccess {
    pub object: TypeScriptType,
    pub index: usize,
}
```

```rust
// from crates/typescript_artifacts/src/module.rs, after
pub(crate) struct IndexedAccess {
    pub object: TypeScriptType,
    pub index: IndexedAccessIndex,
}

pub(crate) enum IndexedAccessIndex {
    /// `[0]`
    Position(usize),
    /// `['(1)']`
    Key(String),
}
```

`resolver_return_type` (`crates/typescript_artifacts/src/output_type.rs:80-102`) passes `IndexedAccessIndex::Position(0)`.

#### The entrypoint module

```rust
// from crates/typescript_artifacts/src/entrypoint.rs, after
/// The module `{Type}/entrypoints/{name}{arguments}/entrypoint.ts`. Its
/// default export is the function of the field with every parameter left to
/// the call, when some literal of `entrypoint` writes no argument list. Its
/// export `bound` maps the argument text of each other literal to the
/// function with that literal's binding.
pub(crate) fn entrypoint_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entrypoint: &EntrypointKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let record_type = imports.iso_type(entrypoint.record.reference())?;
    let value_type = entrypoint_value_type(db, client, entrypoint, &mut imports)?;
    let bound_function = |source: LiteralSource,
                          imports: &mut ModuleImports|
     -> DiagnosticResult<Expression> {
        let resolution = entrypoint_check(db, client, source)
            .as_ref()
            .and_then(|check| check.as_ref().ok())
            .ok_or_else(|| Diagnostic::new(UncheckedEntrypointArgumentsError.to_string(), None))?;
        let binding = entrypoint_binding(db, client, source).clone_err()?;
        let parameters = call_parameters(resolution.missing_arguments.as_slice(), imports)?
            .into_iter()
            .map(|TypedName { name, type_ }| TupleMember { label: name, type_ })
            .collect();
        Expression::Call(
            CallExpression {
                callee: imports.bind_field()?,
                type_args: vec![
                    record_type.clone(),
                    TypeScriptType::Tuple(parameters),
                    value_type.clone(),
                ],
                args: vec![
                    imports.execution_plan(entrypoint)?,
                    binding_expression(binding.as_slice(), |never: &Infallible| match *never {})?,
                    Expression::Array(Vec::new()),
                ],
            }
            .boxed(),
        )
        .wrap_ok()
    };
    let mut items = Vec::new();
    let mut bound = Vec::new();
    entrypoint_literals(db, client, entrypoint.clone())
        .iter()
        .try_for_each(|(text, source)| -> DiagnosticResult<()> {
            let function = bound_function(source.dereference(), &mut imports)?;
            match text {
                None => items.push(TypeScriptItem::ExportDefault(function)),
                Some(text) => bound.push(ObjectProperty {
                    name: PropertyName::quoted(text.0.as_str()),
                    value: function,
                }),
            }
            ().wrap_ok()
        })?;
    if !bound.is_empty() {
        items.push(TypeScriptItem::ExportedConst(ExportedConst {
            name: Identifier::try_from(BOUND)?,
            value: Expression::Object(bound),
        }));
    }
    let path = ArtifactPath::try_from(entrypoint_artifact_path(
        entrypoint,
        EntrypointArtifact::Entrypoint,
    ))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}
```

`entrypoint_value_type` is the type inside `ItemCleanupPair` that PR 7's `entrypoint_module` writes, `type_without_selection_set` with the entrypoint's type arguments applied, extracted unchanged into a function. `BOUND` is `"bound"` in `names.rs`. `ModuleImports::bind_field` imports `bindField` from `@isograph/runtime` in place of `execute_entrypoint` (`crates/typescript_artifacts/src/imports.rs:127-131`), and `ImportedName::ExecuteEntrypoint` becomes `ImportedName::BindField`. `ModuleImports::item_cleanup_pair` loses its caller in this module.

The generated module for the demo's Gallery page, before and after:

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Root/entrypoints/GalleryPage/entrypoint.ts, before
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeEntrypoint } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../../Root/fields/GalleryPage/output_type';
import type { Root__GalleryPage__parameters } from '../../../Root/fields/GalleryPage/parameters_type';
import type { Root } from '../../../types';
import executionPlan from './execution_plan';

export default (record: Root, ...parameters: Root__GalleryPage__parameters) =>
  executeEntrypoint(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Root/entrypoints/GalleryPage/entrypoint.ts, after
import { bindField } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../../Root/fields/GalleryPage/output_type';
import type { Root } from '../../../types';
import executionPlan from './execution_plan';

export default bindField<
  Root,
  readonly [number: number],
  Root__GalleryPage__output_type
>(executionPlan, [{ kind: 'Parameter', index: 0 }], []);
```

`App.tsx` calls `loadGalleryPage(null, route.number)` as it does. The type of the default export is the same function type, with the tuple written inline instead of named.

The generated module of an entrypoint of a generic field with a bound argument:

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Page/entrypoints/find$Number/entrypoint.ts
import { bindField } from '@isograph/runtime';
import type { Page__find__no_selection_set } from '../../../Page/fields/find/output_type';
import type { Page } from '../../../types';
import executionPlan from './execution_plan';

export const bound = {
  '(_, 0)': bindField<
    Page<number>,
    readonly [item: number],
    ReturnType<typeof Page__find__no_selection_set<number>>
  >(
    executionPlan,
    [
      { kind: 'Parameter', index: 0 },
      { kind: 'Literal', value: 0 },
    ],
    [],
  ),
};
```

#### iso.ts

Each argument text gets an overload whose literal is the entrypoint's overload literal (PR 7) followed by the argument text, `entrypoint Root.president(1)`. `overload_order` (`crates/typescript_artifacts/src/iso.rs:214-220`) puts the longer literal first, so `entrypoint Root.president(1)` matches before `entrypoint Root.president`. The overload's return type is `(typeof bound_Root__president)['(1)']`. It checks nothing, because Rust has checked the bound literals.

```ts
// generated by crates/typescript_artifacts/src/iso.rs, iso.ts, before
import type entrypoint_Root__president from './Root/entrypoints/president/entrypoint';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.president', T>,
): typeof entrypoint_Root__president;
```

```ts
// generated by crates/typescript_artifacts/src/iso.rs, iso.ts, after
import type entrypoint_Root__president from './Root/entrypoints/president/entrypoint';
import type { bound as bound_Root__president } from './Root/entrypoints/president/entrypoint';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.president(1)', T>,
): (typeof bound_Root__president)['(1)'];
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.president', T>,
): typeof entrypoint_Root__president;
```

`entrypoint_overload` (`iso.rs:200-209`) returns one overload for each key of `entrypoint_literals`. `ModuleImports::bound_entrypoint(&EntrypointKey) -> Result<TypeScriptType, IdentifierError>` imports `bound` under the name `bound_` followed by what `entrypoint_import_name` writes after `entrypoint_`, and returns `typeof` of it.

#### The transforms

The transforms take the argument text the way the compiler does: the text from the opening parenthesis that follows the header to the end of the literal, trimmed. The header is the text that PR 7's transforms read the folder from, `Page<Number>.find` in `entrypoint Page<Number>.find(_, 0)`, and only whitespace separates it from the parenthesis.

```js
// from libs/isograph-babel-plugin/compileTag.js, before
    const { keyword, parentObjectEntityName, selectableName } = literal;
    switch (keyword) {
      case 'entrypoint':
        compileImportStatement(
          t,
          path,
          parentObjectEntityName,
          selectableName,
          'entrypoint',
          config,
        );
        break;
```

```js
// from libs/isograph-babel-plugin/compileTag.js, after
    const { keyword, parentObjectEntityName, selectableName, argumentText } =
      literal;
    switch (keyword) {
      case 'entrypoint':
        compileImportStatement(
          t,
          path,
          parentObjectEntityName,
          selectableName,
          argumentText,
          config,
        );
        break;
```

`parseIsoLiteral` returns `argumentText`, the empty string for a literal without an argument list. `compileImportStatement` keeps its body for an empty `argumentText`. For any other text it imports the named export `bound` once per artifact with `addNamed(path, 'bound', fileToArtifact, { nameHint: `${field}__bound` })` and replaces the literal with `t.memberExpression(t.identifier(id), t.stringLiteral(argumentText), true)`. Under `require` it replaces the literal with `require(fileToArtifact).bound[argumentText]`. The parameter `artifactType` is dropped, because every call passes `'entrypoint'`.

In `crates/swc_isograph_plugin/src/lib.rs`, `EntrypointLiteral` gains `argument_text: String`, filled by `IsoLiteral::parse` from the text after the header, trimmed. `IsographImport` gains `export: ImportedExport`, and `handle_valid_isograph_entrypoint_literal` builds the member expression for a bound literal.

```rust
// from crates/swc_isograph_plugin/src/lib.rs, after
struct EntrypointLiteral {
    pub field_type: String,
    pub field_name: String,
    /// `(1)` in `entrypoint Root.president(1)`; empty without an argument
    /// list.
    pub argument_text: String,
}

enum ImportedExport {
    Default,
    /// `bound`, indexed by the argument text.
    Bound,
}

struct IsographImport {
    path: Atom,
    item: Atom,
    export: ImportedExport,
    unresolved_ctxt: SyntaxContext,
}
```

The import of `bound` is named `_<Type>__<field>__bound`, so that a file that uses both forms has two imports.

#### mental-model.md

```text
// from docs-website/docs/design-docs/mental-model.md, section "Entrypoint", after
An entrypoint is a record type, a selectable on that type, and the arguments that it binds. It is the function that the application calls to construct the selectable on a record of that type. The function's first parameter is the record, and one parameter follows for each argument that the entrypoint does not bind, in the order of the parameters. Its value is the value of a selection of that selectable with no selection set.

struct Entrypoint {
    record: IsoType,
    selectable: Selectable,
    type_arguments: Vec<IsoType>,
    arguments: Vec<WrittenArgument>,
}

entrypoint Root.HomePage
entrypoint Root.president(1)
entrypoint Page<Number>.find(_, 0)

An entrypoint binds literals and placeholders. Isograph checks each literal against its parameter's type as it checks a selection's arguments. An entrypoint has no enclosing field, so a variable in it is an error.
```

#### Tests

- `crates/typescript_artifacts/tests/generate_artifacts.rs`: `entrypoint Root.president` and `entrypoint Root.president(1)` in one project give one `entrypoint.ts` with a default export and `bound['(1)']`. `entrypoint User.Avatar(_, 48)` on a non-`Root` entity gives the binding `[{ kind: 'Parameter', index: 0 }, { kind: 'Literal', value: 48 }]`. `entrypoint Root.neighbor(_, Neighbor.Predecessor)` gives the `Object` value of the variant. `entrypoint Page<Number>.find(_, 0)` gives the tuple `readonly [item: number]`.
- `crates/isograph_compiler`, in `iso_type_errors.rs`: `entrypoint Root.president("1")` reports `LiteralMismatch` at `"1"`, `entrypoint Root.president(n)` reports `UnknownVariable` at `n`, `entrypoint Root.president(1, 2)` reports `ArgumentCount` at `2`, and `entrypoint Root.president` reports nothing.
- `libs/isograph-runtime/test`: `bindField` with a literal and a parameter passes them to the field's function in declared order, and a parameter after a bound value takes index 0.
- `libs/isograph-babel-plugin` and `crates/swc_isograph_plugin`: a bound literal compiles to the member expression, and an unbound one to the default import, as it does.

### 3. `@loadable` selections

After this change a selection can carry `@loadable`, and its value is the field's function with the record bound.

#### The directive set of a selection

```rust
// from crates/isograph_compiler/src/directive_set.rs, after
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash)]
#[serde(rename_all = "camelCase", untagged)]
pub enum SelectionDirectiveSet {
    Loadable(LoadableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveSet {
    pub loadable: LoadableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveParameters {}

/// The directive set of `selection`. A selection that writes no directive
/// list has `None`.
pub(crate) fn selection_directive_set(
    selection: &Selection,
) -> Result<SelectionDirectiveSet, DirectiveSetError> {
    from_directives(
        selection
            .directive_set
            .iter()
            .flat_map(|list| list.item.0.iter()),
    )
}
```

The shape follows upstream's `ScalarSelectionDirectiveSet` without `Updatable` (`selection_directive_set.rs:7-13`, `:28-44`), and `SelectableDeclarationDirectiveSet` (`crates/isograph_compiler/src/directive_set.rs:23-28`). Validation checks `SelectionDirectiveSet` where it checks `EmptyDirectiveSet` on a selection (`validation.rs:312`).

#### The compiler's representation

A selection without `@loadable` lowers to one value per parameter, and a loadable selection to a binding, so the directive set and the arguments are one field:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
pub struct ReaderSelection<TVariable> {
    pub name: SelectableName,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub selection_set: Option<ReaderSelectionSet<TVariable>>,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub struct ReaderSelection<TVariable> {
    pub name: SelectableName,
    pub arguments: SelectionArguments<TVariable>,
    pub selection_set: Option<ReaderSelectionSet<TVariable>>,
}

/// What a selection passes to its field. The selection's directive set
/// decides the variant, whose names are upstream's
/// (`../isograph/crates/isograph_schema/src/field_loadability.rs:7-10`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SelectionArguments<TVariable> {
    /// A selection without `@loadable`: one value for each parameter of the
    /// field, in order.
    Executed(Vec<ArgumentValue<TVariable>>),
    /// A selection with `@loadable`: one item for each parameter of the
    /// field, in order.
    LoadablySelected(Vec<BoundArgument<TVariable>>),
}

enum ReaderSelectionSetError {
    Unparsed,
    /// The arguments of a selection have an error, or a selection that
    /// did not resolve passes arguments or carries `@loadable`.
    UncheckedArguments,
    DirectiveSet(DirectiveSetError),
}
```

`ReaderSelection` keeps its derived order. `Executed` sorts before `LoadablySelected`, and two `Executed` values compare their lists as the lists compare today, so no record plan of a selection without `@loadable` changes its file name. `ReaderSelectionSetError::DirectiveSet`'s diagnostic is the error's text.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after change 3, inside reader_selection
    let written = written_selection(selection).ok_or(ReaderSelectionSetError::Unparsed)?;
    let arguments = match selection_directive_set(selection)
        .map_err(ReaderSelectionSetError::DirectiveSet)?
    {
        SelectionDirectiveSet::None(_) => {
            SelectionArguments::Executed(executed_arguments(declarations, resolution, written.reference())?)
        }
        SelectionDirectiveSet::Loadable(_) => {
            let resolution = resolution
                .filter(|resolution| resolution.argument_errors.is_empty())
                .ok_or(ReaderSelectionSetError::UncheckedArguments)?;
            SelectionArguments::LoadablySelected(
                binding(
                    declarations,
                    written.arguments.as_slice(),
                    resolution.missing_arguments.as_slice(),
                )
            )
        }
    };
```

`executed_arguments(declarations, resolution, written) -> Result<Vec<ArgumentValue<VariableName>>, ReaderSelectionSetError>` is change 1's gate and lowering, extracted unchanged. A loadable selection that did not resolve is `UncheckedArguments`, because its missing parameters are unknown, and its selection error is reported at its name.

`push_selection_errors` reads `selection_directive_set(selection)` and pushes `MissingArgument` only for `Ok(SelectionDirectiveSet::None(_))`.

`compose_selection` (`execution_plan.rs:234-252`) composes each value of `Executed` and each `BoundArgument::Value` of `LoadablySelected` with `compose_value`, and keeps each `Parameter`. `push_selection_set_text` (`crates/typescript_artifacts/src/names.rs:144-172`) writes `Executed` as it writes the list today and writes `LoadablySelected` as `@loadable` followed by the binding in parentheses, with `_` for a `Parameter`, so that no two selections have one text. `push_field_selections` (`execution_plan.rs:754-810`) pushes no item for a selection whose directive set is `Loadable` and does not enter its selection set, because the planner does not enter the field of a loadable selection.

mental-model.md, section "Arguments", changes its last sentence to: "Validation accepts `@disposable` or nothing on a `field` declaration, `@loadable` or nothing on a selection, and nothing on an `entity`, `struct`, `enum` or `entrypoint` declaration." Its section "Selection" gains: "A selection with `@loadable` reads the function of the selectable on the record, with the arguments that the selection supplies bound. A call of the function supplies each missing argument and executes the selection, with its selection set, on that record."

#### The plan

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// The plan that the function of a field runs on one record.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FunctionPlanKey {
    pub field: SelectableKey,
    /// The selection set of a loadable selection, on the field's target. Its
    /// variables after the field's parameters are the variables of the
    /// enclosing plan that it uses, renumbered in order of first use.
    pub nested_selection_set: Option<MemoRef<ReaderSelectionSet<PlanVariable>>>,
}

/// A step that appends the function of `plan.field` with the step's record
/// bound.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadablySelectedStep {
    pub plan: FunctionPlanKey,
    /// One item for each variable of `plan`.
    pub binding: Vec<BoundArgument<PlanVariable>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStep {
    Construct(ConstructFieldStep),
    LoadablySelected(LoadablySelectedStep),
}

/// A step that calls the function of `field`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstructFieldStep {
    pub field: SelectableKey,
    /// One value for each argument definition of `field`, in order.
    pub arguments: Vec<ArgumentValue<PlanVariable>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}
```

`ConstructFieldStep` is the struct `ExecutionPlanStep` of `execution_plan.rs:49-57` with its fields unchanged, and `ConstructStepField` below is the struct `StepField` of `execution_plan.rs:920-924` with its fields unchanged.

The step key tells the two kinds of selection apart, and the private walk types gain a variant for a loadable step.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
struct StepKey<'db> {
    field: SelectableKey,
    arguments: &'db [ArgumentValue<PlanVariable>],
}

struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    declaration_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    selected: Selected<'db>,
}

enum FieldPositions<'db> {
    Opaque(ValueIndex),
    /// `None` is the key of the value of the field without a selection set.
    To(BTreeMap<Option<&'db ReaderSelectionSet<PlanVariable>>, ValueIndex>),
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct StepKey<'db> {
    field: SelectableKey,
    arguments: StepArguments<'db>,
}

/// What a step's selections pass to its field.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum StepArguments<'db> {
    /// The values of a selection without `@loadable`. The selection sets of
    /// such selections are merged into one step.
    Executed(&'db [ArgumentValue<PlanVariable>]),
    /// A selection with `@loadable`, whose selection set is part of its
    /// function's plan.
    LoadablySelected(LoadablySelectedArguments<'db>),
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct LoadablySelectedArguments<'db> {
    binding: &'db [BoundArgument<PlanVariable>],
    selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
}

enum StepField<'db> {
    Construct(ConstructStepField<'db>),
    LoadablySelected(LoadablySelectedStep),
}

struct ConstructStepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    declaration_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    selected: Selected<'db>,
}

enum FieldPositions<'db> {
    Opaque(ValueIndex),
    /// `None` is the key of the value of the field without a selection set.
    To(BTreeMap<Option<&'db ReaderSelectionSet<PlanVariable>>, ValueIndex>),
    LoadablySelected(ValueIndex),
}
```

`StepArguments::of(selection: &'db ReaderSelection<PlanVariable>) -> StepArguments<'db>` builds the key's arguments, and `insert_selection_set` and `plan_selection_set` build every key with it. `insert_selection_set` (`execution_plan.rs:381-426`) matches the key's arguments. `Executed` keeps today's path. `LoadablySelected` builds the step with `loadably_selected_step` and inserts it under its key when the key is new. It does not call `self_selection`, `insert_selection` or `composed_selection_set`, because the step reads nothing on the record.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn loadably_selected_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    arguments: LoadablySelectedArguments<'_>,
) -> Result<LoadablySelectedStep, PlanError> {
    let target = declared_field(db, client, field.entity, field.selectable)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?
        .target;
    let parameters = arguments.binding.len();
    let (nested_selection_set, captured) = match (target, arguments.selection_set) {
        (DeclaredFieldTarget::To(_), Some(nested)) => {
            let (renumbered, captured) = capture_variables(nested, parameters);
            (pico::intern_ref(db, renumbered).wrap_some(), captured)
        }
        (DeclaredFieldTarget::Opaque, _) | (DeclaredFieldTarget::To(_), None) => {
            (None, Vec::new())
        }
    };
    LoadablySelectedStep {
        plan: FunctionPlanKey {
            field,
            nested_selection_set,
        },
        binding: arguments
            .binding
            .iter()
            .cloned()
            .chain(
                captured
                    .into_iter()
                    .map(|variable| BoundArgument::Value(ArgumentValue::Variable(variable))),
            )
            .collect(),
    }
    .wrap_ok()
}

/// Returns `selection_set` with each variable replaced by `first` plus the
/// position of its first use, and the replaced variables in that order.
fn capture_variables(
    selection_set: &ReaderSelectionSet<PlanVariable>,
    first: usize,
) -> (ReaderSelectionSet<PlanVariable>, Vec<PlanVariable>)
```

`capture_variables` walks the selection set in its map order with an `IndexSet<PlanVariable>` of the variables it has met, and maps each through the set's index. The binding has one item per parameter (`binding` in change 2), so its length is the number of the field's parameters.

The plan of a field's function is one memo, which the entrypoint's plan reads:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// The plan of the function of `key.field` on one record. The last value of
/// the plan is the value of the field, read through `key`'s selection set
/// when it has one.
#[memo]
pub fn function_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: FunctionPlanKey,
) -> Result<ExecutionPlan, PlanError>
```

Its body is the body of `entrypoint_execution_plan` (`execution_plan.rs:105-131`), which passes `None` to `insert_selection` where this passes `key.nested_selection_set.map(|nested| nested.lookup(db))`. `entrypoint_execution_plan`, keyed by `EntrypointKey` from PR 7, returns `function_execution_plan(db, client, FunctionPlanKey { field: key.field, nested_selection_set: None }).clone()`.

`walk_plans` (`execution_plan.rs:589-631`) walks function plans as it walks record plans. `WalkedPlans` gains `function_plans: IndexSet<FunctionPlanKey>`. Each plan that the walk reaches, an entrypoint plan, a record plan or a function plan, adds the `plan` of each of its `LoadablySelected` steps through `ExecutionPlan::function_plan_keys`, which is `nested_keys`'s counterpart, and `nested_keys` reads the `Construct` steps. A new memo `function_plan_keys(db, client) -> Result<Vec<FunctionPlanKey>, PlanError>` returns them as `record_plan_keys` returns record plans.

#### The generated step

`step_expression` (`crates/typescript_artifacts/src/execution_plan.rs:155-200`) matches the two variants. The `Construct` arm is today's body. The `LoadablySelected` arm prints the step with the shared `binding_expression`.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
fn loadably_selected_step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step: &LoadablySelectedStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    Expression::Object(vec![
        property("kind", Expression::String("LoadablySelectedField".to_owned()))?,
        property("plan", imports.function_plan(function_plan_file(db, step.plan.reference()))?)?,
        property(
            "binding",
            binding_expression(step.binding.as_slice(), |variable: &PlanVariable| variable.0)?,
        )?,
    ])
    .wrap_ok()
}
```

```rust
// from crates/typescript_artifacts/src/names.rs, after
/// The file of the plan of a field's function, in the field's folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct FunctionPlanFile {
    pub field: SelectableKey,
    /// The first 8 bytes of the SHA-256 of the text of the selection set,
    /// as for a record plan. `None` for the plan without a selection set.
    pub hash: Option<u64>,
}

pub(crate) fn function_plan_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &FunctionPlanKey,
) -> FunctionPlanFile;

/// `{E}/fields/{name}{parent}/execution_plan` or
/// `{E}/fields/{name}{parent}/execution_plan_{hash}`, relative to the
/// artifact folder and without an extension.
pub(crate) fn function_plan_module_path(file: FunctionPlanFile) -> String;

/// `{E}__{name}{parent}__execution_plan` or
/// `{E}__{name}{parent}__execution_plan_{hash}`.
pub(crate) fn function_plan_alias(file: FunctionPlanFile) -> Result<Identifier, IdentifierError>;
```

The folder and the name prefix are those of question 6 of iso-types-integration.md, so the plan of `Option<Cursor>.after` is `Option/fields/after$Cursor/execution_plan.ts`, imported as `Option__after$Cursor__execution_plan`. `ModuleImports::function_plan(file: FunctionPlanFile) -> Result<Expression, IdentifierError>` imports the default export of that module under that alias. `execution_plan_module` takes the plan and the path in place of the entrypoint, and `function_plan_artifact(db, client, key: FunctionPlanKey)`, a memo, writes the module of `function_execution_plan` at `function_plan_module_path`. `generate_artifacts` (`crates/typescript_artifacts/src/lib.rs:53-98`) writes one function plan artifact for each key of `function_plan_keys`, after the record plans.

#### The runtime step

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep
  | LoadablySelectedFieldStep;

type ConstructStep = Exclude<ExecutionPlanStep, LoadablySelectedFieldStep>;

/**
 * Appends the function of a field selected with `@loadable`, with the record
 * bound. A call runs `plan` on the record and returns the value in a pair
 * with a cleanup, which the caller owns.
 */
type LoadablySelectedFieldStep = {
  readonly kind: 'LoadablySelectedField';
  readonly plan: () => ExecutionPlan;
  readonly binding: Binding;
};
```

`runPlan` (`executionPlan.ts:218-291`) builds the input of each step before its `switch` today. A `LoadablySelectedField` step has no `data` and no `args`, so the input moves into `fieldInput`, which each `Construct` case calls:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
function runPlan(
  plan: ExecutionPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<unknown>> {
  const values: Array<unknown> = [];
  const cleanups: Array<CleanupFn> = [];
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructField': {
        const constructedField = (step.field as FieldFn<FieldInput, unknown>)(
          fieldInput(step, values, variables, record),
        );
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructDisposableField': {
        const [constructedField, cleanup] = (
          step.field as DisposableFieldFn<FieldInput, unknown>
        )(fieldInput(step, values, variables, record));
        cleanups.push(cleanup);
        if (step.selectedWithoutSelectionSet) {
          values.push(constructedField.noSelectionSet());
        }
        if (step.nested != null) {
          cleanups.push(
            pushSelectionSetResults(
              values,
              constructedField,
              step.nested,
              variables,
            ),
          );
        }
        break;
      }
      case 'ConstructOpaqueField': {
        values.push(
          (step.field as OpaqueFieldFn<FieldInput>)(
            fieldInput(step, values, variables, record),
          ),
        );
        break;
      }
      case 'ConstructDisposableOpaqueField': {
        const [value, cleanup] = (
          step.field as DisposableOpaqueFieldFn<FieldInput>
        )(fieldInput(step, values, variables, record));
        cleanups.push(cleanup);
        values.push(value);
        break;
      }
      case 'LoadablySelectedField': {
        const fieldFunction = bindField(step.plan, step.binding, variables);
        values.push((...parameters: ReadonlyArray<unknown>) =>
          fieldFunction(record, ...parameters),
        );
        break;
      }
    }
  }
  return [
    values,
    function dispose() {
      disposeInReverse(cleanups);
    },
  ];
}

function fieldInput(
  step: ConstructStep,
  values: ReadonlyArray<unknown>,
  variables: Variables,
  record: unknown,
): FieldInput {
  return {
    data: step.data == null ? null : selectionData(step.data, values),
    parameters: substitute(step.args, variables),
    self: record,
  };
}
```

The step pushes no cleanup. The cleanup of each call belongs to its caller.

#### The param type

PR 7 builds the readers of the param type from the selection checks, so `selected_type` (`crates/typescript_artifacts/src/param_type.rs:126-165`) receives the `SelectionResolution` of each selection (open question 5). `selected_type` becomes `executed_type` with its body unchanged, and `selected_type` matches the selection's arguments.

```rust
// from crates/typescript_artifacts/src/param_type.rs, after
fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    resolution: &SelectionResolution,
    selection: &ReaderSelection<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    let executed = executed_type(db, client, parent, resolution, selection, imports)?;
    match selection.arguments.reference() {
        SelectionArguments::Executed(_) => executed.wrap_ok(),
        SelectionArguments::LoadablySelected(_) => TypeScriptType::Function(
            FunctionType {
                params: call_parameters(resolution.missing_arguments.as_slice(), imports)?,
                return_type: imports.item_cleanup_pair(executed)?,
            }
            .boxed(),
        )
        .wrap_ok(),
    }
}
```

`SelectionResolution` and its fields become `pub`, because `typescript_artifacts` reads them.

#### Tests

- `crates/isograph_compiler`, planner: a loadable selection and a selection without `@loadable` of one field on one record are two steps. Two loadable selections with equal arguments under two aliases are one step whose value both aliases read. `presidentsAfter(_, first) @loadable` inside `field Root.List(first: Number)` gives the binding `[Parameter(0), Value(Variable(0))]`. A field that selects itself with `@loadable` plans without error.
- `crates/isograph_compiler`, errors: `president(_) @loadable` reports nothing, and `neighbor("1", _) @loadable` reports `LiteralMismatch` at `"1"`.
- `crates/typescript_artifacts`: a loadable selection's param type is a function type whose parameters are the missing parameters with their substituted types (`find(_, 0) @loadable` in `field Page<Number>.NumberSearch` gives `(item: number) => ...`), and a loadable selection with a selection set writes `execution_plan_<hash>.ts` in the field's folder.
- `libs/isograph-runtime/test`: a `LoadablySelectedField` step calls no field during `runPlan`. A call of the appended function constructs the field on the step's record, and the plan's cleanup does not run the call's cleanup.

### 4. The demo: "Reveal fun fact"

The button lives in the Gallery, under the nameplate of the president on show, inside the read of `data.president` that exists (`demos/presidents/src/application/pages/GalleryPage.tsx:63-79`), so it needs no new `Suspense` boundary. A card of the predecessor or the successor is itself a `<button>`, and a button inside it would be invalid HTML.

#### The endpoint

```ts
// from demos/presidents/src/data-layer/fakeEndpoint.ts, before
type Route = {
  readonly pattern: RegExp;
  readonly answer: (parameter: number) => FakePresident | null;
};
...
function respond(url: string): FakePresident | null {
```

```ts
// from demos/presidents/src/data-layer/fakeEndpoint.ts, after
/** A fun fact about each president, by number. */
const funFacts: ReadonlyMap<number, string> = new Map([
  [
    1,
    'George Washington is the only president whom the Electoral College elected unanimously, and it did so twice.',
  ],
  [
    2,
    'John Adams was the first president to live in the White House, from November 1800.',
  ],
  [
    3,
    'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  ],
  [
    4,
    'James Madison, at five feet four inches, was the shortest president.',
  ],
  [
    5,
    'James Monroe died on July 4, 1831, as John Adams and Thomas Jefferson had five years earlier.',
  ],
  [
    6,
    'John Quincy Adams was the first president whose father had also been president.',
  ],
  [7, 'Andrew Jackson killed Charles Dickinson in a duel in 1806.'],
  [
    8,
    'Martin Van Buren was the first president born a citizen of the United States.',
  ],
  [
    9,
    'William Henry Harrison died a month after his inauguration, the shortest presidency.',
  ],
  [10, 'John Tyler had fifteen children, more than any other president.'],
  [11, 'James K. Polk promised to serve one term, and he kept the promise.'],
  [
    12,
    'Zachary Taylor had never voted in a presidential election before he won one.',
  ],
  [13, 'Millard Fillmore was the last president of the Whig Party.'],
  [14, 'Franklin Pierce affirmed his oath of office instead of swearing it.'],
  [15, 'James Buchanan is the only president who never married.'],
  [16, 'Abraham Lincoln is the only president who held a patent.'],
  [17, 'Andrew Johnson was the first president to be impeached.'],
  [18, 'Ulysses S. Grant was born Hiram Ulysses Grant.'],
  [
    19,
    'Rutherford B. Hayes had the first telephone installed in the White House.',
  ],
  [20, 'James A. Garfield was the last president born in a log cabin.'],
  [
    21,
    'Chester A. Arthur hired Louis Comfort Tiffany to redecorate the White House.',
  ],
  [
    22,
    'Grover Cleveland is the only president who married in the White House, in 1886.',
  ],
  [
    23,
    'Benjamin Harrison was the first president with electric lighting in the White House.',
  ],
  [
    24,
    'Grover Cleveland was the first president to serve two terms that were not consecutive.',
  ],
  [
    25,
    'William McKinley campaigned in 1896 from the front porch of his house in Canton, Ohio.',
  ],
  [
    26,
    'Theodore Roosevelt was the first American to win a Nobel Prize, the Peace Prize of 1906.',
  ],
  [
    27,
    'William Howard Taft later served as Chief Justice, the only person to hold both offices.',
  ],
  [28, 'Woodrow Wilson is the only president who earned a PhD.'],
  [29, 'Warren G. Harding was the first sitting senator elected president.'],
  [30, 'Calvin Coolidge was born on July 4, 1872.'],
  [31, 'Herbert Hoover gave his presidential salary to charity.'],
  [32, 'Franklin D. Roosevelt is the only president elected four times.'],
  [33, 'The S in Harry S. Truman does not stand for a name.'],
  [
    34,
    'Dwight D. Eisenhower had a putting green installed outside the Oval Office.',
  ],
  [35, 'John F. Kennedy, at 43, was the youngest person elected president.'],
  [36, 'Lyndon B. Johnson took the oath of office aboard Air Force One.'],
  [
    37,
    "Richard Nixon was the first president to visit the People's Republic of China.",
  ],
]);

type Route = {
  readonly pattern: RegExp;
  readonly answer: (parameter: number) => unknown;
};

// A predecessor or a successor is a request for the relationship: the caller
// does not compute the other president's number.
const routes: ReadonlyArray<Route> = [
  { pattern: /^\/presidents\/(\d+)$/, answer: presidentWithNumber },
  {
    pattern: /^\/presidents\/(\d+)\/predecessor$/,
    answer: (number) => presidentWithNumber(number - 1),
  },
  {
    pattern: /^\/presidents\/(\d+)\/successor$/,
    answer: (number) => presidentWithNumber(number + 1),
  },
  {
    pattern: /^\/presidents\/(\d+)\/fun-fact$/,
    answer: (number) => funFacts.get(number) ?? null,
  },
];

function respond(url: string): unknown {
```

The facts were written from memory for this doc. The change that adds them checks each against a source.

#### The field

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const funFact = iso(`
  field President.funFact @disposable {
    number
  }
`)(({ data }) => {
  const [wrapper, cancel] = fetchDisposable<string | null>(
    `/presidents/${data.number}/fun-fact`,
  );
  return [
    wrapper,
    function cleanup() {
      log('destroying', 'President.funFact');
      cancel();
    },
  ];
});
```

#### The component field

```tsx
// from demos/presidents/src/application/components/FunFact.tsx
import { Suspense, useEffect, useState } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

// A click requests this president's fun fact, and the fact takes the
// button's place. The request belongs to this component: it is cancelled
// when the component unmounts before the response.
export const FunFact = iso(`
  field President.FunFact {
    funFact @loadable
  }
`)(({ data }) => {
  log('constructing', 'President.FunFact');
  return function FunFactComponent() {
    const [loaded, setLoaded] = useState<ReturnType<
      typeof data.funFact
    > | null>(null);

    useEffect(() => loaded?.[1], [loaded]);

    if (loaded == null) {
      return (
        <p className="fun-fact">
          <button
            type="button"
            className="step"
            onClick={() => setLoaded(data.funFact())}
          >
            Reveal fun fact
          </button>
        </p>
      );
    }
    return (
      <Suspense
        fallback={<p className="fun-fact fun-fact-pending">Loading…</p>}
      >
        <ReadPromiseWrapper wrapper={loaded[0]}>
          {(fact) => (
            <p className="fun-fact">{fact ?? 'No fun fact is on file.'}</p>
          )}
        </ReadPromiseWrapper>
      </Suspense>
    );
  };
});
```

The state is `null` before the click and the pair after it. A pair is never `null`, so `null` has one meaning here.

#### The page

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx, before
    president(number) {
      TabTitle
      Portrait
      Nameplate
    }
  ...
                    <>
                      <Frame>
                        <president.Portrait width={272} />
                      </Frame>
                      <president.Nameplate />
                    </>
```

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx, after
    president(number) {
      TabTitle
      Portrait
      Nameplate
      FunFact
    }
  ...
                    <>
                      <Frame>
                        <president.Portrait width={272} />
                      </Frame>
                      <president.Nameplate />
                      <president.FunFact />
                    </>
```

#### Styles

```css
/* from demos/presidents/src/styles.css, after */
/* A fun fact under the nameplate, and the button that reveals it. */
.fun-fact {
  margin: 0.9rem auto 0;
  max-width: 22rem;
  text-align: center;
}

.frame-pending .frame-note,
.lineage-pending,
.face-pending,
.fun-fact-pending {
  animation: waiting 1.6s ease-in-out infinite;
}
```

The second rule is the rule at `styles.css:405-409` with `.fun-fact-pending` added.

#### Generated files

The compiler writes these files after the change.

- `President/fields/funFact/output_type.ts` and `param_type.ts`, as for any field, and `President/fields/funFact/execution_plan.ts`, the plan of its function. No `President/entrypoints/funFact`, because no literal names an entrypoint of `funFact`.
- `President/fields/FunFact/output_type.ts` and `param_type.ts`, whose `funFact` property decision 2 shows.
- A President record plan under `Root.GalleryPage` that replaces the one written before the change, with the two new steps below. Its name is the hash of its new text.
- New `Root/entrypoints/GalleryPage/execution_plan.ts`, `Root/fields/GalleryPage/param_type.ts` and `iso.ts`.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, President/fields/funFact/execution_plan.ts
import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  funFact as President__funFact__resolver,
  number as President__number__resolver,
} from '../../../../data-layer/fields';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructField',
    field: President__number__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: true,
    nested: null,
  },
  {
    kind: 'ConstructDisposableOpaqueField',
    field: President__funFact__resolver,
    args: [],
    data: [
      {
        alias: 'number' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
```

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs, the new steps of the President record plan under Root.GalleryPage
import President__funFact__execution_plan from '../fields/funFact/execution_plan';
import { FunFact as President__FunFact__resolver } from '../../../application/components/FunFact';
...
    {
      kind: 'LoadablySelectedField',
      plan: President__funFact__execution_plan,
      binding: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: President__FunFact__resolver,
      args: [],
      data: [
        {
          alias: 'funFact' as SelectionName,
          valueIndex: 9,
        },
      ],
    },
```

The value index of the function is the position of the `LoadablySelectedField` step's value among the record plan's values, which the compiler computes.

#### The compile test

`the_presidents_demo_has_no_errors_and_generates_its_artifacts` (`crates/isograph_cli/src/compile.rs:801`) gains `application/components/FunFact.tsx` among its sources after `Lineage.tsx`, and `President/fields/funFact/execution_plan.ts` among its written paths.

## Properties this changes

- The language gains the placeholder `_` as a whole argument, an argument list on an entrypoint literal, and `@loadable` on a selection. `_` cannot name a parameter.
- Positional-arguments decision (d), "no omission", holds only for selections without `@loadable`.
- The parser's `Argument` changes from a struct with one field to an enum with `Value` and `Placeholder`. `IsographResolutionNode::Argument` and `ArgumentPath` are replaced by `Placeholder` and `PlaceholderPath`, and `NonConstantValueParent::Argument` holds the slot path. `EntrypointDeclaration` gains `arguments`.
- `iso_types::Selection.arguments` changes from `Vec<Value>` to `Vec<WrittenArgument>`. `check_arguments` returns `ArgumentCheck`, the errors and the missing parameters, in place of `Vec<ArgumentListError>`, and `ArgumentListError` loses `MissingArgument`, which `IsoTypeError::MissingArgument` reports for a selection without `@loadable`. The message of `SelectionArgumentCountMismatch` no longer names the selection. The tests of `iso_types_tests` that assert `MissingArgument` assert `missing` instead.
- `SelectionResolution` gains `missing_arguments` and becomes `pub`. `entrypoint_check` checks the arguments of an entrypoint literal, and `iso_type_errors_in_file` reports its errors.
- `ReaderSelection.arguments` changes from `Vec<ArgumentValue<T>>` to `SelectionArguments<T>`. An unknown directive on a selection makes the enclosing field's reader selection set an error, and so its plan and param type.
- The planner's `StepKey` holds `StepArguments` in place of a slice. The private `StepField` becomes an enum whose `Construct` variant holds the struct, renamed `ConstructStepField`.
- The public `ExecutionPlanStep` becomes an enum with `Construct(ConstructFieldStep)` and `LoadablySelected(LoadablySelectedStep)`. `ConstructFieldStep` is the struct under a new name, and every reader of a step's fields matches the variant.
- `entrypoint_execution_plan` reads `function_execution_plan`.
- `@isograph/runtime` exports `bindField` and `type Binding`, and no longer exports `executeEntrypoint`. A plan has a fifth step kind, `'LoadablySelectedField'`.
- Every `entrypoint.ts` calls `bindField` and writes the parameters' tuple inline. An entrypoint whose literals bind arguments exports `bound` from its `entrypoint.ts`. The transforms import `bound` for a literal with an argument list.
- A field's folder gains `execution_plan.ts` when some plan selects the field loadably, and `execution_plan_<hash>.ts` for each loadable selection of it with a selection set.
- `CallExpression` gains `type_args`, `IndexedAccess.index` becomes `IndexedAccessIndex`, `PropertyName` becomes an enum with `Quoted`, and `TypeScriptItem` gains `ExportedConst`.

## Open questions

Each states the options, what each changes and breaks, and the option this doc holds until the owner answers.

1. The renames that the two kinds of step bring. The public `ExecutionPlanStep` struct becomes `ConstructFieldStep`, with `ExecutionPlanStep` the enum of the two step kinds, and the private `StepField` struct becomes `ConstructStepField` under the enum `StepField`. AGENTS.md asks for a new distinction in the existing names. Held: the enums, because a loadable step has no `arguments`, `directive_set`, `data` or `target`, and a variant of `ExecutionPlanStepTarget` would leave those fields on a step that cannot use them. `ConstructFieldStep` is the runtime's name for the same step (`libs/isograph-runtime/src/executionPlan.ts:26`). The alternative keeps the struct names and adds `LoadablySelected` to `ExecutionPlanStepTarget`, with `arguments` holding the binding's values and `data` always `None`.
2. Where the plan of a loadable selection lives. Held: in the field's folder, `{E}/fields/{name}{parent}/execution_plan.ts`, keyed by `FunctionPlanKey`, because a loadable step knows its field and not its record type, and the plan does not depend on type arguments. A field that has an entrypoint literal and a loadable selection then has one plan in two files. Option (b) moves every entrypoint's `execution_plan.ts` into the field's folder, so that `entrypoint.ts` in `{Type}/entrypoints/{name}{arguments}` imports the field's plan and one file serves both. It reverses the part of E7 and PR 7 that puts `execution_plan.ts` in the entrypoint's folder, and changes the files that E7 moved. Option (c) uses the entrypoint's folder of the loadable selection's record type and type arguments, as upstream generates the entrypoint artifact of a loadably selected field. The planner then needs each loadable selection's record type, which `ReaderSelection` does not hold, and a record type inside a generic field holds the enclosing field's type parameters, which the folder encoding of question 8 of iso-types-integration.md has no form for.
3. The message of an extra argument at an entrypoint. `SelectionArgumentCountMismatch` says "this selection passes 2", and an entrypoint reports it from change 2 on. Held: the message becomes "The field takes 1 argument, and 2 are passed.", which reads true at both, at the cost of the message text that the tests of #1206 and of `iso_type_errors.rs` assert and of "1 are passed" for a field without parameters. The alternatives are the text as it is, which is wrong at an entrypoint, and a second error type for entrypoints, which breaks "the same errors that selection arguments use".
4. Type arguments of a loadable selection. Held: a loadable selection writes every own type argument, and its function is not generic in TypeScript. The owner's rule is that nothing is inferred, a selection has no expected type for its own type arguments (iso-types.md, "Values"), and the record under a selection with `to` depends on the type arguments, so a nested selection set needs them. The alternative leaves an own type argument to the call, `lookup @loadable` giving `<T>(id: Id<T>) => ...`. It adds a placeholder for type arguments, a generic function type to `module.rs`, and a plan for a selection set whose record type is unknown, and TypeScript infers `T` from the call's argument.
5. Coordination with PR 7. PR 7 resolves an entrypoint literal without naming the memo, converts the literal without naming the function, and builds the param type's readers from the selection checks without stating how a reader receives a selection's resolution. Held: this doc names them `entrypoint_check`, `written_entrypoint` and a `resolution: &SelectionResolution` parameter of `selected_type`, and PR 7 adopts those names and shapes. The alternative is to rename them here to whatever PR 7 ships.
6. `check_arguments` returns the missing parameters next to its errors. Held: `ArgumentCheck`, because the missing parameters are an error to one reader and the call's typed parameters to two others, and the types after substitution exist only in the check. It changes the return type of `check_arguments` in #1206, moves the missing-argument error and its message from `iso_types` to `IsoTypeError`, and changes the tests of `iso_types_tests` that assert `MissingArgument`. Option (b) keeps `check_arguments` and its `MissingArgument` error, and the loadable selection and the entrypoint filter that variant out of the list they read, which is the case of a function that inspects one variant of a value it passes on. They then need the substituted parameter types from `resolve_selection` as well. Option (c) adds a second function to `iso_types` for bound argument lists, which walks the values as `check_arguments` does.
7. The parser's `Argument` as an enum. Held: `Argument::Value` and `Argument::Placeholder`, so that `_` exists only as a whole argument. The alternative adds `NonConstantValue::Placeholder`, which leaves `Argument` a struct and lets the type hold `_` inside an object, a list or a payload, which the check then rejects.
8. Placeholders or trailing omission only (decision 3). Held: both. Trailing omission alone needs no parser change and no reserved name, and it cannot bind `first` in `presidentsAfter(after, first)` without reordering the field's parameters.
9. How a transform finds a bound entrypoint. Held: `entrypoint.ts` exports `bound`, keyed by the literal's argument text, and a transform indexes it with the text it reads. Two literals that differ only in whitespace inside the parentheses get two keys and two overloads. The formatter writes an argument list one argument per line with a trailing comma, so a formatted literal's key holds its line breaks and indentation, `'(\n    1,\n  )'`, and the key of an unformatted literal of the same arguments differs. The alternative is one file per binding, named by a hash, which a transform can compute only by parsing and normalizing the arguments, so the Babel plugin would need a port of the iso argument grammar.
10. A reader for a bound entrypoint literal. The demo's entrypoints bind nothing, so after change 2 only tests use `entrypoint E.f(1)`. Held: change 2 ships with the tests as the bound form's only reader, because the owner asked for the form. The alternative gives the demo a use, such as `entrypoint Root.neighbor(_, Neighbor.Predecessor)` for a page of the predecessor, or holds the bound form back until an application needs it.
11. `executeEntrypoint` leaves the exports of `@isograph/runtime`. react-api.md's "Today" quotes the generated call of it, and its snippets compile against the generated function type, which change 2 keeps. Held: the export goes, because no generated module calls it.
12. A loadable selection with a selection set captures enclosing variables by renumbering them after the field's parameters (decision 4). Held: renumbering, because the plan of the function then depends only on the selection set, and two parents that pass different values share it. The alternative composes each enclosing value into the selection set as a literal at compile time, which is impossible for a variable whose value is known only when the parent executes.
13. The variable type of an entrypoint's binding. Held: `BoundArgument<Infallible>`, so that the type states that an entrypoint's values hold no variable and `binding_expression` needs no index for one. It needs `literal_value`, a walk that fails on a variable, which the check has reported as `UnknownVariable`. AGENTS.md questions `Infallible` as an error type, and here it is the variable type of a value. The alternative keeps `BoundArgument<VariableName>`, and the printer then has an arm for a variable that it cannot print, which is the state that `Infallible` rules out.
14. Where the button lives. Held: under the nameplate in the Gallery's figure. The alternative is under the Stepper, with a `Suspense` boundary of its own, as react-api.md question 7 proposes for `LineageButton`.
