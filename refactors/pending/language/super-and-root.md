# Selecting fields on an enclosing record

[Upstream looks up a field on the current record and writes its result under an alias](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L177-L213). I propose one rule for `$super` and `$root`. Each chooses an enclosing record and returns an object containing only the fields selected on it.

```text
// from src/Library.tsx
field Library.Page => {
  album {
    cover {
      caption
      collection: $super { title }
      site: $root { language }
    }
  }
}
```

Suppose `Library.album` points to an `Album`, `Album.cover` points to a `Photo`, and both use direct readers. The component reads `data.album.cover.caption` from the photo, `data.album.cover.collection.title` from the album and `data.album.cover.site.language` from the library.

The author can already select `title` beside `cover` and `language` beside `album`. Selecting upward lets the page pass just `data.album.cover` to a component that needs all three values.

## How can a reader select on a value?

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_parser/src/parse_iso_literal.rs#L445-L454) and [i2](../../../crates/isograph_parser/src/selections.rs#L504-L526) already parse `User(self) { Card }` as a call to a field named `User`. A [parameter named `self`](../../../crates/isograph_compiler/src/validation.rs#L898-L903) is legal. Trying the field first and then the type would let adding a field change an existing program.

I propose `on User($self) { Card }`. The word `on` puts `User` in the type namespace. The dollar sign distinguishes the declaring field’s record from a parameter.

```text
// from src/User.tsx
field User.Page(self: User) => {
  photo {
    viaField: User(self) { Card }
    owner: on User($self) { Card }
    guest: on User(self) { Card }
  }
}
```

- `viaField` calls `Photo.User` with the parameter and selects `Card` on its target.
- `owner` selects `User.Card` on the user that owns `Page`. This is the same read as `owner: $root { Card }`.
- `guest` selects `User.Card` on the user passed as the parameter. The two users have the same type. The value identifies the record, so the compiler never searches for a matching ancestor type.

