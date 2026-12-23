# `loadable` in front of any selection

[anonymous-fields.md](anonymous-fields.md) lets a top-level `loadable` select one field without a selection set. This doc adds the selection set, and it lets the `loadable` select several fields at once.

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

const [data, cleanup] = loadFavorites(ids);
```

`data` is the object `{ terms }`, as it is in a field with this set.

Before, the application had to declare a field for each set that it wanted to load. `Root.FavoritesPage` of the presidents demo exists only so that a `loadable` can name it.

The steps, in the order in which we build them:

1. The field can have a selection set: `loadable(n: TermNumber) term(n) { number Card }`.
2. A set can be loaded: `loadable { MountRushmorePage settings }`.
3. A `loadable` can declare type parameters.
4. The favorites page of the demo loads a set.

Each step is one PR, except that step 2 has a refactor in front of it. The steps of [anonymous-fields.md](anonymous-fields.md) land first. [loadable.md](loadable.md) follows, with `loadable` inside a field.

## Step 1: the field can have a selection set

```text
loadable(n: TermNumber) term(n) { number Card }
loadable(n: TermNumber) match term(n) { Some => { Card } None => {} }
```

The function returns what the same selection gives inside a field, in a pair with a cleanup.

- A parameter can be used inside the braces.
- An error inside the braces has the text and the place that it has inside a `field`.
- Hover, go-to-definition, references, rename and completion work inside the braces.
- The selection starts on the line of the text before it, as the braces of a field do. The formatter gives a loadable with braces its own lines, like a field, and keeps a loadable without braces on one line.

`LoadableDeclaration.selection` stays a `Selection`, which already has a `selection_set`. A `match` is stored there too. Only the parser has to fill it:

```rust
// from crates/isograph_parser/src/selections.rs, after
/// `foo<Number>(1) { ... }` or `match foo<Number>(1) { ... }`.
pub(crate) fn parse_field_with_body(
    cursor: &mut ItemCursor<'_>,
    expected_name: Expectation,
) -> Result<Selection, WithSpan<AstError>>
```

This is the end of `parse_selection_item`, from the word `match` on. `parse_selection_item` and `parse_loadable` call it.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after
impl LoadableDeclaration {
    /// `Compact` for a field without a selection set, and `Block` otherwise.
    fn outer_group(&self) -> Group
}
```

`ParsedIsoLiteral::outer_group` calls it for a `loadable`, which always had `Compact`.

- Checks: `loadable_errors` calls `selection_syntax_errors(parsed, report)`, as a `field` does. It visits the whole literal and reports a name that appears twice, a missing alias and a directive on a selection, so it replaces `directive_set_error`. `validate_selection` checks the set already.
- Plan: `loadable_execution_plan` passes the nested selection to `insert_selection`, where it passes `None` today.
- Type: `loadable_function_type` calls `selected_type` in place of `type_without_selection_set`.

The tests are the tokens, the format and the plan of a field with a set and with `match`, a parameter that is used only inside the braces, each error above, the generated function type, and the editor inside the braces in the fixture `anonymous-field`.

## Step 2: a set can be loaded

```text
loadable { MountRushmorePage settings }
loadable(id: UserId) { user(id) { name } settings }
```

The value is an object with one property for each item. `loadable {}` gives `{}`. One call constructs everything in the set, equal selections share one construction, and the cleanup disposes it in reverse order.

A set needs an alias inside another set, because an alias names a property of the enclosing object. At the top level there is no such object, and the set needs no alias. After the closing `}` of the outer set, completion offers nothing, as in a field.

`Root` has no variants, so `loadable as Some { name }` has the error that `as` has on every type that is not an enum.

### One function for a selection

