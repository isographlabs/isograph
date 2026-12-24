# `fn` in place of `loadable`

These are sketches of the syntax. Nothing here is approved. The meaning is that of `loadable` today: a call constructs the selection and returns the value and a cleanup.

## At the root

```tsx
// from demos/presidents/src/application/App.tsx, today
    case 'Gallery':
      return iso(`loadable(termNumber: TermNumber) GalleryPage(termNumber)`)(
        route.number,
      );
    case 'MountRushmore':
      return iso(`loadable MountRushmorePage`)();
    case 'Timeline':
      return iso(`loadable(pageSize: Number) TimelinePage(pageSize)`)(10);
```

```tsx
// from demos/presidents/src/application/App.tsx, sketch
    case 'Gallery':
      return iso(`fn(termNumber: TermNumber) GalleryPage(termNumber)`)(
        route.number,
      );
    case 'MountRushmore':
      return iso(`fn() MountRushmorePage`)();
    case 'Timeline':
      return iso(`fn(pageSize: Number) TimelinePage(pageSize)`)(10);
```

With a selection set:

```tsx
// from demos/presidents/src/application/pages/FavoritesPage.tsx, sketch
const loadFavorites = iso(`
  fn(ids: Array<PresidentId>) {
    terms(ids) {
      number
      Card
    }
  }
`);

const [data, cleanup] = loadFavorites(ids);
```

## In a field

```tsx
// from demos/presidents/src/application/components/RevealFunFact.tsx, sketch
export const RevealFunFact = iso(`
  field President.RevealFunFact
  "Both requests start at the click."
  {
    facts: fn() {
      funFact
      birthplace
    }
  }
`)(({ data, self }) => {
```

```ts
const [facts, cleanup] = data.facts();
```

```iso
field Root.TimelinePage(pageSize: Number) {
  firstPage: allTerms(pageSize, Option.None) {
    edges { node { number, Card } }
    pageInfo { hasNextPage, endCursor }
  }
  moreTerms: fn(first: Number, after: Option<Cursor>) allTerms(first, after) {
    edges { node { number, Card } }
    pageInfo { hasNextPage, endCursor }
  }
}
```

Without an alias, the function has the name of the field, as today. `data.avatar` is a function here:

```iso
field User.Page {
  name
  fn() avatar
}
```

A function can use the parameters of the field around it. `size` comes from the field, and `after` from the caller:

```iso
field User.Posts(size: Number) {
  morePosts: fn(after: Cursor) posts(after, size) { title }
}
```

## Other selections after `fn`

```iso
fn(id: UserId) match user(id) {
  Some => { name }
  None => {}
}
```

```iso
fn(id: UserId) { user(id) { name }, settings }
```

A function can return a function. The filter is chosen first, and the pages load later:

```iso
field Root.TermSearch {
  termsNamed: fn(filter: Filter) fn(after: Option<Cursor>) termsMatching(filter, after) {
    number
    Card
  }
}
```

The next two do not work with `loadable` today. [loadable-positions.md](loadable-positions.md) describes them.

```iso
field Root.CurrentItem {
  item: match currentItem {
    Ready => fn() Card
    Pending => {}
  }
}
```

```iso
field Store.Lookup {
  get: fn<U>(key: U) get<U>(key)
}
```

## Are the parentheses required?

```iso
fn() MountRushmorePage
```

```iso
fn MountRushmorePage
```

The sketches above require them. At the root, `fn MountRushmorePage` looks like the declaration of a function with that name, next to `field`, `struct` and `entity`, which all declare the name after them.

If they are required, `fn { a }` can only be a field named `fn` with a selection set. With `loadable`, the same text is always the keyword.

## Other forms

The same two literals in each form:

```iso
fn(first: Number) allTerms(first) { number }
fn() MountRushmorePage
```

```iso
function(first: Number) allTerms(first) { number }
function() MountRushmorePage
```

```iso
fn(first: Number) => allTerms(first) { number }
fn() => MountRushmorePage
```

```iso
(first: Number) => allTerms(first) { number }
() => MountRushmorePage
```

```iso
loadable(first: Number) allTerms(first) { number }
loadable MountRushmorePage
```

An arrow already separates the pattern from the selection in a `match`, so the two forms with an arrow have two arrows in an arm:

```iso
match currentItem {
  Ready => fn() => Card
  Pending => {}
}
```

```iso
match currentItem {
  Ready => () => Card
  Pending => {}
}
```

## What the word does not say

`loadable` says that a call can start requests. `fn` says only that the value is a function. Neither word says that the caller has to run a cleanup. The hover text says it for both:

~~~text
```iso
fn(termNumber: TermNumber)
```

```ts
(termNumber: TermNumber) => ItemCleanupPair<Root__GalleryPage__output_type>
```

Each call constructs the selection. The caller runs the cleanup.
~~~
