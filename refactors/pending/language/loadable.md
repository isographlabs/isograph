# `@loadable` selections, missing arguments and entrypoints with bound arguments

A selection marked `@loadable` gives the parent the function of the selected field with the record bound, instead of the field's value. Calling the function executes the field on that record and returns `[value, cleanup]`, and the caller owns the cleanup. An entrypoint literal is the same function without the record bound: `` iso(`entrypoint Root.president`) `` takes the record and every argument, and `` iso(`entrypoint Root.president(1)`) `` takes the record only. An argument that a selection or an entrypoint literal does not supply becomes a parameter of the function, in the order of the field's argument definitions. An executed selection that does not supply an argument is a validation error.

The first consumer is a "Reveal fun fact" button in the Gallery of the presidents demo. The field `President.funFact` sends its own request to the fake endpoint. The component field `President.FunFact` selects `funFact @loadable` and calls it when the button is clicked.

Upstream paths are under `../isograph` at `262ee53df`. [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md) defines entity, selectable, selection, field and entrypoint.

## The owner's decisions

These are decided and are not open.

1. A `@loadable` selection gives the parent the unapplied function of the field with the record bound.
2. An argument that a selection omits becomes a required parameter of the function. Missing arguments land first, as a prefactor that ships without `@loadable`.
3. Nothing restricts what can be marked `@loadable`. Any selection can carry it, whatever the field, with or without a selection set and with or without arguments.
4. An entrypoint and a loadable selection share one mechanism and one code generator. `entrypoint Root.president` takes the record and then every argument. `entrypoint Root.president(1)` binds the first argument and takes the record and then the remaining arguments. The record stays the first parameter of an entrypoint's function, `null` included (react-api.md). A loadable selection's function has the record already bound.

## What the user writes

```text
// from demos/presidents/src/application/components/FunFact.tsx, the iso literal
field President.FunFact {
  funFact @loadable
}
```

The function of `President.FunFact` receives `data.funFact: (...parameters: readonly []) => ItemCleanupPair<PromiseWrapper<string | null>>`. `funFact` declares no argument, so the function takes none.

A selection can supply some arguments and leave others to the call. `_` is a placeholder for an argument that the call supplies, and every position after the last written argument is missing too. Take a pagination field that declares `Root.presidentsAfter(after: Cursor, first: Int)`.

```text
// from an application's iso literal
field Root.PresidentsList(first: Int) {
  presidents(first)
  nextPage: presidentsAfter(_, first) @loadable
}
```

`data.nextPage` is `(...parameters: readonly [after: typeof Cursor__entity]) => ItemCleanupPair<...>`. `first` is bound when the parent is constructed, and the caller passes `after`.

An entrypoint literal binds arguments the same way. The record is not bound, so it stays the first parameter.

```tsx
// from an application's source file
const loadPresident = iso(`entrypoint Root.president`);
// (record: null, number: number) => ItemCleanupPair<PromiseWrapper<boolean>>
const loadFirstPresident = iso(`entrypoint Root.president(1)`);
// (record: null) => ItemCleanupPair<PromiseWrapper<boolean>>
```

An executed selection that leaves an argument missing is an error.

```text
// from an application's iso literal
field Root.Page {
  president(_)
}
```

Validation reports "`Root.president` declares `number`, and this selection does not pass it." on the `_`.

## What the user of the demo sees

The Gallery shows a button labelled "Reveal fun fact" under the nameplate of the president on show. Opening `#/gallery/3` writes no request for a fun fact. The log has `constructing President.FunFact` once the president's record has arrived.

A click on the button writes `constructing President.number` and `request start /presidents/3/fun-fact`. The button is replaced by "Loading…", which pulses as the other pending texts do. Between 300 and 1000 ms later the log writes `request end /presidents/3/fun-fact`, and the text "Thomas Jefferson wrote his own epitaph, and it does not mention that he was president." replaces "Loading…".

A step to No. 4 destroys the Gallery page of No. 3, and its `FunFact` component unmounts. The log writes `destroying President.funFact` among the page's `destroying` entries, and also `request cancelled /presidents/3/fun-fact` when the step happens before the response. The Gallery of No. 4 shows the button again. This order was read from the code and was not observed in a browser.

## The mechanism

A field's function, with some of its arguments bound, is a plan and a binding.

- The plan is the plan of the field on one record, with one variable for each argument definition of the field, in declared order. For a selection without a selection set it is the plan that `entrypoint E.f` runs today, `<E>/fields/<f>/execution_plan.ts`, whose step for the field passes `{ kind: 'Variable', index: i }` at position `i`.
- The binding has one item for each variable of the plan. An item is a value, which may be a variable of the enclosing plan, or the parameter of the call at an index.
- `bindField(plan, binding, variables)` in `@isograph/runtime` substitutes the values of the binding against `variables`, the variables of the enclosing execution, and returns `(record, ...parameters) => [value, cleanup]`. A call fills each `Parameter` item from `parameters` and runs the plan on `record`.

An entrypoint literal calls `bindField` in its generated module with the enclosing variables `[]`, because an entrypoint literal has no enclosing field. A loadable selection becomes a step whose value is the result of `bindField` with the step's record bound. Both take the binding from one compiler function, `SelectionArguments::binding`, and both print it with one TypeScript generator function, `binding_expression`. Both type the parameters with one generator function, `call_parameters_type`.

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Root/fields/president/entrypoint.ts
import { bindField } from '@isograph/runtime';
import type {
  Int as Int__entity,
  Root as Root__entity,
} from '../../../../data-layer/entities';
import type { Root__president__constructed_field } from './output_type';
import executionPlan from './execution_plan';

export default bindField<
  typeof Root__entity,
  readonly [number: typeof Int__entity],
  ReturnType<typeof Root__president__constructed_field.noSelectionSet>
>(executionPlan, [{ kind: 'Parameter', index: 0 }], []);