A selection set checks, resolves and prints its items in loops. A `loadable` has one item and no set around it, so the body of each loop becomes a function over one item. This is a behavior-preserving refactor and a PR of its own, before the rest of this step.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// `extra` holds the items that did not parse after the selection.
pub(crate) fn validate_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    scope: Scope<'_>,
    parent: ParentType<'_>,
    item: &SelectionItem,
    extra: Option<&WithSpan<UnparsedChunkItems>>,
    report: &mut impl FnMut(FileDiagnostic<ValidationError>),
)
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub(crate) fn reader_item<TProfile: CompilationProfile>(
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

The value of a set belongs to no field, so the file of a loadable needs an owner of its own for the names in it:

```rust
// from crates/typescript_artifacts/src/imports.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum TypeOwner {
    Entity(EntityName),
    Field(SelectableKey),
    Loadable,
}
```

`iso_type`, `type_arguments` and `typescript_parameters` receive a `TypeOwner` too, in place of a `SelectableKey`.

### Parser

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, before, in struct LoadableDeclaration
    pub selection: Result<WithSpan<Selection>, ()>,
```

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in struct LoadableDeclaration
    pub selection: Result<WithSpan<SelectionItem>, ()>,
```

`parse_loadable` calls `parse_selection_item`, the function that a selection set calls after an alias, so the same text parses to the same node in both places. A `SelectionItem`, a `VariantSelection` and a set can now stand after a `loadable`, so each has the `SelectionItemParent` of anonymous-fields.md as its parent:

```rust
// from crates/isograph_parser/src/selections.rs, after
/// The place where a selection stands, which decides the record it reads.
#[derive(Debug)]
pub enum SelectionItemParent<'a> {
    AliasedSelection(PathLink<'a, AliasedSelectionPath<'a>>),
    /// The record is `Root`.
    Loadable(LoadableDeclarationPath<'a>),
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

### Compiler and generated files

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, before, in struct AnonymousField
    pub selection: ReaderSelection<VariableName>,
```

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after, in struct AnonymousField
    pub selection: ReaderSelectionItem<VariableName>,
```

- `loadable_errors` calls `validate_item`, `anonymous_field` calls `reader_item`, and `loadable_function_type` calls `item_type` with `TypeOwner::Loadable`.
- `loadable_execution_plan` plans the selection as the only item of a set, with the alias `value`. It calls `compose_selection_set`, `insert_selection_set` and `plan_selection_set`, which exist. The last value of the plan is then the value of the selection, because `plan_selection_set` adds the `returnData` step of [aliased-selection-set.md](../../past/language/aliased-selection-set.md) for a set inside a set.

The plan of the literal at the top of this doc:

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
// __isograph/loadables/89b3dcf85b682974/execution_plan.ts
let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Root__terms__resolver,
    args: [{ kind: 'Variable', index: 0 }],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Term__record_plan__…,
  },
  {
    kind: 'ConstructOpaqueField',
    field: returnData,
    args: [],
    data: [{ alias: 'terms' as SelectionName, valueIndex: 0 }],
  },
]);
```

The runtime does not change. I ran the plan of a set through the executor on i2. It returns the object, returns `{}` for an empty set, and disposes the fields in reverse order.

A plan error always points into the declaration of a field, so the addresses in `plan_error.rs` do not change. No field can select an anonymous field, so it is part of no cycle.

In the section "Loadable" of [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md), "a selection of one selectable" becomes "a selection", the field `selection` of the struct has the type `SelectionItem`, and the examples gain the second literal of this step. The section adds: "The value of the last one is an object with `user` and `settings`."

The tests are the tokens and the format of `loadable {}` and of a set with items, a line break before the `{`, which is an error, a missing field and a name that appears twice in the set, the plan and the function file of a set and of an empty set, `executeLoadable` with a plan that ends in `returnData`, and the editor inside the braces. The Babel plugin, the SWC plugin and the compiler give a text that starts with `loadable {` the same hash.

## Step 3: a `loadable` declares type parameters

A `loadable` declares type parameters directly after the keyword. These examples use `field Root.at<T>(record: T) to T`, which [implicit-root.md](../../past/language/implicit-root.md#records-of-other-types) shows, and a field `Root.find<T, U>(items: Array<T>, key: U)`:

```text
loadable<T, U>(items: Array<T>, key: U) find<T, U>(items, key)
loadable<T> empty<T>
```

```ts
// the types of the two functions
<T, U>(items: ReadonlyArray<T>, key: U) => ItemCleanupPair<...>
<T>() => ItemCleanupPair<...>
```

A `field` has two lists, one for its parent type and one for itself. A `loadable` writes no parent type, so it has one list, and the caller of the function supplies every type.

TypeScript infers `T` and `U` from the arguments of the call. The `T` of `empty<T>` stands in no parameter, so the caller writes it: `iso(...)<User>()`. Without it, TypeScript uses `unknown`. A declared field `empty` has the same property.

The errors are:

- `loadable<T> foo`: "The type parameter `T` is not used."
- `loadable<T, T>` and `loadable<User>`, where `User` is a type, have the messages that a field has today.

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs, after, in struct LoadableDeclaration
    #[resolve_field]
    pub keyword: WithSpan<LoadableKeyword>,
    #[resolve_field(ok)]
    #[parent_variant(Loadable)]
    pub type_parameters: Option<Result<WithSpan<Box<TypeParameterList>>, ()>>,
```

`TypeParameterListParent` gains `Loadable(LoadableDeclarationPath<'a>)`. `parse_loadable` calls `consume_field_type_parameter_list(cursor)` before it reads the parameters.

```rust
// from crates/isograph_compiler/src/anonymous_field.rs, after
/// A selection with declared parameters.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AnonymousField {
    pub type_parameters: IndexSet<TypeParameterName>,
    /// The position of a parameter is the index of its plan variable.
    pub parameters: Vec<Parameter>,
    pub selection: ReaderSelectionItem<VariableName>,
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
/// Each type parameter once, in order.
pub(crate) fn loadable_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &LoadableDeclaration,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> IndexSet<TypeParameterName> {
    let mut declared = IndexSet::new();
    parameters(declaration.type_parameters.as_ref()).for_each(|parameter| {
        check_type_parameter(db, client, &mut declared, parameter, report);
    });
    declared
}
```

`loadable_errors` and `anonymous_field` call it. They pass its result to `resolve_field_type`, to `loadable_variables`, which gains the parameter `type_parameters: &Slice<TypeParameterName>`, and to the `Scope`. `anonymous_field` returns `Err` when it reports an error.

A plan holds no types, so one plan serves every `T`.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// Reports each parameter and type parameter that nothing in the literal
/// uses. No error when a part of the literal did not parse, because that part
/// can hold the use.
fn unused_parameter_errors(
    parsed: &ParsedIsoLiteral,
    declaration: &LoadableDeclaration,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) {
    if !parsed.errors.is_empty() {
        return;
    }
    let mut variables = BTreeSet::new();
    let mut types = BTreeSet::new();
    parsed.for_each_path(|path| match path.item {
        Node::VariableNameWrapper(name)
            if matches!(name.parent, VariableNameWrapperParent::Usage(_)) =>
        {
            variables.insert(name.inner.0);
        }
        Node::EntityNameWrapper(name) => {
            types.insert(name.inner.0);
        }
        _ => {}
    });
    declaration
        .variable_definitions
        .iter()
        .flat_map(|list| items_that_parsed(list.item.0.reference()))
        .map(|variable| variable.item.name)
        .filter(|name| !variables.contains(name.item.0.reference()))
        .for_each(|name| {
            report(ValidationError::UnusedParameter(name.item.0).with_span(name.location));
        });
    parameters(declaration.type_parameters.as_ref())
        .filter(|parameter| !types.contains(parameter.item.0.unchecked_conversion().reference()))
        .for_each(|parameter| {
            report(
                ValidationError::UnusedLoadableTypeParameter(parameter.item.0)
                    .with_span(parameter.location),
            );
        });
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after, in enum ValidationError
    #[error("The type parameter `{0}` is not used.")]
    UnusedLoadableTypeParameter(TypeParameterName),
```

In the generator, `ArrowFunction` gains `type_params: Vec<TypeParam>`, as `FunctionType` has, and `loadable_module` fills it from the function type:

```rust
// from crates/typescript_artifacts/src/loadable.rs, after, in loadable_function_type
    let type_params = field
        .type_parameters
        .iter()
        .map(|name| {
            imports
                .identifier(LocalName::TypeParameter((owner, name.dereference())))
                .map(TypeParam::unconstrained)
        })
        .collect::<Result<Vec<_>, _>>()?;
```

The overload in `iso.ts` needs nothing for a generic function, because `typeof loadable__<hash>` is the generic type. The plugins need nothing, because they read only the keyword and hash the text.

In the editor, `SelectingDeclaration` gains the method that `type_parameter_for_path` reads:

```rust
// from crates/isograph_compiler/src/type_parameter_for_path.rs, after, in impl SelectingDeclaration
    /// The list after the name of a field, or the list after `loadable`.
    fn type_parameters(self) -> Option<&'a Result<WithSpan<Box<TypeParameterList>>, ()>> {
        match self {
            Self::Selectable(field) => field.type_parameters.as_ref(),
            Self::Loadable(loadable) => loadable.type_parameters.as_ref(),
        }
    }
```

Hover on the keyword shows the type parameters in the header and in the type of the function. In [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md), the struct `Loadable` gains `type_parameters: Vec<TypeParameterName>`, and the section adds: "A `loadable` can declare type parameters, as in `loadable<T>(record: T) at<T>(record) { describe }`. The caller of the function supplies them."

The tests are the tokens of a list with and without parameters after it, the three errors, the function file of `loadable<T>(record: T) at<T>(record) { describe }`, hover and rename on a type parameter, and the hash of a text that starts with `loadable<T>(` in both plugins and in the compiler.

## Step 4: the favorites page loads a set

`Root.FavoritesPage` exists only so that `loadable` can name it. No other selection uses it. The page becomes a function that calls a loadable.

```tsx
// from demos/presidents/src/application/pages/FavoritesPage.tsx, before
export const FavoritesPage = iso(`
  field Root.FavoritesPage(ids: Array<PresidentId>)
  "Each favorite appears once, under the number of their first term."
  {
    terms(ids) {
      number
      Card
    }
  }
`)(({ data, parameters: [ids] }) => {
  log('constructing', `Root.FavoritesPage([${ids.join(', ')}])`);
  return function FavoritesPageComponent({ onSelect }: SelectProps) {
```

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
  log('constructing', `the favorites page with [${ids.join(', ')}]`);
  const [data, cleanup] = loadFavorites(ids);
  function FavoritesPageComponent({ onSelect }: SelectProps) {
```

The JSX stays. The function ends with `return [FavoritesPageComponent, cleanup];` in place of the callback's end, and `App.tsx` calls `loadFavoritesPage(favoriteIds())`. `ItemCleanupPair` comes from `@isograph/disposable-types`, `Component` from `../component` and `PresidentId` from `../../__isograph/types`.

The user sees the same page. In the Log tab the line for the page names the page instead of the field.

## What stays special

- A set in a selection set needs an alias, and a set after a top-level `loadable` does not, because no object holds its value.
- A `loadable` has one list of type parameters and a `field` has two, because only a `field` writes a parent type.

## Open questions

There are none.
