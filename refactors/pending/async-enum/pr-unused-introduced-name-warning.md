# The compiler has warnings, and a name that a type in front of a selection set introduces and that no entry uses is the first one

not behavior-preserving

A literal with such a name compiles as before and gets one more diagnostic. `isograph compile` and `isograph errors` print the same text as today for a project without a warning. No generated file, no plan and no run-time behavior changes. Nothing in this file is built, and nothing has run.

The files that this one links to still write `BlockEnum`, `EnclosingEnum` and `enclosing_enums`. Their build renames them, and this file uses the new names: `TypeInFront`, `TypeInFrontForm`, `types_in_front`, `EnclosingType` with `type_name`, `enclosing_types` and `TypeOfBlock`. It assumes that `TypeInFrontPath`, `TypeInFrontParent` and `IsographResolutionNode::TypeInFront` are renamed with them.

## What

### The warning

A type that introduces a name gets a warning at the name if no entry refers to the name.

```tsx
// src/PetDetails.tsx. Pet.name: Async<Result<String>>. Pet.age: Async<Result<Number>>.
import { iso } from './__isograph/iso';
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
    *await name
    age
  }
`)(({ data }) => …);
```

```text
src/PetDetails.tsx:4:48: warning: The name `*catch` is not used.
import { iso } from './__isograph/iso';
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
                                               ^^^^^^
    *await name
    age