export const bound = {
  '(1)': bindField<
    typeof Root__entity,
    readonly [],
    ReturnType<typeof Root__president__constructed_field.noSelectionSet>
  >(executionPlan, [{ kind: 'Literal', value: 1 }], []),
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

`President__funFact__execution_plan` is the default export of `President/fields/funFact/execution_plan.ts`, which the generator writes with the same function that writes `Root/fields/president/execution_plan.ts` for the entrypoint above.

## Decisions traced

Each item states upstream's behavior first, then the options, what each changes, and the option this doc holds.

### 1. Step 0: the demo without compiler work

Upstream has no counterpart. Upstream's user would select `funFact @loadable` (`../isograph/docs-website/docs/loadable-fields.md:37-56`).

The demo could ship first without any compiler change. The component field `President.FunFact` would read `self`, keep `` iso(`entrypoint President.funFact`) `` and call it with `self` in the click handler. A component field's function receives `{ data, parameters, self }`, and `self` is the president's record (`libs/isograph-runtime/src/executionPlan.ts:226-230`). The entrypoint artifact generator takes any entity's record type (`crates/typescript_artifacts/src/entrypoint.rs:56`), and no assertion covers a generated entrypoint of a field on `President` today (`crates/isograph_cli/src/compile.rs:847-860`).

- Option (a): step 0 ships first and `@loadable` replaces it. The demo gets the button before the compiler work, and change 4 shrinks to two lines. The code of step 0 is deleted one change later.
- Option (b), held: step 0 does not ship. Change 4 is the demo with `@loadable`. Its compile test asserts `President/fields/funFact/execution_plan.ts`, a plan of a field on an entity other than `Root`, which closes the gap that react-api.md question 6 names. Step 0 stays available if change 3 stalls.

The reason for (b) is that the owner ordered the demo last and step 0 has no reader once change 4 lands.

### 2. The value of a loadable selection and its type

Upstream gives a `LoadableField`, `(args, fetchOptions) => [StableId, Factory<FragmentReference>]` (`../isograph/libs/isograph-react/src/core/reader.ts:171-183`). The reader builds it from the record's id and the selection's arguments (`../isograph/libs/isograph-react/src/core/read.ts:308-340`). The param type is `LoadableField<<E>__<f>__param, <E>__<f>__output_type, Omit<...>>` (`../isograph/crates/artifact_content/src/generate_updatable_and_parameter_type.rs:616-650`).

i2 gives the function itself: `(...parameters) => ItemCleanupPair<T>`. `T` is the type that the same selection without `@loadable` has in the param type. This deviates from upstream for three reasons. The stable id exists for upstream's suspense cache, and react-api.md section 4 identifies an execution by its list of function and parameters, so the function's identity serves. `fetchOptions` configures a network request, and the core has none (mental-model.md, "Where entities and selectables come from"). The factory exists so that the hook decides when to execute, and the caller of the function decides that directly.

The param type writes the function type directly, with the type of the selection without `@loadable` as the item of `ItemCleanupPair`.

```ts
// generated by crates/typescript_artifacts/src/param_type.rs, President/fields/FunFact/param_type.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { President as President__entity } from '../../../../data-layer/entities';
import type { President__funFact__output_type } from '../../../President/fields/funFact/output_type';

export type President__FunFact__param = {
  readonly data: {
    readonly funFact: (
      ...parameters: readonly []
    ) => ItemCleanupPair<President__funFact__output_type>;
  };
  readonly parameters: readonly [];
  readonly self: typeof President__entity;
};
```

`President__funFact__output_type` is `ReturnType<typeof resolver>[0]` for a field declared without `to` and with `@disposable` (`crates/typescript_artifacts/src/output_type.rs:79-101`), which is `PromiseWrapper<string | null>`.

The function is created once per execution of its step, so `data.funFact` has one identity for the life of the parent's execution.

### 3. Arguments

Upstream lets a loadable selection omit any argument by name (`../isograph/crates/isograph_schema/src/validate_use_of_arguments.rs:161-164`, `../isograph/crates/isograph_schema/src/variable_context.rs:47-48`). The selection's arguments are bound, and the call supplies the others as an object (`../isograph/libs/isograph-react/src/core/read.ts:320-328`). i2's arguments are positional ([positional-arguments.md](../../past/positional-arguments.md) section 2), and today every selection passes every argument (its section 3, decision (d)). The owner's decision 2 replaces decision (d) for the selections whose value is a function. Which positions a selection can leave missing is the question. The pagination field `Root.presidentsAfter(after: Cursor, first: Int)` is the test case: `first` is bound in the selection and `after` comes from the call.

- Option (a): trailing omission only. A selection writes the first `k` arguments, and positions `k` and later are missing. `presidentsAfter(first)` cannot express the case, because `first` is in position 1. The field's author reorders the definitions to `(first: Int, after: Cursor)`, and every selection of the field changes. Two callers that bind different subsets, one binding `first` and another binding `after`, cannot both be served by one order. The representation stays `Vec<ArgumentValue>`, and validation compares counts as today.
- Option (b), held: trailing omission and the placeholder `_`. `presidentsAfter(_, first) @loadable` binds `first` and leaves `after` to the call. Trailing omission is still needed, because the owner's `entrypoint Root.president` writes no argument list. `_` follows Scala's placeholder syntax for partial application (`f(_, 10)`) and the placeholders of lodash's `_.partial` and Ramda's `R.__`. Its costs are these. `_` becomes a reserved name, so an argument definition named `_` is rejected as `true`, `false` and `null` are. The parser's `Argument` becomes an enum with a `Placeholder` variant. The compiler represents each position as a value or a placeholder.
- Option (c): holes written as empty positions, `presidentsAfter(, first)`. The chunker reports a comma without an item today (`CommaWithoutItem`), and a line break is also a separator, so an empty position has no visible form across lines.

(b) keeps upstream's ability to bind any subset under positional arguments. `president` and `president(_)` are the same selection: the compiler drops trailing placeholders, so the two have one representation and one step key.

A selection can bind a variable of the enclosing field, as `first` above. The step substitutes it when the parent executes, so the function closes over its value. Upstream substitutes the same variables at call time from the reader's variables (`read.ts:324-328`). The variables of one execution do not change, so the two orders give the same values.

### 4. A selection set on a loadable selection

Upstream accepts `@loadable` only on a scalar selection, and a scalar selection has no selection set. `ObjectSelectionDirectiveSet` has no `Loadable` variant (`../isograph/crates/isograph_lang_types/src/selection_directive_set.rs:7-20`). Upstream also rejects `@loadable` on a server field, an exposed field and a `__link` (`../isograph/crates/isograph_schema/src/validate_selection_sets.rs:170-220`). The owner's decision 3 removes every such restriction, and i2 has one kind of selection and no server fields.

A loadable selection with a selection set gives the function that executes the selection as a plain selection with that selection set would, on the bound record. `president(number) @loadable { Card }` gives `(...parameters: readonly []) => ItemCleanupPair<ReturnType<typeof Root__president__constructed_field.readerSelectionSet<unknown, { readonly Card: ... }>>>`.

Who supplies the selection set: the parent's literal, as for any selection. Its interaction with `ConstructedField` (`libs/isograph-runtime/src/executionPlan.ts:149-158`): the parent's plan calls none of the field's functions, because the parent's step only binds. The plan that the function runs has one step for the field, the last step of that plan. That step calls `mergedSelectionSet` with the record plan of the selection set and then `readerSelectionSet`, as an executed step with a selection set does today (`executionPlan.ts:239-248`), and the function's value is the result of `readerSelectionSet`. Without a selection set, the step calls `noSelectionSet` for a field declared with `to`, and the value is its result. For a field declared without `to`, a selection set is not read, as for an executed selection (`crates/isograph_compiler/src/execution_plan.rs:1129-1131`), and validation reports `SelectionSetOnFieldWithoutTarget` as today.

The plan of a loadable selection with a selection set is a plan of its own, because its last step differs from the plan without one. Its file is `<E>/fields/<f>/execution_plan_<hash>.ts`, where the hash is computed from the selection set's text as for a record plan (`crates/typescript_artifacts/src/names.rs:78-110`).

A selection set under a loadable selection can use variables of the enclosing field: `president(_) @loadable { Card(size) }` inside `field Root.Page(size: Int)`. The plan of the function has the field's arguments as its first variables. The compiler renumbers each enclosing variable that the selection set uses to the positions after them, in order of first use, and appends one binding item for each, whose value is the enclosing variable. The function then closes over those values as it does over bound arguments.

### 5. The plan

Upstream writes a `LoadablySelectedField` node into the parent's reader AST (`../isograph/libs/isograph-react/src/core/reader.ts:144-159`, generated at `../isograph/crates/artifact_content/src/reader_ast.rs:542-655`). The node holds the field's entrypoint artifact (`reader_ast.rs:559-565`), and upstream generates that entrypoint for every field that some literal selects loadably (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs:977-1008`, `../isograph/crates/artifact_content/src/generate_artifacts.rs:227-300`). The field's data is not part of the parent's query (`loadable-fields.md:7`).

i2 matches that structure.

- The step. A loadable selection becomes a step of kind `'LoadablySelectedField'`, upstream's name for the reader node. The step appends one value, the function. It does not call the field's function, and it does not read the field's declaration selection set, so the parent's plan constructs nothing that only the field needs.
- The plan that the function runs. It is the plan that an entrypoint of the field runs, written by the same generator, `execution_plan_module` (`crates/typescript_artifacts/src/execution_plan.rs:45-65`). The compiler writes it for each field that an entrypoint literal names or that some reachable plan selects loadably.
- Deduplication. The step key gains the selection's loadability, so a loadable selection is never one step with an executed selection of the same field. Two loadable selections of one field on one record with equal arguments and equal selection sets are one step, and their aliases read the same function. Loadable selections with different arguments or different selection sets are different steps, and when they differ only in arguments they share the plan file. Each record gets its own function, because the record is bound.
- Cleanup. A call of the function returns `[value, cleanup]`, and the caller owns the cleanup. The cleanup of the parent's execution does not include it. The function holds the plan, the binding's values and the record, and it does not hold the parent's execution, so a call after the parent's cleanup still executes, and the destruction of the parent does not destroy executions that the function started.
- A field that selects itself loadably on the same record, `field President.X { X @loadable }`, is not a self-selection error. The step needs no value of `X`, and the plan of `X` is its own plan.

### 6. Validation

Today validation accepts `@disposable` or nothing on a `field` declaration and nothing on a selection (`crates/isograph_compiler/src/validation.rs:171-189`, `:428`). The planner does not read a selection's directives.

Held: validation accepts `@loadable` or nothing on a selection, and nothing else changes in what is accepted where. `@loadable` takes no argument. Upstream's `LoadableDirectiveParameters` has `lazyLoadArtifact` (`selection_directive_set.rs:39-44`), which loads the field's JavaScript lazily. i2 has no reader for that flag, so the directive has no parameter until a change that lazy-loads artifacts adds it.

Validation on demand places each check at its reader.

- The directive set of a selection is read by `reader_selection`, because the planner and the param type generator both need to know whether a selection is loadable. An unknown directive on a selection then fails `selectable_reader_selection_set` for the enclosing field, so that field's plan and param type report it. Hover, semantic tokens, formatting and go-to-definition read the parser's types and keep working.
- Missing arguments are a question of the planner. An executed step asks for the value of every argument, and `SelectionArguments::complete` answers `Err` with the first missing one. A loadable step and an entrypoint ask for a binding, and `SelectionArguments::binding` never reports a missing argument. Validation reports the same errors for diagnostics, at the `_` or at the selection's name.

### 7. Cleanup in components, hooks and Strict Mode

Upstream gives `useImperativeLoadableField` (`../isograph/libs/isograph-react/src/loadable-hooks/useImperativeLoadableField.ts:26-50`) and `useClientSideDefer` (`../isograph/libs/isograph-react/src/loadable-hooks/useClientSideDefer.ts:17-49`). The first keeps the fragment reference in `useUpdatableDisposableState`, and the second loads during render through the suspense cache.

Held: this doc adds no hook. The demo's component executes in the click handler, keeps the pair in state and calls the cleanup in an effect, which is the pattern of `demos/presidents/src/application/App.tsx:123-135`. The execution starts in an event handler, so no render executes it, nothing needs a temporary retain, and a discarded render cannot leave an execution without an owner.

Strict Mode is off in the demo (`demos/presidents/src/main.tsx:9-11`), and this pattern does not depend on it being off. React runs the mount effects twice under Strict Mode, and at mount the state is `null`, so the effect has no cleanup to run. The pair arrives in a later update, whose effect runs once. The click handler runs once, and it passes `setLoaded` a value, not an updater function, so React does not call anything twice. A future React that hides a subtree and runs its effects' cleanups while keeping its state, as `<Activity>` does, would destroy the execution while the pair stays in state. The demo does not use `<Activity>`.

The function has the type that react-api.md's hooks take: `entrypoint: (...parameters: TParameters) => ItemCleanupPair<TValue>`. When react-api.md's change 3 lands, `useImperativeReference(data.funFact)` replaces the state and the effect of the demo with no change to either doc, and `useLazyReference(data.funFact)` is upstream's `useClientSideDefer`. The record is bound, so `TParameters` is the tuple of missing arguments.

### 8. The invariants

- The framework stays dumb. The step of a loadable selection appends a function and never calls it. `bindField` returns what the plan's last step returns, typed by the generated type argument, and never inspects it.
- Nothing about fetching enters the core. `President.funFact` sends its request inside its own function, and its cleanup cancels it. `@loadable` defers the execution of a field, and the core does not know whether the field fetches. The plan has no step kind for a request, and the step kind `LoadablySelectedField` holds a plan and a binding.
- Where a field comes from does not matter. A loadable selection of a field that a plugin provides binds that field's plan as it binds any other.

## Changes in order

Each change ships on its own, in this order.

1. Prefactor: missing arguments. No `@loadable` and no entrypoint arguments.
2. Entrypoints with bound arguments, `bindField`, and the shared generator.
3. `@loadable` selections.
4. The demo's "Reveal fun fact".

Change 2 can land after change 1 alone, and change 3 needs both. Change 4 needs change 3.

### 1. Prefactor: missing arguments

After this change a selection represents which arguments it supplies and which it leaves missing, and every selection that leaves one missing is an error, at validation and at planning. No literal in the repository changes.

#### Grammar

```text
// from crates/isograph_parser/src/arguments.rs, the grammar that this file implements, before and after
before:  arguments := "(" [ value { separator value } ] ")"
after:   arguments := "(" [ argument { separator argument } ] ")"
         argument  := "_" | value
```

`_` is the placeholder only as a whole argument. Inside an object or a list, `_` is an identifier in value position, so it is a variable, and validation reports it as undeclared, because no argument definition can be named `_`.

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
#[resolve_position(parent_type = ArgumentPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Placeholder;

const PLACEHOLDER: &str = "_";

fn parse_argument(cursor: &mut ItemCursor<'_>) -> Result<Argument, WithSpan<AstError>> {
    let is_placeholder = cursor
        .peek()
        .is_some_and(|peek| &cursor.text()[peek.view().location.as_usize_range()] == PLACEHOLDER);
    if is_placeholder {
        let span = cursor
            .require_token(NonBracketTokenKind::Identifier, IsographSemanticToken::Keyword)
            .map_err(|()| cursor.expected(Expectation::Value))?;
        return Argument::Placeholder(Placeholder.with_span(span.location)).wrap_ok();
    }
    Argument::Value(parse_non_constant_value(cursor)?).wrap_ok()
}
```

The semantic token of `_` is `Keyword`. A position on `_` resolves to the `Placeholder`. The formatter prints `_` as written.

`Argument` changes from a struct with one field to an enum. Every reader of `argument.0` matches the two variants: `reader_selection` in `crates/isograph_compiler/src/field_declaration.rs`, `argument_value_errors` and `missing_field_arguments` in `crates/isograph_compiler/src/validation.rs`, the directive deserializer in `crates/isograph_compiler/src/directive_set.rs`, and the formatter.

#### The directive deserializer

A directive's argument list is an `ArgumentList` too, so `@disposable(_)` parses. The deserializer rejects the placeholder.

```rust
// from crates/isograph_compiler/src/directive_set.rs, before
impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        SeqDeserializer::new(
            self.0
                .into_iter()
                .map(|argument| ValueDeserializer(argument.item.0.item.reference())),
        )
        .deserialize_any(visitor)
    }
```

```rust
// from crates/isograph_compiler/src/directive_set.rs, after
impl<'de> Deserializer<'de> for DirectiveDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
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

impl<'de> IntoDeserializer<'de, DeserializationError> for ArgumentDeserializer<'de> {
    type Deserializer = Self;

    fn into_deserializer(self) -> Self {
        self
    }
}

impl<'de> Deserializer<'de> for ArgumentDeserializer<'de> {
    type Error = DeserializationError;

    fn deserialize_any<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        match self.0 {
            Argument::Value(value) => ValueDeserializer(value.item.reference()).deserialize_any(visitor),
            Argument::Placeholder(_) => {
                DeserializationError::custom("A directive argument cannot be `_`.").wrap_err()
            }
        }
    }

    fn deserialize_option<V: Visitor<'de>>(
        self,
        visitor: V,
    ) -> Result<V::Value, DeserializationError> {
        visitor.visit_some(self)
    }

    serde::forward_to_deserialize_any! {
        bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
        bytes byte_buf unit unit_struct newtype_struct seq tuple
        tuple_struct map struct enum identifier ignored_any
    }
}
```

#### The compiler's representation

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

/// The arguments of a selection, in the positions of the field's argument
/// definitions. A position after the last item is missing, as a placeholder
/// is. The last item is never a placeholder.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SelectionArguments<TVariable>(Vec<SelectionArgument<TVariable>>);

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SelectionArgument<TVariable> {
    Value(ArgumentValue<TVariable>),
    /// `_`
    Placeholder,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IncompleteArguments {
    TooMany,
    /// The first argument definition that the selection does not supply.
    Missing(VariableName),
}

impl<TVariable> SelectionArguments<TVariable> {
    pub fn new(mut written: Vec<SelectionArgument<TVariable>>) -> Self {
        let end = written
            .iter()
            .rposition(|argument| matches!(argument, SelectionArgument::Value(_)))
            .map_or(0, |last| last + 1);
        written.truncate(end);
        SelectionArguments(written)
    }

    pub fn written(&self) -> &[SelectionArgument<TVariable>] {
        self.0.as_slice()
    }
}

impl<TVariable: Clone> SelectionArguments<TVariable> {
    /// The value at the position of each of `definitions`.
    pub fn complete(
        &self,
        definitions: &[ArgumentDefinition],
    ) -> Result<Vec<ArgumentValue<TVariable>>, IncompleteArguments> {
        if self.0.len() > definitions.len() {
            return IncompleteArguments::TooMany.wrap_err();
        }
        definitions
            .iter()
            .enumerate()
            .map(|(position, definition)| match self.0.get(position) {
                Some(SelectionArgument::Value(value)) => value.clone().wrap_ok(),
                Some(SelectionArgument::Placeholder) | None => {
                    IncompleteArguments::Missing(definition.name).wrap_err()
                }
            })
            .collect()
    }
}
```

The field `SelectionArguments.0` is private, so `new` is the only constructor, and `president` and `president(_)` are equal values. `ReaderSelection` keeps its derived order. Its `arguments` compare item by item, and a selection without placeholders compares as today, so no record plan file changes its name.

`reader_selection` builds the arguments with `SelectionArguments::new`, mapping `Argument::Value` through `argument_value` and `Argument::Placeholder` to `SelectionArgument::Placeholder`.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, inside reader_selection
        arguments: SelectionArguments::new(
            selection
                .arguments
                .as_ref()
                .map_or_else(
                    || Vec::new().wrap_ok(),
                    |arguments| every_item(arguments.item.0.reference()),
                )
                .map_err(|_| ReaderSelectionSetError::Unparsed)?
                .into_iter()
                .map(|argument| match argument.item.reference() {
                    Argument::Value(value) => {
                        argument_value(value.item.reference()).map(SelectionArgument::Value)
                    }
                    Argument::Placeholder(_) => SelectionArgument::Placeholder.wrap_ok(),
                })
                .collect::<Result<Vec<_>, _>>()?,
        ),
```

`compose_selection` (`crates/isograph_compiler/src/execution_plan.rs:284-362`) composes each `Value` and keeps each `Placeholder` in its position, and it builds the result with `SelectionArguments::new`. `first_variable` runs over the values of `written()`. `wrapped_variable` (`execution_plan.rs:999-1014`) takes `&[SelectionArgument<VariableName>]` and skips placeholders without changing positions. `push_selection_set_text` (`crates/typescript_artifacts/src/names.rs:112-138`) writes `_` for a placeholder. `write_selection` in `crates/typescript_artifacts/src/iso.rs:301-310` writes `_`, and `push_argument_mismatches` (`iso.rs:205-264`) skips placeholders.

#### The planner

The step key borrows the selection's arguments, and the step owns the complete values.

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
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
struct StepKey<'db> {
    field: SelectableKey,
    arguments: &'db SelectionArguments<PlanVariable>,
}

struct StepField<'db> {
    /// One value for each argument definition of the field, in order.
    arguments: Vec<ArgumentValue<PlanVariable>>,
    directive_set: SelectableDeclarationDirectiveSet,
    declaration_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    selected: Selected<'db>,
}
```

`insert_selection_set` replaces its count comparison (`execution_plan.rs:613-628`) with `complete`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before, inside insert_selection_set
        let declared = field_argument_definitions(db, client, key.entity, key.selectable)
            .clone_err()
            .map_err(InvalidDeclarationError::Lookup)?
            .len();
        let passed = selection.arguments.len();
        if passed != declared {
            return InvalidDeclarationError::ArgumentCount(ArgumentCountError {
                field: key,
                declared,
                passed,
            })
            .to::<PlanError>()
            .wrap_err();
        }
        let step_key = StepKey {
            field: key,
            arguments: selection.arguments.as_slice(),
        };
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, inside insert_selection_set
        let definitions = field_argument_definitions(db, client, key.entity, key.selectable)
            .clone_err()
            .map_err(InvalidDeclarationError::Lookup)?;
        let arguments = selection
            .arguments
            .complete(definitions.as_slice())
            .map_err(|incomplete| match incomplete {
                IncompleteArguments::TooMany => {
                    InvalidDeclarationError::ArgumentCount(ArgumentCountError {
                        field: key,
                        declared: definitions.len(),
                        passed: selection.arguments.written().len(),
                    })
                }
                IncompleteArguments::Missing(variable) => {
                    InvalidDeclarationError::MissingArgument(MissingFieldArgument {
                        field: key,
                        variable,
                    })
                }
            })?;
        let step_key = StepKey {
            field: key,
            arguments: selection.arguments.reference(),
        };
```

`insert_selection` takes `arguments: Vec<ArgumentValue<PlanVariable>>` after `key`, passes it to `composed_selection_set` where it passes `key.arguments.to_vec()` today, and stores it in `StepField.arguments`. `steps` writes `field.arguments` into `ExecutionPlanStep.arguments` where it writes `key.arguments.to_vec()` today. `entrypoint_arguments` returns `SelectionArguments<PlanVariable>` with one `Value(Variable(i))` per definition, and `entrypoint_execution_plan` passes the same values as a `Vec` to `insert_selection`. `plan_selection_set` builds its key with `selection.arguments.reference()`.

```rust
// from crates/isograph_compiler/src/plan_error.rs, after
pub enum InvalidDeclarationError {
    #[error("{0}")]
    ArgumentCount(ArgumentCountError),
    #[error("{0}")]
    MissingArgument(MissingFieldArgument),
    #[error("{}", .0.0.message)]
    Lookup(Diagnostic),
}
```

`MissingFieldArgument` is the type that validation already reports (`crates/isograph_compiler/src/validation.rs:60-65`), so the planner's text is validation's text: "`Root.president` declares `number`, and this selection does not pass it." `ArgumentCountError` now reports only too many arguments, and its text, "Wrong number of arguments", stays true.

#### Validation

`missing_field_arguments` (`validation.rs:543-568`) reports a placeholder as well as the definitions after the last argument. A placeholder's error is placed on the `_`.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// Each argument definition that `selection` does not supply, placed on its
/// placeholder or, after the last argument, on the selection's name. Empty
/// when an argument of `selection` did not parse.
fn missing_field_arguments<'a>(
    field: SelectableKey,
    declaration: &'a SelectableDeclaration,
    selection: &'a Selection,
) -> impl Iterator<Item = WithSpan<MissingFieldArgument>> + 'a {
    selection
        .arguments
        .as_ref()
        .map_or_else(
            || Vec::new().wrap_ok(),
            |arguments| every_item(arguments.item.0.reference()),
        )
        .ok()
        .into_iter()
        .flat_map(move |passed| {
            definition_slots(declaration.variable_definitions.as_ref())
                .iter()
                .enumerate()
                .filter_map(move |(position, definition)| {
                    let location = match passed.get(position) {
                        None => selection.name.location,
                        Some(argument) => match argument.item.reference() {
                            Argument::Value(_) => return None,
                            Argument::Placeholder(placeholder) => placeholder.location,
                        },
                    };
                    let definition = definition.item.as_ref().ok()?;
                    MissingFieldArgument {
                        field,
                        variable: definition.item.item.name.item.0,
                    }
                    .with_span(location)
                    .wrap_some()
                })
        })
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, inside field_argument_errors
    missing_field_arguments(field, declaration, selection)
        .map(|missing| {
            ValidationError::MissingFieldArgument(missing.item).with_span(missing.location)
        })
        .chain(too_many)
        .chain(argument_value_errors(selection.arguments.as_ref()))
