# The `loadable` keyword in a selection

`loadable` in front of a selection gives the reader a function instead of a value. A call constructs the selection on the record that the reader was read from, and returns the value and a cleanup.

```text
field Root.Page {
  loadable(id: FooId) foo(id)
  details: loadable(id: FooId) {
    foo(id)
    bar
  }
}
```

```ts
// the type of data
{
  readonly foo: (id: FooId) => ItemCleanupPair<...>;
  readonly details: (id: FooId) => ItemCleanupPair<{ foo, bar }>;
}
```

The first selection has the name of its field. A set has no name of its own, so the second needs an alias.

`loadable` cuts the selection after it out of the field and makes it an anonymous field. [anonymous-fields.md](anonymous-fields.md) defines anonymous fields, the grammar and the rule for the value of each selection. The top-level `loadable` of that doc and the `loadable` of this one use the same key, the same planner function, the same kind of plan file and the same runtime function, `executeLoadable`. The enclosing plan only keeps a step that remembers the record and the captured variables and calls `executeLoadable`.

## What the user writes and gets

`loadable` stands in front of any selection, and the result is a selection:

- `loadable foo`, `loadable foo { name }` and `loadable match foo { ... }` return the value that the selection has without `loadable`.
- `details: loadable { foo bar }` returns `{ foo, bar }`, read from the current record.
- `loadable as Some { name }` returns `{ name } | null`. The name is `Some`.
- `loadable(x: X) loadable(y: Y) foo(x, y)` returns a function that returns a function.
- `match item { Ready => loadable Card  Pending => {} }` gives the arm `Ready` a function as its value.

The value of `loadable<T>(p) S` is `<T>(p) => ItemCleanupPair<the value of S>` in every case.

The parameters use the grammar of a field's parameters. They are in scope in everything after them, together with the parameters of the field and of each enclosing `loadable`. These two literals differ in the call that supplies `x`:

```text
loadable(x: X) foo { loadable bar(x) { name } }
loadable foo { loadable(x: X) bar(x) { name } }
```

A function captures the enclosing variables that it uses:

```text
field Root.AllTermsPage(pageSize: PageSize) {
  loadable(after: Option<Cursor>) termsAfter(after, pageSize) {
    number
    Card
  }
}
```

`data.termsAfter(after)` uses `after` and the `pageSize` of this execution of `AllTermsPage`.

Type parameters stand after the keyword, as at the top level. The type parameters of the enclosing field are in scope and are not declared again. In a field on `Array<T>`, `loadable<U>(key: U) get<U>(key)` has the type `<U>(key: U) => ItemCleanupPair<...>`, and a captured variable can have the type `T`. Plans hold no types, so neither changes a plan.

### Errors

- `loadable(id: FooId) foo`: "Missing argument `id` for `Root.foo`." An omitted argument is always an error. The parameter is also reported as unused.
- `loadable { foo }` without an alias: the error of [aliased-selection-set.md](../../past/language/aliased-selection-set.md) for a set without an alias.
- A parameter that has the name of a variable in scope: "`Root.Page` declares `id` more than once." Two sibling loadables can declare the same name. The same rule holds for type parameters: "The type parameter `T` is declared more than once." Open question 2 covers this.
- A parameter that nothing uses: "The parameter `id` of `loadable` is not used."
- `match loadable foo { Some => { name } None => {} }`: "`foo` is loadable, so it is a function and has no variants to match. Write `loadable match foo { ... }` to match its value." The error points at `loadable`.

### Composition

`loadable(x: X) loadable(y: Y) foo(x, y)` has the type `(x: X) => ItemCleanupPair<(y: Y) => ItemCleanupPair<the value of foo>>`. At run time:

- A call of the outer function constructs nothing. It returns the inner function, which holds `x` and the record.
- The cleanup of the outer call has nothing to dispose. The caller still receives a pair, because each `loadable` returns one. A caller of a loadable never needs to know what stands after the keyword.
- Each call of the inner function constructs `foo` and gives its own cleanup.
- No cleanup runs the cleanup of a call. The caller of each call owns it. This holds for the cleanup of the enclosing field and for the cleanup of an outer call.
- The functions keep working after those cleanups, because they hold only the record and argument values.

One use is a list whose filter is chosen first and whose pages load later:

```text
field Root.TermSearch {
  termsNamed: loadable(filter: Filter) loadable(after: Option<Cursor>) termsMatching(filter, after) {
    number
    Card
  }
}
```

```ts
const [loadPage] = data.termsNamed(filter);
const [requests, cleanup] = createRequests(loadPage, {
  kind: 'Option.None',
  value: null,
});
```

`createRequests` of #1194 takes a function of one argument that returns an `ItemCleanupPair`, and `loadPage` has that type. The author can also write `loadable(filter: Filter, after: Option<Cursor>) termsMatching(filter, after)` and pass `(after) => data.termsMatching(filter, after)`. Both construct the same things. `loadable` needs no rule for the first form. It follows from "the result is a selection", and a rule against it would be a special case.

### What a boundary changes

The selection after `loadable` is planned on its own:

- Each call constructs the whole selection, and two calls construct twice.
- A field that is selected outside and inside is constructed separately for each. Inside one call, equal selections share one construction, as on any record.
- The cleanup of the parent does not dispose what a call constructed.
- A selection under `loadable` does not count toward the rule that a field may not need its own value on the same record, because it runs after the field has its value. `field Root.Results(after: Cursor) { nextPage: loadable(next: Cursor) Results(next) }` is valid. Its plan contains the step of `nextPage`, which points to the same plan, so planning ends.
- The check for arguments that grow at each level still looks inside. `field Root.a(x: X) { loadable a(Wrap(x)) }` would need a plan for each level.
- A plan error inside points into the declaration of a field, as it does today.
- One plan serves every `T` of a generic parent.

## Change 1: the value of every selection is the value of a step

A record plan has two parts today: steps, and readers that build an object from the values of the steps. A reader builds a set (`readFields`) or picks an arm (`readMatch`). A selection can now be a field, a function or a nested `match` in any position, and each would need its own reader. With `returnData` of [aliased-selection-set.md](../../past/language/aliased-selection-set.md), a set is a step already. This change makes `match` a step too, so each reader is the position of one value.

Users see no change. The generated record plans change.

```ts
// from libs/isograph-runtime/src/executionPlan.ts, before
export type NestedPlan = {
  readonly steps: ExecutionPlan;
  readonly selectionSets: ReadonlyArray<Reader>;
};
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/**
 * `steps` runs on each record that a field declared with `to` points to.
 * `selectionSets` has one entry for each distinct selection that readers wrote
 * under the field, and each entry is the position of its value in the values
 * of `steps`.
 *
 * A step holds a function that returns the `NestedPlan`, so that a step of a
 * `NestedPlan` can hold that same `NestedPlan`.
 */
export type NestedPlan = {
  readonly steps: ExecutionPlan;
  readonly selectionSets: ReadonlyArray<number>;
};
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, before, in pushSelectionSetResults
  for (const read of selectionSets) {
    mutableValues.push(constructedField.readerSelectionSet(constructed, read));
  }
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after, in pushSelectionSetResults
  for (const valueIndex of selectionSets) {
    mutableValues.push(
      constructedField.readerSelectionSet(
        constructed,
        // Only `selectVariant` reads a value that is not an object, and it
        // passes the value through.
        (values: ReadonlyArray<unknown>) => values[valueIndex] as object,
      ),
    );
  }
```

`readFields`, `readMatch`, `Reader` and `MatchArm` are deleted. `matchedArm` replaces `readMatch`:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
/** `data` has one property for each variant with a payload, by its kind. */
export const matchedArm = ({
  data,
  self,
}: {
  readonly data: { readonly [kind: string]: unknown };
  readonly self: { readonly kind: string };
}) => ({
  kind: self.kind,
  value: Object.hasOwn(data, self.kind) ? data[self.kind] : null,
});
```

`readMatch` picks the first arm whose value is not null. `matchedArm` picks the arm by the `kind` of the record, so an arm can have the value null. A property changes: a record whose `kind` is no declared variant throws today, and then gives `{ kind, value: null }`. The types of the enum forbid such a record.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
// a record plan on DeathReason, for match reason { Assassination => { assassin } Medical => {} }
let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('DeathReason.Assassination'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Assassination__record_plan__…,
    },
    {
      kind: 'ConstructOpaqueField',
      field: matchedArm,
      args: [],
      data: [
        {
          alias: 'DeathReason.Assassination' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
  ],
  selectionSets: [1],
});
```

