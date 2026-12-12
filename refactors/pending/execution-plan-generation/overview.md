# Generating the construction demo's files

This project makes the compiler generate every file under `demos/construction/src/__isograph/`, and makes the Babel plugin rewrite the demo's `iso` calls, so that the demo runs with no hand-written generated code. The files exist today, written by hand, at i2 `343106432`. They are the specification of the output.

The scope is one demo (`demos/construction`), the Babel plugin, and source entities (`entity X` declared in an iso literal). The SWC plugin, arguments and variables, and entities that come from a GraphQL schema are later work and are listed at the end.

This document supersedes `refactors/pending/language/load-plan-generation.md`, which plans the same generation for an earlier runtime (`loadPlan.ts`, one node kind, item plans). The decisions U3, U4, L2, L10 and L11 of that document are carried over below under their new numbers.

The contract of a field, the plan format and the executor are in `../pico/plan-iso/i2/contracts.md` and `../pico/plan-iso/i2/construction-and-selection.md`.

## What exists today

- The parser accepts `entity Name`, `field Type.name`, `to Target`, variable definitions, arguments and `entrypoint Type.name` (`crates/isograph_parser/src/parse_iso_literal.rs:203-295`). It parses `@disposable` on a `field` and reports `AstError::UnexpectedDirective` on it, because `DeclarationDirectiveName` has no variant (`crates/isograph_parser/src/directives.rs:40`).
- The language server already handles `entity`: keyword highlighting, hover, go-to-definition, references and completion all go through `resolve_offset` and `entity_named` (`crates/isograph_lsp/src/entity_or_selectable.rs:48`). No step of this project changes the language server.
- Extraction finds each literal with one regex and records the name of the exported const (`TypeScriptLiteralContext::const_export_name`, `crates/isograph_extract_typescript/src/lib.rs:20-36`). It reports `MissingExport` for a `field` literal and nothing for an `entity` literal.
- Validation rejects three things the demo needs: an entrypoint on a source entity (`EntrypointNotFetchable`, `crates/isograph_compiler/src/entrypoint.rs:48-50`), a selection without braces of a field declared with `to` a source entity (`MissingSelectionSet`, `crates/isograph_compiler/src/validation.rs:586-589`), and `@disposable`.
- The compiler writes two files, `iso.ts` with one untyped signature and `tsconfig.json`, through `HostLanguage::generate_artifacts()`, which takes no input (`crates/isograph_compiler/src/host_language.rs:83`, `crates/typescript_artifacts/src/lib.rs:18-27`). It writes nothing while any file has an error (`crates/isograph_cli/src/compile.rs:56-75`).
- The Babel plugin replaces a `field` literal with its function, an `entrypoint` literal with an import of `__isograph/<Type>/<field>/entrypoint.ts`, and a bare `entity` literal with `void 0`. It throws on a called entity literal, which is the form the demo uses (`libs/isograph-babel-plugin/compileTag.js:21-29`).
- The demo has no `isograph.config.json` and no Babel plugin. Its `iso` runs at runtime and returns the function it is given.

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

What the compiler generates differs from the hand-written files at `343106432` in these ways, and in no other:

1. A generated file has no comment.
2. An overload's literal is `field <Entity>.<name>`, as upstream writes it (`iso_overload_file.rs:84-92`), where the hand-written file has the whole declaration (`field Query.user to User @disposable`). The overloads are ordered by upstream's rule, which puts a field whose name is a prefix of another field's name after that field (`iso_overload_file.rs:446`, `sort_field_name`).
3. `iso.ts` has one overload per `entrypoint` literal, which returns `typeof` the entrypoint module's default export, as upstream (`iso_overload_file.rs:22-52`).
4. The body of `iso` throws, as upstream and as the compiler's `iso.ts` does today (`crates/typescript_artifacts/src/iso.rs:18-40`). The hand-written body returns its argument, because the demo has no Babel plugin yet.
5. The steps of a plan are in the order the derivation produces (decision 7). Under `user` that order is `email`, `name`, `bestFriendId`, `bestFriend`, `friends`, where the hand-written plan has `name` first.
6. The entrypoint's function takes the root record (decision 9).
7. The files are formatted by the compiler's formatter (`crates/typescript_artifacts/src/format.rs`).
8. Imports and import specifiers are sorted by byte order, and `__isograph/tsconfig.json` is written, as it is for every project today.
9. An import of types only is `import type { A, B }`. The hand-written `execution_plan.ts` has `import { type A, type B }`.