```

`argument_value_errors` checks the values of `Argument::Value` only. `literal_argument_name_errors` (`validation.rs:301-313`) adds `_` to the reserved names.

```rust
// from crates/isograph_compiler/src/validation.rs, after
    #[error("Naming variables `true`, `false`, `null` or `_` is not allowed.")]
    LiteralArgumentName,
```

#### mental-model.md

```text
// from docs-website/docs/design-docs/mental-model.md, section "Arguments", before
An argument definition is a name and a type, and the type is an entity name. ... A selection passes every argument that the selectable defines, in the order of the definitions.
```

```text
// from docs-website/docs/design-docs/mental-model.md, section "Arguments", after
An argument definition is a name and a type, and the type is an entity name. ... A selection passes arguments in the order of the definitions. At each position it writes a value or the placeholder `_`, and every position after the last one it writes is missing as well. `president` and `president(_)` are the same selection. A selection whose value is executed supplies every argument, and a missing argument is a validation error. `_` cannot name an argument definition.
```

The `Selection` struct of the mental model changes its `arguments` to `Vec<SelectionArgument>`, with `enum SelectionArgument { Value(ArgumentValue), Placeholder }`.

#### Tests

- `crates/isograph_parser`: `president(_, 1)` parses to a placeholder and a value, and `_` has the semantic token `Keyword`. `[_]` parses `_` as a variable.
- `crates/isograph_compiler`, validation: `president(_)` reports `MissingFieldArgument` on the `_`. A definition named `_` reports `LiteralArgumentName`. `@disposable(_)` reports the directive error.
- `crates/isograph_compiler`, planner: `president(_)` and `president` give the same `PlanError::MissingArgument`, and `SelectionArguments::new` gives equal values for both.

### 2. Entrypoints with bound arguments

After this change an entrypoint literal can bind arguments, and every entrypoint's module calls `bindField`. The demo's three entrypoints write no argument list, and their modules change only in form.

#### Grammar and parser

```text
// from crates/isograph_parser/src/parse_iso_literal.rs, the grammar, before and after
before:  entrypoint := "entrypoint" Type "." name [ directives ]
after:   entrypoint := "entrypoint" Type "." name [ arguments ] [ directives ]
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
pub struct EntrypointDeclaration {
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub parent_type: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub name: WithSpan<SelectableNameWrapper>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub arguments: Option<WithSpan<ArgumentList>>,
    #[resolve_field]
    #[parent_variant(EntrypointDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}
```

The parse of an entrypoint calls `consume_argument_list` after the name, as the parse of a selection does. `ArgumentListParent` gains the variant `EntrypointDeclaration`. The formatter prints the list as it prints a selection's.

#### The binding

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// One variable of the plan of a field's function: a value that the binding
/// supplies, or the parameter of the call at an index.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BoundArgument<TVariable> {
    Value(ArgumentValue<TVariable>),
    Parameter(ParameterIndex),
}

/// A position in the parameters of a call of a field's function, after the
/// record.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ParameterIndex(pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TooManyArguments;

impl<TVariable: Clone> SelectionArguments<TVariable> {
    /// One item for each of `declared` positions. A missing position is the
    /// next parameter of the call.
    pub fn binding(
        &self,
        declared: usize,
    ) -> Result<Vec<BoundArgument<TVariable>>, TooManyArguments> {
        if self.0.len() > declared {
            return TooManyArguments.wrap_err();
        }
        (0..declared)
            .scan(0, |next, position| match self.0.get(position) {
                Some(SelectionArgument::Value(value)) => {
                    BoundArgument::Value(value.clone()).wrap_some()
                }
                Some(SelectionArgument::Placeholder) | None => {
                    let index = ParameterIndex(next.dereference());
                    *next += 1;
                    BoundArgument::Parameter(index).wrap_some()
                }
            })
            .collect::<Vec<_>>()
            .wrap_ok()
    }
}

/// The binding that leaves each of `declared` positions to the call.
pub fn all_parameters<TVariable>(declared: usize) -> Vec<BoundArgument<TVariable>> {
    (0..declared)
        .map(|index| BoundArgument::Parameter(ParameterIndex(index)))
        .collect()
}
```

`binding` is the one function that turns written arguments into a binding. Change 2 calls it for entrypoint literals and change 3 calls it for loadable selections. `all_parameters` is the binding of a literal without an argument list, which cannot have too many arguments, so it returns no `Result`. It gives the same value as `binding` on an empty list.

#### Entrypoint literals

An entrypoint literal has no enclosing field, so its values contain no variable. The binding of an entrypoint literal is `Vec<BoundArgument<Infallible>>`, and the type states that no variable can occur.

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

/// The text of an entrypoint literal after the selectable's name, without the
/// whitespace around it: `(1)` in `entrypoint Root.president(1)`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EntrypointArgumentText(pub String);

/// The argument text of each entrypoint literal of `field`. `None` stands for
/// the literals that write no argument list.
#[memo]
pub fn entrypoint_argument_texts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> BTreeSet<Option<EntrypointArgumentText>> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entrypoint(declaration)
                if declaration.parent_type.item.0 == field.entity
                    && declaration.name.item.0 == field.selectable =>
            {
                declaration
                    .arguments
                    .as_ref()
                    .map(|_| {
                        EntrypointArgumentText(
                            source_item.text[declaration.name.location.end.as_usize()..]
                                .trim()
                                .to_owned(),
                        )
                    })
                    .wrap_some()
            }
            IsoLiteralItem::Entrypoint(_)
            | IsoLiteralItem::Entity(_)
            | IsoLiteralItem::Selectable(_) => None,
        })
        .collect()
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum EntrypointBindingError {
    #[error("{0}")]
    ArgumentCount(ArgumentCountError),
    #[error("An entrypoint binds literals, and `{0}` is a variable.")]
    Variable(VariableName),
    #[error("{}", .0.message)]
    Lookup(Diagnostic),
}