A unit arm needs no step.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    SelectionSet(PlanSelectionSet),
}

pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanReader>,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    SelectionSet(PlanSelectionSet),
    Match(MatchStep),
}

/// Its value is the kind of the record and the value of that variant's arm.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchStep {
    pub entity: EntityName,
    /// The arms of the variants that have a payload.
    pub arms: BTreeMap<VariantName, ValueIndex>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<ValueIndex>,
}
```

`PlanReader`, `MatchProjection` and `ArmProjection` are deleted. `ReaderVariant` holds a `NestedSelectionSet` in place of `NestedFields`, and `NestedFields` is deleted, so one type describes the selection on another record:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderVariant<TVariable, TTypeArguments = Vec<IsoType>> {
    pub entity: EntityName,
    pub variant: VariantName,
    pub nested: Box<NestedSelectionSet<TVariable, TTypeArguments>>,
}
```

The planner finds the position of a value by the selection that reads it:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// A reader depends on aliases and runtime calls. Two readers can agree
/// at every depth even if their calls point to different plan directories.
#[derive(Clone, Copy)]
struct Reader<'db>(&'db ReaderSelectionItem<PlanVariable, ()>);

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum ReaderItem<'db> {
    Field((StepKey<'db>, Option<Reader<'db>>)),
    Variant((VariantKey, Reader<'db>)),
    SelectionSet(Reader<'db>),
    Match(Reader<'db>),
}

impl<'db> ReaderItem<'db> {
    fn of(item: &'db ReaderSelectionItem<PlanVariable, ()>) -> Self {
        match item {
            ReaderSelectionItem::Field(field) => Self::Field((
                StepKey::of(field),
                field
                    .nested_for_plan()
                    .map(|nested| Reader(nested.selection.reference())),
            )),
            ReaderSelectionItem::Variant(variant) => Self::Variant((
                variant.key(),
                Reader(variant.nested.selection.reference()),
            )),
            ReaderSelectionItem::SelectionSet(_) => Self::SelectionSet(Reader(item)),
            ReaderSelectionItem::Match(_) => Self::Match(Reader(item)),
        }
    }
}

impl Ord for Reader<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.0, other.0) {
            (
                ReaderSelectionItem::SelectionSet(left),
                ReaderSelectionItem::SelectionSet(right),
            ) => reader_fields(left).cmp(reader_fields(right)),
            (ReaderSelectionItem::Match(left), ReaderSelectionItem::Match(right)) => left
                .entity
                .cmp(right.entity.reference())
                .then_with(|| reader_arms(left).cmp(reader_arms(right))),
            _ => ReaderItem::of(self.0).cmp(ReaderItem::of(other.0).reference()),
        }
    }
}
```

The last arm ends, because two items of different kinds differ in the variant of `ReaderItem`, and a field or a variant compares its key and then a selection one level deeper.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in impl ValuePositions
    /// The position of the value of `item`. Adds the steps of the sets and
    /// matches in `item` that have no position yet.
    fn value(
        &mut self,
        item: &'db ReaderSelectionItem<PlanVariable, ()>,
        steps: &mut Vec<PlanStep>,
    ) -> ValueIndex {
        let reader = ReaderItem::of(item);
        if let Some(position) = self.0.get(reader.reference()) {
            return position.dereference();
        }
        let step = match item {
            ReaderSelectionItem::Field(_) | ReaderSelectionItem::Variant(_) => {
                return self.position(reader.reference());
            }
            ReaderSelectionItem::SelectionSet(set) => {
                PlanStep::SelectionSet(self.plan_selection_set(set, steps))
            }
            ReaderSelectionItem::Match(matched) => PlanStep::Match(MatchStep {
                entity: matched.entity,
                arms: reader_arms(matched)
                    .filter_map(|(name, payload)| {
                        let key = (matched.entity, name);
                        let position = self.position(ReaderItem::Variant((key, payload?)).reference());
                        (name, position).wrap_some()
                    })
                    .collect(),
            }),
        };
        steps.push(step);
        self.push(reader);
        self.position(ReaderItem::of(item).reference())
    }
```

`plan_selection_set` calls `value` for each item. `nested_record_plan` calls it for each distinct reader, and `anonymous_field_plan` calls it once for its selection, so the special case for a set at the end of `anonymous_field_plan` disappears. `insert_item` adds the variant steps of a `Match`, for the arms that have a payload. `position` indexes the map, as today: the walk that adds the steps visits the same selections.

The generator prints a `MatchStep` as the step above, and `RuntimeFunctionName` gains `MatchedArm` and loses `ReadFields` and `ReadMatch`.

I ran the new executor and `matchedArm` in a scratch copy of `executionPlan.ts`: an arm with the value null, a unit arm, and a nested plan whose two readers are a set and one field. The Rust is not compiled.

## Change 2: any selection in every position

Three positions hold a selection without an alias and accept only one kind of it today. After this change, each accepts any selection:

- An arm: `Some => name` has the value of `name`, and `Some => match reason { ... }` has a tagged union.
- The payload of `as`: `as Some name` is the value of `name`, or null. If `name` can be null, a reader cannot tell the two apart. `match` can.
- The operand of `match`, and `match` without an operand outside an arm: `result: match { Some => { name } None => {} }` matches the current record.

The arm and the payload of a unit variant stay `{}`, because there is no record to select from. The body of a declared field stays a set, because the names in `data` come from it.

The reason is one rule. Without it, each kind of selection would need a list of the places where it may stand, and `loadable` would add an entry to each list.

### The parser

```rust
// from crates/isograph_parser/src/selections.rs, before, in struct VariantSelection
    #[resolve_field(ok)]
    #[parent_variant(VariantSelection, recursive)]
    pub selection_set: Result<WithSpan<SelectionSet>, ()>,
```

```rust
// from crates/isograph_parser/src/selections.rs, after, in struct VariantSelection
    #[resolve_field(ok)]
    #[parent_variant(Variant, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
```

`SelectionItemParent` gains `Variant(PathLink<'a, VariantSelectionPath<'a>>)`, and `SelectionSetParent` loses `VariantSelection`.

The arms of a `match` are the last brace group of the selection. An operand can take a group only if enough groups stay for each enclosing `match`:

```text
match foo { arms }                     the operand is foo
match { arms }                         no operand
match { foo } { arms }                 the operand is a set
match foo { name } { arms }            the operand is foo { name }
match match foo { arms } { arms }      the inner match takes the first group
```

An item ends at a line break or a comma outside brackets, so the count is known before the operand is parsed, and the grammar has one reading for each literal.

```rust
// from crates/isograph_parser/src/chunk_stream.rs, after, in impl ItemCursor
    /// The number of brace groups from here to the end of the item.
    pub(crate) fn brace_groups(&mut self) -> usize {
        let later = self
            .items
            .after_next()
            .filter(|item| is_brace_group(item.item.reference()))
            .count();
        later + usize::from(self.next_is_brace_group())
    }

    pub(crate) fn next_is_brace_group(&mut self) -> bool {
        self.items
            .peek()
            .is_some_and(|peek| is_brace_group(peek.view().item.reference()))
    }
```