Like [`match`](../../past/language/exhaustive-match.md#which-matches-compile), `on` has special meaning only before another identifier in the same selection. A field named `on` still works. The alias occupies the normal result namespace. Without an alias the result key is `User`, so the two `on` selections above would collide. The shorter `$User(self)` would compete with `$root` and `$super` for names.

The planner knows where to place `owner` because `$self` identifies a record in this declaration. For `guest`, an arbitrary parameter supplies a value without a path back to a record plan. The type alone cannot justify sharing a construction or merging a [GraphQL read](../../past/graphql-store.md). Supporting arbitrary values would require settling who constructs and releases their fields. The namespace proposal leaves that runtime decision open.

## Which names can collide?

[Upstream](https://github.com/isographlabs/isograph/blob/262ee53df/crates/isograph_lang_parser/src/parse_iso_literal.rs#L484-L507) and [i2](../../../crates/isograph_parser/src/selections.rs#L74-L79) use the written alias or the field name as the result key. I would keep that rule. The [lexer](../../../crates/isograph_parser/src/token_kind.rs#L46-L47) excludes `$` from identifiers.

```text
// from src/Library.tsx, inside cover
super
root
collection: $super { title }
site: $root { language }
```

- `super` and `root` always select ordinary fields on `Photo`. `$super` and `$root` require braces and never expose a raw record. A future [dotted selection](dotted-selections.md) such as `super.title` would still call the field named `super`.
- Without an alias, `$root { language }` produces a property called `root`. Selecting `root` alongside it produces the [ordinary duplicate alias error](../../../docs-website/docs/design-docs/mental-model.md#selectionset). An alias such as `site` resolves the collision. Writing `root: $super { title }` is legal if the result key `root` is free.
- Names inside the braces resolve as fields on the chosen record. If the album also selects `heading: title`, the photo still writes `$super { title }`. The [field argument proposal](field-arguments.md#can-an-argument-use-a-sibling-result) uses `%` to refer to a reader alias.

## Where does lookup start?

[Upstream passes a new record to each nested read](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L192-L212). In i2 the [resolution path](../../../crates/isograph_compiler/src/selectable_for_path.rs#L254-L307) already identifies the enclosing selections and the field declaration.

- `$super` goes up one record in the current declaration. Inside `cover`, it selects on the album. Inside `album`, it selects on the library. At the outermost level the compiler reports that there is no enclosing record.
- `$root` goes to the first record in the same declaration. Inside `Library.Page` it always means the library.
- Inside `$super { … }` lookup resumes at the chosen record. In the example, `$super { $super { language } }` reaches the library. Aliases and braces alone introduce no records.
- Inside a [match arm](../../past/language/exhaustive-match.md), `$super` returns to the record that selected the matched field. If `Album.thumbnail` points to `Option<Photo>`, the parent of the photo is the album. An enum can have fields of its own, as in `field Option<Photo>.label`. Whether `$super` inside `when Some` or an arm means the enum or the album is open.
- Completion and hover use the chosen record’s substituted type. Go-to-definition on `$super` visits the selection that introduced the enclosing record, or the declaration’s parent type if that record is the root. On `$root` it visits that parent type. Renaming an ordinary field called `root` leaves `$root` alone.

## Can a field reach its caller?

In v0, both references stop at the enclosing field declaration. The compiler must be able to place every selection on a specific record using that declaration alone.

```text
// from src/Album.tsx
field Album.Page => {
  cover {
    album: $super { title }
    Card
  }
}

field Photo.Card => {
  caption
}
```

Inside `cover`, `$super` selects on the album. Moving `album: $super { title }` into `Photo.Card` is an error. The diagnostic reads “`$super` has no enclosing record in `Photo.Card`.” Inside `Photo.Card`, `$root` selects on the photo.

This rule holds even if `Album.Page` is the only caller. A search result can also select `Card`, and a field `Root.photo` can reach it from a [`fn`](../../past/language/fn.md) without any enclosing album. Adding a caller must leave existing declarations valid.

A future design could generate an enum of possible parents and let authors match on it. The enum would need a case for `Root`, whose fields can also lead to a photo. Even when two paths lead from albums, the compiler still needs to know which album supplies the selected fields. Inferring variants from callers would also make adding a new parent type a breaking change for exhaustive matches.

## When do fields run?

[Upstream reads from a store](https://github.com/isographlabs/isograph/blob/262ee53df/libs/isograph-react/src/core/read.ts#L147-L166). In i2, a field can start work during construction. I propose treating a selection on an ancestor as a dependency of the step that enters the child.

The [planner](../../../crates/isograph_compiler/src/execution_plan.rs#L440-L498) schedules `Library.language` before `Library.album`, and `Album.title` before `Album.cover`. An ordinary selection of the same field with the same arguments on that record shares the construction. The compiler resolves both references before merging readers. It passes the requested results down by index, without adding properties to the outer reader. A nested plan keeps the indices, and each execution supplies its own values. The [reader](../../../libs/isograph-runtime/src/executionPlan.ts#L483-L503) keeps the enclosing field’s wrapper. The ancestor owns cleanup and releases the child first.

[what-a-plan-captures.md](../../past/runtime/what-a-plan-captures.md) says that only a `fn` uses values of the plan around it. This proposal would add a second case: the plan of a child record reads values of its ancestor.

The album constructs `title` even if `cover` never supplies a photo. A request that must wait for the photo belongs on the photo.

Two readers can share the step that constructs `cover` and still mean different things by `$root`.

```text
// from src/Library.tsx
field Library.Page => {
  album {
    cover { $root { title } }
    Card
  }
}

field Album.Card => {
  cover { $root { title } }
}
```

The first reader needs `Library.title`. The second needs `Album.title`. The compiler must distinguish the two sources when assigning indices, even though the selections under `cover` have identical text.

The compiler checks for cycles after merging selections. In `cover { $super { cover { caption } } }`, constructing the cover would require its own reader result. The diagnostic should point at the inner `cover`. Selecting `cover` on another album remains legal.

## What about conditional work?

A match promises to run only the chosen arm. Suppose the page always selects `viewer { name }` and only `Some` requests `$root { viewer { history } }`. Merging both requests eagerly could load the history for `None`. Waiting until `Some` runs would require extending the viewer’s [already constructed selection set](../../../libs/isograph-runtime/src/executionPlan.ts#L192-L222).

For v0 I would allow a reference across an arm boundary only when the same declaration already requests that exact result unconditionally on the ancestor. The field, arguments and nested selection must agree. The outer alias is irrelevant.

```text
// from src/Album.tsx
field Album.Card => {
  heading: title
  match thumbnail {
    Some => { caption, album: $super { title } }
    None => {}
  }
}
```

Removing `heading: title` would produce an error at the inner `title`. Adding a different reader that selects `title` cannot change whether `Card` compiles.

A [`fn`](../../past/language/fn.md) in a selection set runs later than its parent. It cannot be called after its parent was cleaned up, and [captured-values.md](../../past/runtime/captured-values.md) lets it read values that its parent constructed. An upward selection inside a `fn` could use the same mechanism. That is not designed, so v0 rejects it.
