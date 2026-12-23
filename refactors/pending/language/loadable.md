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

`loadable` cuts the selection after it out of the field and makes it an anonymous field: declared parameters and a selection, without a name or a function. A top-level literal declares one too ([anonymous-fields.md](anonymous-fields.md), [loadable-selection-sets.md](loadable-selection-sets.md)). The text after `loadable` is the same in both positions. One parser function, one node, one set of checks, one planner function, one kind of plan file and one runtime function, `executeLoadable`, serve both. Two things differ:

- The alias. In a selection set the value is a property of an object, so it needs a name. At the top level no object holds the value.
- Who supplies the record. In a selection it is the record that the selection reads. At the top level it is the value of `Root`, which the generated function passes.

The enclosing plan keeps a step that remembers the record and the captured variables and calls `executeLoadable`.

## The grammar and the value rule

```text
item      := [alias ':'] selection
selection := field [type arguments] [arguments] [set]
           | 'as' Variant selection
           | set
           | 'match' [selection] '{' arms '}'
           | loadable
loadable  := 'loadable' [type parameters] [parameters] selection
set       := '{' items '}'
arm       := pattern '=>' selection

literal   := loadable | a declaration
```

One rule gives the value of each selection:

- The value of a field is what the field gives its reader. With a set, the field applies its own structure to the object of the set.
- The value of a set is an object with one property for each item.
- The value of `as V S` is the value of `S` on the payload, or null.
- The value of `match S { arms }` is a tagged union with the value of the arm.
- The value of `loadable<T>(p) S` is `<T>(p) => ItemCleanupPair<the value of S>`.

A selection has a default name if it starts with a field or a variant: a field gives its own name, `as Some` gives `Some`, and `match foo` and `loadable foo` give `foo`. A set and `match { ... }` have none, so they need an alias inside a selection set.

### Fields with the name of a keyword

A field can have the name `as`, `match` or `loadable`. A GraphQL schema can have a field `match`, and nobody can rename it. The parser decides from the text of the selection, without any type: a word is a keyword if the text after it can complete the form that the keyword starts. Otherwise it is the name of a field.

- Each of the three words is a keyword directly before a name.
- `match {` is the keyword if an item in the braces has a `=>`, and otherwise the field `match` with a set.
- `loadable {` is the keyword.
- `loadable(` is the keyword if an item in the parentheses has the form `name:`, and otherwise the field `loadable` with arguments. `loadable()` is the keyword if a selection follows.
- `loadable<` is the keyword if every item in the brackets is a single name and parameters or a selection follow.

```text
match { score }                        the field match with a set
match {}                               the field match with an empty set
match { Some => { a } None => {} }     a match on the current record
match match { Some => {} None => {} }  a match on the field match
as { a }                               the field as with a set
loadable                               the field loadable
loadable(id)                           the field loadable with an argument
loadable(id) { a }                     the same with a set
loadable<User>(id)                     the field loadable with a type argument
loadable(id: UserId) user(id)          the keyword
loadable { a }                         the keyword before a set
loadable loadable                      the keyword before the field loadable
loadable match { score }               the keyword before the field match
```

A top-level literal starts with the keyword `loadable`, and the same rules hold for the text after it.

`loadable { a }` has two readings, and the parser takes the keyword. A field `loadable` without arguments therefore cannot be selected with a set, unless one of its type arguments is more than a name, as in `loadable<Array<User>> { a }`. The grammar has no other way to write this selection. Without a set, or with an argument, the field can be selected.

While the user types `result: match { Som`, no `=>` exists yet. The editor shows the field `match` with a set, so it reports "Field `T.match` is not defined." if the type has no such field, and it does not complete the name of the variant. With the first `=>` the braces become arms, and completion offers the variants. An arm that is edited while another arm exists does not change the reading. `match foo { Som` completes the variant from the start, because `match` stands before a name. In the same way, `loadable(aft` is the field until the colon after the name of the parameter.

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
- `loadable { foo }` without an alias: "This selection needs an alias, like `details: ...`."
- A parameter that has the name of a variable in scope: "`Root.Page` declares `id` more than once." Two sibling loadables can declare the same name. The same rule holds for type parameters: "The type parameter `T` is declared more than once." Each name in a literal then has one meaning, and a reader does not have to look upward to learn which `id` an argument means. A rename is always possible.
- A parameter that nothing uses: "The parameter `id` is not used."
- `match loadable foo { Some => { name } None => {} }`: "This selection is not an enum, so it has no variants to match." This is the error for every operand of `match` whose value is not a record. It points at the operand.

### Composition

`loadable(x: X) loadable(y: Y) foo(x, y)` has the type `(x: X) => ItemCleanupPair<(y: Y) => ItemCleanupPair<the value of foo>>`. At run time:

- A call of the outer function constructs nothing. It returns the inner function, which holds `x` and the record.
- The cleanup of the outer call has nothing to dispose. The caller still receives a pair, because each `loadable` returns one. The type of a call does not depend on what stands after the keyword, so the caller never needs to know it.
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

Users see no change. This change reorganizes the generated record plans, so that `loadable` can be added as one more kind of step.

The demo selects the reason of a death:

```text
match reason { Assassination => { assassin } Medical => { reason } }
```

Today the runtime builds the value of this selection in two phases. First it runs steps, and the values of the steps go into an array. For Kennedy, this part of the array is:

```text
values[0] = { assassin: 'Lee Harvey Oswald' }   the arm Assassination
values[1] = null                                the arm Medical
```

Then it calls a second kind of function, a reader. `readMatch` takes the first arm whose value is not null and returns `{ kind: 'DeathReason.Assassination', value: values[0] }`. The other reader, `readFields`, builds the object of a set.

After this change the match is a step as well, so its finished value is in the array, and the reader is only the position 2:

```text
values[2] = { kind: 'DeathReason.Assassination', value: values[0] }
```

A set is a step already where it has an alias, through `returnData` of [aliased-selection-set.md](../../past/language/aliased-selection-set.md). Now every set and every match is one.

The reason is what an arm can be. Today it is always a set. With this doc it can be a function, as in `Ready => loadable Card`, a field, or another `match`, and each would need its own reader. Its value can also be null, which `readMatch` takes for an arm that does not apply. When the value of every selection is in the array, a `loadable` is one more step, and it works in an arm, in a set and after another `loadable` without a rule for each position.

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

`plan_selection_set` calls `value` for each item. `nested_record_plan` calls it for each distinct reader, and `loadable_execution_plan` calls it once for its selection, so the special case for a set at the end of `loadable_execution_plan` disappears. `insert_item` adds the variant steps of a `Match`, for the arms that have a payload. `position` indexes the map, as today: the walk that adds the steps visits the same selections.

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
match foo { name } { arms }            the operand is foo { name }
match match foo { arms } { arms }      the inner match takes the first group
```

An item ends at a line break or a comma outside brackets, and a top-level literal is one item, so the count is known before the operand is parsed, and the grammar has one reading for each literal.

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

    pub(crate) fn next_identifier(&mut self) -> Option<&'a str> {
        let text = self.text;
        let peek = self.items.peek()?;
        let item = peek.view();
        if !is_token(item.item.reference(), NonBracketTokenKind::Identifier) {
            return None;
        }
        text[item.location.as_usize_range()].wrap_some()
    }

    /// The items after the next one, up to the arms of enclosing matches.
    pub(crate) fn after_next_in_selection(
        &mut self,
        arms: ArmGroups,
    ) -> impl Iterator<Item = &'a ChunkContentItem> + use<'a> {
        let mut groups = self.brace_groups().saturating_sub(arms.0);
        self.items
            .after_next()
            .map(|item| item.item.reference())
            .take_while(move |item| {
                if !is_brace_group(item) {
                    return true;
                }
                let has_group = groups > 0;
                groups = groups.saturating_sub(1);
                has_group
            })
    }
```

```rust
// from crates/isograph_parser/src/chunk_stream.rs, after
pub(crate) fn is_brace_group(item: &ChunkContentItem) -> bool {
    matches!(
        item,
        ChunkContentItem::Group(group) if group.opening.item.0 == BracketKind::Brace
    )
}

pub(crate) fn is_token(item: &ChunkContentItem, kind: NonBracketTokenKind) -> bool {
    matches!(item, ChunkContentItem::NonBracket(token) if token.0 == kind)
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
    if cursor.brace_groups() > arms.0
        && let Some(set) = consume_selection_set(cursor)
    {
        return SelectionItem::SelectionSet(set.item).wrap_ok();
    }
    match consume_selection_keyword(cursor, arms) {
        None => parse_field(cursor, expected_name, arms).map(SelectionItem::Field),
        Some(keyword) => match keyword.item {
            SelectionKeyword::As => parse_variant(cursor, arms).map(SelectionItem::Variant),
            SelectionKeyword::Match => parse_match(cursor, arms).map(SelectionItem::Match),
        },
    }
}

/// `foo<Number>(1) { ... }`
pub(crate) fn parse_field(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
    arms: ArmGroups,
) -> Result<Selection, WithSpan<AstError>>

/// `as V foo` after the keyword.
fn parse_variant(
    cursor: &mut ItemCursor<'_>,
    arms: ArmGroups,
) -> Result<VariantSelection, WithSpan<AstError>>

/// `match foo { arms }` after the keyword.
fn parse_match(
    cursor: &mut ItemCursor<'_>,
    arms: ArmGroups,
) -> Result<MatchSelection, WithSpan<AstError>> {
    let arms = ArmGroups(arms.0 + 1);
    let operand = if cursor.next_is_brace_group() {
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

/// The selection after `as V` or after the parameters of a `loadable`.
fn consume_inner_selection(
    cursor: &mut ItemCursor<'_>,
    arms: ArmGroups,
) -> Result<WithSpan<Box<SelectionItem>>, ()> {
    cursor
        .spanning(|cursor| {
            parse_selection_item(cursor, Expectation::Selection, arms).map(Box::new)
        })
        .map_err(|error| cursor.report_error(error))
}
```

`parse_field` takes the set after a field only if `cursor.brace_groups() > arms.0`. A selection in a set and in an arm and the selection after a top-level `loadable` start with `ArmGroups(0)`, and `parse_loadable` gains the parameter `arms` and calls `consume_inner_selection`. `parse_match_arm` no longer looks for the word `match`, because `parse_selection_item` finds it.

The functions that return a `bool` each answer a yes/no question about one item.

### Keywords

Today `as` and `match` are keywords only before a name, and `match {` after `=>` always starts arms. One function now decides for every place:

```rust
// from crates/isograph_parser/src/selections.rs, after
/// A word that starts a selection other than a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
enum SelectionKeyword {
    As,
    Match,
}

/// Consumes nothing when the next word is the name of a field.
fn consume_selection_keyword(
    cursor: &mut ItemCursor<'_>,
    arms: ArmGroups,
) -> Option<WithSpan<SelectionKeyword>> {
    let keyword = cursor.next_identifier()?.parse::<SelectionKeyword>().ok()?;
    let mut later = cursor.after_next_in_selection(arms);
    let is_keyword = match keyword {
        SelectionKeyword::As => later.next().is_some_and(is_name),
        SelectionKeyword::Match => later
            .next()
            .is_some_and(|item| is_name(item) || is_arm_group(item)),
    };
    if !is_keyword {
        return None;
    }
    let token = cursor.consume_token_if(
        NonBracketTokenKind::Identifier,
        IsographSemanticToken::Keyword,
    )?;
    keyword.with_span(token.location).wrap_some()
}

fn is_name(item: &ChunkContentItem) -> bool {
    is_token(item, NonBracketTokenKind::Identifier)
}

/// Braces that contain a `=>` between their own items.
fn is_arm_group(item: &ChunkContentItem) -> bool {
    let ChunkContentItem::Group(group) = item else {
        return false;
    };
    is_brace_group(item)
        && group.children.item.0.iter().any(|chunk| {
            chunk
                .item
                .contents()
                .iter()
                .any(|item| is_token(item.item.reference(), NonBracketTokenKind::Arrow))
        })
}
```