```rust
// from crates/isograph_parser/src/chunk_stream.rs, after
fn is_brace_group(item: &ChunkContentItem) -> bool {
    matches!(
        item,
        ChunkContentItem::Group(group) if group.opening.item.0 == BracketKind::Brace
    )
}
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// The number of brace groups at the end of the item that hold the arms of
/// enclosing matches.
#[derive(Clone, Copy)]
pub(crate) struct ArmGroups(pub usize);

pub(crate) fn parse_selection_item(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
    arms: ArmGroups,
) -> Result<SelectionItem, WithSpan<AstError>> {
    match consume_keyword_or_set(cursor, arms)? {
        Some(selection) => selection.wrap_ok(),
        None => parse_field(cursor, expected_name, arms),
    }
}

/// The selection after `as V` or after the header of a `loadable`. When only arms follow, the selection is missing
/// and the parser reports nothing, because the operand of a `match` is then
/// not an enum, which is the error that the user sees.
fn consume_inner_selection(
    cursor: &mut ItemCursor<'_>,
    arms: ArmGroups,
) -> Result<WithSpan<Box<SelectionItem>>, ()> {
    if arms.0 > 0 && next_is_arms(cursor, arms) {
        return ().wrap_err();
    }
    cursor
        .spanning(|cursor| {
            parse_selection_item(cursor, Expectation::Selection, arms).map(Box::new)
        })
        .map_err(|error| cursor.report_error(error))
}

/// `match <operand> { arms }` after the keyword.
fn parse_match(
    cursor: &mut ItemCursor<'_>,
    arms: ArmGroups,
) -> Result<MatchSelection, WithSpan<AstError>> {
    let arms = ArmGroups(arms.0 + 1);
    let operand = if next_is_arms(cursor, arms) {
        None
    } else {
        cursor
            .spanning(|cursor| {
                parse_selection_item(cursor, Expectation::Selection, arms).map(Box::new)
            })?
            .wrap_some()
    };
    MatchSelection {
        operand,
        arms: consume_match_arms(cursor),
    }
    .wrap_ok()
}

fn next_is_arms(cursor: &mut ItemCursor<'_>, arms: ArmGroups) -> bool {
    cursor.next_is_brace_group() && cursor.brace_groups() <= arms.0
}
```

`parse_field` and the set branch of `consume_keyword_or_set` take a brace group only if `cursor.brace_groups() > arms.0`. A selection in a set, in an arm and at the top level starts with `ArmGroups(0)`. `next_is_arms`, `next_is_brace_group` and `is_brace_group` return a `bool`, because each answers a yes/no question about one token.

### Keywords

Today `as` and `match` are keywords only before a name, and a field can have the name `match`. `match { ... }` in a set then has two readings: the field `match` with a set, and a `match` on the current record. This change makes `as` and `match` keywords wherever a selection starts, and change 3 does the same for `loadable`. An alias can still have these names, because a colon follows it. A declaration reports the name:

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("A field cannot be named `{0}`, because `{0}` is a keyword in a selection.")]
    KeywordFieldName(SelectableName),
```

Open question 1 covers this.

### An operand that is not an enum

`match` reads a record, so its operand is a field without a set, or nothing. Every other operand parses, and the check reports why its value has no variants. The operand itself is checked like any selection, so hover, go-to-definition, completion and formatting work inside it. The arms are not checked, because there is no variant to look up.

```rust
// from crates/isograph_compiler/src/validation/match_operand.rs, after
/// The operand of a `match` is a selection whose value is not a record.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum MatchOperandError {
    #[error("A selection set is an object and has no variants to match.")]
    SelectionSet,
    #[error("`as {0}` is an object or null and has no variants to match.")]
    Variant(VariantName),
    #[error("The result of a `match` is not a record and has no variants to match.")]
    Match,
}
```

A field with a set reports `SelectionSet` at the set. The error for a field whose record is not an enum stays `ExpectedEnumError`. These errors are a type of their own, because `NonEnumType` holds the types of records, and an operand of this kind has no record type.

In the resolved form, `match foo { ... }` stays the field `foo` with a nested `Match`, and `match { ... }` is a `Match` item.

An item without a default name needs an alias. For a selection that ends in a set, the error is the one of [aliased-selection-set.md](../../past/language/aliased-selection-set.md). For `match { ... }` it is "A `match` without an operand needs an alias, like `result: match { ... }`."

## Change 3: `loadable` in a selection, and the fun fact

The parser, the checks, the planner, the generator and the editor ship together, because source that parses must also compile. The runtime step ships with them, because nothing else uses it.

### The runtime step

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
type ExecutionPlanStep =
  | ConstructFieldStep
  | ConstructDisposableFieldStep
  | ConstructOpaqueFieldStep
  | ConstructDisposableOpaqueFieldStep
  | LoadableStep;

/**
 * Appends a function. Each call runs `plan` on the record that this step runs
 * on, and returns its last value in a pair with a cleanup.
 *
 * The variables of `plan` are the first `parameterCount` arguments of the call,
 * then this plan's variables at the indexes in `captured`.
 */
type LoadableStep = {
  readonly kind: 'Loadable';
  readonly plan: () => ExecutionPlan;
  readonly parameterCount: number;
  readonly captured: ReadonlyArray<number>;
};
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after, at the start of the loop in runPlan
    if (step.kind === 'Loadable') {
      values.push(loadableFunction(step, variables, record));
      continue;
    }
```

```ts
// from libs/isograph-runtime/src/executionPlan.ts, after
function loadableFunction(
  step: LoadableStep,
  variables: Variables,
  record: unknown,
): (...parameters: ReadonlyArray<unknown>) => ItemCleanupPair<unknown> {
  const captured = step.captured.map((index) => variables[index]);
  return (...parameters) =>
    executeLoadable(
      step.plan(),
      // An event handler passes its event to a function without parameters.
      [...parameters.slice(0, step.parameterCount), ...captured],
      record,
    );
}
```

`executeLoadable` does not change. The step adds nothing to the cleanups of its plan.

I ran this in the scratch copy: a loadable in a loadable that captures a variable of the enclosing plan, calls after both outer cleanups, two calls with separate cleanups, and a loadable set. TypeScript 5.6.3 accepts a generic function type as the argument of `ItemCleanupPair`, infers both levels of `loadable<T>(a: T) loadable<U>(b: U) pair<T, U>(a, b)`, and accepts `data.termsNamed(filter)[0]` as the first argument of `createRequests` with its signature in #1194.

### The parser

Both positions have the same header, so it becomes a type:

```rust
// from crates/isograph_parser/src/selections.rs, after
/// `loadable(id: FooId) foo(id)` in a selection
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableSelection {
    #[resolve_field]
    #[parent_variant(Selection)]
    pub header: WithSpan<LoadableHeader>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
}

/// `loadable<T>(id: FooId)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = LoadableHeaderParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableHeader {
    #[resolve_field]
    pub keyword: WithSpan<LoadableKeyword>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field]
    #[parent_variant(Loadable)]
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
}

#[derive(Debug)]
pub enum LoadableHeaderParent<'a> {
    Declaration(LoadableDeclarationPath<'a>),
    Selection(LoadableSelectionPath<'a>),
}

pub type LoadableSelectionPath<'a> =
    PositionResolutionPath<&'a LoadableSelection, SelectionItemParent<'a>>;
pub type LoadableHeaderPath<'a> =
    PositionResolutionPath<&'a LoadableHeader, LoadableHeaderParent<'a>>;
```

`LoadableDeclaration` holds `header: WithSpan<LoadableHeader>` in place of its three fields. The parent of `LoadableKeyword` is `LoadableHeaderPath`. In `TypeParameterListParent` and `VariableDeclarationListParent`, the variant `LoadableDeclaration` becomes `Loadable(LoadableHeaderPath<'a>)`. `SelectionItem` gains `Loadable(LoadableSelection)`, and `SelectionItemParent` gains `Loadable(PathLink<'a, LoadableSelectionPath<'a>>)`.

```rust
// from crates/isograph_parser/src/selections.rs, after
/// The rest of the header after the keyword at `keyword`.
pub(crate) fn parse_loadable_header(
    cursor: &mut ItemCursor<'_>,
    keyword: WithSpan<LoadableKeyword>,
) -> LoadableHeader {
    LoadableHeader {
        keyword,
        type_parameters: consume_field_type_parameter_list(cursor),
        variable_definitions: consume_variable_declaration_list(cursor),
    }
}
```

`parse_loadable` calls it at the top level. `consume_keyword_or_set` calls it after the keyword `loadable` and then `consume_inner_selection(cursor, arms)`. `default_name` of a `Loadable` is the default name of its selection.

The formatter prints `loadable(id: FooId) foo(id)`. Today a closing parenthesis has no space before a name, and a period after a closing bracket, as in `Option<Number>.Some(5)`, must stay without one:

```rust
// from crates/isograph_parser/src/layout.rs, before
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded)) => Gap::Inline(" "),
```

```rust
// from crates/isograph_parser/src/layout.rs, after
        (Spaced | SpaceAfter, _)
        | (_, Spaced | SpaceBefore | Open(Group::Block | Group::Padded))
        | (Close, Plain) => Gap::Inline(" "),
```

`Layout` gains the variant `Tight`, which has no space on either side unless its neighbor asks for one, and `RecordedToken::new` gives it to `Token::Period`.

### Variables and type parameters in scope

`variable_for_path` serves hover, go-to-definition, references and rename. It walks outward through each selection and stops at the first declaration of the name:

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after
fn variable_in_item<'a>(
    parent: &SelectionItemParent<'a>,
    name: VariableName,
) -> Option<&'a VariableDeclaration> {
    match parent {
        SelectionItemParent::AliasedSelection(aliased) => {
            variable_in_set(aliased.parent.parent.parent.reference(), name)
        }
        SelectionItemParent::Variant(variant) => {
            variable_in_item(variant.parent.reference(), name)
        }
        SelectionItemParent::MatchOperand(matched) => {
            variable_in_item(matched.parent.reference(), name)
        }
        SelectionItemParent::MatchArm(arm) => {
            variable_in_item(arm.parent.parent.parent.parent.reference(), name)
        }
        SelectionItemParent::Loadable(loadable) => {
            variable_in_list(loadable.inner.header.item.variable_definitions.as_ref(), name)
                .or_else(|| variable_in_item(loadable.parent.reference(), name))
        }
        SelectionItemParent::LoadableDeclaration(loadable) => {
            variable_in_list(loadable.inner.header.item.variable_definitions.as_ref(), name)
        }
    }
}