0 errors, 1 warning
```

- The message is ``The name `*catch` is not used.``. Its location is the name in the parentheses with its star.
- An entry refers to a name by the rule of [pr-entry-validation.md](./pr-entry-validation.md). Of the types around the selection, it refers to the first one that introduces the name and that no nested `fn` separates from the selection. A name that only an entry inside a nested `fn` writes is therefore not used, and that entry has the error of rule 2 of that file.
- The quick fix has the title ``Remove `Result(*catch)` ``. It replaces the text from the start of the type to the start of the next type or of the selection set with nothing, which leaves `=> Async(*await) {`. The quick fix changes the type of the block, because a type in front of a selection set puts a layer around the object also when it removes nothing ([enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#quick-fixes)).
- The check reads only the parse of the literal. It asks no memo for a type, so a literal with a validation error gets its warnings too, and every type in front is treated alike, also one that [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) rejects.
- The check reports nothing for a type whose selection set is missing or contains an error of the parser, because an entry can be in the text that did not parse ([pico.md](../../../docs-website/docs/design-docs/pico.md#errors)).
- The check reports nothing for a type whose parentheses hold another number of names than one. That type has the error of rule 3 of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md).
- A literal in a Markdown file gets no warning. The language server shows only the errors of the parser there ([file_diagnostics.rs](../../../crates/isograph_lsp/src/file_diagnostics.rs#L101-L131)).

### How a warning reaches the author

A warning is a diagnostic that does not keep the compiler from writing the generated files. The memo that returns a diagnostic decides its severity. `iso_literal_validation_errors` keeps the errors of a literal, and a second memo returns its warnings. `Diagnostic` has no severity and does not change ([diagnostic.rs](../../../crates/common_lang_types/src/diagnostic.rs#L5-L11)).

```rust
// crates/isograph_compiler/src/enclosing_types.rs
pub(crate) struct EnclosingType {
    pub introduced: Option<WithSpan<LayerName>>, // was Option<LayerName>; the span is the name with its star
    // type_name, block, index and fn_between as in pr-entry-validation.md
}
// the first item that introduces `name` and has `FnBetween::NoFn`
pub(crate) fn introducing_type(enclosing: &[EnclosingType], name: LayerName) -> Option<&EnclosingType>;
// crates/isograph_compiler/src/validation/unused_introduced_name.rs
pub(crate) fn unused_introduced_name_warnings(text: &str, parsed: &ParsedIsoLiteral, report: &mut impl FnMut(Diagnostic<LiteralSpan>));
// crates/isograph_compiler/src/validation.rs
#[memo]
pub fn iso_literal_warnings<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, literal: LiteralId) -> Vec<Diagnostic<LiteralSpan>>;
#[memo]
pub fn iso_literal_warnings_in_file<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, path: RelativePathToSourceFile) -> Option<Vec<Diagnostic<FileSpan>>>;
// crates/isograph_lsp/src/file_diagnostics.rs
pub struct FileDiagnostic {
    range: lsp_types::Range,
    severity: lsp_types::DiagnosticSeverity, // new
    message: StringKey,
    related_information: Vec<(&'static str, DefinitionLocation)>,
}
pub fn diagnostic(range: lsp_types::Range, severity: lsp_types::DiagnosticSeverity, message: String) -> lsp_types::Diagnostic; // `severity` is new
// crates/isograph_cli/src/compile.rs
pub struct CompilerErrorReport {
    pub path: AbsolutePath,
    pub severity: lsp_types::DiagnosticSeverity, // new
    pub message: String,
    pub location: Option<ErrorLocation>,
    pub related_information: Vec<RelatedReport>,
}
pub(crate) fn has_error(reports: &[CompilerErrorReport]) -> bool;
// crates/isograph_cli/src/event.rs
#[derive(Debug)]
pub struct CompileToAnswer {
    pub request: AfterCompute,
    pub warnings: Vec<CompilerErrorReport>, // the reports of the compile that wrote the files
}
pub(crate) struct ArtifactsReplacedEvent {
    pub request: CompileToAnswer, // was AfterCompute
    pub result: Result<(), crate::write_artifacts::WriteArtifactsError>,
}
// crates/isograph_cli/src/effect.rs
pub struct WriteArtifactsEffect {
    pub request: Option<crate::event::CompileToAnswer>, // was Option<AfterCompute>
    // folder, files and version as today
}
// crates/isograph_cli/src/errors.rs
const WARNED: anstyle::Style = anstyle::AnsiColor::BrightYellow.on_default();
fn write_location(out: &mut impl Write, path: &Path, location: &ErrorLocation, severity: lsp_types::DiagnosticSeverity, message: &str) -> io::Result<()>; // `severity` is new
fn print_excerpt(out: &mut impl Write, excerpt: &Excerpt, spanned: anstyle::Style) -> io::Result<()>; // `spanned` is new
```

- `lsp_types::DiagnosticSeverity` has `ERROR` and `WARNING`, and `CompilerErrorReport` holds an `lsp_types::Range` already, so the PR adds no type for the severity.
- `compiler_errors_in_file`, `literal_has_errors` and the API for plugins do not change. A reader of errors never gets a warning, a plugin cannot return one, and a top-level `fn` with only a warning has its plans.
- `has_error` says whether a report has `ERROR`. `compile`, `artifacts_for_request` and `reports_exit_code` ask it where they ask today whether the list is empty.
- `introducing_type` is the rule to which name an entry refers. [pr-entry-validation.md](./pr-entry-validation.md) states the rule and gives it no function. This PR adds the function, and `entry_errors` and `entry_layers` call it, unless the build of that file or of [pr-hover-explains-types-in-front-and-entries.md](./pr-hover-explains-types-in-front-and-entries.md) has added it before.
- [pr-entry-validation.md](./pr-entry-validation.md) gives `introduced` no span, because no reader of that PR needs one. The warning is the first reader of the span.

The command line prints `warning: ` before the message of a warning, and the carets below it are yellow. The last line is `{n} errors` or `1 error` as today. If the list has a warning, `, 1 warning` or `, {n} warnings` follows, as in `0 errors, 1 warning` and `2 errors, 3 warnings`. `isograph compile` and `isograph errors` return 0 for a project whose reports are all warnings. The language server sends a warning with `"severity":2`.

### The three questions of pico.md

The questions are those of [pico.md](../../../docs-website/docs/design-docs/pico.md).

`iso_literal_warnings(db, literal)` returns the warnings of one literal. Its callers are `iso_literal_warnings_in_file` and `code_actions_for_range`.

- Does the caller use everything that it gets? The first one maps each warning to a span in the file. The second one reads the quick fixes of each warning, and builds the diagnostic of a quick fix from the message and the location.
- Does the caller need one item? Both ask for one literal and need each of its warnings.
- If another part of the definition is broken, does the caller still get its answer? The memo reads `iso_literal` and `parsed_iso_literal` and nothing else, so an error of a field or of a type does not change it.

`iso_literal_warnings_in_file(db, client, path)` returns the warnings of one file with spans in the file. Its callers are `lsp_diagnostics_for_file`, `file_reports` and `source_files_with_errors`.

- Does the caller use everything that it gets? The first two make one diagnostic or one report of each warning. `source_files_with_errors` reads only whether the list is empty, as it does with `compiler_errors_in_file` today.
- Does the caller need one item? Each asks for one file.
- If another part of the definition is broken, does the caller still get its answer? The memo reads the starts of the literals of the file and the warnings of each literal. It returns `None` for a file without literal starts, as `iso_literal_validation_errors_in_file` does, and its callers read `None` as no warning.

### An example from start to end

The literal is the one of "The warning".

1. `iso_literal_warnings(db, literal)` reads the parse of the literal and calls `unused_introduced_name_warnings(text, parsed, report)`.
2. The check visits the selection `*await name`. `enclosing_types` returns `Async` with the name `await` and `Result` with the name `catch`, each with the span of its name. `introducing_type(enclosing, await)` returns the item of `Async`, and the check keeps the span of `*await` as used. `age` has no entry.
3. The check visits the two types in front of the selection set. The span of `*await` is used. The span of `*catch` is not, so the memo returns one `Diagnostic` at `*catch` with the message ``The name `*catch` is not used.`` and the quick fix ``Remove `Result(*catch)` ``.
4. `iso_literal_warnings_in_file` returns it with its span in `src/PetDetails.tsx`. `file_reports` makes a `CompilerErrorReport` with `severity: WARNING` of it, and `lsp_diagnostics_for_file` makes a `FileDiagnostic` with the same severity.
5. For `isograph compile`, `artifacts_for_request` gets the one report from `project_errors`. `has_error` is false, so `compile_for_request` returns a `WriteArtifactsEffect` whose `request` holds the report. After the write, `finish_compile_request` answers the request with the list. The command prints the text of "The warning" and returns 0.
6. The editor gets the diagnostic with `"severity":2`. With the cursor on `*catch`, `code_actions_for_range` offers the quick fix, and the literal is `field Pet.PetDetails => Async(*await) {` after it.

## Why

After [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), `Result(*catch)` without an entry `*catch` compiles and nothing says that the name does nothing, while the type still puts a `Result` around the object of the block. The name is no error, because the literal has one meaning and the author may write the entry next. The compiler has only errors today, so this PR adds the severity on the way from a memo to the editor and to the command line, and the generated files are written while a project has only warnings.

## Changes

The line numbers are those of commit 783b8f6448 on `i2`, before the PRs that this one depends on are built.

1. `crates/isograph_compiler/src/enclosing_types.rs` of [pr-entry-validation.md](./pr-entry-validation.md): `introduced` becomes `Option<WithSpan<LayerName>>`, and `enclosing_types` sets the span from the location of the `LayerNameWrapper` in the parentheses. The file gets `introducing_type`. In `validation/entries_before_field.rs` and `entry_layers.rs` of that PR, each reader of `introduced` reads `.item`, and the lookup of the item to which an entry refers becomes a call of `introducing_type`.
2. The PR adds `crates/isograph_compiler/src/validation/unused_introduced_name.rs`, with its `mod` in [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L1-L5). `unused_introduced_name_warnings` visits each path with `parsed.for_each_path`, as `unused_parameter_errors` does ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L477-L515)). For each `Selection` with an entry, it calls `enclosing_types` once and `introducing_type` for each `LayerEntry::Name`, and collects the spans of the items that it gets in a `BTreeSet<Span>`. For each `TypeInFront` whose form is `Names` and whose `every_item` is `Some` with one name, it reports the warning if the span of the name is not in the set. It reports nothing if the selection set after the types is `Err` or `None`, or if the location of an item of `parsed.errors` is inside the span of that selection set. The quick fix is `removal(span, title)` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L141-L147)), which becomes `pub(crate)`. Its span is from the start of the `TypeInFront` to the start of the next item of `types_in_front`, or of the selection set after the last one. Its title is ``Remove `{}` `` with the text of the `TypeInFront`.
3. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L95-L137) gets the two memos after `iso_literal_validation_errors`. `iso_literal_warnings` gets the literal and its parse as that memo does, and calls the check. `iso_literal_warnings_in_file` has the body of `iso_literal_validation_errors_in_file` with the other memo. [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L137-L140) exports both.
4. [file_diagnostics.rs](../../../crates/isograph_lsp/src/file_diagnostics.rs#L15-L30): `FileDiagnostic` gets `severity`, `diagnostic` gets its parameter and writes it in place of `ERROR`, and `into_lsp` passes it on (line 52). `lsp_diagnostics_for_file` (lines 57 to 99) reads `iso_literal_warnings_in_file` beside `compiler_errors_in_file`. It returns early in line 76 only if both lists are empty, and it makes the diagnostics of the errors with `ERROR` and then those of the warnings with `WARNING`. The diagnostic of a file that cannot be read (line 66) and the diagnostics of a Markdown file (line 124) have `ERROR`.
5. [code_action.rs](../../../crates/isograph_lsp/src/code_action.rs#L52-L81): the closure of line 52 chains the items of `iso_literal_validation_errors(db, literal)` with `ERROR` and those of `iso_literal_warnings(db, literal)` with `WARNING`, and line 81 passes the severity to `diagnostic`.
6. [compile.rs](../../../crates/isograph_cli/src/compile.rs#L35-L58): `CompilerErrorReport` gets `severity`. `without_location`, the report of an artifact cycle (line 446) and `config_reports` (line 468) set `ERROR`. `file_reports` (lines 514 to 555) sets `ERROR` for each item of `compiler_errors_in_file` and appends one report with `WARNING` for each item of `iso_literal_warnings_in_file`. `source_files_with_errors` (lines 497 to 512) keeps a file whose warnings are not empty. `project_errors` sorts the reports by path and start as today, so a warning stands between the errors of its file.
7. [compile.rs](../../../crates/isograph_cli/src/compile.rs#L209-L231) gets `has_error`. `compile` calls `generate_artifacts` if `has_error` is false (line 219). `artifacts_for_request` (lines 335 to 352) returns `Break` with all reports if `has_error` is true, and otherwise `Continue` with the folder, the files and the reports, which are all warnings. `compile_for_request` (lines 307 to 333) puts them into `CompileToAnswer`. `finish_compile_request` (lines 354 to 363) answers `reports_body(replaced.request.warnings)` after a write that succeeded, and sends the answer to `replaced.request.request`. The two `tracing::info!` lines log `errors` and `warnings` as two numbers. The comment of line 122 says that the artifacts are current only when the response has no error.
8. [event.rs](../../../crates/isograph_cli/src/event.rs#L127-L131) gets `CompileToAnswer`, and `ArtifactsReplacedEvent.request` gets that type. [effect.rs](../../../crates/isograph_cli/src/effect.rs#L37-L43): `WriteArtifactsEffect.request` gets the type `Option<CompileToAnswer>`. [daemon.rs](../../../crates/isograph_cli/src/daemon.rs#L382-L407) passes the value on as today. The tests that build one of the two structs (lines 981, 1011 and 1046 of `daemon.rs`, lines 1265 and 1338 of `compile.rs`) get the new type.
9. [errors.rs](../../../crates/isograph_cli/src/errors.rs#L113-L182): `reports_exit_code` returns `FAILURE` only if `has_error` is true. `write_reports` passes the severity of a report to `write_location`, which writes `warning: ` before the message of a warning and passes `WARNED` or `SPANNED` to `print_excerpt`. A report without a location gets the same `warning: `. The related places of a report keep `SPANNED`. The last line counts the reports with `ERROR`, and the reports with `WARNING` after a comma if there is one.
10. [diagnostics.rs](../../../crates/isograph_cli/src/diagnostics.rs#L131-L136): `config_diagnostic` passes `error.severity` to `isograph_lsp::diagnostic`. Each test that builds a `CompilerErrorReport` gets `severity: ERROR`: lines 670, 850 and 908 of `compile.rs`, lines 237 and 261 of `errors.rs` and line 3623 of [state.rs](../../../crates/isograph_cli/src/state.rs#L3623).
11. The PR adds the folder `crates/isograph_cli/tests/fixtures/compile/only-a-warning` with `src/model.iso`, which declares the struct `Pet`, and `src/PetDetails.tsx`, which declares the fields `Pet.name` and `Pet.age` with `to` and holds the literal of "The warning", as [home.tsx](../../../crates/isograph_cli/tests/fixtures/compile/no-errors/src/pages/home.tsx) does. It adds the folder `crates/isograph_cli/tests/fixtures/lsp/unused-introduced-name` with `model.iso.input` and `view.ts.input`. The second file holds the same declarations and one `textDocument/codeAction` request at `*catch`, as [view.ts.input](../../../crates/isograph_cli/tests/fixtures/lsp/wrap-in-field/view.ts.input) has them. `scripts/regenerate-lsp-fixtures.sh` writes `compile.expected`, `generated-files.expected`, `entities.expected` and the folder `__isograph` of the first case, and `responses.expected` and the `*.expected` files of the second one ([README.md](../../../crates/isograph_cli/tests/fixtures/README.md#L22-L23)). No other fixture changes.
12. The docs pages change in these places. [workflow.md](../../../docs-website/docs/workflow.md#L12-L33) gets the printed text of a warning after the example of an error, and one sentence that the compiler updates the generated files while the project has only warnings. Its list of exit codes (lines 64 to 68) gets one sentence that a warning does not change the exit code. [troubleshooting.md](../../../docs-website/docs/troubleshooting.md#L68-L70) gets a section ``The name `*catch` is not used.`` after the one for a parameter, which says that the author writes the entry or deletes the type. In [event-model.md](../../../docs-website/docs/design-docs/event-model.md#L59-L61), the two items about `isograph errors` and `isograph compile` say that a project with only warnings has the exit code 0 and that its files are written, and the second one says that the answer after the write holds the warnings. The section that [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) adds to [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L140-L147) gets one sentence about the warning.

The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. The API for plugins does not change, so `plugin-api.md` and `writing-a-plugin.md` stay as they are. `isograph errors --watch` prints the list again when a warning changes without a change of its own, because `notify_subscriber` compares the whole list of reports with the last one that it sent ([compile.rs](../../../crates/isograph_cli/src/compile.rs#L166-L172)).

## Tests and demo

- A test in `unused_introduced_name.rs` asserts the message and the text at the span for `=> Async(*await) Result(*catch) { *await name }`, which is one warning at `*catch`.
- A test there asserts one warning at `*await` for `=> Async(*await) { load: fn() => { *await name } }`. It shows that an entry inside a nested `fn` does not use a name of a type outside of it.
- A test there asserts no warning for `=> Async(*await) { name( }`. It shows that a selection set with an error of the parser gets none.
- A test in [code_actions.rs](../../../crates/isograph_cli/src/state/tests/code_actions.rs#L64-L88) asserts with `after_quick_fix` that the first literal is `=> Async(*await) { *await name }` after the quick fix.
- A test in `errors.rs` asserts that `write_reports` prints `warning: ` before the message of a report with `WARNING`, and `0 errors, 1 warning` as the last line. A second test asserts that `reports_exit_code` is `SUCCESS` for that list.
- A test in `compile.rs` asserts that a compile request for a project with only a warning returns a `WriteArtifactsEffect`, and that `finish_compile_request` answers with the warning after the write. `a_compile_request_is_answered_after_its_artifacts_are_written` is its model (line 1256).
- The fixture `compile/only-a-warning` shows the printed text in `compile.expected` and the written files in `generated-files.expected`. The fixture `lsp/unused-introduced-name` shows `"severity":2` and the quick fix.

No file of a demo changes. As [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) stands, `PetCard` has starred types, and each name of `PetDetails` and `RevealFunFact` has an entry, so both demos compile without a warning. A demo can hold a name without an entry, because the files are written and the exit code is 0. The first question of "The owner decides" is whether one does. `pnpm watch` prints the output of `isograph compile` only when the command fails ([watch-build.sh](../../../scripts/watch-build.sh#L19-L24)), so a warning of a demo is visible in the editor and in `isograph errors`, and not in the pane of `pnpm watch`.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/check-git-status.sh && ./scripts/check-file-names.sh
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test && pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
```

## Depends on

- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), for `TypeInFront`, `TypeInFrontForm`, `types_in_front`, `Selection.entries` and `LayerEntry`.
- [pr-entry-validation.md](./pr-entry-validation.md), which is not on `i2`, for `EnclosingType`, `FnBetween` and `enclosing_types`, and for the rule to which name an entry refers. It depends on [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) and on [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md), of which this PR reads nothing.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It is no core library, and it is not one of the small changes of "Landing" in `AGENTS.md`. It adds the first warning, and it changes when the generated files are written, what the command line prints and what the answer of `isograph/compile` holds.

## Decisions needed before the build

### The owner decides

1. Does a demo hold a name that no entry uses? `AGENTS.md` wants a demo to exercise everything new that it can. This file is written with no demo change, and the two fixtures show the warning. With a demo, one declaration of `demos/presidents` gets a type that introduces a name without an entry, "Changes" gets that file, and every compile of the demo has one warning.
2. Which exit code does a project with only warnings have? This file is written with 0. With 1, `reports_exit_code` keeps its body, and CI and `pnpm watch` fail while a demo has a warning ([rust.yml](../../../.github/workflows/rust.yml#L119-L134)). The third option is a flag of `isograph compile` and `isograph errors` that returns 1 for a warning. It adds an argument to `ErrorsArgs` and to the command `compile`, and one sentence to `workflow.md`.
3. Where is the severity? This file is written with the memo that decides it, so `Diagnostic` and the API for plugins do not change. The other option is a field of `Diagnostic`. Then changes 3 to 6 have one memo and one list in place of two, `Diagnostic` and `plugin-api.md` change, a plugin can return a warning, an `Err` of a `DiagnosticResult` can hold one, and `literal_has_errors`, `compile`, `artifacts_for_request`, `reports_exit_code`, `lsp_diagnostics_for_file` and `source_files_with_errors` each ask for a list without an error. The code has no warning today, so no place shows which of the two the repository does.
4. Do the parameter and the type parameter that are not used become warnings? This file is written with both as errors, as today ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L477-L515)). If they become warnings, `unused_parameter_errors` moves from the two places that call it into `iso_literal_warnings`, the fixture `lsp/unused-names` gets `"severity":2`, and a project with an unused parameter compiles. That change can be a PR of its own before this one, with changes 3 to 10, and this PR then has changes 1, 2, 11 and 12.
5. Do the two other cases in which [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md#quick-fixes) deletes a type with a quick fix get a warning? They are a starred type without a layer of its type in the tree of its selection set, and the same starred type a second time in front of one selection set. This file is written without them. The second one needs only the parse and is one more loop in change 2. The first one needs the type of each field, so its check gets the database and calls `entry_layers` of [pr-entry-validation.md](./pr-entry-validation.md), and it cannot run for a literal with an error of a field.

### Built as written

- An author cannot silence a warning. The two ways are to write the entry or to delete the type. A key in the config or a mark in the literal adds to the API for authors, which does not grow without the owner.
- The command line prints `warning: ` before the message, yellow carets and `0 errors, 1 warning`. The other options are another text before the message and a last line that always counts the warnings.
- The warnings of a compile travel to the answer in the new struct `CompileToAnswer`. The other option is a tuple of `AfterCompute` and the list.
- A type whose parentheses hold another number of names than one gets no warning, because the quick fix would delete a name that an entry uses. The other option is a warning without a quick fix for each of its names.
- A selection set that contains an error of the parser gets no warning for any of its types. The check for a parameter reports in that case, and `known-bugs.md` has a line about it.
- `introducing_type` is added here, and `entry_errors` and `entry_layers` call it. The other option writes the rule a second time in the check.
- `has_error` returns a `bool`, because it is a question about a list and no field of a type.
- The names of the memos, the functions, the struct and the fixtures and the text of the message are proposals.