/// The binding that the entrypoint literals of `field` with `text` write.
#[memo]
pub fn entrypoint_binding<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    text: EntrypointArgumentText,
) -> Result<Vec<BoundArgument<Infallible>>, EntrypointBindingError>
```

The body finds the first entrypoint literal of `field` with `text`, converts its `ArgumentList` with the function that `reader_selection` uses, `selection_arguments`, extracted from `reader_selection` with its body unchanged, and maps each `ArgumentValue::Variable(name)` to `EntrypointBindingError::Variable(name)`, so the result is `SelectionArguments<Infallible>`. It then calls `binding` with the number of the field's argument definitions and maps `TooManyArguments` to `ArgumentCount`.

Validation reports the same two errors on the literal: `TooManyFieldArguments` on each extra argument, and the new `ValidationError::EntrypointVariable(VariableName)`, "An entrypoint binds literals, and `{0}` is a variable.", on the variable.

`entrypoint_keys` and `entrypoint_execution_plan` do not change. The plan of an entrypoint is the plan of its field with every argument a variable, whatever the literals bind.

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

`executeEntrypoint` (`executionPlan.ts:204-211`) stays and is no longer exported. Its cast moves from every generated entrypoint into `bindField`. `libs/isograph-runtime/src/index.ts` exports `bindField` and `type Binding` instead of `executeEntrypoint`. `libs/isograph-runtime/test/executionPlan.test.ts` calls `bindField(() => plan, binding, [])` where it calls `executeEntrypoint`.

#### The shared generator

`crates/typescript_artifacts/src/bound_field.rs` is a new module with the two functions that every function of a field is printed with.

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

/// `readonly [<label>: <type>, ...]` with one member for each argument
/// definition whose position `binding` leaves to the call, in order.
pub(crate) fn call_parameters_type<TVariable>(
    field: SelectableKey,
    definitions: &[ArgumentDefinition],
    binding: &[BoundArgument<TVariable>],
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    definitions
        .iter()
        .zip(binding)
        .filter(|(_, argument)| matches!(argument, BoundArgument::Parameter(_)))
        .map(|(definition, _)| tuple_member(field, definition, imports))
        .collect::<DiagnosticResult<Vec<_>>>()
        .map(TypeScriptType::Tuple)
}
```

