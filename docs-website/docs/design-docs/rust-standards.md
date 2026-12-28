# Rust coding standards

## Types

- Impossible states cannot be written down. A value has the narrowest type that is still possible, also after a `match` has ruled out a variant.
- An enum in place of a `bool`. An `Option` in place of a flag with a value beside it.
- A struct with one field is a newtype. A variant has no payload or one named payload.
- A function that needs a `T` does not take an `Option<T>`.
- No type merges entities, selectables, variants and parameters. The syntax already says which one a name is.
- Avoid traits. A trait with one implementor is a concrete type.
- `FooEffect` and `FooEvent` are types. The variant that holds one is `Foo`.
- A parser wrapper of an interned name is `SelectionNameWrapper(SelectionName)`.

## Spans

- A type always has a span or never has one, and the span is in one place.
- A value that is not in the source has no span. Do not invent one.
- A token without meaning, such as `!`, is not recorded.

## Errors

- A mistake of a user is a `Diagnostic`, made by the function that finds it. Other errors use `thiserror`.
- A broken invariant is an `UnexpectedError` or a panic. The owner hears about each new one.
- `let value = expr.map_err(…)?;` in place of a `match` that returns the error.
- The parser never panics.

## State

- Ask the owner before you add `Arc`, `Rc`, `Mutex`, `RefCell`, `OnceLock`, a `static`, a thread local or an atomic. Tests may use them.

## Style

- `prelude::Postfix`: `x.wrap_ok()`, `x.wrap_some()`, `x.wrap_err()`, `x.boxed()`, `x.wrap_vec()`, `x.to()`, `x.reference()`, `x.dereference()`, `x.with_span(span)`. A constructor that is passed as a function stays, as in `.map(Some)`.
- Bind the result of a `match` or an `if` to an immutable local. Several values are a tuple.
- Iterators in place of loops. A loop is for a cursor or a worklist.
- Return an iterator, or push to a `&mut Vec`. Collect only when a later step needs the list. No `either`.
- `collect::<Vec<_>>()`, not a type on the binding.
- `map.entry(key)` in place of `get` and `insert`.
- `#[expect]`, never `#[allow]`.
- No manual `ResolvePosition`. Extend the derive.
- A conversion to an enum is `derive_more::From`. `Display` of an enum is `strum`.
