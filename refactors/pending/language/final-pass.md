# The compiler finds every mistake before it writes files

The compiler writes files when it finds no error. Each example below is a mistake that it accepts: it reports "0 errors" on i2 at 1fa85c170. The author then gets a confusing error from TypeScript or the bundler, or wrong behavior at run time.

Each step is one PR. The check of each step is part of `compiler_errors_in_file`, so `isograph compile` and the editor both show the error.

## 1. A syntax error can hide literals

```ts
export const c = iso(`field Root.c`)(() => null;
```

The parser for TypeScript cannot read this file, so the compiler finds no literal in it. The generated files of its literals are deleted. After this step, the syntax error is an error of the compile, and no generated file changes. This applies only to files that use `iso`.

The editor then shows the syntax error twice, once from TypeScript and once from Isograph.

## 2. The SWC and Babel plugins reject what the compiler accepts

- ``export const User = iso(`entity User`);``, without a call after it
- ``export const U = iso(`struct U { a: Number }`);``, because a `struct` or an `enum` is not assigned to a variable
- ``iso(`field Root.n`)()`` and ``iso(`field Root.n`)(f, g)``, because a field is called with one function
- `iso('field Root.n')`, `` iso(`field Root.${x}`) `` and `iso()`, because the argument is a template string without `${...}`

## 3. Names that differ only in case

`Root.name` and `Root.Name` have the same generated folder on macOS and Windows, and one overwrites the other. The entities `Pet` and `PET` do the same. After this step, the second name is an error, also on Linux.

A component `User.Name` can then not stand next to a field `User.name`.

## 4. An import cannot reach the source file

When `src/a.ts` and `src/a.tsx` both exist, the generated files import `src/a`, and TypeScript takes `a.ts`. After this step, a literal in `a.tsx` is an error.

## 5. `.mts`, `.mjs`, `.cts` and `.cjs` files are skipped

A literal in such a file has no effect, and no message says so. After this step, they are source files. webpack needs the setting `resolve.extensionAlias` to use the generated imports of `.mts` files. `tsc`, esbuild and Vite need nothing.

## 6. The second definition of an entity is not checked

```iso
struct User { a: Number }
struct User { b: Missing }
```

Only the duplicate is reported today. After this step, `Missing` is reported too.
