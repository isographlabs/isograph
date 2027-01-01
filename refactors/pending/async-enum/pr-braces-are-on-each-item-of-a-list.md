# The braces after a field, a `when` or an arm of a `match` are on each item of a list

not behavior-preserving

This PR is not built. It starts from the commit of [pr-member-braces-select-from-the-value-in-a-cell.md](./pr-member-braces-select-from-the-value-in-a-cell.md). The function `constructOnItems` ran against the runtime of `i2` with each type that "Tests and demo" lists. The compiler part has not run.

The braces on a value of the type `Array<X>` are on each `X`, and the reader gets an array with one object for each item. Today this holds only for a member of a struct. After this PR, it holds wherever a type can have a list.

```ts
// Root.presidents(ids: Array<PresidentId>): Cell<Async<Result<Array<President>>>>
fn(ids: Array<PresidentId>) => Cell* {
  match presidents(ids) {
    Pending => {}
    Ready => match {
      Err => {}
      Ok => { name }
    }
  }
}
```

```ts
// the value after `Ok`
{ kind: 'Result.Ok', value: [{ name: 'Washington' }, { name: 'Lincoln' }] }
```

## What

`Cell` and `Array` are the two layers that braces go into, and they stand in any order. The layers are those of the type after the type arguments are put in, so the payload `T` of `Ok` is a list on a `Result<Array<President>>`.

- `Array<Array<Pet>>` with `{ name }` gives an array of arrays of objects.
- On an `Array<Async<Pet>>`, the `match` is on each item.
- The braces on an empty list give an empty array.
- A `Cell` that stays needs a `Cell` in front before the braces go into it, as today.
- A `Cell` that comes from a type argument is a layer too. With `struct Box<T> { content: T }` and `Root.box: Box<Cell<Pet>>`, `=> Cell* { box { content { name } } }` is valid, and `content` is a cell of `{ name }`. On `i2` it is the error ``Field `Cell<Pet>.name` is not defined.``, because `field_target` and `field_cells_at_outside` read the declared type `T`. The same holds for the payload of an arm, as in `Some => { number }` on an `Option<Cell<Kennel>>`. The PR deletes the line about both in `~/code/pico/plan-iso/i2/known-bugs.md`.
- A field that is declared on a list, such as `field<T> Array<T>.count`, is not selected in the braces after a list, because these braces are on the item. Today this holds for a member of a struct only. [The owner decides](#the-owner-decides) whether it stays so.

### The types and the signatures

```ts
// libs/isograph-runtime/src/executionPlan.ts. It replaces `selectListMember`.
export function constructOnItems<TInput, R>(
  field: (input: TInput) => ConstructedField<ReadonlyArray<R>>,
): (input: TInput) => ConstructedField<R>;

/** The same for a field with `@disposable`. */
export function constructOnItemsDisposable<TInput, R>(
  field: (input: TInput) => ItemCleanupPair<ConstructedField<ReadonlyArray<R>>>,
): (input: TInput) => ItemCleanupPair<ConstructedField<R>>;
```

```rust
// crates/iso_types/src/iso_type.rs
/// A layer that braces go into.
pub enum OutsideLayer { Cell, Array }
impl FieldType {
    /// The `Cell` and `Array` layers at the outside, and the type inside them.
    pub fn outside_layers(&self) -> (Vec<OutsideLayer>, &Self);
    // It replaces `inside_cells` and `cells_at_outside`.
}

// crates/isograph_compiler/src/field_declaration.rs
pub struct ReaderSelection<…> { pub layers: Vec<OutsideLayer>, /* the fields of today */ }
pub struct ReaderVariant<…> { pub layers: Vec<OutsideLayer>, /* the fields of today */ }
pub struct ReaderMatch<…> {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, ReaderArm<…>>, // was NestedSelectionSet<…>
}
pub struct ReaderArm<…> { pub layers: Vec<OutsideLayer>, pub body: NestedSelectionSet<…> }

// crates/isograph_compiler/src/execution_plan.rs, in the API for plugins
pub struct ExecutionPlanStep { pub layers: Vec<OutsideLayer>, /* the fields of today */ }
pub struct VariantStep { pub layers: Vec<OutsideLayer>, /* the fields of today */ }
```

`SelectableFunction::SelectListMember` and the memo `field_cells_at_outside` go. The layers stand in the reader, because a plan is shared between record types, and the declared type `T` does not say whether a selection has a list there.

### From the literal to the value

1. `reader_selection` asks `outside_layers` of the type of the selection, and an arm asks it of its payload. For `presidents` the layers are `[Cell]`, for `Ready` there are none, and for `Ok` they are `[Array]`.
2. The step of the plan gets these layers, and the generated plan has one call for each of them around the function, the outermost layer inside.

   ```ts
   constructOnCellValueDisposable(Root__presidents__resolver);
   selectVariant('Async.Ready');
   constructOnItems(selectVariant('Result.Ok'));
   // a member `terms: Array<TermRef>`, which was selectListMember('terms')
   constructOnItems(selectMember('terms'));
   // a field of the type Cell<Array<Pet>>
   constructOnItems(constructOnCellValue(Root__pets__resolver));
   ```

3. `constructOnItems` constructs the selections on each item, and its cleanup is that of every item. When a cell around a list gets a new list, every item is constructed again, as `constructLatest` does it for every value of a cell.
4. The generated type has a `ReadonlyArray` for each `Array` and a `ReadonlyCell` for each `Cell`, in the same order.

## Why

An author of a field that loads a list writes the type `Result<Array<President>>`, and today no selection can stand on its items. `demos/presidents` has the struct `PresidentList` with one member for that reason alone.

## Changes

1. [executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts) gets the two functions and loses `selectListMember`. [index.ts](../../../libs/isograph-runtime/src/index.ts) follows.
2. The Rust types and functions above, and each place that reads the three that go.
3. In [output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs), the `read` function of a field no longer writes the `ReadonlyCell` of the declared type. [param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs) writes the layers of the selection, so that a list in a type argument is in the type.
4. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md) and [fields.md](../../../docs-website/docs/fields.md).

