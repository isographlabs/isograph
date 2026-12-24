# Any selection in every position

This doc is for later. After [loadable.md](../../past/language/loadable.md), `loadable` is an item of a selection set. Three other places hold a selection and accept only one kind of it: the arm of a `match`, the payload after `as V` and the operand of `match`. This doc lets every selection stand in all of them, and it lets a `loadable` in a field declare type parameters.

```text
item: match currentItem {
  Ready => loadable Card
  Pending => {}
}
nameOrNull: as Some name
result: match { Some => { name } None => {} }
loadable<U>(key: U) get<U>(key)
```

- The arm `Ready` has a function as its value.
- `as Some name` is the name, or null.
- `match` without an operand matches the current record.
- `get` is a function with a type parameter: `<U>(key: U) => ItemCleanupPair<...>`.

[loadable-selection-sets.md](../../past/language/loadable-selection-sets.md) and loadable.md land first. Nothing in them needs this doc.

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

## `loadable` after `loadable`

This works from step 5 of loadable.md on, because the parser reads any item after the keyword.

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

## Errors

- `match loadable foo { Some => { name } None => {} }`: "This selection is not an enum, so it has no variants to match." This is the error for every operand of `match` whose value is not a record. It points at the operand.
- `loadable<T>` inside a field that declares `T`: "The type parameter `T` is declared more than once." A type parameter of the field is in scope and is not declared again.
- `loadable<T> foo`: "The type parameter `T` is not used."

## Change 1: `match` is a selection

A loadable holds one selection without an alias, and so does an arm. Two types describe such a selection today: `SelectionItem`, and `SelectionBody` for the braces after a field or in an arm. A `match` is not a `SelectionItem`. It is a field whose body is a list of arms. This change makes `match` a kind of `SelectionItem` and removes `SelectionBody`, so every function over a `SelectionItem` works for a loadable and for an arm. The same literals parse, the same errors are reported, and the same files are generated.

A slot of a selection set holds an `AliasedSelection { reader_alias, item: WithSpan<SelectionItem> }`.

```rust
// from crates/isograph_parser/src/selections.rs, before
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
    SelectionSet(SelectionSet),
    Loadable(LoadableDeclaration),
}

pub struct Selection {
    pub name: WithSpan<SelectionNameWrapper>,
    pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
    pub arguments: Option<WithSpan<ArgumentList>>,
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    pub selection_set: Option<Result<WithSpan<SelectionBody>, ()>>,
}

pub enum SelectionBody {
    Fields(SelectionSet),
    Match(MatchArms),
}

pub struct MatchArm {
    pub pattern: WithSpan<ArmPattern>,
    pub body: Result<WithSpan<SelectionBody>, ()>,
}

pub enum SelectionBodyParent<'a> {
    Field(PathLink<'a, SelectionPath<'a>>),
    MatchArm(PathLink<'a, MatchArmPath<'a>>),
}
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// A selection reads one value from one record.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
    SelectionSet(#[parent_variant(Item)] SelectionSet),
    Match(MatchSelection),
    Loadable(#[parent_variant(Selection)] LoadableDeclaration),
}

/// `match foo { Some => { name } None => {} }`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct MatchSelection {
    /// `None` matches the record that the selection reads.
    #[resolve_field]
    #[parent_variant(MatchOperand, recursive)]
    pub operand: Option<WithSpan<Box<SelectionItem>>>,
    #[resolve_field(ok)]
    pub arms: Result<WithSpan<MatchArms>, ()>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = SelectionItemParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct Selection {
    #[resolve_field]
    #[parent_variant(Selection)]
    pub name: WithSpan<SelectionNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(Selection)]
    pub type_arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub arguments: Option<WithSpan<ArgumentList>>,
    #[resolve_field]
    #[parent_variant(Selection)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
    #[resolve_field]
    #[parent_variant(Selection, recursive)]
    pub selection_set: Option<WithSpan<SelectionSet>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = MatchArmSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct MatchArm {
    #[resolve_field]
    pub pattern: WithSpan<ArmPattern>,
    #[resolve_field(ok)]
    #[parent_variant(MatchArm, recursive)]
    pub body: Result<WithSpan<SelectionItem>, ()>,
}

/// The place where a selection stands, which decides the record it reads.
#[derive(Debug)]
pub enum SelectionItemParent<'a> {
    AliasedSelection(PathLink<'a, AliasedSelectionPath<'a>>),
    MatchOperand(PathLink<'a, MatchSelectionPath<'a>>),
    MatchArm(PathLink<'a, MatchArmPath<'a>>),
    Loadable(PathLink<'a, LoadableDeclarationPath<'a>>),
}

#[derive(Debug)]
pub enum SelectionSetParent<'a> {
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
    /// The set after a field, which reads the target of the field.
    Selection(PathLink<'a, SelectionPath<'a>>),
    VariantSelection(PathLink<'a, VariantSelectionPath<'a>>),
    /// The set is itself the selection in this place.
    Item(SelectionItemParent<'a>),
}

pub type MatchSelectionPath<'a> =
    PositionResolutionPath<&'a MatchSelection, SelectionItemParent<'a>>;
pub type MatchArmsPath<'a> = PositionResolutionPath<&'a MatchArms, MatchSelectionPath<'a>>;
```

