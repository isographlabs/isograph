# A starred enum removes every layer of its enum, and `*_` before a field is for a layer that stays

These two PRs add the starred enum `Async*` and the entry `*_` to the blocks of [enum-block-syntax.md](./enum-block-syntax.md), [enum-name-usage-validation.md](./enum-name-usage-validation.md) and [enum-block-transformation.md](./enum-block-transformation.md). PR 1 adds the starred enum, which removes every layer of its enum from every selection of its block. PR 2 adds `*_`, which is an entry for a layer that stays, so that a name can be for a layer inside that one. They are the first PRs after the minimum in [enum-block-prs.md](./enum-block-prs.md), and each depends on all PRs of the minimum. They build the sections "A starred enum", "Names" and "Which block removes a layer" of [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), which this doc calls the main doc. `Cell*` and `*_` for a `Cell` are in [cell-in-front-of-a-selection-set.md](./cell-in-front-of-a-selection-set.md). Nothing in this doc is built, and nothing has run.

## The starred enum

```text
enum = identifier "*" | identifier "(" "*" identifier ")"
```

An item is a block if its first token is an identifier and the next one is `*`, or a parenthesis whose first token is `*`. The lexer drops spaces, so `Async *` is `Async*`. A block can mix the two forms.

```ts
// The types: Pet.name Async<Result<String>>, Pet.favoritePhrase Async<Result<Option<String>>>, Pet.age Async<Result<Number>>.
export const PetCard = iso(`
  field Pet.PetCard => Async* Result* {
    name
    favoritePhrase
    later: Async* Result* {
      age
    }
  }
`)(({ data }) => …);
```

This declaration has the `data` type, the plan and the values of the example of [enum-block-transformation.md](./enum-block-transformation.md), which writes the same enums with names and an entry for each removed layer.

### The AST and the parser

```rust
// crates/isograph_parser/src/selections.rs
pub struct BlockEnum {
    pub name: WithSpan<EntityNameWrapper>,
    pub form: WithSpan<BlockEnumForm>, // was names: WithSpan<IntroducedNames>
}
pub enum BlockEnumForm {
    Starred(Starred),       // `Async*`
    Names(IntroducedNames), // `Async(*await)`
}
pub struct Starred;

// crates/isograph_compiler/src/enclosing_enums.rs
pub(crate) struct EnclosingEnum {
    pub introduced: Option<WithSpan<LayerName>>, // was WithSpan<LayerName>; `None` for a starred enum
    // the other fields as today
}
```

