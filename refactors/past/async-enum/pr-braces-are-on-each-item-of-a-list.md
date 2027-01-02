# The braces after a field, a `when` or an arm of a `match` are on each item of a list

not behavior-preserving

This is built, as [PR 2572](https://github.com/isographlabs/isograph/pull/2572).

The braces on a value of the type `Array<X>` are on each `X`, and the reader gets an array with one object for each item. This holds wherever a type can have a list: after a field with a function, after a member of a struct, in the payload of a variant and in an item of a list.

```ts
// Root.presidents(ids: Array<PresidentId>): Cell<Async<Result<Array<President>>>>
const loadNames = iso(`
  fn(ids: Array<PresidentId>) => Cell* {
    match presidents(ids) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => { name }
      }
    }
  }
`);
```

```ts
// the value after `Ok`
{ kind: 'Result.Ok', value: [{ name: 'Washington' }, { name: 'Lincoln' }] }
```

## What

The layers are those of the type after the type arguments are put in. The payload `T` of `Ok` is a list on a `Result<Array<President>>`, and the member `content: T` of `Box<Array<Pet>>` is one too.

- `Array<Array<Pet>>` with `{ name }` gives an array of arrays of objects.
- On an `Array<Async<Pet>>`, a `match` is on each item.
- The braces on an empty list give an empty array.
- An arm `_` is on each item of a payload that is a list, as an arm with the name of the variant is.
- A field that is declared on a list, such as `field<T> Array<T>.size`, cannot be selected in the braces after a list. `{ many { size } }` with `Root.many: Array<Pet>` is the error ``Field `Pet.size` is not defined.`` A field that is declared on every type is on each item.

### The types and the signatures

```ts
// libs/isograph-runtime/src/executionPlan.ts
/** The selections are constructed on each item, and each reader gets a list. */
export const constructOnItems: <R>(input: {
  readonly self: ReadonlyArray<R>;
}) => ConstructedField<R>;

export const readValue: (index: ValueIndex) => Reader;
```

```rust
// crates/isograph_compiler/src/field_declaration.rs
/// A layer that braces go into.
pub enum OutsideLayer { Cell, Array }
/// The reader gets the layer with the result of `body` for each value in it.
pub struct ReaderLayer<V, A = Vec<FieldType>, R = FieldType> {
    pub layer: OutsideLayer,
    pub body: Box<NestedSelectionSet<V, A, R>>,
}
pub enum ReaderBody<F, M, L> { Fields(F), Match(M), Layer(L) }

// crates/isograph_compiler/src/execution_plan.rs, in the API for plugins
pub enum PlanStep { /* … */ Layer(LayerStep) }
/// The record of its plan is a cell or a list. `nested` is the plan of each
/// value in it.
pub struct LayerStep { pub layer: OutsideLayer, pub nested: RecordPlanKey }
pub enum PlanReader { /* … */ Layer(ValueIndex) }
```

### From the literal to the value

1. The reader of a selection has one `ReaderLayer` for each `Cell` and each list that its braces go into. For the payload of `Ok`, it is a `ReaderLayer` for the `Array` with the fields `{ name }` in it.
2. The plan has one step for each of these layers, and its nested plan is that of the value in the layer. The step of the field or of the variant has its own function only, so a field is called once, also if one reader selects it with braces and another one without.

   ```ts
   // in the plan of the payload of `Ready`
   { kind: 'ConstructField', field: selectVariant('Result.Ok'), selfKey: null, args: [], data: null, nested: getRecordPlan5 },
   // `getRecordPlan5`, the plan of the list
   { kind: 'ConstructField', field: constructOnItems, selfKey: null, args: [], data: null, nested: getRecordPlan6 },
   ```

3. `constructOnItems` constructs the selections on each item, and its cleanup is that of every item. When a cell around a list gets a new list, every item is constructed again.
4. The reader of the list is `readValue(0)`, which gives the array of the objects.
5. The function of a plugin with a list or a `Cell` at the outside of its type has a `satisfies` in the plan, such as `Root__pet__resolver satisfies (input: never) => ConstructedField<ReadonlyCell<unknown>>`. No `iso` call checks that it returns the list or the cell that the next step takes.

## Why

An author of a field that loads a list writes the type `Result<Array<President>>`, and the readers of the field select from each president.

## Demo

In `demos/presidents`, `Root.presidents` has the type `Cell<Async<Result<Array<President>>>>`, and [FavoritesPage.tsx](../../../demos/presidents/src/application/pages/FavoritesPage.tsx) selects from its items.
