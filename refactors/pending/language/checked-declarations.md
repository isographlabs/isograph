# A function asks only for what it needs

This applies "Errors" in [pico.md](../../../docs-website/docs/design-docs/pico.md) to the whole compiler and editor.

## Problem

Many functions search for a parse error near the thing that they read, or ask whether a whole declaration is valid. If they find an error, they give up. So a typo in one place hides a mistake in another:

```text
field Root.take(size: Number extra)
field Root.p { take("x") }
```

`size` is a `Number` and `"x"` is not, but the only error is the one at `extra`.

## The model

- The parser gives a tree. Each part of it is there, absent, or an `Err`.
- A function reads the parts that it needs. If one of them is an `Err`, it returns no answer.
- `project_errors` collects every error, and the compiler writes files only when there is none. No other function looks for errors.

An item that is followed by text that did not parse is there. In the example, `size: Number` is an argument, and `extra` is an error by itself.

Formatting needs the whole text to have parsed, so it still asks whether it did. A quick fix is offered when every item that it reads or removes parsed, with no text left over after it.

## The PRs

Each PR deletes more than it adds, and there are no new types. They build on the steps of [literal-positions.md](literal-positions.md).

1. [#1737](https://github.com/isographlabs/isograph/pull/1737): Generated files and plans no longer ask whether a declaration is valid. `entity_validity`, `field_validity` and `DeclarationKeys` are deleted.
2. [#1738](https://github.com/isographlabs/isograph/pull/1738): The checks of types and entities read only the parsed tree. `annotation_is_unparsed` and `check_parsed_annotations` are deleted.
3. [#1739](https://github.com/isographlabs/isograph/pull/1739): The checks of values and the quick fixes read only the parsed tree. `bracket_errors_in` is deleted.
4. [#1740](https://github.com/isographlabs/isograph/pull/1740): The checks of a selection read only the parsed header of the field. `field_header_problem` and `parse_error_in` are deleted. After this PR, no check receives the list of parse errors.
5. [#1741](https://github.com/isographlabs/isograph/pull/1741): One error type says why a type has no answer. `ParameterTypeError` and `TargetTypeError` are deleted.

## What changes for the author

The example has a second error at `"x"`. Next to a typo, an author can also see an error that goes away when the typo is fixed:

- `field Root.next too Root` and the selection `next { p }`: the selection reports that `Root.next` has no target.
- `struct Range { from: Number to: Number }`, without the comma, and the value `Range { from: 1, to: 2 }`: the value reports that `Range` declares no key `to`.
- `enum End<T, T> { Elected }`: each use of `End` without a type argument reports that one is missing.

That is the price of the simple model.

A quick fix can remove correct code when a bracket is not closed. In `take(1, b, label }`, where `take` has one argument, it removes `, b, label`.