The brackets of a literal are matched and split into items before the grammar runs, so the lookahead reads a tree that exists. It costs one scan of the items of one group, and an accessor for the private field `contents` of `Chunk`:

```rust
// from crates/isograph_parser/src/chunk.rs, after
impl Chunk {
    pub(crate) fn contents(&self) -> &NonEmpty<WithSpan<ChunkContentItem>> {
        self.contents.reference()
    }
}
```

### An operand that is not an enum

`match` reads a record, so its operand is a field without a set, or nothing. Every other operand parses and is checked like any selection, so hover, go-to-definition, completion and formatting work inside it. Its value is not a record, so the check reports one error at the operand: "This selection is not an enum, so it has no variants to match." A field that is declared without `to` has no record either and gets the same error. The arms are not checked then, because there is no variant to look up.

`ExpectedEnumError` reports it, as it reports a record that is not an enum:

```rust
// from crates/isograph_compiler/src/validation/expected_enum.rs, before
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{}, so it has {selection}.", found_text(type_source.as_ref(), found))]
pub struct ExpectedEnumError {
    pub type_source: Option<TypeSource>,
    pub found: NonEnumType,
    pub selection: EnumSelection,
}
```

```rust
// from crates/isograph_compiler/src/validation/expected_enum.rs, after
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{found}, so it has {selection}.")]
pub struct ExpectedEnumError {
    pub found: NonEnum,
    pub selection: EnumSelection,
}

#[derive(Clone, Debug, PartialEq, Eq, strum::Display)]
pub enum NonEnum {
    #[strum(to_string = "{0}")]
    Record(NonEnumRecord),
    /// A selection whose value is not a record.
    #[strum(to_string = "This selection is not an enum")]
    Selection,
}

/// A record that a selection or a match reads.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
#[display("{}", found_text(type_source.as_ref(), found))]
pub struct NonEnumRecord {
    pub type_source: Option<TypeSource>,
    pub found: NonEnumType,
}
```

The texts for records stay. In `opaque_selection.rs`, `SelectionSetOnFieldWithoutTargetError::diagnostic` loses its case for `match`, because it is now called only for a set, and the test `deleting_only_the_match_body_would_leave_invalid_syntax` is deleted with it.

In the resolved form, `match foo { ... }` stays the field `foo` with a nested `Match`, and `match { ... }` is a `Match` item.

An item of a selection set that has no default name needs an alias. One error covers a set, a `match { ... }` and every selection that ends in one of them:

```rust
// from crates/isograph_compiler/src/validation.rs, before, in enum ValidationError
    #[error("A selection set needs an alias, like `details: {{ {0} }}`.")]
    SelectionSetWithoutAlias(SelectionName),
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("This selection needs an alias, like `details: ...`.")]
    MissingAlias,
```

`selection_syntax_errors` reports it at each `AliasedSelection` whose `response_name` is `None`. `first_field_name`, which wrote the example into the old text, is deleted.

## Change 3: `loadable` in a selection, and the fun fact

The parser, the checks, the planner and the generator ship together, because source that parses must also compile. The runtime step, the refactors, hover and the demo are steps of their own.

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

### The plan of an anonymous field has a file of its own

A `loadable` in a field has no text that could name its plan. Its plan depends on the arguments that each selection of the field passes, so one `loadable` can have several plans. The file of a plan is therefore named by a hash of the resolved selection, as the file of a record plan is. The plan of a top-level literal gets the same kind of file, so two loadables that mean the same share one plan, wherever they stand. `loadables/<hash>/execution_plan.ts` disappears, and `loadables/<hash>/loadable.ts` imports the plan:

```ts
// generated by crates/typescript_artifacts/src/loadable.rs
// __isograph/loadables/eba049909dfb55be/loadable.ts
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { executeLoadable } from '@isograph/runtime';
import type { Root__GalleryPage__output_type } from '../../Root/fields/GalleryPage/output_type';
import Root__anonymous_field__7481b72a84e762a2 from '../../Root/anonymous_fields/7481b72a84e762a2';
import type { TermNumber } from '../../types';

export default (...parameters: readonly [termNumber: TermNumber]) =>
  executeLoadable(
    Root__anonymous_field__7481b72a84e762a2(),
    parameters,
    null,
  ) as ItemCleanupPair<Root__GalleryPage__output_type>;
```

The hashes of plans in this doc are examples.

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// Two anonymous fields with one key have one plan. The parameters' names,
/// their types and every type argument are absent, because no plan holds them.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AnonymousFieldKey {
    /// The outer entity of the record.
    pub entity: Option<EntityName>,
    pub selection: MemoRef<ReaderSelectionItem<PlanVariable, ()>>,
}
```

`loadable_execution_plan` becomes a function of the key:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
/// The last value of the plan is the value of the anonymous field.
#[memo]
pub fn anonymous_field_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: AnonymousFieldKey,
) -> Result<ExecutionPlan, PlanError> {
    let selection = key.selection.lookup(db);
    let mut step_order = StepOrder::default();
    insert_item(
        db,
        client,
        &mut step_order,
        &mut Vec::new(),
        &mut Vec::new(),
        selection,
    )?;
    let (mut plan, mut positions) = steps(db, step_order);
    positions.value(selection, &mut plan.0);
    plan.wrap_ok()
}
```

