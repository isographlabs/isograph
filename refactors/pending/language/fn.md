# `fn` in place of `loadable`

These are sketches of the syntax. The owner chose the arrow and optional parentheses. The rest is not approved. The meaning is that of `loadable` today: a call constructs the selection and returns the value and a cleanup.

```iso
fn(first: Number) => allTerms(first) { number }
fn => MountRushmorePage
```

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
      return iso(`fn(termNumber: TermNumber) => GalleryPage(termNumber)`)(
        route.number,
      );
    case 'MountRushmore':
      return iso(`fn => MountRushmorePage`)();
    case 'Timeline':
      return iso(`fn(pageSize: Number) => TimelinePage(pageSize)`)(10);
```

With a selection set:

```tsx
// from demos/presidents/src/application/pages/FavoritesPage.tsx, sketch
const loadFavorites = iso(`
  fn(ids: Array<PresidentId>) => {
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
    facts: fn => {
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
  moreTerms: fn(first: Number, after: Option<Cursor>) => allTerms(first, after) {
    edges { node { number, Card } }
    pageInfo { hasNextPage, endCursor }
  }
}
```

Without an alias, the function has the name of the field, as today. `data.avatar` is a function here:

```iso
field User.Page {
  name
  fn => avatar
}
```

A function can use the parameters of the field around it. `size` comes from the field, and `after` from the caller:

```iso
field User.Posts(size: Number) {
  morePosts: fn(after: Cursor) => posts(after, size) { title }
}
```

## Other selections after `fn`

```iso
fn(id: UserId) => match user(id) {
  Some => { name }
  None => {}
}
```

```iso
fn(id: UserId) => { user(id) { name }, settings }
```

A function can return a function. The filter is chosen first, and the pages load later:

```iso
field Root.TermSearch {
  termsNamed: fn(filter: Filter) => fn(after: Option<Cursor>) => termsMatching(filter, after) {
    number
    Card
  }
}
```

The next two do not work with `loadable` today. [loadable-positions.md](loadable-positions.md) describes them.

```iso
field Root.CurrentItem {
  item: match currentItem {
    Ready => fn => Card
    Pending => {}
  }
}
```

```iso
field Store.Lookup {
  get: fn<U>(key: U) => get<U>(key)
}
```

## When `fn` is the keyword

`fn` is the keyword if a `=>` follows it, directly or after its type parameters and parameters. Otherwise it is the name of a field.

```text
fn => avatar                  the keyword
fn(id: UserId) => user(id)    the keyword
fn                            the field fn
fn(id)                        the field fn with an argument
fn { a }                      the field fn with a set
fn => fn                      the keyword before the field fn
```

The rule for `loadable` has to look for a `name:` inside the parentheses and for the start of a selection after them.

`fn() => avatar` means the same as `fn => avatar`.

In an arm of a `match`, the first arrow ends the pattern and the second one belongs to the function. A variant named `fn` stays possible, because an arm starts with a pattern:

```iso
match currentItem {
  Ready => fn => Card
  Pending => {}
}
```

[loadable-positions.md](loadable-positions.md) proposes `match { ... }` on the current record and recognizes it by a `=>` in the braces. A function in the set of a field named `match` has a `=>` too, so that rule has to look for a pattern directly before the arrow.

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
