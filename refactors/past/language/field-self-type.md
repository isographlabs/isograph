# Extracting the self type of a field as a variable

This document explores an idea. Nothing in it is approved.

In `field Term.predecessor to Option<Term>`, each field selected inside `predecessor { ... }` receives an `Option<Term>` as `self`. A reader that selects `predecessor` alone gets something else, a `PromiseWrapper<Option<Term>>`, because the option has not arrived when the field is constructed. How can the thing inside the braces get a name?

"As a variable" can mean three things.

- A value: a reader gets the record itself, next to the fields it selects. This works today with one declared field.
- A TypeScript type: code names the type of `self` or the type after `to`, starting from the field. This works today, and the generated types are simpler.
- A type variable in iso: a declaration refers to the type that another field leads to. This works for a parent, and not for the type after `to`.

I think the first is meant. The option cannot be handed out without its wrapper, but inside the braces it is already there, and only a name for it is missing.

## A value

This field is on every type and returns the record that it is selected on.

```ts
// from src/fields.ts, a file of the user's project
export const self = iso(`field<T> T.self`)(({ self }) => self);
```

A reader selects it wherever it can select anything.

```iso
field Root.Page {
  term {
    predecessor {
      self
      as Some { self, number }
    }
  }
}
```

`data.term.predecessor` is then a promise wrapper around this object:

```ts
{
  self: Option<Term>;
  Some: { self: Term; number: TermNumber } | null;
}
```

I compiled, typechecked and ran a small project with this field. In each position the generated type and the value were these.

```text
predecessor { self }                          the option, inside the promise wrapper
predecessor { as Some { self } }              the Term
match predecessor { Some => { self } ... }    the Term
match outcome { ... _ => { self } }           the payload of the variant that is present
terms { self }                                one Term per row, inside the promise wrapper
outcome { self }                              the enum, with its `kind` and `value`
```

`self` can be renamed like any selection, as in `previous: self`. Declared as `field<T> T.self to T` instead, it also accepts a selection set.

A use: the [mutations design](../../pending/runtime/mutations-without-store.md#where-a-mutation-lives) calls `renamePresident(id, name)`. The demo's `struct President` has an `id`, and no field exposes it. A reader outside `President` could write `president { self, name }` and pass `data.president.self.id`. Without `self`, someone declares `field President.id`, or a field on `President` makes the call, as that design does with `President.rename`.

The cost is that a reader of `self` gets the whole record. Its contents are plain data: `self.president` is the raw president, without the fields that a selection constructs. The reader also depends on the shape of the struct and not on the fields declared on it.

Nothing has to be built. A project that wants the field declares it, and i2 does not provide it. Upstream provides `__link` on every object, which is a reference to the record and not its data (`../isograph/crates/isograph_schema/src/validated_isograph_schema/add_link_fields.rs:14-38`).

## A TypeScript type

`types.ts` already exports `Term` and `Option`, so `Option<Term>` can be written directly. Both types can also be taken from the field.

```ts
type Self = Parameters<typeof predecessor>[0]['self']; // Term

type RecordOf<F extends (input: never) => unknown> =
  ReturnType<F> extends {
    mergedSelectionSet: (
      construct: (record: infer R) => ItemCleanupPair<any>,
    ) => unknown;
  }
    ? R
    : never;
type Selected = RecordOf<typeof termEnd>; // TermEnd
```

The first fails for a function that takes no input, such as `() => ...`. The second needs one more step for a `@disposable` field such as `predecessor`, whose function returns a pair.

I found no use in the demo or the pending designs. A helper such as [`promisedRecord`](../../../demos/presidents/src/data-layer/promisedRecord.ts#L9-L17) is generic over the record, and TypeScript infers the type at the call. Everywhere else the name of the type is shorter than the expression.

## A type variable in iso

A field can bind the type of its record, or part of it, and use it in its parameters and after `to`.

```iso
field<T> T.twin to T
```

```iso
field<T> Option<T>.orElse(other: T) to T
```

For `T.twin`, `T` is the self type as a variable. There is no `Self`: `field Term.predecessor to Option<Self>` reports "Entity `Self` is not defined." It would save repeating the parent's name.

There is also no way to say "the type that `Term.predecessor` leads to". That would need syntax, and the compiler would have to read one field's declaration while it resolves the types of another, with an error for two fields that refer to each other. The demo, `loadable`, pagination and mutations all name their types directly, so nothing needs it.