Both kinds of plan with a file of their own go into one queue, because each can lead to the other:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
struct WalkedPlans {
    keys: IndexSet<RecordPlanKey>,
    errors: IndexSet<PlanError>,
}
```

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
    walked.keys.extend(
        loadable_literals(db, client)
            .keys()
            .filter_map(|text| anonymous_field(db, client, text.dereference()).as_ref().ok())
            .map(|field| field.key(db).to::<PlanKey>()),
    );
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

`plan_keys` replaces `record_plan_keys`. `ExecutionPlan::nested_keys` returns a `PlanKey` for each step that has one. The key of a top-level literal numbers its parameters:

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
impl AnonymousField {
    pub fn key<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
    ) -> AnonymousFieldKey {
        let variables = (0..self.parameters.len())
            .map(|index| ArgumentValue::Variable(PlanVariable(index)))
            .collect::<Vec<_>>();
        let received = self
            .parameters
            .iter()
            .map(|parameter| parameter.name)
            .zip(variables.iter())
            .collect::<BTreeMap<_, _>>();
        let selection = compose_item(received.reference(), self.selection.reference());
        AnonymousFieldKey {
            entity: (*ROOT).wrap_some(),
            selection: pico::intern_ref(db, selection.reference()),
        }
    }
}
```

```rust
// from crates/typescript_artifacts/src/names.rs, after
/// The file of the plan of one anonymous field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct AnonymousFieldFile {
    pub entity: Option<EntityName>,
    pub hash: u64,
}

pub(crate) fn anonymous_field_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &AnonymousFieldKey,
) -> AnonymousFieldFile {
    let mut text = record_directory(key.entity).to_owned();
    text.push('\n');
    push_item_text(&mut text, key.selection.lookup(db));
    AnonymousFieldFile {
        entity: key.entity,
        hash: hash_of_text(text.as_str()),
    }
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn anonymous_field_module_path(file: AnonymousFieldFile) -> String {
    format!(
        "{}/anonymous_fields/{:016x}",
        record_directory(file.entity),
        file.hash
    )
}

pub(crate) fn anonymous_field_alias(file: AnonymousFieldFile) -> String {
    format!(
        "{}__anonymous_field__{:016x}",
        record_directory(file.entity),
        file.hash
    )
}
```

The plan of a `loadable` on another type is in the folder of that type. A record whose type is a bare type parameter has no entity, and its plan is in `$any/anonymous_fields`, next to the record plans that `$any` has today.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs, after
#[memo]
pub(crate) fn anonymous_field_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: AnonymousFieldKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let plan = anonymous_field_plan(db, client, key.clone()).clone_err()?;
    let file = anonymous_field_file(db, key.reference());
    let path = ArtifactPath::try_from(format!("{}.ts", anonymous_field_module_path(file)))?;
    let mut imports = ModuleImports::default();
    let name = imports.identifier(LocalName::Generated(EXECUTION_PLAN))?;
    let type_ = imports.runtime_type(RuntimeTypeName::ExecutionPlan)?;
    let value = plan_expression(db, plan, &mut imports)?;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, path)?,
        path,
        items: lazy_default_export(name, type_, value),
    })
}
```

`generate_artifacts` makes one artifact for each of `plan_keys`. `execution_plan_artifact` and `execution_plan_module` are deleted. `ImportedName::ExecutionPlan(LoadableFile)` becomes `ImportedName::AnonymousField(AnonymousFieldFile)`. `LoadableArtifact` has one variant left, so it is deleted, and `loadable_artifact_module(key, artifact)` becomes `loadable_module_path(file)`, which returns `loadables/<hash>/loadable`. The plugins do not change.

### The parser

`SelectionItem` gains the node that a top-level literal already holds. The fields of the node stay, and it can have two parents. The node, its keyword and `parse_loadable` move from `parse_iso_literal.rs` to `selections.rs`. The selection is boxed, because a `SelectionItem` can now contain a `LoadableDeclaration`.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before
pub type LoadableDeclarationPath<'a> =
    PositionResolutionPath<&'a LoadableDeclaration, IsoLiteralParsePath<'a>>;
```

```rust
// from crates/isograph_parser/src/selections.rs, after
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = LoadableDeclarationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct LoadableDeclaration {
    #[resolve_field]
    pub keyword: WithSpan<LoadableKeyword>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
    #[resolve_field]
    #[parent_variant(Loadable)]
    pub variable_definitions: Option<WithSpan<VariableDeclarationList>>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
}

/// The place of a `loadable`, which decides the record that it reads.
#[derive(Debug)]
pub enum LoadableDeclarationParent<'a> {
    /// The record is `Root`.
    Literal(IsoLiteralParsePath<'a>),
    /// The record is the one that a selection in this place reads.
    Selection(SelectionItemParent<'a>),
}

pub type LoadableDeclarationPath<'a> =
    PositionResolutionPath<&'a LoadableDeclaration, LoadableDeclarationParent<'a>>;
```

```rust
// from crates/isograph_parser/src/selections.rs, after, in enum SelectionItem
    Loadable(#[parent_variant(Selection)] LoadableDeclaration),
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in enum IsoLiteralItem
    Loadable(#[parent_variant(Literal)] LoadableDeclaration),
```

`SelectionKeyword` gains `Loadable`, and `parse_selection_item` calls `parse_loadable(cursor, keyword, arms)` for it, as `parse_iso_literal_item` does for the first word of a literal.

