# The compiler finds every mistake before it writes files

The compiler writes files when `project_errors` finds no error. It misses some mistakes today. The compile then succeeds, and the author gets a confusing error from TypeScript or the bundler, or at run time. In the worst case the compiler deletes generated files that are still needed.

This doc closes the gaps. [checked-declarations.md](checked-declarations.md) lands first, and step 6 also needs [config-source.md](../config-source.md).

## Steps

Each step is one PR and closes one gap. Steps 2 and 4 matter most.

### 1. Every declaration of an entity is checked

When an entity is defined twice, only that is reported today. The other mistakes in both definitions are reported too.

### 2. A field that selects itself is an error

```text
field User.A { A }
```

Today this is an error only when a `loadable` reaches `User.A`. No `loadable` can ever use such a field, so the declaration is an error by itself: "`User.A` selects itself on the same record: `User.A` selects `User.A`."

### 3. The compiler reports what the SWC and Babel plugins reject

Each of these compiles today and then fails in the plugins:

- ``iso(`entity User`)`` without a call after it
- a `struct` or an `enum` that is assigned to a variable
- a field that is called with no function, or with more than one argument
- `iso` with a plain string, with `${...}`, or without an argument

### 4. A syntax error that hides literals is an error

```ts
export const c = iso(`field Root.c`)(() => null;
```

The parser for TypeScript cannot read this file, so the compiler can miss literals in it. Today the compile succeeds, and the generated files of a missed `loadable` are deleted. After this step the compile fails with the syntax error, and no generated file changes. This applies only to files that use `iso` and that the parser cannot read at all.

### 5. Names that differ only in case are an error

`Root.name` and `Root.Name` have the same generated folder on macOS and Windows, so one overwrites the other today. The same check covers the names of entities, such as `Pet` and `PET`.

### 6. An output directory outside of the project is an error

With `"output_directory": "../generated"`, nothing is written today, and only the log has the reason. This becomes an error. `.` and `src/../gen`, which are inside the project and are broken today, work.

### 7. A source file that an import cannot reach is an error

When `src/a.ts` and `src/a.tsx` both exist, the generated files import `src/a`, and TypeScript always takes `a.ts`. A literal in `a.tsx` gets an error.

### 8. `.mts`, `.mjs`, `.cts` and `.cjs` files are source files

They are skipped today without a message.

## Decisions

- A syntax error in a file that uses `iso` stops the compile (step 4). The cost is that the editor shows it twice, once from TypeScript and once from Isograph.
- A component `User.Name` cannot stand next to a field `User.name` (step 5), also on Linux, where it works today.
- webpack needs one setting, `resolve.extensionAlias`, to use `.mts` files (step 8). `tsc`, esbuild and Vite need nothing.