## Tests and demo

The runtime test of `selectListMember` becomes one for `constructOnItems`, with the cleanup of each item and a list in a cell. One test in [generate_artifacts.rs](../../../crates/typescript_artifacts/tests/generate_artifacts.rs) asserts the type and the step for each of these types, all with `{ name }` on a pet:

- `Array<Pet>` gives `[{ name }, { name }]`.
- `Cell<Array<Pet>>` gives a cell of an array.
- `Array<Cell<Pet>>` gives an array of cells.
- `Array<Array<Pet>>` gives an array of arrays.
- The payload of `Ok` in `Result<Array<Pet>>` gives an array.
- The member `content` of `Box<Cell<Pet>>`, with `struct Box<T> { content: T }`, gives a cell.
- The payload of `Some` in `Option<Cell<Pet>>` gives a cell.

In `demos/presidents`, `Root.presidents` has the type `Cell<Async<Result<Array<President>>>>`, the struct `PresidentList` goes, and `loadFavorites` has `Ok => { terms { … } }`. The fixtures `plugin/enum` and `plugin/owners` declare fields on `Array<T>`. A selection of such a field in the braces after a list goes.

## The owner decides

Can a selection after a field reach a field that is declared on `Array<T>`? On `i2`, the braces after a field with a function and after an arm are on the list, so `many { size }` selects `field<T> Array<T>.size`, and only the braces after a member of a struct are on the item. After this PR, the braces are on the item in all three places, and no selection after a field reaches `size`. The owner decided the same question for `Cell`: a reader can only remove it for now, and fields on `Cell<T>` are a postponed idea in `~/code/pico/plan-iso/i2/known-bugs.md`.

1. No, for now. This file is written with this answer. The selections `pets { size }`, `many { size, longest { card } }` and `Among => { count }` of the fixtures `plugin/owners` and `plugin/enum` go, and `known-bugs.md` gets one line for fields on `Array<T>` as a postponed idea.
2. Yes. The value of braces is either an array with one object for each item or an object with the fields of the list, so the braces after a list then stay on the list, also after a member of a struct. The items get a built-in field, the `Array<T>.each` that `known-bugs.md` has as a wish of the owner, as in `presidents { count, each { name } }`. `constructOnItems` is the function of `each`, each selection on the items of a list in both demos and in the fixtures gets `each`, and the reader gets the array under the key `each`.