```rust
// from crates/isograph_parser/src/selections.rs, after, in consume_selection_keyword
        SelectionKeyword::Loadable => starts_loadable(later),
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// `items` can be the rest of a loadable after its keyword.
fn starts_loadable<'a>(mut items: impl Iterator<Item = &'a ChunkContentItem>) -> bool {
    let first = items.next();
    let next = if first.is_some_and(is_list_of_names) {
        items.next()
    } else {
        first
    };
    match next {
        Some(ChunkContentItem::Group(group))
            if group.opening.item.0 == BracketKind::Parenthesis =>
        {
            declares_parameters(group)
                || (group.children.item.0.is_empty() && items.next().is_some_and(starts_selection))
        }
        Some(item) => starts_selection(item),
        None => false,
    }
}

fn starts_selection(item: &ChunkContentItem) -> bool {
    is_name(item) || is_brace_group(item)
}

/// `<T, U>`, which can declare type parameters.
fn is_list_of_names(item: &ChunkContentItem) -> bool {
    matches!(
        item,
        ChunkContentItem::Group(group)
            if group.opening.item.0 == BracketKind::Angle
                && group.children.item.0.iter().all(|chunk| {
                    let contents = chunk.item.contents();
                    contents.len() == 1 && is_name(contents.first().item.reference())
                })
    )
}

/// An item of the group starts with `name:`. No argument does.
fn declares_parameters(group: &ChunkedGroup) -> bool {
    group.children.item.0.iter().any(|chunk| {
        let mut contents = chunk
            .item
            .contents()
            .iter()
            .map(|item| item.item.reference());
        contents.next().is_some_and(is_name)
            && contents
                .next()
                .is_some_and(|item| is_token(item, NonBracketTokenKind::Colon))
    })
}
```

`loadable(id: UserId)` without a selection is the keyword, so its parameters keep their hover while the user types. In `match loadable { Some => {} None => {} }` the braces hold the arms of the `match`, so `loadable` is a field.

 `default_name` of a `Loadable` is the default name of its selection. `LoadableDeclaration::outer_group` gives a `loadable` in a `loadable` the group of the inner one.

### One function each for the scope and the checks

A top-level literal is checked by `loadable_errors` and resolved by `anonymous_field`, and both know that nothing encloses the `loadable`. Three functions take their place. Each receives the scope and the record around the `loadable`, so both positions call the same three. The third, `resolve_loadable`, is under "The resolved selection".

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// What a selection under a `loadable` can use: the names of the enclosing
/// scope, then the names that the `loadable` declares.
pub(crate) struct LoadableScope {
    pub type_parameters: IndexSet<TypeParameterName>,
    /// `None` when the variables of the enclosing scope are unknown or the
    /// parameters did not parse.
    pub variables: Option<Vec<ArgumentDefinition>>,
}

impl LoadableScope {
    pub(crate) fn within<'a>(&'a self, enclosing: Scope<'a>) -> Scope<'a> {
        Scope {
            type_parameters: self.type_parameters.as_slice(),
            variables: self.variables.as_deref(),
            ..enclosing
        }
    }
}

pub(crate) fn loadable_scope<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    enclosing: Scope<'_>,
    loadable: &LoadableDeclaration,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> LoadableScope {
    let mut type_parameters = enclosing
        .type_parameters
        .iter()
        .copied()
        .collect::<IndexSet<_>>();
    parameters(loadable.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut type_parameters, parameter, report);
    });
    let list = loadable.variable_definitions.as_ref();
    list.into_iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .for_each(|variable| {
            let _ = resolve_field_type(
                db,
                client,
                type_parameters.as_slice(),
                variable.item.type_.reference(),
                enclosing.parse_errors,
                report,
            );
        });
    let known = enclosing.variables.unwrap_or_default();
    duplicate_argument_definition_errors(enclosing.owner, known, list)
        .map(|(error, _)| error)
        .chain(literal_argument_name_errors(list))
        .for_each(&mut *report);
    let declared = argument_list(enclosing.parse_errors, list).and_then(|list| {
        argument_definitions(
            db,
            client,
            enclosing.owner,
            type_parameters.as_slice(),
            list,
            enclosing.parse_errors,
        )
    });
    LoadableScope {
        variables: enclosing
            .variables
            .zip(declared.ok())
            .map(|(known, declared)| known.iter().cloned().chain(declared).collect()),
        type_parameters,
    }
}
```

`duplicate_argument_definition_errors` gains the parameter `enclosing: &[ArgumentDefinition]`, whose names count as declared. A field passes an empty slice.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// `extra` holds the items that did not parse after the selection.
pub(crate) fn validate_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    loadable: &LoadableDeclaration,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
) {
    let inner = loadable_scope(db, client, scope, loadable, &mut |error| {
        report(scope.site.diagnostic(error));
    });
    let Ok(selection) = loadable.selection.as_ref() else {
        return;
    };
    validate_item(
        db,
        client,
        inner.within(scope),
        parent,
        selection.item.as_ref(),
        extra,
        report,
    );
}
```

A top-level literal has an empty enclosing scope and the record `Root`. Nothing else is specific to it.

```rust
// from crates/isograph_compiler/src/check_value.rs, after
impl<'a> Scope<'a> {
    /// The scope around a top-level `loadable`, which declares no names.
    pub(crate) fn of_loadable_literal(
        site: LiteralSite,
        parse_errors: &'a [WithSpan<ParseError>],
    ) -> Self {
        Self {
            site,
            owner: SelectionOwner::Loadable,
            type_parameters: Slice::new(),
            variables: <&[ArgumentDefinition]>::default().wrap_some(),
            parse_errors,
        }
    }
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in item_validation_errors
        IsoLiteralItem::Loadable(loadable) => {
            let mut problems = Vec::new();
            selection_syntax_errors(parsed, &mut |error| problems.push(site.diagnostic(error)));
            unused_parameter_errors(parsed, &mut |error| problems.push(site.diagnostic(error)));
            let root = root_type();
            let parent = ParentType {
                type_: root.reference(),
                type_source: None,
            }
            .with_span(loadable.keyword.location);
            validate_loadable(
                db,
                client,
                Scope::of_loadable_literal(site, parse_errors),
                parent,
                loadable,
                parsed.extra(),
                &mut |error| problems.push(error),
            );
            problems.into_iter().boxed()
        }
```

