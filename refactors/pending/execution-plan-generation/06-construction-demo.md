# Step 6: the construction demo runs on generated files

Overview: [overview.md](overview.md).

After this step `demos/construction/src/__isograph/` is written by the compiler, the demo's `iso` calls are rewritten by the Babel plugin, and `App.tsx` gets the entrypoint from the literal. Nothing under `demos/construction/src/__isograph/` is written by hand.

This step needs steps 1 to 5.

## What the developer does

```sh
cargo build -p ts_graphql_react_isograph_cli
target/debug/isograph start --config demos/construction/isograph.config.json
pnpm --filter construction-demo dev
```

The daemon writes `demos/construction/src/__isograph/` after its first compile and after each change to a source file. The generated files are committed (overview, decision 13).

## `demos/construction/isograph.config.json`, new

```json
{
  "source_files": ["src/**/*.ts", "src/**/*.tsx"],
  "output_directory": "src"
}
```

There is no `schema` key. The artifact folder is `src/__isograph`, which the compiler does not read as source (`crates/isograph_cli/src/watch.rs:224`).

## The Babel plugin

```json
// from demos/construction/package.json, devDependencies, added
    "@isograph/babel-plugin": "workspace:*",
```

```ts
// from demos/construction/vite.config.ts, before
export default defineConfig({
  plugins: [react()],
});
```

```ts
// from demos/construction/vite.config.ts, after
export default defineConfig({
  plugins: [react({ babel: { plugins: ['@isograph/babel-plugin'] } })],
});
```

The plugin finds `isograph.config.json` from the working directory, which is `demos/construction` for `pnpm --filter construction-demo dev` and `build`. `pnpm install` at the repository root updates `pnpm-lock.yaml`, which is committed.

## `demos/construction/src/App.tsx`

```tsx
// from demos/construction/src/App.tsx, before
import { Suspense, useEffect, useState, useSyncExternalStore } from 'react';
// const loadHomePage = iso(`entrypoint Query.HomePage`);
// The Babel plugin would replace the literal with this import.
import loadHomePage from './__isograph/Query/HomePage/entrypoint';
import type { Component } from './component';
import { logEntries, subscribeToLog } from './log';
```

```tsx
// from demos/construction/src/App.tsx, after
import { Suspense, useEffect, useState, useSyncExternalStore } from 'react';
import { iso } from './__isograph/iso';
import type { Component } from './component';
import { logEntries, subscribeToLog } from './log';

// The Babel plugin replaces this call with an import of `__isograph/Query/HomePage/entrypoint.ts`.
const loadHomePage = iso(`entrypoint Query.HomePage`);
```

```tsx
// from demos/construction/src/App.tsx, before
    const [value, cleanup] = loadHomePage();
```

```tsx
// from demos/construction/src/App.tsx, after
    // The entrypoint takes the Query record, which is backed by null.
    const [value, cleanup] = loadHomePage(null);
```

## `demos/construction/src/HomePage.tsx`

The compiler finds a literal with a regular expression that matches `iso` followed by a backtick (`crates/isograph_extract_typescript/src/lib.rs:52`). The file's first comment has the text `` `iso` call ``, which the expression reads as a tagged template literal, and it says that there is no compiler. Its first paragraph is replaced. The second paragraph, which starts "A field receives", is unchanged.

```tsx
// from demos/construction/src/HomePage.tsx, before
// Query.HomePage and every entity and field its selection reaches. Each field is written as its author writes it, in
// an `iso` call that gives the field's function its types. `__isograph/iso.ts` stands in for the generated file. There
// is no compiler, no Babel plugin and no schema: every entity and every field, scalars included, is declared here.
```

```tsx
// from demos/construction/src/HomePage.tsx, after
// Query.HomePage and every entity and field its selection reaches. Each field is written as its author writes it, in a
// call of the iso function. The compiler generates `__isograph/` from these literals, and the overload of the iso
// function it generates for a literal gives the field's function its types. The Babel plugin replaces each call with
// the function it is given. There is no schema: every entity and every field, scalars included, is declared here.
```

No other line of `HomePage.tsx` changes. No comment in `demos/construction/src/` outside `__isograph/` has `iso` directly followed by a backtick or by `(` and a backtick after this step. `grep -n 'iso(\?\s*`' demos/construction/src/*.ts demos/construction/src/*.tsx` lists only the calls.

## The generated files

Run the daemon as in "What the developer does". It reads the folder, writes each file whose text differs, and deletes nothing, because the hand-written folder has exactly the generated paths plus none. Then stop it with `target/debug/isograph stop --config demos/construction/isograph.config.json`.

The result is 24 files: `iso.ts`, `tsconfig.json`, `param_type.ts` and `output_type.ts` for each of the ten fields, and `Query/HomePage/execution_plan.ts` and `Query/HomePage/entrypoint.ts`. `tsconfig.json` is new.

`git diff demos/construction/src/__isograph` shows, against the hand-written files, the differences the overview lists under "The generated files" and no other. A difference that is not in that list goes to the main chat before the files are committed.

If the daemon writes nothing, the project has a compile error or is not supported. The test below prints which.

## A test of the demo's sources

```rust
// hypothetical crates/isograph_cli/src/compile.rs, mod generation_tests
#[test]
fn the_construction_demo_has_no_errors_and_generates_its_artifacts() {
    let mut state = state();
    present(
        &mut state,
        "/tmp/proj/src/HomePage.tsx",
        include_str!("../../../demos/construction/src/HomePage.tsx"),
    );
    present(
        &mut state,
        "/tmp/proj/src/App.tsx",
        include_str!("../../../demos/construction/src/App.tsx"),
    );
    assert_eq!(errors(state.reference()), vec![]);
    let changes = changes(&mut state);
    assert_eq!(written_paths(changes.reference()).len(), 24);
}
```

`state`, `present`, `errors`, `changes` and `written_paths` are the module's helpers. Where one is in the sibling module `tests`, the test goes where both are reachable. It takes the place of `the_pet_demo_has_no_compiler_errors` as the check that a real demo compiles, and it is how the implementer reads the demo's compile errors, which the daemon only counts.

## Checks

```sh
cargo test --workspace
pnpm install
pnpm compile-libs
pnpm --filter construction-demo typecheck
pnpm --filter construction-demo build
pnpm --filter @isograph/babel-plugin test
pnpm lint
```

Then the demo in a browser, with `pnpm --filter construction-demo dev`. The page reads:

```
Header: SAM (sam@example.com)
User: Sam
Best friend: Mia
Friends: Mia, Leo, Zoe
```

The log under it has `constructing email` before the first `constructing name`, one `creating Header` and one `creating HomePage`. `demos/construction/dist/assets/*.js` after the build has no `iso(` call and no `Unexpected invocation at runtime`.

If the typecheck fails in a generated file, the step stops and goes to the main chat with the error. The fix is in step 5's printer, not in the generated file.

As a PR this step is one commit: `Run the construction demo on generated files`.