`match foo { ... }` parses to a `Match` whose operand is the field `foo` without a set. An arm `Some => match { ... }` holds a `Match` without an operand, and any other arm holds a `SelectionSet`. The parser produces no other operand and no other arm. As today, `match` is a keyword only before a name on the same line in a set, and `match` without an operand parses only after `=>`.

`AliasedSelection::response_name` uses the default name of its item:

```rust
// from crates/isograph_parser/src/selections.rs, after
impl SelectionItem {
    /// The name of the value when the selection has no alias.
    pub fn default_name(&self) -> Option<WithSpan<SelectionNameWrapper>> {
        match self {
            Self::Field(field) => field.name.wrap_some(),
            Self::Variant(variant) => variant
                .name
                .map(|name| SelectionNameWrapper(name.0.unchecked_conversion()))
                .wrap_some(),
            Self::Match(matched) => matched.operand.as_ref()?.item.default_name(),
            Self::Loadable(loadable) => loadable.selection.as_ref().ok()?.item.default_name(),
            Self::SelectionSet(_) => None,
        }
    }
}
```

### The resolved selection

The compiler has the same two types, `ReaderSelectionItem` and `ReaderBody`. `ReaderSelectionItem` stays, for three reasons. It is the resolved form of `SelectionItem`, and the parser's counterpart of `ReaderBody` disappears. The map of a selection set already holds it. `ReaderBody` is generic over what its two variants hold, because the parser's result, a borrowed form, a key and a generated reader all use it, and one enum of selections needs none of that.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>> {
    Field(ReaderSelection<TVariable, TTypeArguments>),
    Variant(ReaderVariant<TVariable, TTypeArguments>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments>),
    Loadable(ReaderLoadable<TVariable, TTypeArguments>),
}

pub enum ReaderBody<F, M> {
    Fields(F),
    Match(M),
}

pub type NestedSelectionSet<V, A = Vec<IsoType>> =
    ReaderBody<NestedFields<V, A>, ReaderMatch<V, A>>;
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// A selection with its names resolved.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderSelectionItem<TVariable, TTypeArguments = Vec<IsoType>> {
    Field(Box<ReaderSelection<TVariable, TTypeArguments>>),
    Variant(ReaderVariant<TVariable, TTypeArguments>),
    SelectionSet(ReaderSelectionSet<TVariable, TTypeArguments>),
    Match(ReaderMatch<TVariable, TTypeArguments>),
    Loadable(ReaderLoadable<TVariable, TTypeArguments>),
}

/// The selection on the target of a field or on the payload of an arm.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct NestedSelectionSet<TVariable, TTypeArguments = Vec<IsoType>> {
    pub selection: ReaderSelectionItem<TVariable, TTypeArguments>,
    /// Unit variants and unresolved type parameters have no outer entity.
    pub entity: Option<EntityName>,
}
```

`Field` is boxed because a field holds a `NestedSelectionSet`, which now holds a `ReaderSelectionItem`. `ReaderVariant` keeps its `NestedFields`, because `as V` takes only a set. `ReaderMatch` keeps its fields. `match foo { ... }` resolves to the field `foo` whose nested selection is a `Match`, so the planner receives what it receives today.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
pub type RecordPlanReader = ReaderBody<
    MemoRef<ReaderSelectionSet<PlanVariable, ()>>,
    MemoRef<ReaderMatch<PlanVariable, ()>>,
>;

pub type PlanReader = ReaderBody<PlanSelectionSet, MatchProjection>;
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
pub type RecordPlanReader = MemoRef<ReaderSelectionItem<PlanVariable, ()>>;

/// How a record plan makes the data of one selection from its values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanReader {
    Fields(PlanSelectionSet),
    Match(MatchProjection),
}
```

### One function for a selection

`validate_item`, `reader_item` and `item_type` of loadable-selection-sets.md gain an arm for `Match`. The planner and the hash of a plan get the same kind of function, because an arm holds a selection without an alias:

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
pub(crate) fn compose_item(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    item: &ReaderSelectionItem<VariableName>,
) -> ReaderSelectionItem<PlanVariable, ()>