`loadable_errors`, `loadable_type_parameters` and `loadable_variables` are deleted. `anonymous_field` keeps its signature and ends in a call of `resolve_loadable`:

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after, at the end of anonymous_field
    let declaration = parsed.loadable().ok_or_else(unparsed)?;
    let root = root_type();
    let parent = ParentType {
        type_: root.reference(),
        type_source: None,
    }
    .with_span(declaration.keyword.location);
    let scope = Scope::of_loadable_literal(site, parsed.errors.as_slice());
    resolve_loadable(db, client, scope, parent, declaration)
```

### Variables and type parameters in scope

`variable_for_path` serves hover, go-to-definition, references, rename and the check for unused parameters. It walks outward through each selection and stops at the first declaration of the name:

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
            variable_in_list(loadable.inner.variable_definitions.as_ref(), name).or_else(|| {
                match loadable.parent.reference() {
                    LoadableDeclarationParent::Literal(_) => None,
                    LoadableDeclarationParent::Selection(parent) => variable_in_item(parent, name),
                }
            })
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

`type_parameter_for_path` walks in the same way through the type parameter lists. A type in the parameters of a `loadable` looks in the list of that `loadable` first. The two methods of `SelectingDeclaration` that return the lists are deleted.

`item_context` of anonymous-fields.md goes through a `loadable` in a selection without a change of the record:

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after, in item_context
        SelectionItemParent::Loadable(loadable) => match loadable.parent.reference() {
            LoadableDeclarationParent::Literal(_) => (
                SelectingDeclaration::Loadable(loadable.inner),
                SelectionParent::root(),
            )
                .wrap_ok(),
            LoadableDeclarationParent::Selection(parent) => item_context(db, client, parent),
        },
```

### Checks

`validate_item` calls `validate_loadable` with the scope and the record of the selection:

```rust
// from crates/isograph_compiler/src/validation.rs, after, in validate_item
        SelectionItem::Loadable(loadable) => {
            validate_loadable(db, client, scope, parent, loadable, extra, report);
        }
```

`unused_parameter_errors` finds every `loadable` in the literal, and a literal of a `field` calls it too. It counts a use for the declaration that the use resolves to, because two siblings can declare the same name.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// Reports each parameter and type parameter of a `loadable` that nothing in
/// the literal refers to. No error when a part of the literal did not parse,
/// because that part can hold the use.
fn unused_parameter_errors(
    parsed: &ParsedIsoLiteral,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    if !parsed.errors.is_empty() {
        return;
    }
    let mut used = HashSet::new();
    let mut declared = Vec::new();
    parsed.for_each_path(|path| match path.item {
        Node::VariableNameWrapper(name)
            if matches!(name.parent, VariableNameWrapperParent::Usage(_)) =>
        {
            used.extend(variable_for_path(name.reference()).map(|found| found.name.location));
        }
        Node::EntityNameWrapper(name) => {
            used.extend(type_parameter_for_path(name.reference()).map(|found| found.location));
        }
        Node::LoadableDeclaration(loadable) => {
            let variables = loadable.inner.variable_definitions.as_ref();
            declared.extend(
                variables
                    .into_iter()
                    .flat_map(|list| items_that_parsed(list.item.0.reference()))
                    .map(|variable| {
                        let name = variable.item.name;
                        ValidationError::UnusedParameter(name.item.0).with_span(name.location)
                    }),
            );
            declared.extend(parameters(loadable.inner.type_parameters.as_ref()).map(
                |parameter| {
                    ValidationError::UnusedLoadableTypeParameter(parameter.item.0)
                        .with_span(parameter.location)
                },
            ));
        }
        _ => {}
    });
    declared
        .into_iter()
        .filter(|error| !used.contains(error.location.reference()))
        .for_each(report);
}
```

A use is counted for the declaration that it resolves to, by the place of that declaration.

A `loadable` as the operand of a `match` gets the error that every operand without a record gets (change 2).

### The resolved selection

The resolved form of a `loadable` is an `AnonymousField` in both positions. In a selection it can use variables of the enclosing scope, and its record can have any type.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in enum ReaderSelectionItem
    Loadable(AnonymousField<TVariable, TTypeArguments, TSignature>),
```

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, before
pub struct AnonymousField {
    pub type_parameters: IndexSet<TypeParameterName>,
    pub parameters: Vec<Parameter>,
    pub selection: ReaderSelectionItem<VariableName>,
}

pub struct AnonymousFieldKey {
    pub entity: Option<EntityName>,
    pub selection: MemoRef<ReaderSelectionItem<PlanVariable, ()>>,
}
```

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// A selection with declared parameters.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AnonymousField<
    TVariable,
    TTypeArguments = Vec<IsoType>,
    TSignature = LoadableSignature,
> {
    pub signature: TSignature,
    /// The variables that the function's parameters bind, in order.
    pub parameters: Vec<TVariable>,
    /// The variables of the enclosing scope that `selection` uses, in the order
    /// of first use.
    pub captured: Vec<TVariable>,
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments, TSignature>>,
    /// The outer entity of the record.
    pub entity: Option<EntityName>,
}

/// The types that a `loadable` writes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LoadableSignature {
    pub type_parameters: Vec<TypeParameterName>,
    /// One type for each parameter, in order.
    pub parameter_types: Vec<IsoType>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct AnonymousFieldKey {
    pub entity: Option<EntityName>,
    pub selection: MemoRef<ReaderSelectionItem<PlanVariable, (), ()>>,
}
```

