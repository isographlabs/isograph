# Unwraps stand before any selection

This is built, as [PR 2558](https://github.com/isographlabs/isograph/pull/2558) and [PR 2559](https://github.com/isographlabs/isograph/pull/2559). The demos use it since [PR 2560](https://github.com/isographlabs/isograph/pull/2560).

An unwrap inside braces stands before a selection of any kind: a field, a `match`, a `when`, a `fn` or a selection set. The value of the selection has the types of the unwraps around it.

```iso
field Term.predecessor to Cell<Async<Result<Option<Term>>>>
```

```ts
field Term.Lineage => {
  Card
  Cell* Result* Async* Option* predecessor {
    Lineage
  }
}
// data: {
//   Card: …;
//   predecessor: ReadonlyCell<Result<Async<Option<{ Lineage: … }>>>>;
// }
```

The key is the alias if there is one. Otherwise it is the name of the selection, as it is without an unwrap. A selection set has no name, so it needs an alias:

```ts
field Root.GalleryPage(termId: TermId) => Cell* {
  hero: Result* Async* Option* term(termId) { Nameplate }
  names: Result* Async* Option* { term(termId) { Nameplate } }
}
// hero: Result<Async<Option<{ Nameplate: … }>>>
// names: Result<Async<Option<{ term: { Nameplate: … } }>>>
```

## What follows

- An unwrap is in scope for the selection after it and for everything in the braces of that selection, up to a nested `fn`. A name can therefore stand before the field itself: `Async(*await) Result* *await nicknames`.
- The type arguments, the arguments, the directives and the braces of the field stay after its name. A field without braces can have unwraps too: `Cell* Async* age` is a `ReadonlyCell<Async<…>>` around the rest of the type of `age`.
- `Cell* match predecessor { … }` matches on the type that is left, `Async<…>`. The value is the value of the `match` inside a `ReadonlyCell`.
- `Async* when Some { name }` is an `Async` around the object or `null`.
- `Cell* fn() => name` is a `ReadonlyCell` around the function. The unwrap does not reach `name`, because a nested `fn` ends the scope. `fn() => Cell* name` unwraps `name`, and a call of the function returns the `ReadonlyCell`.
- The selection after the `=>` of a nested or a top-level `fn` is a selection like any other, so `fn() => Cell* Async* favoriteUser { name }` is valid. After the `=>` of a `field` stands a selection set and no single field, as today.
- Unwraps of several selections around a field are all in scope, and the nearest one of a type decides.

## The grammar

```text
selection = [alias ":"] item
item      = unwrap+ item | "{" selections "}" | "fn" … "=>" item | "when" … | ["match"] entry* name …
unwrap    = Name "*" | Name "(" "*" name ")"
entry     = "*" name
```

The grammar has no ambiguity:

- Each selection ends at a comma or a line break, so an unwrap never belongs to the selection on the line before it.
- An unwrap is a name directly followed by `*`, or by parentheses whose first token is `*`. After the name of a field stands neither: an argument is a value, and no value starts with `*`. `Async`, `Async { a }` and `Async(1)` are still a field called `Async`.
- An entry starts with its `*`, and an unwrap starts with its name. In `Async* *await age`, the first `*` belongs to `Async` and the second one to `await`.
- `match` before `*` is the keyword, as in `match *await age { … }`. No type is called `match`.

Unwraps without a selection after them are an error with the message of any missing selection: `Expected a selection, found nothing more.`

## The types

One form holds unwraps and what they stand before, in the parser and in the plan.

```rust
// crates/isograph_parser/src/selections.rs
pub enum SelectionItem {
    Field(Selection),
    Variant(VariantSelection),
    SelectionSet(SelectionSet),
    Unwrapped(UnwrappedSelection), // was UnwrappedSelectionSet
    Loadable(LoadableDeclaration),
}

pub struct UnwrappedSelection {
    pub unwraps: NonEmpty<WithSpan<Unwrap>>,
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>, // was Result<WithSpan<SelectionSet>, ()>
}

pub enum SelectionItemParent<'a> {
    AliasedSelection(PathLink<'a, AliasedSelectionPath<'a>>),
    Loadable(PathLink<'a, LoadableDeclarationPath<'a>>),
    Unwrapped(PathLink<'a, UnwrappedSelectionPath<'a>>), // new
}
```

`SelectionSetParent::UnwrappedSelectionSet` goes, because the braces after an unwrap are in a `SelectionItem`.

```rust
// crates/isograph_compiler/src/plan_layers.rs, in the API for plugins
pub enum PlanLayers {
    Removed(RemovedLayer),
    Variants(PlanVariants),
    Cell(Box<PlanLayers>),
    Object(BTreeMap<SelectionName, Option<PlanLayers>>),
    Unwrapped(UnwrappedLayers), // was UnwrappedSelectionSet(SelectionSetLayers)
}

pub struct UnwrappedLayers {
    pub unwraps: Vec<LayerType>,
    /// For the value that the unwraps stand before.
    pub payload: Option<Box<PlanLayers>>,
}

pub struct UnwrapPosition {
    /// Counts the `Unwrapped` around the layer outwards.
    pub unwrapped: usize, // was selection_set
    pub index: usize,
}

pub struct ReaderSelectionSet<…> {
    pub layers: Option<PlanLayers>, // was selection_set_layers: Option<SelectionSetLayers>
    pub selections: …,
}
```

`PlanData` has the same change. `SelectionSetLayers` goes. The unwraps after the `=>` of a `field` are an `Unwrapped` too, and a selection set without unwraps is an `Object`, so the outermost value has no form of its own.

The reader of an unwrapped selection is the reader of the selection. Only the layers differ, so a `fn` still captures the value of a field that has unwraps before it.

```ts
// libs/isograph-runtime/src/removeLayers.ts
type Layers =
  | { readonly kind: 'Removed'; readonly unwrapped: number; readonly index: number; readonly payload: Layers }
  | { readonly kind: 'Variants'; readonly arms: ReadonlyArray<Arm> }
  | { readonly kind: 'Cell'; readonly payload: Layers }
  | { readonly kind: 'Object'; readonly selections: Selections }
  | Unwrapped
  | null;

type Unwrapped = {
  readonly kind: 'Unwrapped';
  readonly unwraps: ReadonlyArray<VariantKind | 'Cell'>;
  readonly payload: Layers;
};
```

## The plan

The plan gets no new kind of step and no new kind of layers. `Cell* Async* age`, with the type `Cell<Async<Number>>`, has these layers:

```ts
const layers = {
  kind: 'Object',
  selections: [
    {
      alias: 'age',
      layers: {
        kind: 'Unwrapped',
        unwraps: ['Cell', 'Async.Ready'],
        payload: {
          kind: 'Removed',
          unwrapped: 0,
          index: 0,
          payload: { kind: 'Removed', unwrapped: 0, index: 1, payload: null },
        },
      },
    },
  ],
};
```

Before braces, the `payload` is the `Object` of the braces. If the unwraps remove no layer, the `payload` is `null`, and the value gets their types all the same.