/// Adds the steps whose values `item` reads. `parents` holds the steps from
/// the declaration to `item`, outermost first.
fn insert_item<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut StepOrder<'db>,
    entered: &mut Vec<SelectableKey>,
    parents: &mut Vec<SelectionStep>,
    item: &'db ReaderSelectionItem<PlanVariable, ()>,
) -> Result<(), PlanError>
```

```rust
// from crates/typescript_artifacts/src/names.rs, after
/// Appends the text that the hash of a plan is made of.
fn push_item_text(text: &mut String, item: &ReaderSelectionItem<PlanVariable, ()>)
```

`validate_item` receives a `WithSpan<ParentType>`, because the error for `match` on a type that is not an enum points at the name that has the type. The functions that take a `SelectionBody` or a `ReaderBody`, such as `validate_body`, `compose_nested`, `push_nested_selections`, `nested_type` and `push_nested_text`, become part of the functions over one item, and `selection_body_context` becomes part of `item_context`.

`selection_syntax_errors` checks the directives of an item at `Node::AliasedSelection` today. The operand of a `match` has no `AliasedSelection`, so the check moves to `Node::Selection` and `Node::VariantSelection`, which every field and every variant has in every position. `SelectionItem::directive_set` has no production reader then and is deleted. The tests in `directive_set.rs` read the directives of the field.

I built this change together with the alias prefactor in a copy of i2 at `0b5354b73`, with other type names. The presidents demo regenerated with no change in its 111 files, and no language server fixture changed.

## Change 2: the value of every selection is the value of a step

Users see no change. This change reorganizes the generated record plans, so that an arm can hold any selection.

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

The reason is what an arm can be. Today it is always a set. With this doc it can be a function, as in `Ready => loadable Card`, a field, or another `match`, and each would need its own reader. Its value can also be null, which `readMatch` takes for an arm that does not apply. When the value of every selection is in the array, an arm needs only a position. An item of a selection set has such a position already, so loadable.md does not need this change.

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
    Loadable(LoadableStep),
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
    Loadable(LoadableStep),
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
    Loadable(&'db ReaderLoadable<PlanVariable, ()>),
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
            ReaderSelectionItem::Loadable(loadable) => Self::Loadable(loadable),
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
            ReaderSelectionItem::Field(_)
            | ReaderSelectionItem::Variant(_)
            | ReaderSelectionItem::Loadable(_) => {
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

`plan_selection_set` calls `value` for each item. `nested_record_plan` calls it for each distinct reader, and `loadable_execution_plan` calls it once for its selection. The key of a plan holds selections in place of sets, so the plan of a `loadable` no longer wraps its selection in a set with the alias `value`. `insert_item` adds the variant steps of a `Match`, for the arms that have a payload. `position` indexes the map, as today: the walk that adds the steps visits the same selections.

The generator prints a `MatchStep` as the step above, and `RuntimeFunctionName` gains `MatchedArm` and loses `ReadFields` and `ReadMatch`.

I ran the new executor and `matchedArm` in a scratch copy of `executionPlan.ts`: an arm with the value null, a unit arm, and a nested plan whose two readers are a set and one field. The Rust is not compiled.

## Change 3: any selection in every position

After this change, each of the three places accepts any selection:

- An arm: `Some => name` has the value of `name`, and `Some => match reason { ... }` has a tagged union.
- The payload of `as`: `as Some name` is the value of `name`, or null. If `name` can be null, a reader cannot tell the two apart. `match` can.
- The operand of `match`, and `match` without an operand outside an arm: `result: match { Some => { name } None => {} }` matches the current record.

The arm and the payload of a unit variant stay `{}`, because there is no record to select from. The body of a declared field stays a set, because the names in `data` come from it.

The reason is one rule. Without it, each kind of selection would need a list of the places where it may stand.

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
            SelectionKeyword::Loadable => {
                let keyword = keyword.map(|_| LoadableKeyword);
                SelectionItem::Loadable(parse_loadable(cursor, keyword, arms)).wrap_ok()
            }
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

Today `as` and `match` are keywords only before a name, and `match {` after `=>` always starts arms. One function now decides for all three words and every place. It replaces `consume_loadable_keyword`:

```rust
// from crates/isograph_parser/src/selections.rs, after
/// A word that starts a selection other than a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
enum SelectionKeyword {
    As,
    Match,
    Loadable,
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
        SelectionKeyword::Loadable => starts_loadable(later),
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

The brackets of a literal are matched and split into items before the grammar runs, so the lookahead reads a tree that exists.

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

### `loadable` in these places

`SelectionItem::Loadable` parses in each place, and every function over one item has its arm for it since loadable.md. Two things change:

- `field_of_item`, `type_parameter_for_path` and `item_context` walk outward through `SelectionItemParent::Variant`, `MatchOperand` and `MatchArm`.
- A selection can stand directly in an arm, where it has no alias. `SelectionAddress` therefore loses its field `alias`, and `parents` becomes `steps: Vec<SelectionStep>`, which ends at the selection itself. An alias or an arm takes one step, and `as`, `match` and `loadable` lead to the selection inside them without one. `parsed_selection` in `plan_error.rs` follows the same steps.

## Change 4: a `loadable` in a field declares type parameters

Type parameters stand after the keyword, as at the top level. The type parameters of the enclosing field are in scope. In a field on `Array<T>`, `loadable<U>(key: U) get<U>(key)` has the type `<U>(key: U) => ItemCleanupPair<...>`, and a captured variable can have the type `T`. Plans hold no types, so neither changes a plan.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderLoadable<
    TVariable,
    TTypeArguments = Vec<IsoType>,
    TSignature = LoadableSignature,
> {
    pub signature: TSignature,
    /// The variables that the function's parameters bind, in order.
    pub parameters: Vec<TVariable>,
    /// The variables of the enclosing scope that `selection` uses, each once,
    /// in the order of first use.
    pub captured: Vec<TVariable>,
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments, TSignature>>,
}

/// The types that a `loadable` writes.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LoadableSignature {
    pub type_parameters: Vec<TypeParameterName>,
    /// One type for each parameter, in order.
    pub parameter_types: Vec<IsoType>,
}
```

Two loadables that differ only in the types that they write have one plan, so the form in a plan has `()` as its signature. `ReaderSelectionItem`, `ReaderSelection`, `ReaderVariant`, `ReaderSelectionSet`, `ReaderMatch` and `NestedSelectionSet` gain the parameter `TSignature`.

- `validate_loadable` and `reader_loadable` check each type parameter with `check_type_parameter`, which starts with the ones in scope, and pass the longer list on in the `Scope`.
- `type_parameter_for_path` looks in each `loadable` around the type first, then in the field.
- `unused_parameter_errors` reports a type parameter that no type in the literal resolves to.
- `loadable_function_type` prints the list.

## Tests

- Parser: each row of the table of `match` operands and of "Fields with the name of a keyword", and `match foo` without arms. `loadable` in an arm, after `as V`, as the operand of `match` and after `loadable`.
- Validation: a set, a field with a set, a field without `to`, `as V foo`, `loadable foo` and `match foo { ... }` as the operand of `match` have the same error, and hover works inside each in the language server fixture. The errors for type parameters.
- Plan: a record plan with a set, a nested set and a `match` has the expected steps and positions, and equal sets under one field share a step.
- Runtime: `matchedArm` with an arm whose value is null, a unit arm and a selected arm.
- Generator: the type of an arm that is a field, of an arm that is a `loadable`, of `as Some name`, of `result: match { ... }`, of `loadable loadable foo` and of a generic `loadable` in a generic field.

## What stays special

- The arm and the payload of a unit variant are `{}`, because they have no record.
- The body of a declared field is a set, because it names the properties of `data`.
- The operand of `match` must be a field without a set, or nothing, because `match` needs a record and every other selection gives a value that is not one. The parser accepts every operand, and one error reports the others.
- `match foo { ... }` is stored as the field `foo` with a nested selection, because the field `foo` applies its own structure, such as a list, around the arms.
- The planner has a step for a selection on the current record and a nested plan for a selection on another record, because only a field or a variant can reach another record.

## Open questions

There are none.

## Steps

Each step is one PR. Each builds and passes its tests without the next one.

1. The parser has `SelectionItem::Match`, and `SelectionBody` is deleted (change 1). Behavior-preserving refactor.
2. The compiler has `ReaderSelectionItem::Match`, `ReaderBody` is deleted, and the planner and the hash work on one selection (change 1). Behavior-preserving refactor. It depends on step 1.
3. `ReaderVariant` holds a `NestedSelectionSet`, and `NestedFields` is deleted (change 2). Behavior-preserving refactor. It depends on step 2.
4. Every selection has its value in a step, and a record plan names positions instead of holding readers (change 2). It changes generated record plans and nothing that a user sees. It depends on step 3.
5. Any selection can stand after `=>` and after `as V` (change 3). The user can write `Some => name`, `Ready => loadable Card` and `as Some name`. `SelectionAddress` holds steps. It depends on step 4.
6. Any selection can stand after `match`, and `match` without an operand can stand in every position (change 3). The user can write `result: match { ... }`. `consume_selection_keyword` decides between a keyword and a field, and `NonEnum::Selection` reports an operand without a record. It depends on step 5.
7. A `loadable` in a field declares type parameters (change 4). It depends on step 3 of loadable-selection-sets.md and on loadable.md.