## Decisions

Each decision states upstream's behaviour and the held option. The user decided 1, 2 and 3 in chat on 2026-12-09. The others are held by this document. The user asked on 2026-12-09 for the implementation to proceed without waiting and reviews the decisions with the finished stack.

1. One demo. `demos/construction` is the only demo. `demos/pet-demo` is deleted by step 7.
2. Babel first. The SWC plugin is unchanged by this project and keeps rejecting a called entity literal.
3. The layout above, with `iso.ts` minimal and the execution plan importing each field as `<Entity>__<field>__resolver`.
4. The name of an export. Upstream imports a field by the name of its exported const, which extraction records (`../isograph/crates/artifact_content/src/eager_reader_artifact.rs:520-570`). Held: the same, for fields and for entities. The compiler reads `const_export_name`, so the demo's `StringEntity` keeps its name. An `entity` literal without `export const <name> =` becomes a `MissingExport` error, as a `field` literal is today. This replaces the option stated in chat (a const must have the entity's name), because extraction already records the name.
5. What `to` states. Upstream's pointer target is a type annotation with list and null wrappers. Held: generation reads only the entity name inside the annotation (`ClientPointerTarget::Parsed(Wrapper<EntityName>)`, `crates/isograph_compiler/src/schema.rs`). List and null wrappers have no effect on any generated file, because the field's three functions decide the structure. `friends to User` leads to a list in the demo.
6. A selection without braces of a field declared with `to`. Upstream requires braces on an object selection. Held: valid (U4). It selects what the field's `noSelectionSet` returns. Empty braces are valid too (U3) and produce an empty selection set.
7. The derivation of a plan. Upstream has no plan. Held: for one entrypoint, the compiler walks the entrypoint field's own braces in written order. For each selection it first adds the steps of the selected field's own braces, then the selected field's step, to the array for the record the selection is on, unless that array already has a step for the field. A selection with braces under it registers those braces with the selected field's step and walks them into the step's `nested.steps`. Every field is a step (L2). After the walk, positions are assigned in each array, in step order: a step for a field without `to` takes one position, and a step for a field with `to` takes one position when some selection of it has no braces, then one per distinct braces. Two braces are the same when they have the same selections, aliases and nested braces in the same order. A field that is reached again while its own braces are being walked is an error (L11).
8. Arguments and variables. Upstream composes arguments per selection. Held: out of scope. A `field` literal with variable definitions, or a selection with arguments, makes the project unsupported (decision 14), and every step is generated with `args: []`. The demo has neither.
9. The root record. Upstream's entrypoint has no record. The hand-written entrypoint passes `null`, which is correct only because the demo's `Query` is backed by `null`. Held: the generated entrypoint is `(record: typeof <Entity>__entity) => executeEntrypoint(executionPlan(), {}, record) as ItemCleanupPair<<Entity>__<field>__output_type>`, and the application passes the root record. The demo's call becomes `iso(\`entrypoint Query.HomePage\`)(null)`.
10. An entrypoint on a source entity is valid (L10) and generates an execution plan and no query. An entrypoint on an entity from a GraphQL schema keeps today's behaviour and generates nothing.
11. Directives. Upstream keeps a directive list on the AST and deserializes it with serde into a directive-set type (`../isograph/crates/isograph_lang_types/src/isograph_directives.rs:19`). Held, by the user's decisions of 2026-12-10: the same. The parser accepts any directive list. The compiler deserializes a list into the set its position accepts, on demand: `SelectionDirectiveSet` (`@loadable` or none), `SelectableDeclarationDirectiveSet` (`@disposable` or none), `EmptyDirectiveSet` for an `entrypoint`. A directive is a struct with `deny_unknown_fields`, so `@disposable` is an empty object, and an argument added later is a field. Validation reports a list that does not deserialize. Hover, tokens and formatting do not depend on it.
12. A called entity literal. Upstream's Babel plugin has no entity support. Held: `iso(\`entity X\`)<T>()`, a call of the literal with no argument, is the one valid form, and the plugin replaces the outer call with `void 0`. An entity literal that is not called, or is called with an argument, is an error. The bare form that the plugin accepts today is removed, because its type is a function that nothing calls.
13. Generated files are committed, as `demos/pet-demo/src/__isograph/` is today. Nothing in CI checks that they are current.
14. An unsupported project. Upstream reports every unsupported construct as a diagnostic. Held: the compiler writes artifacts only for a project in which every `field` and `entrypoint` literal can be put in an execution plan. A selection of a GraphQL field, an entrypoint on a GraphQL type, variables, arguments and `@loadable` make a project unsupported. The compiler then logs the first such construct and writes nothing. It reports no diagnostic for it, which is the minimal validation the user asked for. A consequence: a GraphQL project, which gets `iso.ts` with one untyped signature today, gets no artifact after step 5.
15. Tests. Step 0 adds the executor's tests, which the user asked for on 2026-12-09. Each compiler step changes the existing tests whose assertions it invalidates and adds the tests its document lists, by the Tests section of `AGENTS.md`. No test compares against a checked-in output file.

