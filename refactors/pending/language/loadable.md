# `loadable` inside a field

`loadable` in front of a selected field gives the component a function in place of the value. The field is constructed when the component calls the function.

```text
field Root.Page {
  bar
  loadable(id: FooId) foo(id)
}
```

```ts
// the type of data
{
  readonly bar: Bar;
  readonly foo: (id: FooId) => ItemCleanupPair<Foo>;
}
```

`const [foo, cleanup] = data.foo(id)` constructs `foo`. Each call constructs it again, and the caller runs the cleanup.

The steps, in the order in which we build them:

1. The compiler accepts `loadable(id: FooId) foo(id)` and leaves it out of `data`.
2. `data` has the function, with its type. A call throws.
3. A call constructs the field. The presidents demo loads a fun fact on a click.
4. The field can have a selection set: `loadable(id: FooId) foo(id) { name }`.
5. A set can be loaded: `details: loadable { foo bar }`.
6. Hover on `loadable` shows the type of the function.

The steps of [anonymous-fields.md](anonymous-fields.md) land first. Steps 1, 2 and 3 need nothing else. Steps 4 and 5 also need steps 1 and 2 of [loadable-selection-sets.md](loadable-selection-sets.md), which let a `loadable` at the top level select the same things. The code names below are those that anonymous-fields.md leaves.

## Step 1: the compiler accepts `loadable` and skips it

The user writes `loadable foo` or `loadable(id: FooId) foo(id)` as an item of a selection set, at any depth, also with an alias. The parameters have the grammar of a field's parameters. The arguments can use them and the parameters of the enclosing field:

```text
field Root.AllTermsPage(pageSize: PageSize) {
  firstPage: loadable(after: Option<Cursor>) termsAfter(after, pageSize)
}
```

The literal has its colors, the formatter works, and the editor offers hover, completion, go-to-definition, references and rename on the field and the parameters. The property is missing from the type of `data`, so TypeScript reports a component that reads `data.firstPage`.

The checks of the literal already run:

- `loadable(id: FooId) foo`: "Missing argument `id` for `Root.foo`." An argument is never filled in.
- A parameter with the name of a parameter of the field: "`Root.Page` declares `id` more than once." Two loadables next to each other can declare the same name.
- A parameter that nothing uses: "The parameter `id` is not used."
- An undefined field, an undeclared variable, an argument of the wrong type and two items with one name have the errors that they have without `loadable`.

A field can still have the name `loadable`. The word is the keyword directly before a name, before parentheses that contain `name:`, and before `()` and a name. Otherwise it is a field:

```text
loadable foo                 the keyword
loadable(id: FooId) foo(id)  the keyword
loadable loadable            the keyword before the field loadable
loadable                     the field loadable
loadable(id)                 the field loadable with an argument
```

### Parser

A selection set gets the node that a top-level literal has, with a second kind of parent:

```rust
// from crates/isograph_parser/src/selections.rs, after, in enum SelectionItem
    Loadable(#[parent_variant(Selection)] LoadableDeclaration),
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in enum IsoLiteralItem
    Loadable(#[parent_variant(Literal)] LoadableDeclaration),
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
/// The place of a `loadable`, which decides the record that it reads.
#[derive(Debug)]
pub enum LoadableDeclarationParent<'a> {
    /// The record is `Root`.
    Literal(IsoLiteralParsePath<'a>),
    /// The record is the one that the selection set reads.
    Selection(AliasedSelectionPath<'a>),
}

pub type LoadableDeclarationPath<'a> =
    PositionResolutionPath<&'a LoadableDeclaration, LoadableDeclarationParent<'a>>;
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// Consumes nothing when the next word is the name of a field.
fn consume_loadable_keyword(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<LoadableKeyword>>
```

`parse_selection_item` calls it after it has looked for a set, and passes the keyword to `parse_loadable`. `Chunk` gets the accessor `contents()`, because the rule looks into the parentheses. `default_name` and `directive_set` of the new variant are those of the selected field.