fn variable_in_set<'a>(
    parent: &SelectionSetParent<'a>,
    name: VariableName,
) -> Option<&'a VariableDeclaration> {
    match parent {
        SelectionSetParent::SelectableDeclaration(field) => {
            variable_in_list(field.inner.variable_definitions.as_ref(), name)
        }
        SelectionSetParent::Selection(selection) => {
            variable_in_item(selection.parent.reference(), name)
        }
        SelectionSetParent::Item(item) => variable_in_item(item, name),
    }
}

fn variable_in_list(
    list: Option<&WithSpan<VariableDeclarationList>>,
    name: VariableName,
) -> Option<&VariableDeclaration> {
    items_that_parsed(list?.item.0.reference())
        .map(|variable| variable.item.reference())
        .find(|variable| variable.name.item.0 == name)
}
```

`type_parameter_for_path` walks in the same way through the type parameter lists of the headers. A type in a header, for example of a parameter, looks in the header first. The walk to the enclosing declaration of anonymous-fields.md goes through a `Loadable` without change of record.

### Checks

One function gives the scope under a header, for both positions:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// What a selection under a `loadable` can use: the names of the enclosing
/// scope, then the names of the header.
pub(crate) struct LoadableScope {
    pub type_parameters: IndexSet<TypeParameterName>,
    /// `None` when the variables of the enclosing scope are unknown or a
    /// parameter did not parse.
    pub variables: Option<Vec<ArgumentDefinition>>,
}

pub(crate) fn loadable_scope<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    header: &LoadableHeader,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> LoadableScope {
    let mut type_parameters = scope.type_parameters.iter().copied().collect::<IndexSet<_>>();
    parameters(header.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut type_parameters, parameter, report);
    });
    let mut variables = scope.variables.unwrap_or_default().to_vec();
    let slots = header
        .variable_definitions
        .iter()
        .flat_map(|list| list.item.0.iter());
    slots
        .clone()
        .filter_map(|slot| slot.item.as_ref().ok())
        .for_each(|slot| {
            let parameter = slot.item.item.reference();
            let name = parameter.name;
            let _ = resolve_field_type(
                db,
                client,
                type_parameters.as_slice(),
                parameter.type_.reference(),
                scope.parse_errors,
                report,
            );
            if variables.iter().any(|known| known.name == name.item.0) {
                let duplicate = DuplicateArgumentDefinition {
                    owner: scope.owner,
                    variable: name.item.0,
                };
                report(
                    ValidationError::DuplicateArgumentDefinition(duplicate)
                        .with_span(name.location),
                );
                return;
            }
            variables.push(ArgumentDefinition {
                name: name.item.0,
                type_: parameter_type(
                    db,
                    client,
                    type_parameters.as_slice(),
                    slot,
                    scope.parse_errors,
                ),
            });
        });
    literal_argument_name_errors(header.variable_definitions.as_ref()).for_each(&mut *report);
    let parsed = slots.into_iter().all(|slot| slot.item.is_ok());
    LoadableScope {
        type_parameters,
        variables: scope
            .variables
            .and(parsed.to_option())
            .map(|()| variables),
    }
}
```

At the top level, the enclosing scope has no type parameters and no variables. `loadable_declaration_errors` and `anonymous_field` of anonymous-fields.md call `loadable_scope` in place of their own code for the header.

`validate_item` gains the arm:

```rust
// from crates/isograph_compiler/src/validation.rs, after, in validate_item
        SelectionItem::Loadable(loadable) => {
            let header = loadable.header.item.reference();
            let inner = loadable_scope(db, client, scope, header, &mut |error| {
                report(site.diagnostic(error));
            });
            let scope = Scope {
                type_parameters: inner.type_parameters.as_slice(),
                variables: inner.variables.as_deref(),
                ..scope
            };
            if let Ok(selection) = loadable.selection.as_ref() {
                validate_item(
                    db,
                    client,
                    scope,
                    parent,
                    selection.item.reference(),
                    extra,
                    report,
                );
            }
        }
```

`parent` stays the same, because the function reads the current record. `unused_parameter_errors` of anonymous-fields.md collects the declarations of every header in the literal and the declaration that each use resolves to, by location, and reports the rest. A use inside a nested `loadable` counts.

`MatchOperandError` gains two variants, both reported at the keyword:

```rust
// from crates/isograph_compiler/src/validation/match_operand.rs, after, in enum MatchOperandError
    /// The operand is `loadable` in front of a field without a set.
    #[error("`{0}` is loadable, so it is a function and has no variants to match. Write `loadable match {0} {{ ... }}` to match its value.")]
    LoadableField(SelectionName),
    #[error("A `loadable` selection is a function and has no variants to match.")]
    Loadable,
```

### The resolved selection

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in enum ReaderSelectionItem
    Loadable(ReaderLoadable<TVariable, TTypeArguments>),
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// A function that constructs `selection` on the record it is selected on.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderLoadable<TVariable, TTypeArguments = Vec<IsoType>> {
    /// One `IsoType::Parameter` for each type parameter. Plans hold `()`.
    pub type_parameters: TTypeArguments,
    /// The variables that the function's parameters bind, in order.
    pub parameters: Vec<TVariable>,
    /// One type for each parameter. Plans hold `()`.
    pub parameter_types: TTypeArguments,
    /// The variables of the enclosing scope that `selection` uses, in the order
    /// of first use.
    pub captured: Vec<TVariable>,
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments>>,
    /// The outer entity of the record.
    pub entity: Option<EntityName>,
}
```

`type_parameters` uses `TTypeArguments`, so that the form in a plan has no names of types and two loadables that differ only in them have one plan.

The top-level form uses the same type. Its record is the first argument of the function, and it captures nothing:

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, before
pub struct AnonymousField {
    pub type_parameters: Vec<TypeParameterName>,
    pub record: IsoType,
    pub parameters: Vec<ArgumentDefinition>,
    pub selection: ReaderSelectionItem<VariableName>,
}
```

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
pub struct AnonymousField {
    pub record: IsoType,
    pub loadable: ReaderLoadable<VariableName>,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// `Err` when the header or the selection has an error.
pub(crate) fn reader_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    header: &LoadableHeader,
    selection: WithSpan<&SelectionItem>,
) -> DiagnosticResult<ReaderLoadable<VariableName>> {
    let unchecked = || Diagnostic::new(UncheckedArgumentsError(scope.owner).to_string(), None);
    let mut problem = None;
    let inner = loadable_scope(db, client, scope, header, &mut |error| {
        problem.get_or_insert(error.item);
    });
    if let Some(problem) = problem {
        return Diagnostic::new(problem.to_string(), None).wrap_err();
    }
    let variables = inner.variables.ok_or_else(unchecked)?;
    let (parameters, parameter_types) = variables
        .iter()
        .skip(scope.variables.map_or(0, <[_]>::len))
        .map(|parameter| {
            let type_ = parameter.type_.clone().map_err(|_| unchecked())?;
            (parameter.name, type_).wrap_ok()
        })
        .collect::<DiagnosticResult<(Vec<_>, Vec<_>)>>()?;
    let inside = Scope {
        type_parameters: inner.type_parameters.as_slice(),
        variables: variables.as_slice().wrap_some(),
        ..scope
    };
    let selection = reader_item(db, client, inside, parent, selection)?;
    let mut used = IndexSet::new();
    push_used_variables(selection.reference(), &mut used);
    ReaderLoadable {
        type_parameters: inner
            .type_parameters
            .iter()
            .skip(scope.type_parameters.len())
            .copied()
            .map(IsoType::Parameter)
            .collect(),
        captured: used
            .into_iter()
            .filter(|name| !parameters.contains(name))
            .collect(),
        parameters,
        parameter_types,
        selection: selection.boxed(),
        entity: parent.item.type_.entity_name(),
    }
    .wrap_ok()
}

