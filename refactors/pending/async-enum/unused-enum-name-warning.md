# The compiler has warnings, and an introduced name that no entry uses is one

This PR gives the compiler warnings and adds the first one: an enum in front of a selection set introduces a name, and no entry in its block uses the name. It is the third PR of the series that builds [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md), after [enum-block-syntax.md](./enum-block-syntax.md). It changes no generated type and no run-time behavior. Nothing in this doc is built, and nothing has run. Each statement about the code comes from reading it.

## The code today

The compiler has no warnings. Every diagnostic is an error.

- A `Diagnostic` has a message, a location, quick fixes and related places, and no severity ([diagnostic.rs](../../../crates/common_lang_types/src/diagnostic.rs#L5-L11)). A function that fails returns one as the `Err` of a `DiagnosticResult` ([diagnostic.rs](../../../crates/common_lang_types/src/diagnostic.rs#L62)), and a plugin returns a list of them ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L257-L264)).
- The memo `iso_literal_validation_errors` returns the errors of one literal ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L120-L138)). `compiler_errors_in_file` joins them with the errors of the parser, of the host language and of the plugins ([compiler_errors.rs](../../../crates/isograph_compiler/src/compiler_errors.rs#L54-L79)).
- Four places decide something by whether a list of errors is empty. `literal_has_errors` decides whether the plans of a top-level `fn` are computed ([compiler_errors.rs](../../../crates/isograph_compiler/src/compiler_errors.rs#L117-L126)). `compile` and `artifacts_for_request` write the generated files only if the project has no report ([compile.rs](../../../crates/isograph_cli/src/compile.rs#L209-L231), [compile.rs](../../../crates/isograph_cli/src/compile.rs#L335-L352)). `reports_exit_code` returns 1 if the list has a report ([errors.rs](../../../crates/isograph_cli/src/errors.rs#L113-L119)).
- `isograph compile` and `isograph errors` print each report as `path:line:column: message` with an excerpt and red carets, and then `1 error` or `{n} errors` ([errors.rs](../../../crates/isograph_cli/src/errors.rs#L125-L158)). The daemon compiles after each change, and `isograph errors --watch` prints the list again when it changes ([compile.rs](../../../crates/isograph_cli/src/compile.rs#L166-L172)).
- The language server builds every diagnostic with `DiagnosticSeverity::ERROR`, in one function ([file_diagnostics.rs](../../../crates/isograph_lsp/src/file_diagnostics.rs#L22-L30)). A quick fix carries the diagnostic that it fixes, built by the same function ([code_action.rs](../../../crates/isograph_lsp/src/code_action.rs#L81)).
- CI and `pnpm watch` run `isograph compile` for both demos and fail if the exit code is not 0 ([rust.yml](../../../.github/workflows/rust.yml#L119-L134), [watch-build.sh](../../../scripts/watch-build.sh#L19-L24)).
- A parameter of a `fn` that no selection uses is an error with the message ``The parameter `n` is not used.`` ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L477-L515)). Its check reads only the parse of the literal.
- A unit test reads a memo and compares messages and spans. A fixture in `compile` compares the text that `isograph compile` prints and the list of the files that it wrote ([README.md](../../../crates/isograph_cli/tests/fixtures/README.md#L22-L23)). A fixture in `lsp` compares the JSON of each diagnostic, which contains `"severity":1`.

## Warnings

A warning is a diagnostic that does not keep the compiler from writing the generated files. The memo that returns a diagnostic decides its severity. The errors of a literal stay in `iso_literal_validation_errors`, and a second memo returns its warnings. This section and the next one are one PR, because a memo of warnings without a check has no warning to return and nothing to test.

```rust
// crates/isograph_compiler/src/validation.rs
#[memo]
pub fn iso_literal_warnings<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Vec<Diagnostic<LiteralSpan>>;

#[memo]
pub fn iso_literal_warnings_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<Diagnostic<FileSpan>>>;

// crates/isograph_lsp/src/file_diagnostics.rs
pub struct FileDiagnostic {
    range: lsp_types::Range,
    severity: lsp_types::DiagnosticSeverity,
    message: StringKey,
    related_information: Vec<(&'static str, DefinitionLocation)>,
}

pub fn diagnostic(
    range: lsp_types::Range,
    severity: lsp_types::DiagnosticSeverity,
    message: String,
) -> lsp_types::Diagnostic;

// crates/isograph_cli/src/compile.rs
pub struct CompilerErrorReport {
    pub path: AbsolutePath,
    pub severity: lsp_types::DiagnosticSeverity,
    pub message: String,
    pub location: Option<ErrorLocation>,
    pub related_information: Vec<RelatedReport>,
}
```

- `Diagnostic`, `iso_literal_validation_errors`, `compiler_errors_in_file`, `literal_has_errors` and the API for plugins do not change. A reader of errors never gets a warning, and a plugin cannot return one.
- The PR adds no type. `lsp_types::DiagnosticSeverity` has `ERROR` and `WARNING`, and `CompilerErrorReport` already holds an `lsp_types::Range`.
- `lsp_diagnostics_for_file` and `file_reports` read both memos for a source file and set the severity ([file_diagnostics.rs](../../../crates/isograph_lsp/src/file_diagnostics.rs#L57-L99), [compile.rs](../../../crates/isograph_cli/src/compile.rs#L514-L554)). `source_files_with_errors` keeps a file that has a warning. `code_actions_for_range` offers the quick fixes of both memos.
- `compile` and `artifacts_for_request` write the generated files if no report is an error. `reports_exit_code` returns 1 only if a report is an error.
- `finish_compile_request` answers `isograph compile` with an empty list after the write ([compile.rs](../../../crates/isograph_cli/src/compile.rs#L354-L363)). After the PR, the warnings of that compile travel with the request in `WriteArtifactsEffect` and `ArtifactsReplacedEvent`, and the answer contains them ([effect.rs](../../../crates/isograph_cli/src/effect.rs#L38-L43), [event.rs](../../../crates/isograph_cli/src/event.rs#L127-L131)).
- The CLI prints `warning: ` before the message of a warning, and its carets are yellow. The last line counts the warnings only if there is one, so the printed text of a project without warnings stays as it is.

For a project whose only diagnostic is a warning, `isograph compile` writes the generated files, prints the warning and returns 0. `isograph errors` prints the same text and returns 0. The language server sends the diagnostic with `"severity":2`.

## The warning

An enum that introduces a name gets the warning if no entry in its block uses the name.

```tsx
// Pet.name  Async<Result<String>>
// Pet.age   Async<Result<Number>>
// data, with the block and the entry and without them:
// ReadonlyCell<{ name: ReadonlyCell<Async<Result<string>>>; age: ReadonlyCell<Async<Result<number>>> }>
import { iso } from './__isograph/iso';
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
    *await name
    age
  }
`)(({ data }) => …);
```

```text
src/PetDetails.tsx:7:48: warning: The name `*catch` is not used.
import { iso } from './__isograph/iso';
export const PetDetails = iso(`
  field Pet.PetDetails => Async(*await) Result(*catch) {
                                               ^^^^^^
    *await name
    age

0 errors, 1 warning
```

- The message is ``The name `*catch` is not used.``, in the form of the message for a parameter. The location is the name in the parentheses with its star.
- The check is a plain function that `iso_literal_warnings` calls. That memo returns one fact, the warnings of one literal. The check reads only the parse of the literal, as the check for a parameter does, so it needs no type and also runs for a literal with errors.
- The check needs, for each entry, the enum that introduced its name. [enum-name-usage-validation.md](./enum-name-usage-validation.md) shows the function for this, `enclosing_enums`, and [enum-block-syntax.md](./enum-block-syntax.md) reports an entry whose name no block introduces. The first of the three PRs that needs the function adds it, and the other two call it. The warning reads two of its fields. `introduced` holds the name with its location, because the warning is at that location, and the location says which enum an entry refers to.
- An entry uses the name of the item of `enclosing_enums` that introduces its name and has `outside_fn` false. This is step 1 of the check of [enum-name-usage-validation.md](./enum-name-usage-validation.md), so the warning and the errors for an entry agree on which enum an entry refers to.
- The check reports nothing for a block whose selection set did not parse completely, because an entry can be in the part that did not parse ([pico.md](../../../docs-website/docs/design-docs/pico.md#errors)).
- The quick fix deletes the enum, as the main doc states in ["Quick fixes"](./enum-layers-in-selection-sets.md#quick-fixes). It is a `QuickFix::EditLiteral` with the title ``Remove `Result(*catch)` ``, and it replaces the enum and the space after it with nothing ([validation.rs](../../../crates/isograph_compiler/src/validation.rs#L141-L147)).

```rust
// crates/isograph_compiler/src/enclosing_enums.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct EnclosingEnum {
    /// `None` for a starred enum.
    pub introduced: Option<WithSpan<LayerName>>,
    pub outside_fn: bool,
}

pub(crate) fn enclosing_enums(selection: &SelectionPath<'_>) -> Vec<EnclosingEnum>;
```

## What follows

- As [enum-block-syntax.md](./enum-block-syntax.md) stands, `PetCard` and `PetDetails` of `demos/pets` get `Async(*await) Result(*catch)`, and entries use both names, so the demos have no warning. That doc leaves open whether the declarations that handle each layer with a `match` get enums that introduce names. If they do, each of these names has a warning in the editor and in the text of `isograph compile`, from this PR until the declaration writes an entry. The generated files of the demos are written as before and the exit code is 0, so the checks of CI and `pnpm watch` pass.
- The text of the 92 fixtures in `compile` and the `"severity":1` of the fixtures in `lsp` do not change. The PR adds one fixture to `compile` for a project with only this warning, whose expected files show the printed text and the generated files, and one to `lsp`, which shows `"severity":2` and the quick fix.
- `isograph errors --watch` prints the list again when a warning changes, because the daemon compares the whole list of reports with the last one that it sent.
- A literal in a Markdown file gets no warning. The language server shows only the errors of the parser there ([file_diagnostics.rs](../../../crates/isograph_lsp/src/file_diagnostics.rs#L101-L131)).
- `workflow.md`, `troubleshooting.md` and `design-docs/event-model.md` in `docs-website/docs` describe the printed text, the messages and the exit codes, and the PR updates them.
- [enum-block-hover.md](./enum-block-hover.md) reads `enclosing_enums` to say which enum introduced the name of an entry.

## Not decided

- It is not decided which exit code a project with only warnings has. As this doc stands, it is 0. With 1, CI and `pnpm watch` fail while a demo has a warning. A third option is a flag of `isograph compile` that returns 1 for a warning, which CI can pass.
- It is not decided whether an author can silence a warning. This PR has no way to do it, and the author uses the name or deletes the enum. The options are a key in the config and a mark in the literal, and both add to the API for authors.
- It is not decided where the severity is. As this doc stands, the memo decides it. The other option is a field of `Diagnostic`. It changes a type of the API for plugins, an `Err` of a `DiagnosticResult` can then hold a warning, and each of the four places that decide by an empty list has to ask for a list without an error.
- It is not decided whether the parameter and the type parameter that are not used become warnings. If they do, that change can be a PR of its own before this one, with the types and the memos of the section "Warnings", and this PR then adds only the check.
- It is not decided how the CLI prints a warning. `warning: ` before the message, yellow carets and `0 errors, 1 warning` are a proposal.
- It is not decided whether the two other cases in which the main doc deletes an enum with a quick fix get a warning. They are a starred enum without a layer in its block, and the same starred enum a second time. A warning for the first one needs the types.
- [enum-name-usage-validation.md](./enum-name-usage-validation.md) lists the open question of a name that two blocks introduce. The warning follows `enclosing_enums`, whatever the answer is.
