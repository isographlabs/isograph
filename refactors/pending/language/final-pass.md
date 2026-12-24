# The compiler finds every mistake before it writes files

The compiler writes files when `project_errors` finds no error. It misses some mistakes today. The compile then succeeds, and the author gets a confusing error from TypeScript or the bundler, or at run time. In the worst case the compiler deletes generated files that are still needed.

This doc closes the gaps. [checked-declarations.md](checked-declarations.md) lands first, and step 5 also needs [config-source.md](../config-source.md).

Every check that this doc adds is part of `compiler_errors_in_file`, which the compile and the language server both read. Step 5 is the exception, because its error is in the config and not in a source file. The language server therefore shows the same errors as a compile, but only for files that are open in the editor. It shows nothing for the other files today. A compile reports the errors of every source file.

## Steps

Each step is one PR and closes one gap. Step 3 matters most.

### 1. Every declaration of an entity is checked

When an entity is defined twice, only that is reported today. The other mistakes in both definitions are reported too.

### 2. The compiler reports what the SWC and Babel plugins reject

Each of these compiles today and then fails in the plugins:

- ``iso(`entity User`)`` without a call after it
- a `struct` or an `enum` that is assigned to a variable
- a field that is called with no function, or with more than one argument
- `iso` with a plain string, with `${...}`, or without an argument

### 3. A syntax error that hides literals is an error

```ts
export const c = iso(`field Root.c`)(() => null;
```

The parser for TypeScript cannot read this file, so the compiler can miss literals in it. Today the compile succeeds, and the generated files of a missed `loadable` are deleted. After this step the compile fails with the syntax error, and no generated file changes. This applies only to files that use `iso` and that the parser cannot read at all.

### 4. Names that differ only in case are an error

`Root.name` and `Root.Name` have the same generated folder on macOS and Windows, so one overwrites the other today. The same check covers the names of entities, such as `Pet` and `PET`.

### 5. An output directory outside of the project is an error

With `"output_directory": "../generated"`, nothing is written today, and only the log has the reason. This becomes an error. `.` and `src/../gen`, which are inside the project and are broken today, work.

### 6. A source file that an import cannot reach is an error

When `src/a.ts` and `src/a.tsx` both exist, the generated files import `src/a`, and TypeScript always takes `a.ts`. A literal in `a.tsx` gets an error.

### 7. `.mts`, `.mjs`, `.cts` and `.cjs` files are source files

They are skipped today without a message.

## Decisions

- A syntax error in a file that uses `iso` stops the compile (step 3). The cost is that the editor shows it twice, once from TypeScript and once from Isograph.
- A component `User.Name` cannot stand next to a field `User.name` (step 4), also on Linux, where it works today.
- webpack needs one setting, `resolve.extensionAlias`, to use `.mts` files (step 7). `tsc`, esbuild and Vite need nothing.
