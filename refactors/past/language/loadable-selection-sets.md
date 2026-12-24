# `loadable` in front of any selection

A top-level `loadable` selects one field without a selection set. With this doc it can have a selection set, and it can select several fields at once:

```iso
loadable(n: TermNumber) term(n) { number, Card }
```

```iso
loadable(id: UserId) { user(id) { name }, settings }
```

Each function returns a value and a cleanup. The first value is what `term(n) { number, Card }` gives inside a field. The second one is an object with `user` and `settings`. Today the application has to declare a field for each set that it wants to load.

The steps, and what depends on each:

1. The field can have a selection set. Step 4 of [loadable.md](loadable.md) needs this, and pagination needs that step.
2. A set can be loaded. Step 5 of loadable.md and step 4 below need this.
3. A `loadable` declares type parameters. Only the last step of [loadable-positions.md](../../pending/language/loadable-positions.md) needs this.
4. The favorites page of the demo loads a set. Nothing needs this.

Each step is one PR, except that step 2 has two refactors in front of it. Steps 1 and 2 can be approved without the later ones. The steps of [anonymous-fields.md](../../pending/language/anonymous-fields.md) and [literal-positions.md](../../pending/language/literal-positions.md) land first, and so do steps 1 to 3 of loadable.md. A `loadable` in a selection set is parsed by the same `parse_loadable`, so each change of the parser below applies there too.

## Step 1: the field can have a selection set

The user writes `loadable(n: TermNumber) term(n) { number, Card }`, or a `match` as in `loadable(n: TermNumber) match term(n) { Some => { Card }, None => {} }`.

- A parameter can be used inside the braces.
- An error inside the braces has the text and the place that it has inside a `field`.
- Hover, go-to-definition, references, rename and completion work inside the braces.
- The selection starts on the line of the text before it. The formatter gives a `loadable` with braces its own lines, like a field, and keeps a `loadable` without braces on one line.

No type changes. `LoadableDeclaration.selection` stays a `Selection`, which has a place for the braces and for the arms of a `match`:

- Parser: `parse_loadable` reads the field with the code that reads it in a selection set, from the word `match` on. `outer_group` is `Block` when the selection has braces.
- Checks: `loadable_errors` also calls `selection_syntax_errors(parsed, report)`, as a `field` does. It keeps `directive_set_error` for the selection itself, which is no item of a set.
- Plan: `loadable_execution_plan` passes the nested selection to `insert_selection`, where it passes `None` today.
- Type: `loadable_function_type` calls `selected_type` in place of `type_without_selection_set`.
- Editor: `resolve_path` goes into the braces of a `loadable`, as it does in a `field`.

## Step 2: a set can be loaded

The user writes `loadable { MountRushmorePage, settings }`, or a set with parameters as at the top of this doc. The value is an object with one property for each item, and `loadable {}` gives `{}`. One call constructs everything in the set, equal selections share one construction, and the cleanup disposes it in reverse order.

- The set needs no alias. Inside another set it needs one, because the alias names a property of the enclosing object.
- After the closing `}`, completion offers nothing, as in a field.
- `loadable as Some { name }` works on the record of an enum, and completion offers the variants after `loadable as`. At the top level it has the error that `as` has on every type that is not an enum.
- After `loadable(x: Number) loadable(y: Number)` at the top level, completion offers the fields of `Root`.

### The first refactor

A selection set checks, resolves and prints its items in loops. The body of each loop becomes a function over one item, because a `loadable` has one item and no set around it:

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// `extra` holds the items that did not parse after the selection.
fn validate_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: &SelectionItem,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(WithSpan<ValidationError>, Option<&Selection>),
)
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
fn reader_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: &SelectionItem,
) -> DiagnosticResult<ReaderSelectionItem<VariableName>>
```

```rust
// from crates/typescript_artifacts/src/param_type.rs, after
/// The type of the value that a selection reads.
pub(crate) fn item_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    item: &ReaderSelectionItem<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypeScriptType>
```

Each of the three has an arm for a `loadable` in a set, which calls `validate_loadable`, `reader_loadable` or `loadable_function_type`.

### The second refactor

The selection of a `loadable` becomes an item of a selection set. The parser still reads only a field there.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in struct LoadableDeclaration
    #[resolve_field(ok)]
    #[parent_variant(Loadable, recursive)]
    pub selection: Result<WithSpan<Box<SelectionItem>>, ()>,
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in struct ReaderLoadable
    pub selection: Box<ReaderSelectionItem<TVariable, TTypeArguments>>,
```

```rust
// from crates/isograph_parser/src/selections.rs, after
/// The place where a selection stands, which decides the record it reads.
#[derive(Debug)]
pub enum SelectionItemParent<'a> {
    AliasedSelection(PathLink<'a, AliasedSelectionPath<'a>>),
    /// The record is the one of the `loadable`.
    Loadable(PathLink<'a, LoadableDeclarationPath<'a>>),
}

#[derive(Debug)]
pub enum SelectionSetParent<'a> {
    SelectableDeclaration(crate::SelectableDeclarationPath<'a>),
    Selection(SelectionBodyParent<'a>),
    VariantSelection(PathLink<'a, VariantSelectionPath<'a>>),
    /// The set is itself the selection in this place.
    Item(SelectionItemParent<'a>),
}
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
pub enum LoadableDeclarationParent<'a> {
    /// The record is `Root`.
    Literal(IsoLiteralParsePath<'a>),
    /// The record is the one that the selection set reads.
    Selection(SelectionItemParent<'a>),
}
```