`argument_value_expression` (`crates/typescript_artifacts/src/execution_plan.rs:204-266`) gains the parameter `variable`, which gives the index of a variable, and moves to `bound_field.rs`. Plan steps pass `|variable: &PlanVariable| variable.0`, and entrypoints pass `|never: &Infallible| match *never {}`. `tuple_member` is the body of the closure in `parameters_type_module` (`crates/typescript_artifacts/src/parameters_type.rs:52-68`), extracted unchanged, and `parameters_type_module` calls it.

`CallExpression` (`crates/typescript_artifacts/src/module.rs:202-205`) gains `type_args: Vec<TypeScriptType>`, printed as `<...>` when it is not empty. Every existing construction passes `Vec::new()`.

#### The entrypoint module

```rust
// from crates/typescript_artifacts/src/entrypoint.rs, after
/// The module `<E>/fields/<f>/entrypoint.ts`. Its default export is the
/// function of the field with every argument left to the call, when some
/// entrypoint literal writes no argument list. Its export `bound` maps the
/// argument text of each other literal to the function with that literal's
/// binding.
pub(crate) fn entrypoint_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entrypoint: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let kind = selectable_kind(db, client, entrypoint.entity, entrypoint.selectable)
        .clone_err()?
        .dereference();
    let definitions =
        field_argument_definitions(db, client, entrypoint.entity, entrypoint.selectable)
            .clone_err()?;
    let definitions = definitions.as_slice();
    let mut imports = ModuleImports::default();
    let bound_function = |binding: &[BoundArgument<Infallible>],
                          imports: &mut ModuleImports|
     -> DiagnosticResult<Expression> {
        Expression::Call(
            CallExpression {
                callee: imports.bind_field()?,
                type_args: vec![
                    imports.entity_type(entrypoint.entity)?,
                    call_parameters_type(entrypoint, definitions, binding, imports)?,
                    type_without_selection_set(entrypoint, kind, imports)?,
                ],
                args: vec![
                    imports.execution_plan(entrypoint)?,
                    binding_expression(binding, |never: &Infallible| match *never {})?,
                    Expression::Array(Vec::new()),
                ],
            }
            .boxed(),
        )
        .wrap_ok()
    };
    let texts = entrypoint_argument_texts(db, client, entrypoint);
    let default = if texts.contains(&None) {
        let binding = all_parameters::<Infallible>(definitions.len());
        TypeScriptItem::ExportDefault(bound_function(binding.as_slice(), &mut imports)?)
            .wrap_some()
    } else {
        None
    };
    let bound = texts
        .iter()
        .flatten()
        .map(|text| {
            let binding = entrypoint_binding(db, client, entrypoint, text.clone())
                .clone_err()
                .map_err(|error| Diagnostic::new(error.to_string(), None))?;
            ObjectProperty {
                name: PropertyName::quoted(text.0.as_str()),
                value: bound_function(binding.as_slice(), &mut imports)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let bound = if bound.is_empty() {
        None
    } else {
        TypeScriptItem::ExportedConst(ExportedConst {
            name: Identifier::try_from(BOUND)?,
            value: Expression::Object(bound),
        })
        .wrap_some()
    };
    let items = default.into_iter().chain(bound).collect::<Vec<_>>();
    let path = ArtifactPath::try_from(artifact_path(entrypoint, ENTRYPOINT))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}
```