If loadable-selection-sets.md has landed, `parse_loadable` already reads a set. Then the two parser types of step 5 are needed here, a missing alias is an error from here on, and the compiler leaves the forms of steps 4 and 5 out of `data` until their step.

### Compiler

The checks of a `loadable` today assume that nothing encloses it. They receive the names and the record around it, because in a field both exist:

```rust
// from crates/isograph_compiler/src/validation.rs, before
fn loadable_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    declaration: &LoadableDeclaration,
    parsed: &ParsedIsoLiteral,
) -> impl Iterator<Item = FileDiagnostic<ValidationError>>
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// `extra` holds the items that did not parse after the selection.
fn validate_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    loadable: &LoadableDeclaration,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
)

/// Reports each parameter of a `loadable` that nothing in the literal uses.
fn unused_parameter_errors(
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(WithSpan<ValidationError>),
)
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// The variables of `scope`, then the parameters of `declaration`.
pub(crate) fn loadable_variables<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    declaration: &LoadableDeclaration,
) -> DiagnosticResult<Vec<ArgumentDefinition>>
```

- `validate_selection_set` calls `validate_loadable` with its own scope and record. A top-level literal calls it with no variables and `Root`.
- `duplicate_argument_definition_errors` gains the parameter `enclosing: &[ArgumentDefinition]`, whose names count as declared.
- `unused_parameter_errors` runs once for each literal, also for a `field`. It counts a use for the declaration that `variable_for_path` finds, because two loadables can declare the same name.
- `reader_selection_set` adds nothing for a `loadable`. This is the line that skips it.

For the editor, a variable belongs to the nearest declaration around it:

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
/// Looks in each `loadable` around the selection, then in the field.
fn variable_in_scope<'a>(
    parent: &SelectionItemParent<'a>,
    name: VariableName,
) -> Option<&'a VariableDeclaration>
```

`variable_for_path` calls it. `item_context` and `type_parameter_for_path` go through a `loadable` in a selection set to the enclosing set, because the record and the type parameters are the same there. Hover on the keyword shows `loadable(id: FooId)`.

### Tests

- Parser: each row of the table above, and the text of a top-level literal gives the same node in a selection set, except for the spans.
- Validation: each error above, and two loadables that declare the same name.
- Language server: a new fixture `crates/isograph_cli/tests/fixtures/lsp/loadable` with formatting, hover, completion, go-to-definition, references and rename.
- Generator: a field with a `loadable` has the files that it has without it.

## Step 2: `data` has the function

The user can now write the component. `data.foo` has the type `(id: FooId) => ItemCleanupPair<...>`, with the type that `foo` has without `loadable` in the pair.

The type cannot land without a value, because the component would call `undefined`. The value in this step is a function that throws "`loadable` does not run yet." Step 3 replaces it. This keeps the change of the types and the change of the generated plans in two PRs.

### The resolved selection and its type

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in enum ReaderSelectionItem
    Loadable(ReaderLoadable<TVariable, TTypeArguments>),
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderLoadable<TVariable, TTypeArguments = Vec<IsoType>> {
    /// The variables that the function's parameters bind, in order.
    pub parameters: Vec<TVariable>,
    /// The type of each parameter, in order. A plan has no types.
    pub parameter_types: TTypeArguments,
    /// The variables of the enclosing field that `selection` uses, each once,
    /// in the order of first use.
    pub captured: Vec<TVariable>,
    pub selection: Box<ReaderSelection<TVariable, TTypeArguments>>,
}

/// `Err` when a parameter or the selection has an error.
fn reader_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: &IsoType,
    loadable: &LoadableDeclaration,
) -> DiagnosticResult<ReaderLoadable<VariableName>>
```

`object_type` in `param_type.rs` prints the type with the function that prints the type of a top-level `loadable`. That function receives the parts, because it now has two callers with different structs:

