# The compiler finds every mistake before it writes files

The compiler writes files when it finds no error. Each example below is a mistake that it accepts: it reports "0 errors" on i2 at 1fa85c170. The author then gets a confusing error from TypeScript or the bundler, or wrong behavior at run time.

Each step is one PR. The check of each step is part of `compiler_errors_in_file`, so `isograph compile` and the editor both show the error.

## 1. A syntax error can hide literals

When TypeScript cannot parse a file, the compiler still searches its text for ``iso(`...`)``. That finds the literals after most syntax errors, but not after all of them:

```ts
import { iso } from './__isograph/iso';
/* export const c = iso(`field Root.c`)(() => null);
export const d = iso(`field Root.d`)(() => null);
```

The comment has no end, so both literals are gone. The compile succeeds and deletes the generated files of `Root.c` and `Root.d`.

After this step, a syntax error is an error of the compile when the text of the file contains `iso` followed by a backtick, as in ``iso(`...`)``, also inside a comment. No generated file changes until it is fixed. Syntax errors in other files do not matter. The editor still uses the search, so hover and completion work next to a syntax error.

The editor then shows the syntax error twice, once from TypeScript and once from Isograph.

## 2. One function finds the `iso` calls

The compiler and the SWC plugin each have their own code that finds `iso` calls and decides which of them are correct, so they disagree. Both are Rust and use the same versions of SWC. After this step, one crate has the function, and both call it. It takes the parsed file and returns each `iso` call, either as a literal or as a mistake with its position and message. The compiler reports the mistake as an error, and the plugin fails with the same message. The Babel plugin is JavaScript and matches it: one list of examples with the expected results is a test of both plugins and of the compiler.

A renamed import, `import { iso as graph }`, is ignored by all three today. It becomes a mistake.

## 3. The compiler reports what the plugins reject

This follows from step 2. The compiler accepts each of these today:

- ``export const User = iso(`entity User`);``, without a call after it
- ``export const U = iso(`struct U { a: Number }`);``, because a `struct` or an `enum` is not assigned to a variable
- ``iso(`field Root.n`)()`` and ``iso(`field Root.n`)(f, g)``, because a field is called with one function
- `iso('field Root.n')`, `` iso(`field Root.${x}`) `` and `iso()`, because the argument is a template string without `${...}`

## 4. Names that differ only in case

`Root.name` and `Root.Name` have the same generated folder on macOS and Windows, and one overwrites the other. The entities `Pet` and `PET` do the same. After this step, the second name is an error, also on Linux.

A component `User.Name` can then not stand next to a field `User.name`.

## 5. Generated imports have the extension of the source file

When `src/a.ts` and `src/a.tsx` both exist, the generated files import `src/a`, and TypeScript takes `a.ts`, also for a literal in `a.tsx`. After this step, they import `src/a.tsx`.

TypeScript accepts this for values only with a setting in the `tsconfig.json` of the project: `allowImportingTsExtensions`, or `rewriteRelativeImportExtensions` from TypeScript 5.7 when `tsc` writes the JavaScript. The quickstart says so.

## 6. `.mts`, `.mjs`, `.cts` and `.cjs` files are source files

A literal in such a file has no effect today, and no message says so. The generated imports need nothing more, because they have the extension.

## 7. The second definition of an entity is not checked

```iso
struct User { a: Number }
struct User { b: Missing }
```

Only the duplicate is reported today. After this step, `Missing` is reported too.