`PropertyName::quoted` is a new constructor of a property name printed as a string literal, and `TypeScriptItem::ExportedConst` is a new item, `export const <name> = <value>;`. `ModuleImports::bind_field` imports `bindField` from `@isograph/runtime`, and `ImportedName::ExecuteEntrypoint` is deleted.

The generated module for the demo's Gallery page, before and after:

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Root/fields/GalleryPage/entrypoint.ts, before
export default (
  record: typeof Root__entity,
  ...parameters: Root__GalleryPage__parameters
) =>
  executeEntrypoint(executionPlan(), parameters, record) as ItemCleanupPair<
    Root__GalleryPage__output_type
  >;
```

```ts
// generated by crates/typescript_artifacts/src/entrypoint.rs, Root/fields/GalleryPage/entrypoint.ts, after
import { bindField } from '@isograph/runtime';
import type {
  Int as Int__entity,
  Root as Root__entity,
} from '../../../../data-layer/entities';
import executionPlan from './execution_plan';
import type { Root__GalleryPage__output_type } from './output_type';

export default bindField<
  typeof Root__entity,
  readonly [number: typeof Int__entity],
  Root__GalleryPage__output_type
>(executionPlan, [{ kind: 'Parameter', index: 0 }], []);
```

`App.tsx` calls `loadGalleryPage(null, route.number)` as today. The type of the default export is the same function type, with the tuple written inline instead of named.

#### iso.ts

Each argument text gets an overload whose literal is the whole text, `entrypoint Root.president(1)`. `overload_order` (`crates/typescript_artifacts/src/iso.rs:380-389`) already puts the longer literal first, so `entrypoint Root.president(1)` matches before `entrypoint Root.president`. The overload's return type is `(typeof bound_Root__president)['(1)']`, and the overload checks each bound literal against the parameter's type with `ArgumentMismatch`, as a field's overload checks its selections' literals (`iso.rs:205-264`).

`CheckedArguments` (`libs/isograph-runtime/src/isoTypes.ts:73-85`) fits a field, whose overload returns a function that takes the field's function: a mismatch adds a property that the field's function lacks, and the error names it. An entrypoint's overload returns the function that the application calls. An intersection with an object type keeps the call signature, so the same trick would let a call compile. `isoTypes.ts` gains a type for entrypoints whose mismatch removes the call signature.

```ts
// from libs/isograph-runtime/src/isoTypes.ts, after
/**
 * `TEntrypoint` when `TMismatch` is `never`. Otherwise an object type without
 * a call signature, whose properties are the messages of `TMismatch`, so that
 * calling the entrypoint is an error that names them.
 */
export type CheckedEntrypoint<TEntrypoint, TMismatch extends string> = [
  TMismatch,
] extends [never]
  ? TEntrypoint
  : { readonly [TKey in TMismatch]: never };
```

```ts
// generated by crates/typescript_artifacts/src/iso.rs, iso.ts, after
import type entrypoint_Root__president from './Root/fields/president/entrypoint';
import type { bound as bound_Root__president } from './Root/fields/president/entrypoint';

export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.president(1)', T>,
): CheckedEntrypoint<
  (typeof bound_Root__president)['(1)'],
  ArgumentMismatch<
    1,
    Root__president__parameters[0],
    'president(1): 1 does not fit number'
  >
>;
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'entrypoint Root.president', T>,
): typeof entrypoint_Root__president;
```

`IndexedAccess` (`crates/typescript_artifacts/src/module.rs:155-159`) gains a string index for `['(1)']`.

#### The transforms

The transforms take the argument text the way the compiler does: the literal's text after the selectable's name, trimmed.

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

`parseIsoLiteral` returns `argumentText: content.slice(typeAndField[0].length).trim()`. `compileImportStatement` keeps its body for an empty `argumentText`. For any other text it imports the named export `bound` with `addNamed(path, 'bound', fileToArtifact, { nameHint: field })` and replaces the literal with `t.memberExpression(t.identifier(id), t.stringLiteral(argumentText), true)`. Under `require` it replaces the literal with `require(fileToArtifact).bound[argumentText]`. The parameter `artifactType` is dropped, because every call passes `'entrypoint'`.

In `crates/swc_isograph_plugin/src/lib.rs`, `EntrypointLiteral` gains `argument_text: String`, filled by `IsoLiteral::parse` from the text after the regex's match, trimmed. `IsographImport` gains `export: ImportedExport`, and `handle_valid_isograph_entrypoint_literal` builds the member expression for a bound literal.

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
An entrypoint is an entity, a selectable on that entity, and the arguments that it binds. It is the function that the application calls to construct the selectable on a record of that entity. The function's first parameter is the record, and one parameter follows for each argument that the entrypoint does not bind, in the order of the definitions. Its value is the value of a selection of that selectable with no selection set.

entrypoint Root.HomePage
entrypoint Root.president(1)
entrypoint Root.presidentsAfter(_, 10)

An entrypoint binds literals and placeholders. It has no enclosing field, so it cannot pass a variable.
```

#### Tests

