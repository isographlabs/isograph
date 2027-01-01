# Working with pico

Pico stores the result of each memo and records what the memo read. After an edit, a memo runs again only if something that it read has changed. If its new result equals the old one, nothing that read the memo runs again.

So two things decide how much work an edit causes: what a memo reads, and what it returns.

## A memo returns one fact

A caller gets the fact that it needs, and not a larger value that contains the fact.

```rust
// Wrong. The caller needs the type parameters of `President`. It runs again
// after each new key in `struct President`.
let parameters = &entity_definition(db, client, name)?.type_parameters;

// Right. It runs again only when the type parameters change.
let parameters = type_parameters(db, client, name)?;
```

Three questions before you write a memo or call one:

- Does the caller use everything that it gets? If not, it needs a memo with a smaller result.
- Does the caller need one item? Then it asks for that item, as in "the field `name` on `User`". Only code that shows or checks everything asks for a list, such as completion and `project_errors`.
- If another part of the definition is broken, does the caller still get its answer?

The same holds for a [plugin](../plugins/plugin-api.md). The functions of its trait receive the database and one name, and return what belongs to that name. [How we design Isograph](./isograph-standards.md#definitions) applies this to types and fields.

## Arguments

- The arguments are what the caller already has: a `ClientId` with a path, an `EntityName`, a `SelectableKey` or a `LiteralId`. A caller never reads a value from the database to pass it on. The memo reads it.
- The text of a file is never an argument. A memo calls `file_contents(db, client, path)`. The text of one literal is the argument of `parsed_iso_literal`, so two equal literals share one parse.
- The position of the cursor is never an argument of a memo. A function that takes a position is a plain function that calls memos.
- What reads files takes a `ClientId`, because two editors can have different unsaved text for one file.

## Reads

- A memo reads only its arguments, sources and other memos. It opens no file and reads no clock. `handle` writes what comes from outside into sources.
- For one key of a map, use `db.try_get(T::id_for_key(&key))`. It also records that a key was missing. `tracked()` depends on every key, and is only for iterating. A memo that iterates over `untracked()` does not notice a new key.
- Inside a memo, read a `MemoRef` with `lookup_tracked`. `lookup` records nothing, so the memo keeps an old value.
- A memo that calls itself, also through other memos, panics. Two types can refer to each other, so a memo about one type does not call the same memo for the types that it mentions. To follow references, use a loop in a plain function over a memo of one item.

## Results

- A result is owned and has `PartialEq`. It cannot borrow from the result of another memo. A function that returns such a borrow is a plain function.
- A generated file is the result of a memo that returns `(ArtifactPath, String)`. A plugin returns plain values, also for the text of its files, and no `MemoRef`.
- A result has a position in a file only if its readers need one. Spans are relative to the literal, so an edit above a literal does not run its readers again.

## Errors

- A function returns an error only if a fact that it needs is missing. It does not ask whether the rest of the declaration is correct. In `field User.Avatar(size: Missing) => { name }`, only the check of the argument `size` fails.
- "Is this name in the list?" has the answer yes as soon as the name is found. The answer no needs a list that parsed completely.
- `project_errors` asks every question about every file and collects the errors. A new kind of error belongs there. Code that generates files does not check its input, because no file is written while the project has an error.

## Garbage collection

A collection keeps the last 10,000 calls that were made outside of a memo, and everything that they read. So work that covers every file or every field is one memo. A plain function that calls a memo for each file makes too many calls in a large project, and the next compile computes everything again.
