# Default values

This doc is speculative. Nothing in it is approved, and nothing waits for it. It is the later support for omitted arguments that section 3 of [positional-arguments.md](../../past/positional-arguments.md) postponed.

The Presidents demo declares `presidentsConnection(first: Number, after: Option<Cursor>)`. The goal is that a selection can leave out `Option.None`:

```text
presidentsConnection(pageSize, Option.None)  // today
presidentsConnection(pageSize)               // with a default
```

Today the second form is an error: ``Missing argument `after` for `Root.presidentsConnection`.``

## The rule

Arguments are positional, so a selection can omit only arguments at the end, and the type of each omitted argument must have a default. A parameter with [`@global`](../../past/runtime/global-variables.md) is not counted, because a selection never passes it. The compiler writes the default into the plan as the argument, so both forms above are the same step. The function of the field receives `Option.None` in both cases.

The default belongs to the type. One variant without a payload is marked, as with `#[default]` in Rust, and the built-in `Option` has the mark:

```text
enum Option<T> { None @default, Some(T) }  // a sketch: `@default` is an error today
```

## What needs traits

A marked variant needs no traits. A generic declaration that uses the default of `T` needs a bound such as `T: Default`, and [generic-ref.md](generic-ref.md#what-needs-traits) needs bounds too. A struct could implement `Default` when the type of each member implements it, and its default would then consist of the defaults of its members.

## Open

- Does the default hold for every parameter of type `Option`, or does the parameter ask for it? If it holds for every one, a forgotten argument is no longer an error.
- Is the mark the directive `@default` or a keyword?
- Can a member of a struct value in iso be omitted by the same rule?
- Can a TypeScript call of a `fn` omit the argument, as in `loadMoreTerms()`? The generated type and the runtime would both need the default.
