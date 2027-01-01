# Generating the construction demo's files

This project makes the compiler generate every file under `demos/construction/src/__isograph/`, and makes the Babel plugin rewrite the demo's `iso` calls, so that the demo runs with no hand-written generated code.

The scope is one demo (`demos/construction`), the Babel plugin, and the entities that `entity` literals declare. The core has no network protocol and no query generation ("Where entities and selectables come from" in `docs-website/docs/design-docs/mental-model.md`). Arguments and variables, and entities and selectables that a compiler plugin provides, are later work and are listed at the end.

This document supersedes `refactors/pending/language/load-plan-generation.md`, which plans the same generation for an earlier runtime (`loadPlan.ts`, one node kind, item plans). The decisions U3, U4, L2, L10 and L11 of that document are carried over below under their new numbers.

The contract of a field, the plan format and the executor are in `../pico/plan-iso/i2/contracts.md` and `../pico/plan-iso/i2/construction-and-selection.md`.

## State

Every step is implemented. Steps 0 to 3 and 7 to 9 are on `i2`, and so are the parts of step 10 that were merged as prefactors (#1060 to #1065). Steps 4, 5 and 6 and the rest of step 10 are the stack of unmerged commits whose top is `792a5c647`. "Steps" names the commits of each step. No step has an open decision. What is left is in "Later, not planned here".

## The generated files

```
src/__isograph/iso.ts
src/__isograph/tsconfig.json
src/__isograph/<Entity>/<field>/param_type.ts     one per field
src/__isograph/<Entity>/<field>/output_type.ts    one per field
src/__isograph/<Entity>/<field>/execution_plan.ts one per entrypoint
src/__isograph/<Entity>/<field>/entrypoint.ts     one per entrypoint
```

`param_type.ts`, `output_type.ts` and `entrypoint.ts` are upstream's file names (`../isograph/crates/artifact_content/src/generate_artifacts.rs:47-72`). `execution_plan.ts` is new. The types the generated files are written with (`IdentityWithInputTo`, `Entity`, `MatchesWhitespaceAndString`, `CheckedConstructedField` and the rest) are in `libs/isograph-runtime/src/isoTypes.ts`, which is not generated. Upstream generates those types into `iso.ts` (`../isograph/crates/artifact_content/src/iso_overload_file.rs`). i2 keeps `iso.ts` to imports, overloads and the `iso` function, by the user's decision.

For the demo the compiler writes 24 files: `iso.ts`, `tsconfig.json`, `param_type.ts` and `output_type.ts` for each of the ten fields, and `Query/HomePage/execution_plan.ts` and `Query/HomePage/entrypoint.ts`. The generated files have these properties.

1. A generated file has no comment.
2. An overload's literal is `field <Entity>.<name>`, as upstream writes it (`iso_overload_file.rs:84-92`). The overloads are ordered by upstream's rule, which puts a field whose name is a prefix of another field's name after that field (`iso_overload_file.rs:446`, `sort_field_name`).
3. `iso.ts` has one overload per `entity` literal, which returns `Entity`, and one per `entrypoint` literal, which returns `typeof` the entrypoint module's default export, as upstream (`iso_overload_file.rs:22-52`).
4. The body of `iso` throws, as upstream.
5. The steps of a plan are in the order the derivation produces (decision 7). Under `user` that order is `email`, `name`, `bestFriendId`, `bestFriend`, `friends`.
6. The entrypoint's function takes the root record (decision 9).
7. The files are formatted by the compiler's formatter (`crates/typescript_artifacts/src/format_typescript.rs`).
8. The import statements of a module are in the order that `import_statements` in `crates/typescript_artifacts/src/imports.rs` sets: packages first, then relative modules, each in byte order of the specifier, and for one module `import type` before `import`. The names of one import are in byte order of their local names.
9. An import of types only is `import type { A, B }`.

## Decisions

Each decision states upstream's behaviour and the held option. The user decided 1, 2 and 3 in chat on 2026-12-09, and the later changes to 2, 8, 10, 11 and 14 in chat on 2026-12-10 and 2026-12-12. The others are held by this document.

1. One demo. `demos/construction` is the only demo. Step 7 deleted `demos/pet-demo`.
2. Babel first. The demo runs on the Babel plugin. The SWC plugin accepts a called entity literal and rejects the bare one since #1059 (`89d4dc3ee`), and the demo does not use it.
3. The layout above, with `iso.ts` minimal and the execution plan importing each field as `<Entity>__<field>__resolver`.
4. The name of an export. Upstream imports a field by the name of its exported const, which extraction records (`../isograph/crates/artifact_content/src/eager_reader_artifact.rs:520-570`). Held: the same, for fields and for entities. The compiler reads `const_export_name`, so the demo's `StringEntity` keeps its name. An `entity` literal without `export const <name> =` is a `MissingEntityExport` error, as a `field` literal without one is a `MissingExport` error.
5. What `to` states. Upstream's pointer target is a type annotation with list and null wrappers. Held: generation reads only the first entity that the type after `to` names (`SelectableKind::To(Result<EntityName, UnparsedTargetTypeError>)`, `crates/isograph_compiler/src/schema.rs`). A type after `to` that did not parse is the `Err`. List and null wrappers have no effect on any generated file, because the field's three functions decide the structure. `friends to User` leads to a list in the demo.
6. A selection without braces of a field declared with `to`. Upstream requires braces on an object selection. Held: valid (U4). It selects what the field's `noSelectionSet` returns. Empty braces are valid too (U3) and produce an empty selection set.
7. The derivation of a plan. Upstream has no plan. Held: the plan of a record is a function of the record's entity and of the selection sets read on the record. One walk visits the selections in written order. The first selection of a field adds the field after the fields that the field's own braces select, and each later selection of the field is added to how the field is selected. Every field is a step (L2). Positions are numbered in step order. A step for a field without `to` fills one position. A step for a field with `to` fills one position when some selection of it has no braces, then one per distinct braces, in the order in which the walk first meets each braces. Two braces are the same when they are equal as written, without spans (`ReaderSelectionSet`). A field whose own braces reach the field itself is an error, and the error names the first field in step order that selects itself (L11). [04-execution-plan-model.md](04-execution-plan-model.md) has the planner.
8. Arguments and variables. Upstream composes arguments per selection. Held: out of scope, and a follow-up by the user's decision of 2026-12-12. The plan of an entrypoint that reaches a `field` literal with variable definitions, or a selection that passes arguments, is an error. A field that no entrypoint reaches does not stop generation. Every step is generated with `args: []`.
9. The root record. Upstream's entrypoint has no record. Held: the generated entrypoint is `(record: typeof <Entity>__entity) => executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<T>`, and the application passes the root record. `T` is what a selection of the entrypoint's field without braces reads. The demo's call is `loadHomePage(null)`, because the demo's `Query` is backed by `null`.
10. An entrypoint on any defined entity is valid (L10) and generates an execution plan. An entrypoint is a selection of its field without braces, so the last step of the plan of an entrypoint on a field declared with `to` is `ToStep::WithoutSelectionSet` (step 9).
11. Directives. Upstream keeps a directive list on the AST and deserializes it with serde into a directive-set type (`../isograph/crates/isograph_lang_types/src/isograph_directives.rs:19`). Held, by the user's decisions of 2026-12-10: the same. The parser accepts any directive list on an `entity`, a `field`, an `entrypoint` and a selection. The compiler deserializes a list into the set its position accepts, on demand: `SelectableDeclarationDirectiveSet` (`@disposable` or none) for a `field`, and `EmptyDirectiveSet` for an `entity`, an `entrypoint` and a selection (step 8). A directive is a struct with `deny_unknown_fields`, so `@disposable` is an empty object, and an argument added later is a field. Validation reports a list that does not deserialize. Hover, tokens and formatting do not depend on it.
12. A called entity literal. Upstream's Babel plugin has no entity support. Held: `iso(\`entity X\`)<T>()`, a call of the literal with no argument, is the one valid form, and the plugin replaces the outer call with `void 0`. An entity literal that is not called, or is called with an argument, is an error.
13. Generated files are committed. Nothing in CI checks that they are current.
14. Errors of generation. Upstream reports every error as a diagnostic. Held: every error of an artifact memo is a `Diagnostic` without a location ([10-artifact-memos.md](10-artifact-memos.md)). The compiler writes artifacts only when `project_errors` is empty and every artifact memo returns `Ok`. Otherwise it logs one error and writes and deletes nothing in the artifact folder. No artifact error is a diagnostic in the editor, which is the minimal validation the user asked for.
15. Tests. Step 0 adds the executor's tests, which the user asked for on 2026-12-09. Each compiler step changes the existing tests whose assertions it invalidates and adds the tests its document lists, by the Tests section of `AGENTS.md`. No test compares against a checked-in output file.

## Steps

Each step has its own document. Steps 0, 1, 1a and 3 do not depend on each other. Step 2 needs step 1a. Step 4 needs steps 2 and 3. Step 5 needs step 4. Step 6 needs steps 1 to 5. Steps 7, 8 and 9 were merged before steps 4 and 5, and steps 4 and 5 are written on top of them. Step 10 is folded into steps 4 and 5.

In a fresh worktree, `pnpm install` and `pnpm compile-libs` come before any JavaScript check: the runtime's tests and typecheck resolve `@isograph/disposable-types` through its built `dist`.

0. [00-executor-tests.md](00-executor-tests.md): unit tests of the executor in `libs/isograph-runtime`. On `i2`: #1035 (`5bcb9e3ea`).
1. [01-babel-called-entity.md](01-babel-called-entity.md): the Babel plugin accepts a called entity literal and rejects the bare one. On `i2`: #1036 (`c6fe0c0f7`).
1a. [01a-directive-sets.md](01a-directive-sets.md): the parser accepts any directive list, and validation deserializes each list into a directive set with serde. On `i2`: #1044 (`bfd40b946`).
2. [02-disposable-directive.md](02-disposable-directive.md): `@disposable` is a directive set of a `field` declaration. On `i2`: #1037 (`2c67b8b5d`).
3. [03-source-entity-validation.md](03-source-entity-validation.md): an `entity` literal needs an export, and the validation rules that forbid a construct are removed. On `i2`: #1038 (`cab249816`).
4. [04-execution-plan-model.md](04-execution-plan-model.md): the compiler derives the execution plan of each entrypoint in `crates/isograph_compiler`, one memo per record, and `crates/typescript_artifacts` prints it as `execution_plan.ts`. In the stack: `4e5be7b24` (`declared_field`), `1fffc6697` (the planner), `d7a3405e3` (`FunctionParam` is named `TypedName`), `4a51e24b1` (`execution_plan.ts`, and the import accumulator in `imports.rs`).
5. [05-typescript-artifacts.md](05-typescript-artifacts.md): `crates/typescript_artifacts` prints `iso.ts`, `param_type.ts`, `output_type.ts` and `entrypoint.ts`, one memo per file. In the stack: `96abf9fb8` (the lists of declared fields and entities, and `entity_literal_context`), `91129c384` (`output_type.ts`), `e0de7fd78` (`param_type.ts`), `1cef65c87` (`entrypoint.ts`), `b83d4c74d` (`iso.ts`).
6. [06-construction-demo.md](06-construction-demo.md): the demo gets an `isograph.config.json` and the Babel plugin, its last hand-written `__isograph` files are replaced by generated ones, and `App.tsx` uses the entrypoint literal. In the stack: `792a5c647`.
7. [07-retire-pet-demo.md](../../past/execution-plan-generation/07-retire-pet-demo.md): the scripts, CI steps and editor settings point at `demos/construction`, and `demos/pet-demo` is deleted. On `i2`: `bc8e15c9e`.
8. [08-no-selection-directives.md](../../past/execution-plan-generation/08-no-selection-directives.md): an `entity` literal gets a directive list, and an entity and a selection accept no directive; `@loadable` and its validation are deleted until the feature exists. On `i2`: #1046 (`a8d152026`).
9. [09-definitions-without-origin.md](../../past/execution-plan-generation/09-definitions-without-origin.md): the core does not know where a definition comes from. Validation loses the rules that forbid a construct, query generation and the network protocol are deleted, and `Entity` and `Selectable` record no origin. On `i2`: `cab249816`, `b7fbcac69`, `bc43bcfb3`, `1dc8af007`, #1064 (`1fb20fa50`) and #1067 (`38e3a3ff7`). Its parts in the planner and the artifacts are in steps 4 and 5.
10. [10-artifact-memos.md](10-artifact-memos.md): every artifact is a memo, a record's plan is a memo, a selection is resolved where it is read, and every error is a `Diagnostic`. On `i2`: #1060 (`ecc103b1c`), #1061 (`645ebb580`), #1062 (`d3f250ee2`), #1063 (`9f5d8b7ac`), #1064 (`1fb20fa50`), #1065 (`49dd63315`). The rest is in the commits of steps 4 and 5.

## Later, not planned here

- Arguments and variables: `args` in a step, a `parameters_type.ts` per field (upstream's name), and the entrypoint's variables. The user made this a follow-up on 2026-12-12. No document exists.
- Entities and selectables that a compiler plugin provides, in an execution plan ("Not designed yet" in the mental model).
- Diagnostics in the editor for the errors of generation (decision 14).
- A CI check that the committed generated files are current.