## Steps

Each step has its own document and leaves the repository passing its checks. The implementation is a stack of pull requests, one per step in this order, each of one commit and each based on the branch of the step before it. Steps 0, 1, 1a and 3 do not depend on each other. Step 2 needs step 1a. Step 4 needs steps 2 and 3. Step 5 needs step 4. Step 6 needs steps 1 to 5. Step 7 needs step 6.

In a fresh worktree, `pnpm install` and `pnpm compile-libs` come before any JavaScript check: the runtime's tests and typecheck resolve `@isograph/disposable-types` through its built `dist`.

0. [00-executor-tests.md](00-executor-tests.md): unit tests of the executor in `libs/isograph-runtime`.
1. [01-babel-called-entity.md](01-babel-called-entity.md): the Babel plugin accepts a called entity literal and rejects the bare one.
1a. [01a-directive-sets.md](01a-directive-sets.md): the parser accepts any directive list, and validation deserializes each list into a directive set with serde. Added on 2026-12-10, after steps 0 and 1 were merged.
2. [02-disposable-directive.md](02-disposable-directive.md): `@disposable` is a directive set of a `field` declaration.
3. [03-source-entity-validation.md](03-source-entity-validation.md): an entrypoint on a source entity and a selection without braces of a field with `to` are valid, an entrypoint on a field with `to` is an error, and an `entity` literal needs an export.
4. [04-execution-plan-model.md](04-execution-plan-model.md): the compiler derives the execution plan of each entrypoint in `crates/isograph_compiler`, one memo per record, and `crates/typescript_artifacts` prints it as `execution_plan.ts`.
5. [05-typescript-artifacts.md](05-typescript-artifacts.md): `crates/typescript_artifacts` prints `iso.ts`, `param_type.ts`, `output_type.ts` and `entrypoint.ts`, one memo per file, and the construction demo runs on the generated files.
6. [06-construction-demo.md](06-construction-demo.md): the demo gets an `isograph.config.json` and the Babel plugin, its hand-written `__isograph` files are replaced by generated ones, and `App.tsx` uses the entrypoint literal.
7. [07-retire-pet-demo.md](07-retire-pet-demo.md): the pet demo's files that tests include move into the crate that includes them, the scripts, CI steps and editor settings point at `demos/construction`, and `demos/pet-demo` is deleted.
8. [08-no-selection-directives.md](08-no-selection-directives.md): an `entity` literal gets a directive list, and an entity and a selection accept no directive; `@loadable` and its validation are deleted until the feature exists.
9. [09-definitions-without-origin.md](09-definitions-without-origin.md): the core does not know where a definition comes from. Validation loses the rules that forbid a construct, query generation and the protocol's fetch functions are deleted, `Entity` and `Selectable` record no origin, and steps 3, 4 and 5 are rewritten accordingly. Where this document and steps 3, 4 or 5 disagree, this document holds.

## Later, not planned here

- The SWC plugin: the called entity literal, and its own tests.
- Arguments and variables: `args` in a step, a `parameters_type.ts` per field (upstream's name), and the entrypoint's variables.
- Entities and fields from a GraphQL schema in an execution plan.
- Comments in a generated plan that name the value positions.
- Diagnostics in the editor for what makes a project unsupported (decision 14), and artifacts for a project that selects GraphQL fields.
- A CI check that the committed generated files are current.