/// Adds the variables that `item` uses from the scope around it.
fn push_used_variables(
    item: &ReaderSelectionItem<VariableName>,
    used: &mut IndexSet<VariableName>,
) {
    match item {
        ReaderSelectionItem::Field(selection) => {
            selection.arguments.iter().for_each(|argument| {
                for_each_variable(argument, &mut |name| {
                    used.insert(name.dereference());
                });
            });
            if let Some(Ok(nested)) = selection.selection_set.as_ref() {
                push_used_variables(nested.selection.reference(), used);
            }
        }
        ReaderSelectionItem::Variant(variant) => {
            push_used_variables(variant.nested.selection.reference(), used);
        }
        ReaderSelectionItem::SelectionSet(set) => set
            .0
            .values()
            .for_each(|item| push_used_variables(item, used)),
        ReaderSelectionItem::Match(matched) => matched
            .arms
            .values()
            .flatten()
            .for_each(|payload| push_used_variables(payload.selection.reference(), used)),
        ReaderSelectionItem::Loadable(loadable) => {
            used.extend(loadable.captured.iter().copied());
        }
    }
}

fn for_each_variable<TVariable>(
    value: &ArgumentValue<TVariable>,
    visit: &mut impl FnMut(&TVariable),
) {
    match value {
        ArgumentValue::Variable(variable) => visit(variable),
        ArgumentValue::String(_) | ArgumentValue::Number(_) | ArgumentValue::Boolean(_) => {}
        ArgumentValue::Object(record) => record
            .entries
            .values()
            .for_each(|entry| for_each_variable(entry, visit)),
        ArgumentValue::List(items) => {
            items.iter().for_each(|item| for_each_variable(item, visit));
        }
        ArgumentValue::Wrapper(wrapper) => for_each_variable(wrapper.payload.reference(), visit),
        ArgumentValue::Variant(variant) => variant
            .payload
            .iter()
            .for_each(|payload| for_each_variable(payload, visit)),
    }
}
```

An outer `loadable` captures what an inner one captures, except its own parameters.

### The plan

The variables of the plan are the parameters, then the captured variables in the order of first use. `compose_loadable` renumbers them, and `compose_item` calls it:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn compose_loadable(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    loadable: &ReaderLoadable<VariableName>,
) -> ReaderLoadable<PlanVariable, ()> {
    let parameters = (0..loadable.parameters.len())
        .map(PlanVariable)
        .collect::<Vec<_>>();
    let mut captured = IndexSet::new();
    let captured_values = loadable
        .captured
        .iter()
        .filter_map(|name| received.get_key_value(name))
        .map(|(name, value)| {
            let inside = map_variables(value.dereference(), &mut |outer| {
                let (index, _) = captured.insert_full(outer.dereference());
                ArgumentValue::Variable(PlanVariable(parameters.len() + index))
            });
            (name.dereference(), inside)
        })
        .collect::<Vec<_>>();
    let parameter_values = parameters
        .iter()
        .copied()
        .map(ArgumentValue::Variable)
        .collect::<Vec<_>>();
    let received = loadable
        .parameters
        .iter()
        .copied()
        .zip(parameter_values.iter())
        .chain(captured_values.iter().map(|(name, value)| (name.dereference(), value)))
        .collect::<BTreeMap<_, _>>();
    ReaderLoadable {
        type_parameters: (),
        parameter_types: (),
        selection: compose_item(received.reference(), loadable.selection.reference()).boxed(),
        entity: loadable.entity,
        captured: captured.into_iter().collect(),
        parameters,
    }
}

impl ReaderLoadable<PlanVariable, ()> {
    fn key<TProfile: CompilationProfile>(&self, db: &IsographDb<TProfile>) -> AnonymousFieldKey {
        AnonymousFieldKey {
            entity: self.entity,
            selection: pico::intern_ref(db, self.selection.as_ref()),
        }
    }
}
```

`AnonymousField::key` becomes `compose_loadable(BTreeMap::new().reference(), self.loadable.reference()).key(db)`. A captured variable that has a literal as its value, because a selection wrote the literal, becomes part of the selection and is not captured.

`map_variables` is the body of `compose_value` with the `Variable` arm passed in. `compose_value` calls it and keeps its existing `expect`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
fn compose_value(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    value: &ArgumentValue<VariableName>,
) -> ArgumentValue<PlanVariable> {
    map_variables(value, &mut |name| {
        received
            .get(name)
            .expect("check_value accepts only declared variables and each has a received value")
            .dereference()
            .clone()
    })
}

fn map_variables<TFrom, TTo>(
    value: &ArgumentValue<TFrom>,
    map: &mut impl FnMut(&TFrom) -> ArgumentValue<TTo>,
) -> ArgumentValue<TTo> {
    match value {
        ArgumentValue::Variable(variable) => map(variable),
        ArgumentValue::String(string) => ArgumentValue::String(string.dereference()),
        ArgumentValue::Number(number) => ArgumentValue::Number(number.dereference()),
        ArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()),
        ArgumentValue::Object(record) => ArgumentValue::Object(ObjectArgumentValue {
            entity: record.entity,
            entries: record
                .entries
                .iter()
                .map(|(key, entry)| (key.dereference(), map_variables(entry, map)))
                .collect(),
        }),
        ArgumentValue::List(items) => {
            ArgumentValue::List(items.iter().map(|item| map_variables(item, map)).collect())
        }
        ArgumentValue::Wrapper(wrapper) => ArgumentValue::Wrapper(
            WrapperArgumentValue {
                entity: wrapper.entity,
                declared_payload: wrapper.declared_payload.clone(),
                payload: map_variables(wrapper.payload.reference(), map),
            }
            .boxed(),
        ),
        ArgumentValue::Variant(variant) => ArgumentValue::Variant(
            VariantArgumentValue {
                entity: variant.entity,
                variant: variant.variant,
                payload: variant
                    .payload
                    .as_ref()
                    .map(|payload| map_variables(payload, map)),
            }
            .boxed(),
        ),
    }
}
```

The step holds the key that anonymous-fields.md defines:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in enum PlanStep
    Loadable(LoadableStep),
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// A step whose value is a function that runs `plan` on the record of this
/// step. The variables of `plan` are the function's parameters, then
/// `captured`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadableStep {
    pub plan: AnonymousFieldKey,
    pub parameter_count: usize,
    pub captured: Vec<PlanVariable>,
}
```

