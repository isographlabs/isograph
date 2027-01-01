# The entry `*_` before a field is for a layer that stays

This PR gives the entry `*_` its meaning. `*_` stands in the place of a name before a field, it is for a layer that stays at the field, and a name further from the field can then be for a layer inside that one. The parser accepts `*_` from the PR of [pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md) on, so this PR changes the validation, the types and the run time, and no file of the parser. It comes after the minimum in [enum-block-prs.md](./enum-block-prs.md), and it depends on all PRs of the minimum. It builds the part about `*_` of the section "Names" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this doc calls the main doc. `*_` for a `Cell` is in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md#the-rules-of-the-main-doc-for-cell). Nothing in this doc is built, and nothing has run.

## The entry `*_`

`*_` removes nothing, and the layer that it is for stays at the field. It can be for a layer of any enum.

```ts
// Pet.microchip has the type Option<Cell<Async<String>>>.
export const Microchip = iso(`
  field Pet.Microchip => Cell* Async(*await) {
    *await *_ microchip
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<{ readonly microchip: Option<string> }>>;
```

`Cell*` removes the cell. `*_` is for the `Option`, which stays, and `*await` is for the `Async` inside it. Without `*_`, no entry can be for this `Async`, because the entry nearest to the field is for the outermost enum.

## The pairing, the check and the types

- `entry_layers` pairs a `*_` with a layer as it pairs a name. The layer has its `entry` and `removed_by: None`.
- A `*_` with a layer has no error, and a `*_` without a layer is `NoLayer`. `OtherEnum` is reported only for a name.
- A layer with `*_` is a layer that stays. `layered_type` writes it, and it is a `Variants` in `PlanLayers` if a removed layer is inside it. In the example, the `layers` of `microchip` are a `Variants` with one arm for `Option.Some`. Its `payload` is the `Removed` of the `Cell`, whose `payload` is the `Removed` of the `Async`.
- `removeLayers` does not change, because it reads the `layers` of the plan.

## The PR

- It changes `entry_layers.rs`, `validation.rs` and `validation/entries_before_field.rs` in `crates/isograph_compiler/src`. It changes no file of the parser and no file of `libs`.
- The owner approves it, because the type of `data` and the generated plan of a declaration with `*_` change.
- The tests show the following: `NoLayer` for a `*_` without a layer, and the `data` type and the plan of the example above.

## Not decided

1. It is not decided whether a `*_` that is the entry furthest from the field is an error. The layer that it is for stays without it. It can be an error of this PR, a warning by the means of [unused-enum-name-warning.md](./unused-enum-name-warning.md), or accepted. As this doc stands, it is accepted.
2. It is not decided which selection of a demo shows what `*_` does. `demos/pets` has only fields of the GraphQL plugin, whose types are `Cell<Async<Result<T>>>` or `Cell<Async<Result<Option<T>>>>`, so a `*_` there is for a `Result` that stays. The other option is a field of `demos/presidents` whose type has an `Async` inside another enum.