- The derive of `ResolvePosition` rejects a variant of an enum that does not have exactly one unnamed field ([resolve_position_macro.rs](../../../crates/resolve_position_macros/src/resolve_position_macro.rs#L350-L367)). `Starred` is therefore a unit struct, as `Wildcard` is for `ArmPattern::Wildcard` ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L225-L234)), and `resolve_position` does not change.
- `consume_block_enums` reads a `*` after the identifier as `Starred`. `later: Async* Result*` gives `Expected a selection set, like '{ name }' or '{}', found nothing more.`
- The token `Star` has the layout `Plain`, so the formatter prints `Async* Result(*catch) {`, with no space before the `*`.

### Which layers a starred enum removes

`entry_layers` keeps its signature and gets one step, and `EnumLayer` gets one field.

```rust
// crates/isograph_compiler/src/entry_layers.rs
pub struct EnumLayer {
    pub entity: EntityName,
    /// The index in `Selection.entries` of the entry for this layer.
    pub entry: Option<usize>, // new
    pub removed_by: Option<EnumOfBlock>,
}
```

1. After `type_layers`, it takes for each `Enum` layer the nearest block around the selection that has the enum of the layer, among the items with `outside_fn` false. If the enum is starred there, the `removed_by` of the layer is that enum, and the layer gets no entry. This is rule 2 of "Which block removes a layer" of the main doc.
2. The entries are paired with the `Enum` layers that are left, as before. `entry` says which entry a layer is paired with, because a layer that a starred enum removes can stand between two paired layers.

- Each selection calls `entry_layers` with the blocks around it, so a starred enum removes its layers at any depth of the selections, also in the arms of a `match`. `type_layers` returns every layer of a type, so it removes them at any depth of the type, through every other enum and every list.
- Several layers of one enum at one field have the same `removed_by`, and they give the block one layer. Under `Option*`, a field of the type `Option<Option<T>>` gives the reader `T`.
- The removal ends at a nested `fn`, whose enums around it have `outside_fn` true, at a `_`, where `type_layers` ends, and at a block inside the block that has the same enum, which is then the nearest one.
- If the nearest block has the enum with a name, a layer without that name stays at its field, and a starred enum of a block further out does not remove it.
- The first starred item of an enum in a block removes the layers. In `Option* Option* { … }`, the second one removes none and still puts a layer around the block, which is always `Some`. A starred enum without a layer in the tree of its block does the same.

### The check

```rust
// crates/isograph_compiler/src/validation/entries_before_field.rs
pub(crate) enum EntryError {
    #[strum(to_string = "The nearest block with `{enum_name}` has `{enum_name}*`, which removes every layer of `{enum_name}` from this selection, so `{entry}` has no layer to remove.")]
    RemovedByStar { entry: StringKey, enum_name: EntityName }, // new
    // the other variants as today
}
```

- A name is `RemovedByStar` if the nearest block that has the enum that introduced the name has this enum starred, and that block is nearer than the block that introduced the name. The check needs no type, so it is reported after `Unknown` and `OutsideFn`, also when the field has an error. `=> Async(*await) { later: Async* { *await age } }` has it at `*await`.
- `NoLayer` and `OtherEnum` are reported for the entries and the layers that are left after step 1.
- A `match` with an arm for a layer that a starred enum removes is the error of PR 3 of [enum-block-transformation.md](./enum-block-transformation.md) for a layer that an entry removes.

### The types and the run time

`layered_type`, `block_type`, `PlanLayers` and `removeLayers` do not change, because they read `removed_by` and the enums of the block.

- A `Removed` can now stand below a layer that stays. In `field Pet.PetCard => Async(*await) Result* { *await name, age }`, the type is `Async<Result<{ name: string; age: Async<number> }>>`. The `layers` of `age` are a `Variants` with one arm for `Async.Ready`, whose `payload` is the `Removed` of the `Result`.
- `PetProfile` of the main doc has `*await age` inside `later: Async(*awaitLater) Option(*nonNull) { … }`, under a field with `Result*`. The `Result` of `age` has `block: 1`, and a failure of `age` makes the field `Err`.
- Under `Async* Result*` in front of `pets { name }`, the block is `Pending` while the `name` of one pet is `Pending`. Under `Option*`, a block is `None` if one item of a list of the type `Array<Option<T>>` is `None`.
- Upstream returns `MissingData` for the whole selection set of a client field if one value is missing, which is `Async*` on every declaration. Here the author writes the enum.

## The entry `*_`

`*_` stands in the place of a name before a field. It removes nothing, and the layer that it is for stays at the field. It can be for a layer of any enum.

```ts
// Pet.microchip has the type Option<Async<String>>.
export const Microchip = iso(`
  field Pet.Microchip => Async(*await) {
    *await *_ microchip
  }
`)(({ data }) => …);
```

```ts
data: ReadonlyCell<Async<{ readonly microchip: Option<string> }>>;
```

`*_` is for the `Option`, which stays, and `*await` is for the `Async` inside it. Without `*_`, no entry can be for this `Async`, because the entry nearest to the field is for the outermost enum.

### The AST and the parser

```rust
// crates/isograph_parser/src/selections.rs
pub enum LayerEntry {
    Name(LayerNameWrapper), // `*await`
    Stays(Stays),           // `*_`
}
pub struct Stays;
pub struct Selection {
    pub entries: Vec<WithSpan<LayerEntry>>, // was Vec<WithSpan<LayerNameWrapper>>
    // the other fields as today
}
fn consume_layer_entries(cursor: &mut ItemCursor<'_>) -> Vec<WithSpan<LayerEntry>>;
```

- The grammar does not change, because the lexer reads `_` as an identifier. `consume_layer_entries` reads the identifier `_` as `Stays`, which is a unit struct for the reason that `Starred` is one. `entry_layers` takes `&[WithSpan<LayerEntry>]`.
- The `_` of `*_` is recorded as `LayerName(Reference)`. The `_` of a `match` arm is a `Keyword`, which has a space on both sides, so that kind would print `* _`.
- `later: Async(*_) { name }` gives ``No enum can introduce the name `_`. `*_` before a field marks a layer that stays.`` `check_names_in_item` reports it at the name.

### The pairing, the check and the types

- `entry_layers` pairs a `*_` with a layer as it pairs a name. The layer has its `entry` and `removed_by: None`.
- A `*_` with a layer has no error, and a `*_` without a layer is `NoLayer`. `OtherEnum` is reported only for a name.
- A layer with `*_` is a layer that stays. `layered_type` writes it, and it is a `Variants` in `PlanLayers` if a removed layer is inside it. In the example, the `layers` of `microchip` are a `Variants` with one arm for `Option.Some`, whose `payload` is the `Removed` of the `Async`.

## The PRs

### PR 1: the starred enum

- It adds `BlockEnumForm`, `Starred`, `EnumLayer.entry` and `EntryError::RemovedByStar`, replaces `BlockEnum.names` with `form`, and makes `EnclosingEnum.introduced` an `Option`.
- It changes `selections.rs` in `crates/isograph_parser/src`, and `enclosing_enums.rs`, `entry_layers.rs`, `validation.rs` and `validation/entries_before_field.rs` in `crates/isograph_compiler/src`. It changes no file of `crates/typescript_artifacts` and no file of `libs`.
- The parser, the check, the types and the plan change in one PR, because a starred enum that parses already puts its layer around its block, and the result of `entry_layers` is what the check, the types and the plan read.
- It changes the iso syntax, so the owner approves it.
- In `demos/pets`, `PetPage` becomes `field Root.PetPage(id: String) => Async* Result* Option* { pet(id) { PetCard, loadDetails: fn() => PetDetails } }`, with the `data` type that it has after PR 3 of [enum-block-transformation.md](./enum-block-transformation.md).
- The tests show the following: the fixtures of the parser and of `isograph format` with `Async*`, a unit test of `entry_layers` for each bullet of "Which layers a starred enum removes", the message of `RemovedByStar`, and the `data` type and the generated plan of the `PetCard` above.

### PR 2: `*_`

- It adds `LayerEntry` and `Stays`, and changes the type of `Selection.entries`, the return type of `consume_layer_entries` and the type of the parameter `entries` of `entry_layers`.
- It changes `selections.rs` in `crates/isograph_parser/src`, and `entry_layers.rs`, `validation.rs` and `validation/entries_before_field.rs` in `crates/isograph_compiler/src`.
- It does not depend on PR 1. It changes the iso syntax, so the owner approves it.
- The tests show the following: the fixtures of the parser and of `isograph format` with `*_`, the error for `Async(*_)`, and the `data` type and the plan of the example above.

## Not decided

1. It is not decided whether a `*_` that is the entry furthest from the field is an error. The layer that it is for stays without it. It can be an error of PR 2, a warning by the means of [unused-enum-name-warning.md](./unused-enum-name-warning.md), or accepted. As this doc stands, it is accepted.
2. It is not decided which form counts in a block that has the same enum starred and with a name, such as `Option* Option(*x)`. Rule 2 of the main doc does not say it. As this doc stands, the star removes every `Option`, and `*x` is always `NoLayer`. The other option is an error at the block.
3. It is not decided which selection of a demo gets a `*_`. `demos/pets` has only fields of the GraphQL plugin, whose types are `Async<Result<T>>` or `Async<Result<Option<T>>>`, so a `*_` there is for a `Result` that stays. The other option is a field of `demos/presidents` whose type has an `Async` inside another enum.
4. Item 6 of "Not decided" in [unused-enum-name-warning.md](./unused-enum-name-warning.md#not-decided) decides whether a starred enum without a layer in the tree of its block, and the same starred enum a second time, get a diagnostic.
5. Item 4 of "Not decided" in [enum-block-syntax.md](./enum-block-syntax.md#not-decided) decides what the declarations of the demos get that handle each layer with a `match`. With PR 1, a third option exists for them: starred enums in front of the selection set, and no `match` on a removed layer.