- `crates/typescript_artifacts/tests/generate_artifacts.rs`: `entrypoint Query.president` and `entrypoint Query.president(1)` in one project give one `entrypoint.ts` with a default export and `bound['(1)']`, and `entrypoint User.Avatar(_, 48)` on a non-`Root` entity gives the binding `[{ kind: 'Parameter', index: 0 }, { kind: 'Literal', value: 48 }]`.
- `crates/isograph_compiler`: `entrypoint Query.president(n)` reports `EntrypointVariable`, and `entrypoint Query.president(1, 2)` reports `TooManyFieldArguments`.
- `libs/isograph-runtime/test`: `bindField` with a literal and a parameter passes them to the field's function in declared order, and a parameter after a bound value takes index 0.
- `libs/isograph-babel-plugin` and `crates/swc_isograph_plugin`: a bound literal compiles to the member expression, and an unbound one to the default import as today.

### 3. `@loadable` selections

After this change a selection can carry `@loadable`, and its value is the field's function with the record bound.

#### The directive set of a selection

```rust
// from crates/isograph_compiler/src/directive_set.rs, after
#[derive(Deserialize, Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "camelCase", untagged)]
pub enum SelectionDirectiveSet {
    Loadable(LoadableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveSet {
    pub loadable: LoadableDirectiveParameters,
}

#[derive(Deserialize, Copy, Clone, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct LoadableDirectiveParameters {}
```

`EmptyDirectiveSet` gains `PartialOrd` and `Ord`. The shape follows upstream's `ScalarSelectionDirectiveSet` without `Updatable` (`selection_directive_set.rs:7-13`, `:28-44`).

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub struct ReaderSelection<TVariable> {
    pub name: SelectableName,
    pub arguments: SelectionArguments<TVariable>,
    pub selection_set: Option<ReaderSelectionSet<TVariable>>,
    pub directive_set: SelectionDirectiveSet,
}

enum ReaderSelectionSetError {
    Unparsed,
    DuplicateAlias(SelectionName),
    DuplicateObjectKey(ValueKeyName),
    DirectiveSet(DeserializationError),
}
```

`reader_selection` fills `directive_set` with `directive_set::<SelectionDirectiveSet>` on the selection's list, or `SelectionDirectiveSet::None(EmptyDirectiveSet {})` when the selection writes none. `DirectiveSetError::UnparsedArgument` maps to `Unparsed`, and `DirectiveSetError::Deserialization` to `DirectiveSet`, whose diagnostic is the deserialization error's text. `directive_set` is the last field, so a selection without `@loadable` compares as today and no record plan file changes its name.

`validate_selection` (`validation.rs:428`) checks `SelectionDirectiveSet` where it checks `EmptyDirectiveSet`, and `field_argument_errors` reports `MissingFieldArgument` only when the directive set is `None`. A loadable selection still reports `TooManyFieldArguments`.

mental-model.md, section "Arguments", changes its last sentence to: "Validation accepts `@disposable` or nothing on a `field` declaration, `@loadable` or nothing on a selection, and nothing on an `entity` or an `entrypoint`." Its section "Selection" gains: "A selection with `@loadable` reads the function of the selectable on the record, with the arguments that the selection supplies bound. A call of the function supplies each missing argument and executes the selection, with its selection set, on that record."

#### The plan

The function's plan is the plan of the field, without a selection set or with the loadable selection's selection set.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// The plan that the function of a field runs on one record.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FunctionPlanKey {
    pub field: SelectableKey,
    /// The selection set of a loadable selection, on the field's target. Its
    /// variables after the field's arguments are the variables of the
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

/// Today's `ExecutionPlanStep`, unchanged.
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

The step key gains the selection's loadability, and the private walk types gain a variant for a loadable step.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
struct StepKey<'db> {
    field: SelectableKey,
    arguments: &'db SelectionArguments<PlanVariable>,
    loadability: Loadability<'db>,
}

/// Upstream's name (`../isograph/crates/isograph_schema/src/field_loadability.rs:7-10`).
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Loadability<'db> {
    Executed,
    /// The selection set that the loadable selection writes.
    LoadablySelected(Option<&'db ReaderSelectionSet<PlanVariable>>),
}

enum StepField<'db> {
    Construct(ConstructStepField<'db>),
    LoadablySelected(LoadablySelectedStep),
}

/// Change 1's `StepField`, unchanged.
struct ConstructStepField<'db> {
    arguments: Vec<ArgumentValue<PlanVariable>>,
    directive_set: SelectableDeclarationDirectiveSet,
    declaration_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    selected: Selected<'db>,
}

enum FieldPositions<'db> {
    Opaque(ValueIndex),
    To(BTreeMap<Option<&'db ReaderSelectionSet<PlanVariable>>, ValueIndex>),
    LoadablySelected(ValueIndex),
}
```

