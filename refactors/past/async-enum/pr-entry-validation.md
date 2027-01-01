# The `*await`, `*catch` and `*_` before a field are validated

not behavior-preserving

The PR is built and on `i2` (PR 2520, commit 397404ad19). A literal with an entry before a field, or with a type in front of a selection set, can get one of four new errors. No generated file, no plan and no run-time behavior changes.

## What

### What is enforced

The examples use two fields.

```text
Pet.name: Async<Result<String>>
Pet.funFact: Cell<Async<Result<String>>>
```

1. A name before a field must be in scope. The names in front of each selection set around the field are in scope, up to the nearest `fn`.

   ```text
   Async(*await) { *catch name }
   The name `*catch` is not in scope.

   Async(*await) { load: fn() => { *await name } }
   The name `*await` is not in scope.
   ```

2. Each entry needs a layer of its own, and a layer that a star removes does not count.

   ```text
   Async(*await) Result(*catch) { *catch *catch *await name }
   No layer is left at `name` for `*catch`.
   ```

3. A name must stand at a layer of the type that introduced it. The entry next to the field is for the outermost layer that no star removes.

   ```text
   Result(*catch) { *catch name }
   `*catch` is introduced by `Result`, and the layer at its position is `Async`.
   ```

4. A layer inside a `Cell` can only be removed if the `Cell` is removed first, by the same type or by a type that stands before it, in front of the same selection set or of one further out. This holds for a name and for a star. The error of a name is at the entry, and the error of a star is at the field.

   ```text
   Async(*await) { *await funFact }
   `*await` cannot remove a layer of `funFact`, because the `Cell` of `funFact` is around it, and no `Cell` before `Async` removes that cell.

   Async* { funFact }
   `Async*` cannot remove a layer of `funFact`, because the `Cell` of `funFact` is around it, and no `Cell` before `Async` removes that cell.
   ```

These literals are valid.

```text
Async(*await) Result(*catch) { *catch *await name }
Async* Result(*catch) { *catch name }
Cell* Async(*await) Result* { *await funFact }
Cell* Async(*await) Result* { *_ funFact }
```

### Which layer an entry is for

- The layers of a field are each `Cell` and each enum with one type argument in its type, from the outside in, up to the first type that is neither. A list is passed over, and no entry is for it. A field without `to` has no layer.
- Only what is in scope counts: the types in front of each selection set around the field, up to the nearest `fn`.
- The entry nearest to the field is for the outermost layer that no star removes, and each further entry is for such a layer further in.
- An entry with a name removes its layer. `*_` keeps its layer.
- A starred type removes each layer of its type that has no entry. If several selection sets around a field have the type in front of them, the nearest one decides whether a star removes such a layer, and the first starred one of them removes it.
- At a layer whose type is starred, an entry is for the layer only if it has a name that this type introduced. Otherwise the star removes the layer, and the entry is for a layer further in. A `*_` is therefore never for a layer whose type is starred, and `Async* { *_ name }` with `name` of the type `Async<String>` is the error ``No layer is left at `name` for `*_`.``
- A name at a `Cell` layer that stays has the error of rule 4 if a layer of its type is further in, and the error of rule 3 otherwise.
- Rule 4 also counts the `Cell` layers of a field whose braces are around the selection, if they are at the outside of the type of that field, before its first enum, and if the type that removes the layer stands outside of these braces. The owner decided that the braces after an arm are on the payload as it is at that place, and the check for a `Cell` in the payload of an arm is not in this PR.
- A selection with a name that is not in scope gets only that error.
- If `check_types_in_front` reports an error in a literal, or if text in the parentheses of a type did not parse, the entries of that literal are not checked.

### The types and functions

```rust
// crates/isograph_compiler/src/enclosing_types.rs
pub(crate) struct EnclosingType {
    pub type_name: EntityName,
    pub introduced: Option<LayerName>, // `None` for a starred type
    pub block: usize, // counts the selection sets with a type in front, from the item outwards
    pub index: usize, // the position in front of the selection set
}
pub(crate) struct EnclosingField<'p, 'a> { pub field: &'p SelectionPath<'a>, pub blocks_between: usize }
/// The nearest selection set is first. It ends at a nested `fn`.
pub(crate) fn enclosing_types_of_item(parent: &SelectionItemParent<'_>) -> Vec<EnclosingType>;
/// The nearest field is first. It ends at a nested `fn`.
pub(crate) fn enclosing_fields<'p, 'a>(parent: &'p SelectionItemParent<'a>) -> impl Iterator<Item = EnclosingField<'p, 'a>>;

// crates/isograph_compiler/src/type_layers.rs
pub(crate) fn type_layers<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &FieldType) -> Vec<EntityName>;

// crates/isograph_compiler/src/entry_layers.rs
pub(crate) struct EntityLayer<'a> {
    pub entity: EntityName,
    pub entry: Option<&'a WithSpan<LayerEntry>>,
    pub removed_by: Option<&'a EnclosingType>, // `None` if the layer stays at the field
}
pub(crate) fn entry_layers<'a, TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, type_: &FieldType, enclosing: &'a [EnclosingType], entries: &'a [WithSpan<LayerEntry>]) -> Vec<EntityLayer<'a>>;

// crates/isograph_compiler/src/validation/entries_before_field.rs
pub(crate) fn entry_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));

// crates/isograph_compiler/src/validation.rs
/// `None` if it reports an error or if text in the parentheses did not parse.
fn check_types_in_front<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>)) -> Option<()>;
fn types_in_front_and_entry_errors<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
```