A plan holds no types, so two loadables that differ only in the types that they write have one plan. The form in a plan therefore has `()` as its signature, as it has `()` for type arguments. `ReaderSelectionItem`, `ReaderSelection`, `ReaderVariant`, `ReaderSelectionSet`, `ReaderMatch` and `NestedSelectionSet` gain the parameter `TSignature = LoadableSignature`, and `PlanVariable, ()` becomes `PlanVariable, (), ()`.

A top-level literal captures nothing, and its entity is `Root`.

`anonymous_field` and `reader_item` call one function:

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// `Err` when a parameter or the selection has an error.
pub(crate) fn resolve_loadable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: WithSpan<ParentType<'_>>,
    loadable: &LoadableDeclaration,
) -> DiagnosticResult<AnonymousField<VariableName>> {
    let unchecked = || Diagnostic::new(UncheckedArgumentsError(scope.owner).to_string(), None);
    let mut problem = None;
    let inner = loadable_scope(db, client, scope, loadable, &mut |error| {
        problem.get_or_insert(error.item);
    });
    if let Some(problem) = problem {
        return Diagnostic::new(problem.to_string(), None).wrap_err();
    }
    let (parameters, parameter_types) = inner
        .variables
        .as_ref()
        .ok_or_else(unchecked)?
        .iter()
        .skip(scope.variables.map_or(0, <[_]>::len))
        .map(|definition| {
            let type_ = definition.type_.clone().map_err(|_| unchecked())?;
            (definition.name, type_).wrap_ok()
        })
        .collect::<DiagnosticResult<(Vec<_>, Vec<_>)>>()?;
    let selection = loadable
        .selection
        .as_ref()
        .map_err(|()| Diagnostic::new(UnparsedSelectionError(scope.owner).to_string(), None))?;
    let selection = reader_item(
        db,
        client,
        inner.within(scope),
        parent,
        selection.as_ref().map(Box::as_ref),
    )?;
    let mut used = IndexSet::new();
    push_used_variables(selection.reference(), &mut used);
    AnonymousField {
        signature: LoadableSignature {
            type_parameters: inner
                .type_parameters
                .iter()
                .skip(scope.type_parameters.len())
                .copied()
                .collect(),
            parameter_types,
        },
        captured: used
            .into_iter()
            .filter(|name| !parameters.contains(name))
            .collect(),
        parameters,
        selection: selection.boxed(),
        entity: parent.item.type_.entity_name(),
    }
    .wrap_ok()
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in reader_item
        SelectionItem::Loadable(loadable) => {
            ReaderSelectionItem::Loadable(resolve_loadable(db, client, scope, parent, loadable)?)
                .wrap_ok()
        }
```

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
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
    loadable: &AnonymousField<VariableName>,
) -> AnonymousField<PlanVariable, (), ()> {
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
    AnonymousField {
        signature: (),
        selection: compose_item(received.reference(), loadable.selection.reference()).boxed(),
        entity: loadable.entity,
        captured: captured.into_iter().collect(),
        parameters,
    }
}

impl AnonymousField<PlanVariable, (), ()> {
    fn key<TProfile: CompilationProfile>(&self, db: &IsographDb<TProfile>) -> AnonymousFieldKey {
        AnonymousFieldKey {
            entity: self.entity,
            selection: pico::intern_ref(db, self.selection.as_ref()),
        }
    }
}
```

For a top-level literal, `AnonymousField<VariableName>::key` becomes `compose_loadable(BTreeMap::new().reference(), self).key(db)`. A captured variable that has a literal as its value, because a selection wrote the literal, becomes part of the selection and is not captured.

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

The step holds the key of the anonymous field:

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
    loadables: BTreeSet<&'db AnonymousField<PlanVariable, (), ()>>,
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

`insert_item` does not enter the selection. `anonymous_field_plan` plans it from the key with an empty `entered`, so the check for a field that needs its own value starts over inside. `ReaderItem` gains `Loadable(&'db AnonymousField<PlanVariable, (), ()>)`, and `value` returns its position as it does for a field.

`ExecutionPlan::nested_keys` returns the key of a `LoadableStep` too, so `walk_plans` finds the plan.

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

In `Root/anonymous_fields/0123456789abcdef.ts`, `termsAfter` receives variable 0, which is `after`, and variable 1, which is the captured `pageSize`. A top-level `loadable(after: Option<Cursor>, pageSize: PageSize) termsAfter(after, pageSize) { number Card }` has the same key and uses the same file.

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
  readonly self: null;
};
```

`item_type` calls `loadable_function_type`, which prints the function of a top-level literal too. It takes the names of the type parameters and the types of the parameters from the `signature`, and it receives the owner of the names in scope:

```rust
// from crates/typescript_artifacts/src/loadable.rs, after
/// `<T>(<parameters>) => ItemCleanupPair<value>`
pub(crate) fn loadable_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    field: &AnonymousField<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType>
```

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

Hover on the keyword is the hover of a top-level `loadable` without the generated file: the header, the function type and the sentence "Each call constructs the selection. The caller runs the cleanup." The function type comes from `HostLanguage::loadable_function_type`, which gains the parameter `owner: SelectionOwner`. `loadable_function_type_text` maps `SelectionOwner::Field(key)` to `TypeOwner::Field(key)` and `SelectionOwner::Loadable` to `TypeOwner::Loadable`. At the top level one literal has one function file, and its name is what an import error shows. In a field, the plan depends on the arguments that each selection of the field passes, so one `loadable` can have several plan files, or none if nothing selects the field. The user never meets the name of a plan file. A list of them would also need a record of the literal that each step comes from, in every plan of the project, and an edit of an unrelated selection would change the answer.

```rust
// from crates/isograph_compiler/src/selectable_for_path.rs, after
/// The resolved form of `path`, found by the aliases and arms from the
/// declaration to it. `None` when the declaration has an error.
pub fn anonymous_field_for_path<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    path: &LoadableDeclarationPath<'_>,
) -> Option<&'db AnonymousField<VariableName>>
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

