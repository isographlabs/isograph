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

## What changes

Every search for nearby errors and every check for a valid declaration is deleted. There are no new types.

After this, the example has a second error at `"x"`. Next to a typo, an author can also see an error that goes away when the typo is fixed. That is the price of the simple model.

Edits that need the whole text to have parsed, such as formatting, still ask whether it did.