The step reads only the record and the variables, so it stands before the steps of the fields. Equal loadables on one record share a step.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// Variants and loadables do not depend on another step, so they precede
/// every field that could read them.
#[derive(Default)]
struct StepOrder<'db> {
    variants: BTreeMap<VariantKey, BTreeSet<NestedSelections<'db>>>,
    loadables: BTreeSet<&'db ReaderLoadable<PlanVariable, ()>>,
    fields: IndexMap<StepKey<'db>, StepField<'db>>,
}
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in insert_item
        ReaderSelectionItem::Loadable(loadable) => {
            step_order.loadables.insert(loadable);
            ().wrap_ok()
        }
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in steps, between variants and fields
    plan.extend(step_order.loadables.into_iter().map(|loadable| {
        positions.push(ReaderItem::Loadable(loadable));
        PlanStep::Loadable(LoadableStep {
            plan: loadable.key(db),
            parameter_count: loadable.parameters.len(),
            captured: loadable.captured.clone(),
        })
    }));
```

`insert_item` does not enter the selection. `anonymous_field_plan` plans it from the key with an empty `entered`, so the check for a field that needs its own value starts over inside. `ReaderItem` gains `Loadable(&'db ReaderLoadable<PlanVariable, ()>)`, and `value` returns its position as it does for a field.

`walk_plans` now finds anonymous fields inside plans, so both kinds of key go into one queue:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// A plan that has its own generated file.
#[derive(Clone, Debug, PartialEq, Eq, Hash, derive_more::From)]
pub enum PlanKey {
    AnonymousField(AnonymousFieldKey),
    Record(RecordPlanKey),
}

struct WalkedPlans {
    keys: IndexSet<PlanKey>,
    errors: IndexSet<PlanError>,
}

/// Each plan that a literal of `client` reaches, each once, in the order in
/// which it is first reached.
#[memo]
pub fn plan_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<Vec<PlanKey>, PlanError>
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after, in walk_plans
    let mut index = 0;
    while let Some(key) = walked.keys.get_index(index).cloned() {
        index += 1;
        let steps = match key {
            PlanKey::AnonymousField(key) => anonymous_field_plan(db, client, key).as_ref(),
            PlanKey::Record(key) => nested_record_plan(db, client, key)
                .as_ref()
                .map(|plan| plan.steps.reference()),
        };
        match steps {
            Ok(steps) if growing.is_ok() => walked.keys.extend(steps.nested_keys()),
            Ok(_) => {}
            Err(error) => {
                walked.errors.insert(error.clone());
            }
        }
    }
```

`plan_keys` replaces `anonymous_field_keys` and `record_plan_keys`. `ExecutionPlan::nested_keys` returns a `PlanKey` for each step that has one.

### Arguments that grow

`push_field_selections` becomes a function over one item, `push_item_selections`, and reads the selection under a `loadable` too. A parameter of a `loadable` is a new variable in each function and does not grow, so `declared` holds those names:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// `parents` holds the steps from the declaration to `item`, outermost first.
/// `declared` holds the parameters of the enclosing loadables.
fn push_item_selections(
    field: SelectableKey,
    parents: &mut Vec<SelectionStep>,
    declared: &mut Vec<VariableName>,
    item: &ReaderSelectionItem<VariableName>,
    selections: &mut Vec<FieldSelection>,
) {
    match item {
        ReaderSelectionItem::Field(selection) => {
            selections.push(field_selection(field, parents, declared, selection));
            if let Some(nested) = selection.nested_for_plan() {
                let nested = nested.selection.reference();
                push_item_selections(field, parents, declared, nested, selections);
            }
        }
        ReaderSelectionItem::Variant(variant) => {
            let nested = variant.nested.selection.reference();
            push_item_selections(field, parents, declared, nested, selections);
        }
        ReaderSelectionItem::SelectionSet(set) => set.0.iter().for_each(|(alias, item)| {
            parents.push(SelectionStep::Alias(alias.dereference()));
            push_item_selections(field, parents, declared, item, selections);
            parents.pop();
        }),
        ReaderSelectionItem::Match(matched) => {
            matched.arms.iter().for_each(|(variant, payload)| {
                if let Some(payload) = payload {
                    let nested = payload.selection.reference();
                    parents.push(SelectionStep::Arm(variant.dereference()));
                    push_item_selections(field, parents, declared, nested, selections);
                    parents.pop();
                }
            });
        }
        ReaderSelectionItem::Loadable(loadable) => {
            let enclosing = declared.len();
            declared.extend(loadable.parameters.iter().copied());
            let nested = loadable.selection.reference();
            push_item_selections(field, parents, declared, nested, selections);
            declared.truncate(enclosing);
        }
    }
}
```

`first_variable_at` returns `None` for a variable in `declared`. A selection can now stand directly in an arm, so `SelectionAddress` loses its field `alias`, and `parents` becomes `steps: Vec<SelectionStep>`, which ends at the selection itself. `parsed_selection` in `plan_error.rs` follows the same steps through the parsed literal: an alias or an arm takes one step, and `as`, `match` and `loadable` lead to the selection inside them without one.

### Generated files

The plan of `Root.AllTermsPage` keeps this step. The hash is an example.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
  {
    kind: 'Loadable',
    plan: Root__anonymous_field__0123456789abcdef,
    parameterCount: 1,
    captured: [0],
  },
```

`Root/anonymous_fields/0123456789abcdef.ts` is the file that anonymous-fields.md describes. In it, `termsAfter` receives variable 0, which is `after`, and variable 1, which is the captured `pageSize`. A top-level `loadable(after: Option<Cursor>, pageSize: PageSize) Root.termsAfter(after, pageSize) { number Card }` has the same key and uses the same file.

The type in the parameter type of the field is a function type:

```ts
// generated by crates/typescript_artifacts/src/param_type.rs
export type Root__AllTermsPage__param = {
  readonly data: {
    readonly termsAfter: (after: Option<Cursor>) => ItemCleanupPair<
      ReturnType<
        typeof Root__termsAfter__read<{
          readonly Card: Term__Card__output_type;
          readonly number: ReturnType<typeof Term__number__no_selection_set>;
        }>
      >
    >;
  };
  readonly parameters: Root__AllTermsPage__parameters;
  readonly self: Root;
};
```

```rust
// from crates/typescript_artifacts/src/param_type.rs, after
/// `<T>(<parameters>) => ItemCleanupPair<value>`
pub(crate) fn loadable_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    loadable: &ReaderLoadable<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType>
```

`item_type` calls it. `loadable_signature` of anonymous-fields.md becomes this function, and the top-level function adds the parameter `record` in front of its result.

The text that names a plan file must differ for two different keys, so it includes the parameter count and the captured variables:

```rust
// from crates/typescript_artifacts/src/names.rs, after, in push_item_text
        ReaderSelectionItem::Loadable(loadable) => {
            text.push_str(format!("loadable {}(", loadable.parameters.len()).as_str());
            push_separated(text, loadable.captured.iter(), |text, variable| {
                text.push('$');
                text.push_str(variable.0.to_string().as_str());
            });
            text.push(')');
            text.push_str(record_directory(loadable.entity));
            text.push(' ');
            push_item_text(text, loadable.selection.reference());
        }
```

A field that selects itself through a `loadable` needs the return type annotation that [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#selectionset) describes, because its parameter type names its own output type.

### Editor

Completion, go-to-definition, references and rename work under `loadable`, because every walk goes through `SelectionItemParent`. Rename refuses a name that the literal declares twice, which it does today for every variable, so it refuses a name that two sibling loadables declare.

Hover on the keyword shows the header, the function type and the sentence "Each call constructs the selection. The caller runs the cleanup." It shows no file. At the top level one literal has one file. In a field, the plan depends on the arguments that each selection of the field passes, so one `loadable` can have several plan files, or none if nothing selects the field. Open question 4 covers this.

```rust
// from crates/isograph_compiler/src/host_language.rs, after, in trait HostLanguage
    /// The type of the function in the syntax of the host language.
    fn loadable_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
        loadable: &ReaderLoadable<VariableName>,
    ) -> DiagnosticResult<String>;
```

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after
/// The resolved form of `path`, found by the aliases and arms from the
/// declaration to it. `None` when the declaration has an error.
pub fn reader_loadable_for_path<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    path: &LoadableSelectionPath<'_>,
) -> Option<&'db ReaderLoadable<VariableName>>
```

### The fun fact in the presidents demo

The Gallery shows a button under the nameplate. The user sees:

- Before the click, the button "Reveal fun fact". Nothing is requested.
- After the click, "Loading…" and a button "Hide fun fact". The log shows the construction of `funFact` and the start of its request.
- When the response arrives, the fact and "Hide fun fact".
- If the request fails, "The fun fact did not load." with the buttons "Try again" and "Hide fun fact". "Try again" calls the function again. One request in ten fails so that the demo shows this state.

"Hide fun fact" runs the cleanup of the call and shows the first button again. If the user moves to another president or another page, the component unmounts and React runs the same cleanup. In both cases the cleanup cancels a request that is still in flight, and the log shows "request cancelled". A later click requests the fact again.

The data field:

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

`data.funFact` in the component has the type `() => ItemCleanupPair<PromiseWrapper<string>>`. `loadable funFact` has no selection set, and `funFact` has no `to`, so the value in the pair is the `PromiseWrapper` that the field returns.

The component holds the pair of the current call in state. The effect returns the pair's cleanup, so React runs it when another pair or `null` replaces the pair, and on unmount. `App` holds a page's pair in the same way. No new hook is needed, and open question 5 covers whether to add one.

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

    if (loaded == null) {
      return (
        <div className="fun-fact">
          <button
            type="button"
            className="step"
            onClick={() => setLoaded(data.funFact())}
          >
            Reveal fun fact
          </button>
        </div>
      );
    }
    return (
      <div className="fun-fact">
        <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
          <LoadedFunFact
            wrapper={loaded[0]}
            onTryAgain={() => setLoaded(data.funFact())}
          />
        </Suspense>
        <button type="button" className="step" onClick={() => setLoaded(null)}>
          Hide fun fact
        </button>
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

`ReadPromiseWrapper` throws the error of a failed request, which would need an error boundary. `LoadedFunFact` reads the state with `getPromiseState` instead. It throws the promise while the request is pending, so the Suspense boundary shows "Loading…" and renders again when the promise resolves or rejects.

`GalleryPage` selects `FunFact` inside `president { ... }` of its `term`, and renders it after the nameplate.

```text
// from demos/presidents/src/application/pages/GalleryPage.tsx, before
        president {
          TabTitle
          ZoomablePortrait
        }
```

```text
// from demos/presidents/src/application/pages/GalleryPage.tsx, after
        president {
          FunFact
          TabTitle
          ZoomablePortrait
        }
```

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx, before
                      <term.Nameplate />
```

```tsx
// from demos/presidents/src/application/pages/GalleryPage.tsx, after
                      <term.Nameplate />
                      <term.president.FunFact />
```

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

`.fun-fact-pending` joins the selector lists of the `waiting` animation and of its `prefers-reduced-motion` rule.

The fake endpoint answers by the president's ID, so both terms of Grover Cleveland have the same fact.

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

const funFacts: ReadonlyMap<string, string> = new Map([
  [
    'George Washington',
    'George Washington is the only president whom the electors chose unanimously.',
  ],
  [
    'John Adams',
    'John Adams was the first president to live in the White House.',
  ],
  [
    'Thomas Jefferson',
    'Thomas Jefferson wrote his own epitaph, and it does not mention that he was president.',
  ],
  [
    'James Madison',
    'James Madison, at five feet four inches, was the shortest president.',
  ],
  [
    'James Monroe',
    'James Monroe was the third president to die on Independence Day.',
  ],
  [
    'John Quincy Adams',
    'John Quincy Adams was the first president whose father had also been president.',
  ],
  [
    'Andrew Jackson',
    'Andrew Jackson killed Charles Dickinson in a duel in 1806.',
  ],
  [
    'Martin Van Buren',
    'Martin Van Buren is the only president whose first language was not English. He grew up speaking Dutch.',
  ],
  [
    'William Henry Harrison',
    'William Henry Harrison died after 31 days in office, the shortest presidency.',
  ],
  ['John Tyler', 'John Tyler had 15 children, more than any other president.'],
  [
    'James K. Polk',
    'James K. Polk promised to serve only one term, and he kept the promise.',
  ],
  [
    'Zachary Taylor',
    'Zachary Taylor had never voted before 1848, the year he was elected president.',
  ],
  [
    'Millard Fillmore',
    'Millard Fillmore was the last president who belonged to the Whig Party while in office.',
  ],
  [
    'Franklin Pierce',
    'Franklin Pierce was the first president to deliver his inaugural address from memory.',
  ],
  ['James Buchanan', 'James Buchanan is the only president who never married.'],
  [
    'Abraham Lincoln',
    'Abraham Lincoln is the only president who held a patent. It covered a device that floats riverboats over shallow water.',
  ],
  [
    'Andrew Johnson',
    'Andrew Johnson worked as a tailor before he entered politics.',
  ],
  ['Ulysses S. Grant', 'Ulysses S. Grant was born Hiram Ulysses Grant.'],
  [
    'Rutherford B. Hayes',
    'Rutherford B. Hayes was the first president to take the oath of office in the White House.',
  ],
  [
    'James A. Garfield',
    'James A. Garfield published his own proof of the Pythagorean theorem in 1876.',
  ],
  [
    'Chester A. Arthur',
    'Chester A. Arthur had the White House remodeled, with a fifty-foot glass screen by Louis Comfort Tiffany.',
  ],
  [
    'Grover Cleveland',
    'Grover Cleveland married in the Blue Room of the White House in 1886, during his first term.',
  ],
  [
    'Benjamin Harrison',
    'Benjamin Harrison brought electricity to the White House, but he and his wife feared the light switches.',
  ],
  [
    'William McKinley',
    'William McKinley campaigned in 1896 from his front porch in Canton, Ohio.',
  ],
  [
    'Theodore Roosevelt',
    'Theodore Roosevelt won the 1906 Nobel Peace Prize for helping to end the Russo-Japanese War.',
  ],
  [
    'William Howard Taft',
    'William Howard Taft is the only person to have been both president and chief justice.',
  ],
  ['Woodrow Wilson', 'Woodrow Wilson is the only president who earned a PhD.'],
  [
    'Warren G. Harding',
    'Warren G. Harding was the first sitting senator elected president.',
  ],
  [
    'Calvin Coolidge',
    'Calvin Coolidge is the only president born on Independence Day.',
  ],
  [
    'Herbert Hoover',
    'Herbert Hoover developed gold mines in China before he entered politics.',
  ],
  [
    'Franklin D. Roosevelt',
    'Franklin D. Roosevelt is the only president who served more than two terms.',
  ],
  [
    'Harry S. Truman',
    'The S in Harry S. Truman does not stand for any one name.',
  ],
  [
    'Dwight D. Eisenhower',
    'Dwight D. Eisenhower had golf balls painted black so that he could see them against snow.',
  ],
  [
    'John F. Kennedy',
    'John F. Kennedy, at 43, was the youngest person elected president.',
  ],
  [
    'Lyndon B. Johnson',
    'Lyndon B. Johnson took the oath of office aboard Air Force One.',
  ],
  ['Richard Nixon', 'Richard Nixon was the first president to visit Israel.'],
]);
```

I checked each fact on 2026-12-23 against the linked Wikipedia article: [George Washington](https://en.wikipedia.org/wiki/George_Washington), [John Adams](https://en.wikipedia.org/wiki/John_Adams), [Thomas Jefferson](https://en.wikipedia.org/wiki/Thomas_Jefferson), [James Madison](https://en.wikipedia.org/wiki/Heights_of_presidents_and_presidential_candidates_of_the_United_States), [James Monroe](https://en.wikipedia.org/wiki/James_Monroe), [John Quincy Adams](https://en.wikipedia.org/wiki/John_Quincy_Adams), [Andrew Jackson](https://en.wikipedia.org/wiki/Andrew_Jackson), [Martin Van Buren](https://en.wikipedia.org/wiki/Martin_Van_Buren), [William Henry Harrison](https://en.wikipedia.org/wiki/William_Henry_Harrison), [John Tyler](https://en.wikipedia.org/wiki/John_Tyler), [James K. Polk](https://en.wikipedia.org/wiki/James_K._Polk), [Zachary Taylor](https://en.wikipedia.org/wiki/Zachary_Taylor), [Millard Fillmore](https://en.wikipedia.org/wiki/Millard_Fillmore), [Franklin Pierce](https://en.wikipedia.org/wiki/Franklin_Pierce), [James Buchanan](https://en.wikipedia.org/wiki/James_Buchanan), [Abraham Lincoln](https://en.wikipedia.org/wiki/Abraham_Lincoln), [Andrew Johnson](https://en.wikipedia.org/wiki/Andrew_Johnson), [Ulysses S. Grant](https://en.wikipedia.org/wiki/Ulysses_S._Grant), [Rutherford B. Hayes](https://en.wikipedia.org/wiki/Rutherford_B._Hayes), [James A. Garfield](https://en.wikipedia.org/wiki/James_A._Garfield), [Chester A. Arthur](https://en.wikipedia.org/wiki/Chester_A._Arthur), [Grover Cleveland](https://en.wikipedia.org/wiki/Grover_Cleveland), [Benjamin Harrison](https://en.wikipedia.org/wiki/Benjamin_Harrison), [William McKinley](https://en.wikipedia.org/wiki/William_McKinley), [Theodore Roosevelt](https://en.wikipedia.org/wiki/Theodore_Roosevelt), [William Howard Taft](https://en.wikipedia.org/wiki/William_Howard_Taft), [Woodrow Wilson](https://en.wikipedia.org/wiki/Woodrow_Wilson), [Warren G. Harding](https://en.wikipedia.org/wiki/Warren_G._Harding), [Calvin Coolidge](https://en.wikipedia.org/wiki/Calvin_Coolidge), [Herbert Hoover](https://en.wikipedia.org/wiki/Herbert_Hoover), [Franklin D. Roosevelt](https://en.wikipedia.org/wiki/Franklin_D._Roosevelt), [Harry S. Truman](https://en.wikipedia.org/wiki/Harry_S._Truman), [Dwight D. Eisenhower](https://en.wikipedia.org/wiki/Dwight_D._Eisenhower), [John F. Kennedy](https://en.wikipedia.org/wiki/John_F._Kennedy), [Lyndon B. Johnson](https://en.wikipedia.org/wiki/Lyndon_B._Johnson), [Richard Nixon](https://en.wikipedia.org/wiki/Richard_Nixon).

### mental-model.md

"A variable names a parameter of the enclosing selectable declaration." becomes "A variable names a parameter of the enclosing selectable declaration or of an enclosing `loadable`."

The section "Anonymous field" gains this text:

~~~text
`loadable` also stands in a selection:

```text
field Root.Page {
  loadable(id: UserId) user(id) { name }
}
```

It cuts the selection out of the field and makes it an anonymous field on the current record. The value of the selection is a function. Each call constructs the anonymous field and returns its value in a pair with a cleanup, which the caller owns. The function captures the variables of the field that the selection uses.

`loadable` stands in front of any selection, and the result is a selection. So `loadable(x: X) loadable(y: Y) foo(x, y)` is a function that returns a function.
~~~

To the paragraph on a selectable that needs its own value, it adds: "A selection under `loadable` does not count, because it is constructed when the function is called."

### Tests

- Parser: `loadable` in front of each kind of selection, with type parameters, parameters, both and neither. A missing selection keeps the header. The formatter prints each form.
- Validation: each error of this doc. An inner `loadable` uses a parameter of an outer one. Two siblings declare the same name.
- Plan: two loadables that differ only in the names and types of their parameters share a step. A top-level literal and a `loadable` in a field that select the same have one `AnonymousFieldKey`. `loadable foo` next to `foo` gives two steps. A captured variable inside a list keeps its position.
- Recursion: a field that selects itself under `loadable` has a finite list of plan keys. A captured variable that is wrapped reports `GrowingArgumentError`, and a wrapped parameter does not.
- Generator: the types and steps of `loadable` in front of a field, a set, a `match` and a `loadable`, and of a generic one in a generic field.
- Runtime: the cases that I ran in the scratch copy, in `executionPlan.test.ts`.
- Language server: a fixture `crates/isograph_cli/tests/fixtures/lsp/loadable` with formatting, hover on the keyword and on a parameter, completion, go-to-definition, references and rename under `loadable` and inside `match loadable foo { ... }`.
- Demo: `the_presidents_demo_has_no_errors_and_generates_its_artifacts` in `crates/isograph_cli/src/compile.rs` covers `FunFact.tsx`.

Changes 1 and 2 have these tests:

- Plan: a record plan with a set, a nested set and a `match` has the expected steps and positions, and equal sets under one field share a step.
- Runtime: `matchedArm` with an arm whose value is null, a unit arm and a selected arm.
- Parser: each row of the table of `match` operands, `match` without arms, and `as` and `match` at the start of an item without a selection after them.
- Validation: each `MatchOperandError`, and hover inside such an operand in the language server fixture. A field with the name `match` is an error at its declaration.
- Generator: the type of an arm that is a field, of `as Some name` and of `result: match { ... }`.

## What stays special

- The arm and the payload of a unit variant are `{}`, because they have no record.
- The body of a declared field is a set, because it names the properties of `data`.
- The operand of `match` must be a field without a set, or nothing, because `match` needs a record and every other selection gives a value that is not one. Each such operand still parses.
- `match foo { ... }` is stored as the field `foo` with a nested selection, because the field `foo` applies its own structure, such as a list, around the arms.
- The planner has a step for a selection on the current record and a nested plan for a selection on another record, because only a field or a variant can reach another record.
- A `loadable` reports an unused parameter and a `field` does not, for the reason in anonymous-fields.md.

## Open questions

1. Are `as`, `match` and `loadable` reserved as names of fields?
   - (a) Yes. The declaration of such a field is an error, and a selection that starts with one of the words is always the keyword.
   - (b) No. `match { ... }` in a set is then the field `match` or a `match` on the current record, and the parser must choose one by a rule that the user has to know.
   - Recommendation: (a).
2. Can a parameter reuse a name that is in scope, as in `field Root.Page(id: FooId) { loadable(id: FooId) foo(id) }`?
   - (a) No, it is an error.
   - (b) Yes, and the inner parameter hides the outer one. A reader must then look upward to learn which `id` an argument means.
   - Recommendation: (a). Each name in a literal has one meaning, and a rename is always possible. TypeScript allows (b), and so does `loadable` in a field that another file declares, because each field has its own scope.
3. Does each `loadable` return a pair, also when the call constructs nothing, as the outer call of `loadable(x: X) loadable(y: Y) foo(x, y)`?
   - (a) Yes.
   - (b) No, the outer call returns the inner function directly. The type of a call then depends on what stands after the keyword, and `loadable { loadable foo }` still returns a pair.
   - Recommendation: (a).
4. Does hover on a `loadable` in a field name its generated plan files?
   - (a) No. Hover shows the type.
   - (b) Yes, as a list. The compiler must then record for each step which literal it comes from, in every plan of the project, and an edit of an unrelated selection changes the answer.
   - Recommendation: (a). The hash at the top level is a name that the user meets in an import error. The user never meets the name of a plan file.
5. Does `@isograph/react` get a hook that holds the pair of a call?
   - (a) Not in this work. The fun fact uses `useState` for the pair and `useEffect` for its cleanup, as `App.tsx` does for a page.
   - (b) Yes. Change 3 then also designs and tests a hook.
   - Recommendation: (a). [react-api.md](../react-api.md) designs `useImperativeReference` for this pattern, and pagination brings `createRequests`.

## Steps

Each step is one PR. The steps of [anonymous-fields.md](anonymous-fields.md) land first.

1. Change 1: every selection has its value in a step, and a record plan names positions instead of holding readers. It changes generated record plans and nothing that a user sees. It depends on steps 1 and 3 of anonymous-fields.md.
2. Change 2: any selection can stand after `=>`, after `as V` and after `match`, and `as` and `match` are reserved. It changes behavior and depends on step 1. The user can write `Some => name` and `result: match { ... }`, and `match` on a value that is not an enum says why.
3. Change 3: `loadable` stands in a selection, and the presidents demo shows a fun fact on a click. It adds behavior and depends on step 2. The user can load any selection later, with parameters.
4. Pagination uses `loadable`. It gets its own design. `data.termsAfter` above has the type of the `load` parameter of `createRequests` in #1194, and nothing in this doc has to change for it.