The component holds the pair of the current call in state. The effect returns the pair's cleanup, so React runs it when another pair or `null` replaces the pair, and on unmount. `App` holds a page's pair in the same way. No new hook is needed. [react-api.md](../react-api.md) designs `useImperativeReference` for this pattern, and pagination brings `createRequests`.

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

The section "Loadable" gains this text:

~~~text
`loadable` also stands in a selection:

```text
field Root.Page {
  loadable(id: UserId) user(id) { name }
}
```

It cuts the selection out of the field and makes it an anonymous field on the current record: declared parameters and a selection, without a name. The value of the selection is a function. Each call constructs the anonymous field and returns its value in a pair with a cleanup, which the caller owns. The function captures the variables of the field that the selection uses.

`loadable` stands in front of any selection, and the result is a selection. So `loadable(x: X) loadable(y: Y) foo(x, y)` is a function that returns a function.
~~~

To the paragraph on a selectable that needs its own value, it adds: "A selection under `loadable` does not count, because it is constructed when the function is called."

### Tests

- Parser: each row for `loadable` in "Fields with the name of a keyword". `loadable` in a selection set, in an arm, after `as V`, as the operand of `match` and after `loadable`, with and without an alias. The text of a top-level literal and the same text in a selection set give equal nodes, except for their spans.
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
- Parser: each row of the table of `match` operands and each row for `as` and `match` in "Fields with the name of a keyword", and `match foo` without arms. The rows for `loadable` belong to step 10.
- Validation: a set, a field with a set, a field without `to`, `as V foo` and `match foo { ... }` as the operand of `match` have the same error, and hover works inside each in the language server fixture. A set and a `match { ... }` without an alias have the same error. Fields with the names `match` and `as` can be declared and selected.
- Generator: the type of an arm that is a field, of `as Some name` and of `result: match { ... }`.

## What stays special

- `loadable { a }` is the keyword before a set, so a field `loadable` without arguments cannot be selected with a set.
- A set after `loadable` in a selection set needs an alias, and a set after a top-level `loadable` does not. The record of a `loadable` in a selection is the one that the selection reads, and at the top level it is `Root`. These are the only differences between the two positions.
- The arm and the payload of a unit variant are `{}`, because they have no record.
- The body of a declared field is a set, because it names the properties of `data`.
- The operand of `match` must be a field without a set, or nothing, because `match` needs a record and every other selection gives a value that is not one. The parser accepts every operand, and one error reports the others.
- `match foo { ... }` is stored as the field `foo` with a nested selection, because the field `foo` applies its own structure, such as a list, around the arms.
- The planner has a step for a selection on the current record and a nested plan for a selection on another record, because only a field or a variant can reach another record.
- A `loadable` reports an unused parameter and a `field` does not, for the reason in anonymous-fields.md.

## Open questions

There are none.

## Steps

Each step is one PR. Each builds and passes its tests without the next one. The steps of [loadable-selection-sets.md](loadable-selection-sets.md) land first.

1. `ReaderVariant` holds a `NestedSelectionSet`, and `NestedFields` is deleted (change 1). Behavior-preserving refactor.
2. Every selection has its value in a step, and a record plan names positions instead of holding readers (change 1). It changes generated record plans and nothing that a user sees. It depends on step 1.
3. Any selection can stand after `=>` and after `as V` (change 2). The user can write `Some => name` and `as Some name`. It depends on step 2.
4. Any selection can stand after `match`, and `match` without an operand can stand in every position (change 2). The user can write `result: match { ... }`. `consume_selection_keyword` decides between a keyword and a field, `NonEnum::Selection` reports an operand without a record, and `MissingAlias` replaces `SelectionSetWithoutAlias`. It depends on step 3.
5. The runtime has the step `Loadable` (change 3, "The runtime step"). It is an unused addition with its tests. Step 10 generates the first such step. It depends on nothing.
6. The plan of a top-level literal has a file by the hash of its selection, and `plan_keys` replaces `record_plan_keys` (change 3, "The plan of an anonymous field has a file of its own"). It changes the paths of generated plans and nothing that a user sees. It depends on step 2.
7. `loadable_scope`, `validate_loadable` and `resolve_loadable` receive the enclosing scope and record (change 3, "One function each for the scope and the checks"). `resolve_loadable` returns the `AnonymousField` of loadable-selection-sets.md until step 10. Behavior-preserving refactor. It depends on nothing.
8. `variable_for_path` and `type_parameter_for_path` walk outward one place at a time (change 3, "Variables and type parameters in scope"). Behavior-preserving refactor. It depends on step 4.
9. The check for growing arguments works on one selection, and `SelectionAddress` holds steps (change 3, "Arguments that grow"). It leaves out the arm for `Loadable`. Behavior-preserving refactor. It depends on step 4.
10. `loadable` stands in a selection (change 3). The user can load any selection later, with parameters. Hover on the keyword shows the header. It depends on steps 2 to 9.
11. Hover on the keyword in a selection shows the type of the function. It depends on step 10.
12. The presidents demo shows a fun fact on a click. It depends on step 10.

Pagination uses `loadable` and gets its own design. `data.termsAfter` above has the type of the `load` parameter of `createRequests` in #1194, and nothing in this doc has to change for it.