```rust
// from crates/typescript_artifacts/src/loadable.rs, before
fn loadable_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: &AnonymousField,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType>
```

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
/// `(<parameters>) => ItemCleanupPair<value>`
pub(crate) fn loadable_function_type<'a>(
    owner: SelectableKey,
    parameters: impl Iterator<Item = (VariableName, &'a IsoType)>,
    value: TypeScriptType,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType>
```

`owner` is a `TypeOwner` after loadable-selection-sets.md.

### The step

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in enum PlanStep
    /// Its value is a function.
    Loadable,
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// Variants and loadables depend on no other step, so they precede every
/// field that could read them.
#[derive(Default)]
struct StepOrder<'db> {
    variants: BTreeMap<VariantKey, BTreeSet<NestedSelections<'db>>>,
    loadables: BTreeSet<&'db ReaderLoadable<PlanVariable, ()>>,
    fields: IndexMap<StepKey<'db>, StepField<'db>>,
}

/// Numbers the variables of the function: its parameters, then `captured`.
/// `captured` of the result holds the variables of the enclosing plan.
fn compose_loadable(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    loadable: &ReaderLoadable<VariableName>,
) -> ReaderLoadable<PlanVariable, ()>
```

- If the enclosing field received a constant for a captured variable, the constant becomes part of the selection and nothing is captured.
- `ReaderItem` gains `Loadable(&'db ReaderLoadable<PlanVariable, ()>)`, so a selection set finds the value by its position in the array of values, as for every other item. This also holds in the set of another record, as in `user { loadable foo }`, and when two fields select the same `loadable`: they share one step.
- `insert_selection_set` adds the `loadable` to `loadables` and does not look at the field under it. The rule that a field may not need its own value therefore does not count a selection under `loadable`.
- `push_selection_set_text` in `names.rs` adds `loadable <number of parameters>(<captured>) <selection>` to the text that a plan's hash is made of.

The runtime gets the step `{ kind: 'Loadable' }`, whose value is the function that throws.

### Tests

- Generator: the type for a field with and without `to`, with and without parameters, and for a type parameter of the enclosing field.
- Plan: two loadables that differ only in the names of their parameters share a step. `foo` next to `later: loadable foo` gives two steps.
- Runtime: a call throws, and the other values of the set are there.

## Step 3: a call constructs the field

`data.foo(id)` returns the value of `foo` and a cleanup:

- Each call constructs `foo` and the fields that it needs again, also if the page has already constructed them.
- The component owns the cleanup. The cleanup of the page does not run it, and the function still works after the cleanup of the page.
- `data.termsAfter(after)` in the example of step 1 uses the `pageSize` that this page received.
- A field can select itself, because the selection runs later: `field Root.Results(after: Cursor) { nextPage: loadable(next: Cursor) Results(next) }`. Its function needs a return type annotation, as the [mental model](../../../docs-website/docs/design-docs/mental-model.md#selectionset) describes.

The function holds the record that `data` was read from, and the field is constructed on that record. It does not go through `Root` and does not fetch the record again. Fetching an entity again is the subject of [canonical-fetch.md](canonical-fetch.md).

This step has two PRs: the files with the runtime, and the [fun fact in the demo](#the-fun-fact-in-the-presidents-demo).

### The generated files

The field under `loadable` needs a plan of its own. A selection on another record already has one: a file in `record_plans`, named by a hash of its content. A `loadable` uses the same kind of file, with the record that it stands on and one selection with the alias `value`. No new kind of file is needed, and equal selections share a file.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
// a step in the plan that constructs AllTermsPage(pageSize)
  {
    kind: 'Loadable',
    plan: Root__record_plan__0123456789abcdef,
    parameterCount: 1,
    captured: [0],
  },
```

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
// __isograph/Root/record_plans/0123456789abcdef.ts
let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: Root__termsAfter__resolver,
      args: [
        { kind: 'Variable', index: 0 },
        { kind: 'Variable', index: 1 },
      ],
      data: null,
    },
  ],
  selectionSets: [
    readFields([{ alias: 'value' as SelectionName, valueIndex: 0 }]),
  ],
});
```

Variable 0 is `after`, the parameter. Variable 1 is `pageSize`, which is variable 0 of the enclosing plan. The last value of `steps` is the value of the selection, because the fields that it needs come first. A `loadable` does not read `selectionSets`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in enum PlanStep
    Loadable(LoadableStep),
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// A step whose value is a function that runs `plan` on the record of this
/// step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadableStep {
    /// It has one selection set with one item.
    pub plan: RecordPlanKey,
    pub parameter_count: usize,
    /// The variables that follow the parameters in `plan`.
    pub captured: Vec<PlanVariable>,
}
```

- `steps` gains the parameter `entity: Option<EntityName>` for the key of the plan. It is the entity of the enclosing plan, and `Root` for a top-level literal.
- `ExecutionPlan::nested_keys` returns the key of a `LoadableStep` too, so `walk_plans` generates the file. A field that selects itself through a `loadable` reaches the same key again, so the walk ends.
- `push_field_selections`, which finds arguments that grow at each level, looks at the field under a `loadable`. `field Root.a(x: X) { loadable a(Wrap(x)) }` stays an error, because it would need a plan for each level. A parameter of the `loadable` does not count as growing. `parsed_selection` in `plan_error.rs` finds the field under the `loadable` for the place of the error.

### The runtime

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/**
 * Appends a function that runs `plan` on the record of this step. The
 * variables of `plan` are the first `parameterCount` arguments of the call,
 * then this plan's variables at the indexes in `captured`.
 */
type LoadableStep = {
  readonly kind: 'Loadable';
  readonly plan: () => NestedPlan;
  readonly parameterCount: number;
  readonly captured: ReadonlyArray<number>;
};

function loadableFunction(
  step: LoadableStep,
  variables: Variables,
  record: unknown,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown> {
  const captured = step.captured.map((index) => variables[index]);
  return (...parameters) =>
    executeLoadable(
      step.plan().steps,
      // An event handler passes its event to a function without parameters.
      [...parameters.slice(0, step.parameterCount), ...captured],
      record,
    );
}
```

`runPlan` appends the function and adds nothing to its cleanups. `executeLoadable` does not change. I ran this in a copy of the executor: `user { loadable foo }` read by two fields, two calls with separate cleanups after the cleanup of the page, a captured variable, an extra argument, a field that loads itself three times, and the selections of steps 4 and 5.

### Mental model

In [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md), "A variable names a parameter of the enclosing selectable declaration." becomes "A variable names a parameter of the enclosing selectable declaration or of an enclosing `loadable`." The section "Loadable" gains this text:

~~~text
`loadable` also stands inside a field, in front of a selected field:

```text
field Root.Page {
  loadable(id: UserId) user(id)
}
```

The value of the selection is a function. Each call constructs the selection on the record of the enclosing selection set and returns the value and a cleanup, which the caller owns. The function captures the variables of the field that the selection uses.
~~~

### Tests

- Plan: the key of the plan and the captured variables of `termsAfter` above. A captured variable that is a constant. A field that selects itself under `loadable` has a finite list of plans. A captured variable that is wrapped reports `GrowingArgumentError`, and a wrapped parameter does not.
- Runtime, in `executionPlan.test.ts`: the cases that I ran in the copy.

## Step 4: the field can have a selection set

```text
field Root.Page {
  loadable(id: FooId) foo(id) {
    name
    owner(id)
  }
}
```

A call returns what `foo(id) { name owner(id) }` gives without `loadable`. The parameters can be used inside the braces. `loadable match foo(id) { ... }` works too, because a `match` is stored as the body of its field.

`parse_loadable` reads the braces after step 1 of [loadable-selection-sets.md](loadable-selection-sets.md), and a `ReaderSelection` already holds a selection set. Two walks now go into it: the one that collects `captured`, and `push_field_selections`. A `loadable` inside the braces adds what it captures, except the parameters of the outer `loadable`.

The tests are a parameter that is used only inside the braces, a captured variable there, a `loadable` inside the braces, and the generated type.

## Step 5: `loadable` in front of a set

```text
field Root.Page {
  details: loadable(id: FooId) {
    foo(id)
    bar
  }
}
```

`data.details(id)` returns `{ foo, bar }` and one cleanup for both, read from the current record. A set has no name of its own, so the alias is required: "This selection needs an alias, like `details: ...`." The error of a set without `loadable` gets the same text, so `ValidationError::MissingAlias` replaces `SelectionSetWithoutAlias(SelectionName)`, and `first_field_name` is deleted.

`loadable` directly before `{` is now the keyword, also in `loadable() {`. A field with the name `loadable` and no arguments can therefore not be selected with a set.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in struct LoadableDeclaration
    #[resolve_field(ok)]
    #[parent_variant(Loadable, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in enum LoadableDeclarationParent
    Selection(SelectionItemParent<'a>),
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in struct ReaderLoadable
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments>>,
```

The `Box` in the parser is needed because a `SelectionItem` can now contain another one. For the same reason, `SelectionItemParent::Loadable` holds a `PathLink`. Step 2 of loadable-selection-sets.md has a function over one item for each pass, and the code for a `loadable` calls those in place of the functions over one field. The plan ends in the existing `returnData` step, which builds the object.

The parser reads any item after `loadable`, so `loadable as Some { name }` and `loadable loadable foo` work from this step on. [loadable-positions.md](loadable-positions.md) describes the second one, and the places where `loadable` cannot stand yet.

In the text that step 3 adds to the mental model, "in front of a selected field" becomes "in front of a selected field or a set".

The tests are the generated type and plan of a set and of an empty set, the missing alias, and `loadable {` and `loadable() {` in the parser.

## Step 6: hover shows the type of the function

Hover on the keyword shows what it shows at the top level, without the generated file:

~~~text
```iso
loadable(id: FooId)
```

```ts
(id: FooId) => ItemCleanupPair<Root__foo__output_type>
```

Each call constructs the selection. The caller runs the cleanup.
~~~

The file is left out because one `loadable` can have several. Its plan depends on the constants that the enclosing field receives.

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after
/// `None` when the declaration around `path` has an error.
pub fn reader_loadable_for_path<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    path: &LoadableDeclarationPath<'_>,
) -> Option<(SelectableKey, &'db ReaderLoadable<VariableName>)>
```

```rust
// from crates/isograph_compiler/src/host_language.rs, after, in trait HostLanguage
    /// The type of the function of a `loadable` in the declaration of `field`.
    fn selected_loadable_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
        loadable: &ReaderLoadable<VariableName>,
    ) -> DiagnosticResult<String>;
```

The fixture `loadable` gets a hover on the keyword of a field, of a field with a set, of a set, and of a declaration with an error.

## The fun fact in the presidents demo

This is the second PR of step 3. The Gallery shows the button "Reveal fun fact" under the nameplate, and nothing is requested before the click. Then it shows "Loading…", the fact, and "Hide fun fact". If the request fails, it shows "The fun fact did not load." and "Try again". Hiding the fact and leaving the page both run the cleanup, which cancels a request that is still running.

```ts
// from demos/presidents/src/data-layer/fields.ts, after
export const funFact = iso(`
  field President.funFact @disposable
  "Each construction sends its own request."
`)(({ self }) => {
  const subject = `President(${self.name}).funFact`;
  log('constructing', subject);
  const [wrapper, cancel] = fetchFunFact(self.id);
  return [
    wrapper,
    function cleanup() {
      log('destroying', subject);
      cancel();
    },
  ];
});
```

`data.funFact` has the type `() => ItemCleanupPair<PromiseWrapper<string>>`. The component keeps the pair in its state, as `App` does with a page:

```tsx
// from demos/presidents/src/application/components/FunFact.tsx, after
import { getPromiseState, type PromiseWrapper } from '@isograph/runtime';
import { Suspense, useEffect, useState } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const FunFact = iso(`
  field President.FunFact
  "The request starts at the click."
  {
    loadable funFact
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).FunFact`);
  return function FunFactComponent() {
    const [loaded, setLoaded] = useState<ReturnType<
      typeof data.funFact
    > | null>(null);

    // Runs the cleanup of a call when another call or null replaces it, and
    // on unmount.
    useEffect(() => loaded?.[1], [loaded]);

    const load = () => setLoaded(data.funFact());
    return (
      <div className="fun-fact">
        {loaded == null ? (
          <button type="button" className="step" onClick={load}>
            Reveal fun fact
          </button>
        ) : (
          <>
            <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
              <LoadedFunFact wrapper={loaded[0]} onTryAgain={load} />
            </Suspense>
            <button
              type="button"
              className="step"
              onClick={() => setLoaded(null)}
            >
              Hide fun fact
            </button>
          </>
        )}
      </div>
    );
  };
});

function LoadedFunFact({
  wrapper,
  onTryAgain,
}: {
  readonly wrapper: PromiseWrapper<string>;
  readonly onTryAgain: () => void;
}) {
  const state = getPromiseState(wrapper);
  switch (state.kind) {
    case 'Pending':
      throw state.promise;
    case 'Ok':
      return <p>{state.value}</p>;
    case 'Err':
      return (
        <>
          <p>The fun fact did not load.</p>
          <button type="button" className="step" onClick={onTryAgain}>
            Try again
          </button>
        </>
      );
  }
}
```

`GalleryPage.tsx` selects `FunFact` inside `president { ... }` of its `term` and renders `<term.president.FunFact />` after `<term.Nameplate />`.

```css
/* from demos/presidents/src/styles.css, after */
.fun-fact {
  display: grid;
  justify-items: center;
  gap: 0.6rem;
  max-width: 28rem;
  margin: 0.9rem auto 0;
  text-align: center;
}

.fun-fact p {
  margin: 0;
  font-style: italic;
}
```

`.fun-fact-pending` joins the selectors of the `waiting` animation and of its `prefers-reduced-motion` rule.

```ts
// from demos/presidents/src/data-layer/fakeEndpoint.ts, after
export function fetchFunFact(id: PresidentId) {
  const url = `/fun-fact?${new URLSearchParams({ id })}`;
  return request(url, () => {
    // One request in ten fails so that the demo shows "Try again".
    if (Math.random() < 0.1) throw new Error('The fun fact request failed.');
    const funFact = funFacts.get(id);
    if (funFact == null) throw new Error(`No fun fact for ${id}.`);
    return funFact;
  });
}

const funFacts: ReadonlyMap<string, string>;
```

`funFacts` has one entry for each president. The key is the linked name and the value is the sentence. I checked each sentence on 2026-12-23 against the linked article. The test `the_presidents_demo_has_no_errors_and_generates_its_artifacts` covers `FunFact.tsx`.

- [George Washington](https://en.wikipedia.org/wiki/George_Washington) is the only president whom the electors chose unanimously.
- [John Adams](https://en.wikipedia.org/wiki/John_Adams) was the first president to live in the White House.
- [Thomas Jefferson](https://en.wikipedia.org/wiki/Thomas_Jefferson) wrote his own epitaph, and it does not mention that he was president.
- [James Madison](https://en.wikipedia.org/wiki/Heights_of_presidents_and_presidential_candidates_of_the_United_States), at five feet four inches, was the shortest president.
- [James Monroe](https://en.wikipedia.org/wiki/James_Monroe) was the third president to die on Independence Day.
- [John Quincy Adams](https://en.wikipedia.org/wiki/John_Quincy_Adams) was the first president whose father had also been president.
- [Andrew Jackson](https://en.wikipedia.org/wiki/Andrew_Jackson) killed Charles Dickinson in a duel in 1806.
- [Martin Van Buren](https://en.wikipedia.org/wiki/Martin_Van_Buren) is the only president whose first language was not English. He grew up speaking Dutch.
- [William Henry Harrison](https://en.wikipedia.org/wiki/William_Henry_Harrison) died after 31 days in office, the shortest presidency.
- [John Tyler](https://en.wikipedia.org/wiki/John_Tyler) had 15 children, more than any other president.
- [James K. Polk](https://en.wikipedia.org/wiki/James_K._Polk) promised to serve only one term, and he kept the promise.
- [Zachary Taylor](https://en.wikipedia.org/wiki/Zachary_Taylor) had never voted before 1848, the year he was elected president.
- [Millard Fillmore](https://en.wikipedia.org/wiki/Millard_Fillmore) was the last president who belonged to the Whig Party while in office.
- [Franklin Pierce](https://en.wikipedia.org/wiki/Franklin_Pierce) was the first president to deliver his inaugural address from memory.
- [James Buchanan](https://en.wikipedia.org/wiki/James_Buchanan) is the only president who never married.
- [Abraham Lincoln](https://en.wikipedia.org/wiki/Abraham_Lincoln) is the only president who held a patent. It covered a device that floats riverboats over shallow water.
- [Andrew Johnson](https://en.wikipedia.org/wiki/Andrew_Johnson) worked as a tailor before he entered politics.
- [Ulysses S. Grant](https://en.wikipedia.org/wiki/Ulysses_S._Grant) was born Hiram Ulysses Grant.
- [Rutherford B. Hayes](https://en.wikipedia.org/wiki/Rutherford_B._Hayes) was the first president to take the oath of office in the White House.
- [James A. Garfield](https://en.wikipedia.org/wiki/James_A._Garfield) published his own proof of the Pythagorean theorem in 1876.
- [Chester A. Arthur](https://en.wikipedia.org/wiki/Chester_A._Arthur) had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.
- [Grover Cleveland](https://en.wikipedia.org/wiki/Grover_Cleveland) married in the Blue Room of the White House in 1886, during his first term.
- [Benjamin Harrison](https://en.wikipedia.org/wiki/Benjamin_Harrison) brought electricity to the White House, but he and his wife feared the light switches.
- [William McKinley](https://en.wikipedia.org/wiki/William_McKinley) campaigned in 1896 from his front porch in Canton, Ohio.
- [Theodore Roosevelt](https://en.wikipedia.org/wiki/Theodore_Roosevelt) won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.
- [William Howard Taft](https://en.wikipedia.org/wiki/William_Howard_Taft) is the only person to have been both president and chief justice.
- [Woodrow Wilson](https://en.wikipedia.org/wiki/Woodrow_Wilson) is the only president who earned a PhD.
- [Warren G. Harding](https://en.wikipedia.org/wiki/Warren_G._Harding) was the first sitting senator elected president.
- [Calvin Coolidge](https://en.wikipedia.org/wiki/Calvin_Coolidge) is the only president born on Independence Day.
- [Herbert Hoover](https://en.wikipedia.org/wiki/Herbert_Hoover) developed gold mines in China before he entered politics.
- [Franklin D. Roosevelt](https://en.wikipedia.org/wiki/Franklin_D._Roosevelt) is the only president who served more than two terms.
- The S in [Harry S. Truman](https://en.wikipedia.org/wiki/Harry_S._Truman) does not stand for any one name.
- [Dwight D. Eisenhower](https://en.wikipedia.org/wiki/Dwight_D._Eisenhower) had golf balls painted black so that he could see them against snow.
- [John F. Kennedy](https://en.wikipedia.org/wiki/John_F._Kennedy), at 43, was the youngest person elected president.
- [Lyndon B. Johnson](https://en.wikipedia.org/wiki/Lyndon_B._Johnson) took the oath of office aboard Air Force One.
- [Richard Nixon](https://en.wikipedia.org/wiki/Richard_Nixon) was the first president to visit Israel.

## Open questions

There are none.