```rust
// from crates/typescript_artifacts/src/imports.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TypeOwner {
    Entity(EntityName),
    Field(SelectableKey),
    /// A `loadable` of a literal, which belongs to no field.
    Loadable,
}
```

- A `SelectionItem` and a `VariantSelection` have `SelectionItemParent` as their parent.
- `iso_type`, `type_arguments`, `selected_type` and `object_type` receive a `TypeOwner` in place of a `SelectableKey`.
- `validate_loadable` calls `validate_item`, `reader_loadable` calls `reader_item`, and `loadable_function_type` calls `item_type`.
- `loadable_execution_plan` plans the selection as the only item of a set, with the alias `value`. It calls `loadable_step`, which a `loadable` in a field already uses.
- The body of the loop in `for_each_selection` becomes `for_each_selection_in_item`. `reader_loadable` calls it to collect `captured`.

### The change

- `parse_loadable` calls `parse_selection_item`, so the same text parses to the same node after `loadable` and in a set.
- The check for a set without an alias also covers a set with `loadable` in front of it. `ValidationError::MissingAlias` replaces `SelectionSetWithoutAlias(SelectionName)`: "This selection needs an alias, like `details: ...`."
- The plan of a set ends in the existing `returnData` step, which builds the object. The runtime and the plugins do not change.

In the section "Loadable" of [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md), "a selection of one selectable" becomes "a selection", the field `selection` has the type `SelectionItem`, and the literal with `user(id) { name }, settings` becomes the last example. The section adds: "The value of the last one is an object with `user` and `settings`."

## Step 3: a `loadable` declares type parameters

```text
loadable<T, U>(items: Array<T>, key: U) find<T, U>(items, key)
loadable<T> empty<T>
```

```ts
// the types of the two functions
<T, U>(items: ReadonlyArray<T>, key: U) => ItemCleanupPair<...>
<T>() => ItemCleanupPair<...>
```

A `field` has one list for its parent type and one for itself. A `loadable` writes no parent type, so it has one list. TypeScript infers `T` and `U` from the arguments. No parameter has the type `T` of `empty<T>`, so the caller writes it: `iso(...)<User>()`. Without it, TypeScript uses `unknown`. Hover on the keyword shows the type parameters.

- `loadable<T> foo`: "The type parameter `T` is not used."
- `loadable<T, T>` and `loadable<User>`, where `User` is a type, have the messages that a field has today.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in struct LoadableDeclaration, below keyword
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after, in struct ReaderLoadable
    /// The type parameters of the function, in order. A plan has none.
    pub type_parameters: Vec<TypeParameterName>,
```

- `TypeParameterListParent` gains `Loadable(LoadableDeclarationPath<'a>)`, `ArrowFunction` gains `type_params: Vec<TypeParam>`, and `ValidationError` gains `UnusedLoadableTypeParameter(TypeParameterName)` for the first error above.
- `type_parameters` and `type_parameter` of `SelectingDeclaration` read the list of a `loadable`. `loadable_errors` and `anonymous_field` put the names into the `Scope`, and a parameter's type and the selection can use them.
- `loadable_errors` checks each type parameter with `check_type_parameter`. `anonymous_field` does not check them.
- `loadable_function_type` writes the type parameters. A `loadable` in a field declares none, so its list is empty.
- `unused_parameter_errors(parsed, report)` of loadable.md also reports the type parameters that no type in the literal names. It finds the uses with `type_parameter_for_path`.
- A plan holds no types, so one plan serves every `T`.

In mental-model.md, the struct `Loadable` gains `type_parameters: Vec<TypeParameterName>`, and the section adds: "A `loadable` can declare type parameters, as in `loadable<T>(record: T) at<T>(record) { describe }`. The caller of the function supplies them."

## Step 4: the favorites page loads a set

`Root.FavoritesPage` exists only so that a `loadable` can name it. The page becomes a function that calls a `loadable`, and `App.tsx` calls `loadFavoritesPage(favoriteIds())`:

```tsx
// from demos/presidents/src/application/pages/FavoritesPage.tsx, after
const loadFavorites = iso(`
  loadable(ids: Array<PresidentId>) {
    terms(ids) {
      number
      Card
    }
  }
`);

/** Each favorite appears once, under the number of their first term. */
export function loadFavoritesPage(
  ids: ReadonlyArray<PresidentId>,
): ItemCleanupPair<Component<SelectProps>> {
  const [data, cleanup] = loadFavorites(ids);
  log('constructing', `the favorites page with [${ids.join(', ')}]`);
```

The component does not change, and the function returns `[FavoritesPageComponent, cleanup]`. The user sees the same page. In the Log tab, the line for the page names the page instead of the field.