No memo is new. `entry_errors` visits each selection of the literal. It asks `enclosing_types_of_item` for the types in scope and `selected_type` for the type of the field. `entry_layers` returns the entry of each layer and the type that removes it, and `entry_errors` turns this into errors. `types_in_front_and_entry_errors` calls `check_types_in_front` and then, if that returns `Some`, `entry_errors`.

### An example from start to end

For `Cell* Async(*await) Result* { *await funFact }`:

1. `enclosing_types_of_item` returns the starred `Cell` with `index` 0, `Async` with the name `await` and `index` 1, and the starred `Result` with `index` 2, all with `block` 0.
2. `type_layers` returns `Cell`, `Async` and `Result`.
3. `entry_layers` returns three layers. `Cell*` removes the `Cell`, which has no entry, because `*await` is no name of `Cell`. `Async(*await)` removes the `Async`, which has the entry `*await`. `Result*` removes the `Result`.
4. `entry_errors` reports nothing, because the `Cell` is removed by a type that stands before `Async` and before `Result`.

## Why

Before this PR, each of the invalid literals above compiled without an error. `entry_layers` is the one function that says which type in front of a selection set removes which layer of a field.

## Tests and demo

- The compile fixture `entries-before-a-field` has a literal for each error and for each valid form.
- Nine unit tests in `entry_layers.rs` assert the entry and the `removed_by` of each layer, among them `Cell* Async(*await) Result* { *_ name }`, where the `Async` gets the `*_`, a star in front of a selection set around a nested `fn`, which removes no layer in the `fn`, and `Option* Option* { name }`.
- A test in `type_layers.rs` asserts that a struct `Page<Async<String>>` has no layer.
- Four tests in `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs` assert that the entries are not checked if text in the parentheses of a type did not parse, that a name at a `Cell` without a layer of its type inside has the error of rule 3, that a name that is not in scope is the only error at its selection, and that a `Cell` inside the enum of a field around the selection does not count for rule 4.

The PR changes no demo. Each reader of both demos with an entry or with a type in front of a selection set has `Cell*` as its first type since commits on `i2` that are no part of this PR, and `PetDetails` of `demos/pets` has `=> Cell* Async(*await) Result* { *await nicknames, *_ favoritePhrase }`, so a demo shows `*_`. Both demos compile with this PR.

## Depends on

[pr-explicit-enum-syntax.md](./pr-explicit-enum-syntax.md), [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md), [pr-cell-is-a-built-in-type.md](./pr-cell-is-a-built-in-type.md) and [opaque-type-underscore.md](./opaque-type-underscore.md), which are all on `i2`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes which literals the compiler accepts. It changes no core library.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner.

### Built as written

- A `*_` is never for a layer with a star, so no entry keeps such a layer at one field. The owner has not stated the case of `*_`. The other option gives the `*_` the layer, which then stays at that field.
- An entry is for its layer also if a nearer selection set has the type of the layer starred, as in `Async(*await) { later: Async* { *await name } }`. The other option is an error at the entry.
- Nothing is in scope past a `fn`, so a name from outside a nested `fn` has the message of rule 1. `check_types_in_front` does not follow this yet. It reports a name that is introduced outside a nested `fn` and again inside it, as [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) built it: `Async(*x) { load: fn() => Result(*x) { name } }` has the error `` `Async` already introduces the name `*x`.``
- The check for a `Cell` in the payload of an arm of a `match` or of a `when` is not in this PR.
- The messages of rule 4 give no advice to write `Cell*`, because in `Cell(*live) Async(*await) { *await *_ funFact }` a `Cell` is in front and the `*_` keeps the cell.
- A `match` on a layer that a type in front of a selection set removes is not reported. [pr-blocks-in-types-and-plans.md](../../pending/async-enum/pr-blocks-in-types-and-plans.md) reports it, because nothing is removed before it.
- A layer of another enum than `Async`, `Result` and `Option`, such as `Access`, is a layer, and an entry with a name at it breaks rule 3.