`insert_selection_set` matches the selection's directive set. `None` keeps change 1's path with `Loadability::Executed`. `Loadable` builds the step with `loadably_selected_step` and inserts it under its key when the key is new. It does not call `self_selection`, `insert_selection` or `composed_selection_set`, because the step reads nothing on the record.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn loadably_selected_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    selection: &ReaderSelection<PlanVariable>,
) -> Result<LoadablySelectedStep, PlanError> {
    let definitions = field_argument_definitions(db, client, field.entity, field.selectable)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?;
    let declared = definitions.len();
    let field_binding = selection.arguments.binding(declared).map_err(|TooManyArguments| {
        InvalidDeclarationError::ArgumentCount(ArgumentCountError {
            field,
            declared,
            passed: selection.arguments.written().len(),
        })
    })?;
    let target = declared_field(db, client, field.entity, field.selectable)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?
        .target;
    let (nested_selection_set, captured) = match (target, selection.selection_set.as_ref()) {
        (DeclaredFieldTarget::To(_), Some(nested)) => {
            let (renumbered, captured) = capture_variables(nested, declared);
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
        binding: field_binding
            .into_iter()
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

`capture_variables` walks the selection set in its map order with an `IndexSet<PlanVariable>` of the variables it has met, and maps each through the set's index.

`entrypoint_execution_plan` keeps its signature. Its body moves to a private function that takes the nested selection set, and a new memo plans a function with a selection set.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<ExecutionPlan, PlanError> {
    function_plan(db, client, SelectableKey { entity, selectable }, None)
}

/// The plan of the function of a loadable selection with a selection set.
#[memo]
pub fn loadable_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    nested_selection_set: MemoRef<ReaderSelectionSet<PlanVariable>>,
) -> Result<ExecutionPlan, PlanError> {
    function_plan(db, client, field, nested_selection_set.lookup(db).wrap_some())
}

/// Today's body of `entrypoint_execution_plan`, which passes `None` where
/// this passes `nested_selection_set`.
fn function_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    nested_selection_set: Option<&ReaderSelectionSet<PlanVariable>>,
) -> Result<ExecutionPlan, PlanError>
```

`walk_plans` (`execution_plan.rs:808-848`) walks function plans as it walks record plans. `WalkedPlans` gains `function_plans: IndexSet<FunctionPlanKey>`, seeded with `FunctionPlanKey { field, nested_selection_set: None }` for each entrypoint key. Each plan that the walk reaches, a function plan or a record plan, adds the `plan` of each of its `LoadablySelected` steps through `ExecutionPlan::function_plan_keys`, which is `nested_keys`'s counterpart. A new memo `function_plan_keys(db, client) -> Result<Vec<FunctionPlanKey>, PlanError>` returns them as `record_plan_keys` returns record plans. `growing_argument_check` does not enter a loadable selection's field, as the planner does not.

#### The generated step

`step_expression` (`crates/typescript_artifacts/src/execution_plan.rs:153-198`) matches the two variants. The `Construct` arm is today's body. The `LoadablySelected` arm prints the step with the shared `binding_expression`.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
fn loadably_selected_step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step: &LoadablySelectedStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    Expression::Object(vec![
        property("kind", Expression::String("LoadablySelectedField".to_owned()))?,
        property("plan", imports.function_plan(db, step.plan.reference())?)?,
        property(
            "binding",
            binding_expression(step.binding.as_slice(), |variable: &PlanVariable| variable.0)?,
        )?,
    ])
    .wrap_ok()
}
```

`ModuleImports::function_plan` imports the default export of `<E>/fields/<f>/execution_plan.ts` for `nested_selection_set: None` and of `<E>/fields/<f>/execution_plan_<hash>.ts` otherwise, as `<E>__<f>__execution_plan` or `<E>__<f>__execution_plan_<hash>`. `generate_artifacts` (`crates/typescript_artifacts/src/lib.rs:51-93`) writes one execution plan artifact for each key of `function_plan_keys`, with `execution_plan_module` for `None` and the same function with `loadable_execution_plan` for `Some`, and one `entrypoint.ts` for each entrypoint key.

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

`selected_type` (`crates/typescript_artifacts/src/param_type.rs:127-168`) becomes `executed_type` with its body unchanged, and `selected_type` matches the selection's directive set.

```rust
// from crates/typescript_artifacts/src/param_type.rs, after
fn selected_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &ReaderSelection<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType> {
    match selection.directive_set {
        SelectionDirectiveSet::None(_) => executed_type(db, client, parent, selection, imports),
        SelectionDirectiveSet::Loadable(_) => {
            let field = SelectableKey {
                entity: parent,
                selectable: selection.name,
            };
            let definitions =
                field_argument_definitions(db, client, parent, selection.name).clone_err()?;
            let binding = selection
                .arguments
                .binding(definitions.len())
                .map_err(|TooManyArguments| {
                    Diagnostic::new(
                        ArgumentCountError {
                            field,
                            declared: definitions.len(),
                            passed: selection.arguments.written().len(),
                        }
                        .to_string(),
                        None,
                    )
                })?;
            TypeScriptType::Function(
                FunctionType {
                    rest: call_parameters_type(field, definitions, binding.as_slice(), imports)?,
                    return_type: imports
                        .item_cleanup_pair(executed_type(db, client, parent, selection, imports)?)?,
                }
                .boxed(),
            )
            .wrap_ok()
        }
    }
}
```

`TypeScriptType` gains `Function(Box<FunctionType>)`, printed as `(...parameters: <rest>) => <return_type>`, with `struct FunctionType { rest: TypeScriptType, return_type: TypeScriptType }`.

#### Tests

- `crates/isograph_compiler`, planner: a loadable and an executed selection of one field on one record are two steps. Two loadable selections with equal arguments under two aliases are one step whose value both aliases read. `presidentsAfter(_, first) @loadable` inside `field Root.List(first: Int)` gives the binding `[Parameter(0), Value(Variable(0))]`. A field that selects itself with `@loadable` plans without error.
- `crates/typescript_artifacts`: a loadable selection's param type is a function type whose parameters are the missing arguments, and a loadable selection with a selection set writes `execution_plan_<hash>.ts`.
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

The second rule is today's rule at `styles.css:405-409` with `.fun-fact-pending` added.

#### Generated files

The compiler writes these files after the change.

- `President/fields/funFact/output_type.ts`, `param_type.ts` and `execution_plan.ts`. No `entrypoint.ts`, because no literal names an entrypoint of `funFact`.
- `President/fields/FunFact/output_type.ts` and `param_type.ts`, whose `funFact` property section 2 above shows.
- A President record plan under `Root.GalleryPage` that replaces `President/record_plans/b208e66aff3fa33c.ts`, with the two new steps below. Its name is the hash of its new text.
- New `Root/fields/GalleryPage/execution_plan.ts`, `Root/fields/GalleryPage/param_type.ts` and `iso.ts`.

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

`the_presidents_demo_has_no_errors_and_generates_its_artifacts` (`crates/isograph_cli/src/compile.rs:784-861`) gains `application/components/FunFact.tsx` among its sources after `Lineage.tsx`, and `President/fields/funFact/execution_plan.ts` among its written paths.

## Properties this changes

- The language gains the placeholder `_` as a whole argument, an argument list on an entrypoint literal, and `@loadable` on a selection. `_` cannot name an argument definition.
- A selection represents each argument as supplied or missing. Positional-arguments decision (d), "no omission", now holds only for executed selections.
- The parser's `Argument` changes from a struct with one field to an enum with `Value` and `Placeholder`.
- `ReaderSelection.arguments` changes from `Vec<ArgumentValue<T>>` to `SelectionArguments<T>`, and `ReaderSelection` gains `directive_set`. An unknown directive on a selection makes the enclosing field's reader selection set an error, and so its plan and param type.
- The planner's `StepKey` borrows `SelectionArguments` and gains `loadability`. The private `StepField` becomes an enum whose `Construct` variant holds the struct, renamed `ConstructStepField`.
- The public `ExecutionPlanStep` becomes an enum with `Construct(ConstructFieldStep)` and `LoadablySelected(LoadablySelectedStep)`. `ConstructFieldStep` is today's struct under a new name, and every reader of a step's fields matches the variant.
- `@isograph/runtime` exports `bindField` and `type Binding`, and no longer exports `executeEntrypoint`. A plan has a fifth step kind, `'LoadablySelectedField'`.
- Every `entrypoint.ts` calls `bindField` and writes the parameters' tuple inline. A field whose entrypoint literals bind arguments exports `bound` from its `entrypoint.ts`. The transforms import `bound` for a literal with an argument list.
- The compiler writes an `execution_plan.ts` for each field that some plan selects loadably, and an `execution_plan_<hash>.ts` for each loadable selection with a selection set.

## Open questions

Each states the option this doc holds until the owner answers.

1. The rename of the public `ExecutionPlanStep` struct to `ConstructFieldStep`, with `ExecutionPlanStep` becoming the enum of the two step kinds. AGENTS.md asks for a new distinction in the existing names. Held: the enum, because a loadable step has no `arguments`, `directive_set`, `data` or `target`, and a variant of `ExecutionPlanStepTarget` would leave those fields on a step that cannot use them. The name `ConstructFieldStep` is the runtime's name for the same step (`libs/isograph-runtime/src/executionPlan.ts:26`). The alternative keeps the struct's name and adds `LoadablySelected` to `ExecutionPlanStepTarget`, with `arguments` holding the binding's values and `data` always `None`.
2. The parser's `Argument` as an enum. Held: `Argument::Value` and `Argument::Placeholder`, so that `_` exists only as a whole argument. The alternative adds `NonConstantValue::Placeholder`, which leaves `Argument` a struct and lets the type hold `_` inside an object or a list, which validation then rejects.
3. Placeholders or trailing omission only (decision 3 above). Held: both. Trailing omission alone needs no parser change and no reserved name, and it cannot bind `first` in `presidentsAfter(after, first)` without reordering the field's definitions.
4. How a transform finds a bound entrypoint. Held: `entrypoint.ts` exports `bound`, keyed by the literal's argument text, and a transform indexes it with the text it reads. Two literals that differ only in whitespace inside the parentheses get two keys and two overloads, and the formatter makes them equal on save. The alternative is one file per binding, named by a hash, which a transform can only compute by parsing and normalizing the arguments, so the Babel plugin would need a port of the iso argument grammar.
5. A reader for a bound entrypoint literal. The demo's entrypoints bind nothing, so after change 2 only tests use `entrypoint E.f(1)`. Held: change 2 ships with the tests as the bound form's only reader, because the owner asked for the form. The alternative gives the demo a use, such as `entrypoint Root.GalleryPage(3)` for the first address, or holds the bound form back until an application needs it.
6. `executeEntrypoint` leaves the exports of `@isograph/runtime`. react-api.md's "Today" quotes the generated call of it, and its snippets compile against today's generated function type, which change 2 keeps. Held: the export goes, because no generated module calls it.
7. A loadable selection with a selection set captures enclosing variables by renumbering them after the field's arguments (decision 4 above). Held: renumbering, because the plan of the function then depends only on the selection set, and two parents that pass different values share it. The alternative composes each enclosing value into the selection set as a literal at compile time, which is impossible for a variable whose value is known only when the parent executes.
8. Where the button lives. Held: under the nameplate in the Gallery's figure. The alternative is under the Stepper, with a `Suspense` boundary of its own, as react-api.md question 7 proposes for `LineageButton`.
