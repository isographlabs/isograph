# Printed compiler errors show the source line with carets under the span

The user asked: "when we print errors, show the carrots about where the error refers to, so if we're not doing that, we probably should do that."

Today nothing prints a compiler error to a terminal. `project_errors` in `crates/isograph_cli/src/compile.rs` returns `CompilerErrorReport { path, range, message }`, the daemon logs only `compiled errors=N`, and diagnostics reach the editor over LSP. The terminal printer is the `isograph errors` verb of [compiler-errors.md](compiler-errors.md), changes 4 to 7, which are not implemented. That doc prints one line per error, `path:line:column: message`. This doc makes each printed error that line followed by the lines of the file around the error, with carets under the part of the file the error is about.

The code planned against is the top of the execution-plan stack, `792a5c647`. Every `// from` path below is a path at that commit, or a file that compiler-errors.md creates, which the snippet says.

`text_with_carats` was deleted in PR 1071 (`2cc9bc480`) because nothing read it, with the user's word that it comes back with its first reader. This doc does not restore it. "Decisions this doc holds" says why, and "Open questions" asks.

## What the user does and sees

The project has `src/a.ts` containing `` export const x = iso(`field Query.x { nope }`); `` and `src/Home.ts` containing `` export const Home = iso(` `); ``. The user runs `isograph errors`. It prints:

```text
src/Home.ts:1:26: Expected a declaration. An isograph literal cannot be empty.
export const Home = iso(` `);
                         ^

src/a.ts:1:39: Field `Query.nope` is not defined.
export const x = iso(`field Query.x { nope }`);
                                      ^^^^

2 errors
```

Each error is a block: the line `path:line:column: message` of compiler-errors.md, unchanged; up to two lines of the file before the first line the error's span is on; each line the span is on, followed by a line of carets under the spanned text of that line; up to two lines after the last line the span is on. A blank line follows each block. The last line is the count, as in compiler-errors.md.

When stdout is a terminal, `path:line:column` is bright blue, and the spanned text and its carets are bright red, as upstream colors them. When stdout is not a terminal, or `NO_COLOR` is set, nothing is colored. A test or a pipe reads the plain text.

A span that covers no character (a parser error at a position, such as "expected X, found end of chunk") gets one caret at its position. A span over several lines gets a caret line under each line it covers that has spanned text. A tab before the span on a line is a tab in the caret line too, so the carets line up under the text in a terminal that expands tabs.

`isograph errors --watch` prints the same blocks each time the errors change.

## Upstream

Upstream prints every diagnostic with its location and carets in the batch compiler and after each compile in watch mode.

- `print_result` (`../isograph/crates/isograph_compiler/src/batch_compile.rs:41-68`) logs "Error when compiling.", every diagnostic as `printable(db.print_location_fn(true))` joined by blank lines, and "Compilation took X.", through `tracing::error!`. Watch mode calls it after each compile (`../isograph/crates/isograph_compiler/src/watch.rs:37`, `:61`). The CLI exits 1 on an error (`../isograph/crates/isograph_cli/src/main.rs:57-61`).
- `PrintableDiagnostic` (`../isograph/crates/common_lang_types/src/diagnostic.rs:74-88`) writes the message, then the location on the next line.
- `print_location_fn` (`../isograph/crates/isograph_schema/src/isograph_database.rs:154-205`) reads the file text from the database, calls `text_with_carats`, and writes `path:row:col` in bright blue, then the excerpt. `row` and `col` are 1-based, and `col` counts bytes.
- `text_with_carats` (`../isograph/crates/common_lang_types/src/text_with_carats.rs:16-191`) splits the text on `\n`, prints `LINE_COUNT_BUFFER = 2` lines before and after, and prints each spanned line with the spanned text bright red and a line of `^` under it, padded with spaces to the line's length. The caret line puts one space per byte before the span. An empty span prints nothing (`text_with_carats.rs:48-51`, "Major hack alert"). Color comes from the `colored` crate.
- The LSP prints the message only (`../isograph/crates/isograph_lsp/src/diagnostic_notification.rs:73`), and the fixture tests print without color (`../isograph/crates/isograph_fixture_tests/src/main.rs:141`).

i2's deleted `text_with_carats` (`git show 2cc9bc480^:crates/common_lang_types/src/text_with_carats.rs`) was upstream's function rewritten without the outer span, with `CaratColor` in place of the `bool`, and with the same output.

## Decisions this doc holds

1. Where the excerpt is made. Upstream renders in the process that holds the database. In i2 that is the daemon, and the terminal is the CLI's. Held: the daemon cuts the excerpt out of the file text it compiled and sends it in the report, as data; the CLI renders it. Reason: the CLI reading the file itself could read a different text than the one the errors were computed from, and the daemon cannot know whether the CLI's stdout is a terminal.
2. Lines. Held: the excerpt's lines are the lines of `LineIndex` (`crates/isograph_lsp/src/line_index.rs`), which breaks at `\n`, `\r` and `\r\n`. That is how `path:line:column` is computed. Upstream splits on `\n` only, so in a file with `\r` breaks its excerpt and its row disagree, and a `\r` stays in a printed line.
3. Context. Held: upstream's two lines before and after.
4. An empty span. Held: one caret at its position. Upstream prints nothing. Reason: i2's parser reports "expected X, found end of chunk" at an empty span (`ChunkCursor::end_span`, `crates/isograph_parser/src/chunk_stream.rs:301`), and an excerpt with nothing marked does not say where.
5. The caret line. Held: a tab before the span stays a tab, every other character before the span is one space, and there is one caret per character of spanned text. No trailing spaces. Upstream writes one space per byte before the span, so carets after a multi-byte character are shifted right, and pads the caret line to the line's length.
6. Color. Held: upstream's colors, written with `anstyle` and printed through `anstream`, which removes the codes when stdout is not a terminal and honors `NO_COLOR`, `CLICOLOR` and `CLICOLOR_FORCE`. Upstream uses `colored`, whose decision is a process-wide override (`colored::control`) that the deleted tests had to set under a `Mutex`. `anstream` and `anstyle` are already in `Cargo.lock` through `clap`; i2 removed `colored` in PR 1071.
7. The first line of a block. Held: compiler-errors.md's `path:line:column: message`, with the column in UTF-16 code units plus one, which is the column an editor jumps to. Upstream writes the message first and the location on the next line, with a byte column.

## Types

### `Excerpt`

```rust
// from crates/isograph_cli/src/excerpt.rs
/// The lines of a file around one error's span, as the daemon read the file. A line is
/// without its line break.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Excerpt {
    /// Up to `CONTEXT_LINES` lines before the first line the span is on, in order.
    pub lines_before: Vec<String>,
    /// Each line the span is on, in order. An empty span is on one line.
    pub spanned_lines: NonEmpty<SpannedLine>,
    /// Up to `CONTEXT_LINES` lines after the last line the span is on, in order.
    pub lines_after: Vec<String>,
}

/// One line the span is on, cut at the span's start and end on that line.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SpannedLine {
    pub before_span: String,
    /// Empty for an empty span, and for a line of which the span covers only the line break.
    pub in_span: String,
    pub after_span: String,
}

/// Upstream's `LINE_COUNT_BUFFER`.
const CONTEXT_LINES: u32 = 2;

/// A span that does not fall on character boundaries inside the text it is a span of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("a span is not inside the text it is a span of")]
pub struct SpanOutsideTextError;
```

`spanned_lines` is a `NonEmpty` (the `nonempty` crate, with its `serialize` feature for this crate), so an excerpt always marks a line. Context lines and spanned lines are separate fields, so a context line cannot sit between two spanned lines.

### `CompilerErrorReport`

Before (with change 5 of compiler-errors.md, which adds the serde derives):

```rust
// from crates/isograph_cli/src/compile.rs
/// One compiler error, positioned for a terminal.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompilerErrorReport {
    /// Absolute: the config directory joined with the source path.
    pub path: PathBuf,
    /// LSP positions: 0-based lines, UTF-16 code unit columns.
    pub range: lsp_types::Range,
    pub message: String,
}
```

After:

```rust
// from crates/isograph_cli/src/compile.rs
/// One compiler error, positioned for a terminal.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompilerErrorReport {
    /// Absolute: the config directory joined with the source path.
    pub path: PathBuf,
    /// LSP positions: 0-based lines, UTF-16 code unit columns.
    pub range: lsp_types::Range,
    pub message: String,
    /// The lines of the file around the error, from the text the error was computed from.
    pub excerpt: Excerpt,
}
```

`ProjectErrorsError` gains a variant:

```rust
// from crates/isograph_cli/src/compile.rs, the new variant
    #[error("an error of {} has a span outside the file's text", .0.lookup())]
    SpanOutsideText(RelativePathToSourceFile),
```

## Functions

### `LineIndex::line_range`

```rust
// from crates/isograph_lsp/src/line_index.rs
impl LineIndex {
    /// The byte range of line `line`, 0-based, without its line break. `None` past the last
    /// line.
    pub fn line_range(&self, line: u32) -> Option<Range<u32>> {
        let line = usize::try_from(line).ok()?;
        let start = match line {
            0 => 0,
            n => self.breaks.get(n - 1)?.after,
        };
        let end = self
            .breaks
            .get(line)
            .map_or(self.len, |line_break| line_break.start);
        (start..end).wrap_some()
    }
}
```

`byte_offset` computes the same two values inline today. It calls `line_range` after this change, so that the line bounds are computed in one place.

### `excerpt`

```rust
// from crates/isograph_cli/src/excerpt.rs
/// The excerpt of `text`, whose line index is `line_index`, around `span`. `Err` when `span`
/// is not on character boundaries inside `text`.
pub(crate) fn excerpt(
    text: &str,
    line_index: &LineIndex,
    span: Span,
) -> Result<Excerpt, SpanOutsideTextError> {
    let first = line_index.position(span.start).line;
    let last = match span.is_empty() {
        true => first,
        false => line_index.position(span.end - 1).line,
    };
    let line_text = |line: u32| -> Result<String, SpanOutsideTextError> {
        let range = line_index.line_range(line).ok_or(SpanOutsideTextError)?;
        slice(text, range.start, range.end).map(str::to_owned)
    };
    let spanned_line = |line: u32| -> Result<SpannedLine, SpanOutsideTextError> {
        let range = line_index.line_range(line).ok_or(SpanOutsideTextError)?;
        let start = span.start.clamp(range.start, range.end);
        let end = span.end.clamp(start, range.end);
        SpannedLine {
            before_span: slice(text, range.start, start)?.to_owned(),
            in_span: slice(text, start, end)?.to_owned(),
            after_span: slice(text, end, range.end)?.to_owned(),
        }
        .wrap_ok()
    };
    Excerpt {
        lines_before: (first.saturating_sub(CONTEXT_LINES)..first)
            .map(line_text)
            .collect::<Result<Vec<_>, _>>()?,
        spanned_lines: NonEmpty {
            head: spanned_line(first)?,
            tail: (first + 1..=last)
                .map(spanned_line)
                .collect::<Result<Vec<_>, _>>()?,
        },
        lines_after: (last + 1..=last + CONTEXT_LINES)
            .map_while(|line| line_index.line_range(line).map(|_| line_text(line)))
            .collect::<Result<Vec<_>, _>>()?,
    }
    .wrap_ok()
}

/// `text[start..end]`. `Err` when the range is not on character boundaries inside `text`.
fn slice(text: &str, start: u32, end: u32) -> Result<&str, SpanOutsideTextError> {
    let start = usize::try_from(start).map_err(|_| SpanOutsideTextError)?;
    let end = usize::try_from(end).map_err(|_| SpanOutsideTextError)?;
    text.get(start..end).ok_or(SpanOutsideTextError)
}
```

The last line of a non-empty span is the line of its last byte, so a span that ends right after a line break does not mark the next line. A span that starts at the end of a line and covers only its line break is on that one line, with an empty `in_span` at the end of the line.

### `file_reports`

`file_reports` reads the file's text next to its line index and makes the excerpt of each error. It returns an iterator of `Result`s, which `project_errors` collects, because the excerpt of each error can fail.

Before:

```rust
// from crates/isograph_cli/src/compile.rs
fn file_reports<'a, TProfile: CompilationProfile, TError: std::fmt::Display>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    errors: &'a [WithSpan<TError>],
) -> Result<impl Iterator<Item = CompilerErrorReport> + 'a, ProjectErrorsError> {
    let located = if errors.is_empty() {
        None
    } else {
        let line_index = isograph_lsp::line_index(db, client, path)
            .as_ref()
            .ok_or(ProjectErrorsError::ListedPathWithoutText(path))?;
        let absolute = crate::adapter::absolute_path(db, path)
            .map_err(ProjectErrorsError::MissingWorkingDirectory)?;
        (line_index, absolute).wrap_some()
    };
    located
        .into_iter()
        .flat_map(move |(line_index, absolute)| {
            errors.iter().map(move |error| CompilerErrorReport {
                path: absolute.clone(),
                range: line_index.range(error.location),
                message: error.item.to_string(),
            })
        })
        .wrap_ok()
}
```

After:

```rust
// from crates/isograph_cli/src/compile.rs
fn file_reports<'a, TProfile: CompilationProfile, TError: std::fmt::Display>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    errors: &'a [WithSpan<TError>],
) -> Result<impl Iterator<Item = Result<CompilerErrorReport, ProjectErrorsError>> + 'a, ProjectErrorsError>
{
    let located = if errors.is_empty() {
        None
    } else {
        let text = file_contents(db, client, path)
            .as_ref()
            .ok_or(ProjectErrorsError::ListedPathWithoutText(path))?;
        let line_index = isograph_lsp::line_index(db, client, path)
            .as_ref()
            .ok_or(ProjectErrorsError::ListedPathWithoutText(path))?;
        let absolute = crate::adapter::absolute_path(db, path)
            .map_err(ProjectErrorsError::MissingWorkingDirectory)?;
        (text, line_index, absolute).wrap_some()
    };
    located
        .into_iter()
        .flat_map(move |(text, line_index, absolute)| {
            errors.iter().map(move |error| {
                CompilerErrorReport {
                    path: absolute.clone(),
                    range: line_index.range(error.location),
                    message: error.item.to_string(),
                    excerpt: crate::excerpt::excerpt(text, line_index, error.location)
                        .map_err(|_| ProjectErrorsError::SpanOutsideText(path))?,
                }
                .wrap_ok()
            })
        })
        .wrap_ok()
}
```

`project_errors` flattens the per-file iterators and collects `Result<Vec<CompilerErrorReport>, ProjectErrorsError>`, then sorts as today. `file_contents` and `line_index` read the same text in the same database state as `compiler_errors_in_file`, so every span of an error is a span of `text`. `SpanOutsideText` is reached only if that stops holding.

### Rendering

`report_lines` of compiler-errors.md change 6 becomes `push_report`, which writes one block.

Before (compiler-errors.md change 6):

```rust
// from crates/isograph_cli/src/errors.rs, created by compiler-errors.md change 6
/// `path:line:column: message`, 1-based, `path` relative to `cwd`.
fn report_lines<'a>(
    reports: &'a [CompilerErrorReport],
    cwd: &'a Path,
) -> impl Iterator<Item = String> + 'a {
    reports.iter().map(move |report| {
        let path = pathdiff::diff_paths(report.path.as_path(), cwd)
            .unwrap_or_else(|| report.path.clone());
        format!(
            "{}:{}:{}: {}",
            path.display(),
            report.range.start.line + 1,
            report.range.start.character + 1,
            report.message
        )
    })
}
```

After:

```rust
// from crates/isograph_cli/src/errors.rs
const LOCATION: anstyle::Style = anstyle::AnsiColor::BrightBlue.on_default();
const SPANNED: anstyle::Style = anstyle::AnsiColor::BrightRed.on_default();

/// Pushes to `out` the block of `report`: `path:line:column: message` with `path` relative
/// to `cwd` and 1-based positions, then the excerpt with a caret line under each spanned
/// line, then a blank line. The location and the spanned text are styled with ANSI codes.
fn push_report(out: &mut String, report: &CompilerErrorReport, cwd: &Path) {
    let path = pathdiff::diff_paths(report.path.as_path(), cwd)
        .unwrap_or_else(|| report.path.clone());
    let location = format!(
        "{}:{}:{}",
        path.display(),
        report.range.start.line + 1,
        report.range.start.character + 1
    );
    push_styled(out, LOCATION, location.as_str());
    out.push_str(": ");
    out.push_str(report.message.as_str());
    out.push('\n');
    let excerpt = report.excerpt.reference();
    let count = match excerpt.spanned_lines.tail.is_empty() {
        true => SpannedLineCount::One,
        false => SpannedLineCount::Several,
    };
    excerpt.lines_before.iter().for_each(|line| push_line(out, line.as_str()));
    excerpt
        .spanned_lines
        .iter()
        .for_each(|line| push_spanned_line(out, line, count));
    excerpt.lines_after.iter().for_each(|line| push_line(out, line.as_str()));
    out.push('\n');
}

/// Whether a span is on one line or on several.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SpannedLineCount {
    One,
    Several,
}

/// `line` with its spanned text styled, then the caret line under it. A line with no
/// spanned text gets one caret when it is the only spanned line, which is an empty span,
/// and no caret line when the span is on several lines.
fn push_spanned_line(out: &mut String, line: &SpannedLine, count: SpannedLineCount) {
    out.push_str(line.before_span.as_str());
    push_styled(out, SPANNED, line.in_span.as_str());
    out.push_str(line.after_span.as_str());
    out.push('\n');
    let carets = match (line.in_span.chars().count(), count) {
        (0, SpannedLineCount::Several) => return,
        (0, SpannedLineCount::One) => 1,
        (characters, _) => characters,
    };
    line.before_span
        .chars()
        .for_each(|character| out.push(if character == '\t' { '\t' } else { ' ' }));
    push_styled(out, SPANNED, "^".repeat(carets).as_str());
    out.push('\n');
}

fn push_line(out: &mut String, line: &str) {
    out.push_str(line);
    out.push('\n');
}

fn push_styled(out: &mut String, style: anstyle::Style, text: &str) {
    out.push_str(style.render().to_string().as_str());
    out.push_str(text);
    out.push_str(style.render_reset().to_string().as_str());
}
```

`run` of change 6, after:

```rust
// from crates/isograph_cli/src/errors.rs
pub fn run(args: &ErrorsArgs) -> ExitCode {
    match fetch(args) {
        Ok((reports, cwd)) => {
            let mut out = String::new();
            reports
                .iter()
                .for_each(|report| push_report(&mut out, report, cwd.as_path()));
            out.push_str(count_line(reports.len()).as_str());
            anstream::println!("{out}");
            if reports.is_empty() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(e) => {
            anstream::eprintln!("{e}");
            ExitCode::from(FAILED)
        }
    }
}
```

`anstream::println!` writes through `anstream::stdout()`, which strips the codes when stdout is not a terminal. It is not `std::println!`, so `run` loses `#[expect(clippy::print_stdout, clippy::print_stderr)]`. `run_watch` of change 7 builds its block the same way in its `print_changes` callback: a blank line before every block of reports after the first, then `push_report` for each report, then the count.

The workspace `Cargo.toml` gains `anstream = "1"` and `anstyle = "1"`, the versions `clap` already resolves, and `crates/isograph_cli/Cargo.toml` gains both and `nonempty = { workspace = true, features = ["serialize"] }`.

## Tests

`crates/isograph_cli/src/excerpt.rs`, each over a text and a `LineIndex::new` of it:

- A span on the third of six lines: two lines before, one spanned line cut at the span, two lines after.
- A span on the first line: no lines before. A span on the last line: no lines after. A one-line file.
- An empty span in the middle of a line: one spanned line whose `in_span` is empty. An empty span at the end of the text.
- A span over three lines: three spanned lines, the first cut at the start, the middle whole, the last cut at the end.
- A span that ends right after a line break: the next line is not spanned.
- A span that covers only a line break: one spanned line with an empty `in_span` at its end.
- `\r\n` and `\r` breaks: the lines have no `\r`, and the line of the span equals `LineIndex::position(span.start).line`.
- A non-ASCII character before the span: `before_span` holds it whole.
- A span past the end of the text, and a span inside a multi-byte character: `SpanOutsideTextError`.

`crates/isograph_lsp/src/line_index.rs`: `line_range` of the first line, a middle line, the last line without a break, the empty line after a trailing break, and one past it (`None`); `byte_offset` is unchanged.

`crates/isograph_cli/src/errors.rs`, over `push_report` with ANSI codes removed by `anstream::adapter::strip_str`:

- The block of an error on one line, and the column in `path:line:column`.
- An empty span prints one caret. A span on several lines prints no caret line under a spanned line with no spanned text.
- A tab before the span is a tab in the caret line. A multi-byte character before the span is one space.
- The unstripped block wraps the location and each run of spanned text and of carets in their codes.

`crates/isograph_cli/src/compile.rs`: `project_errors` of a broken file has, for each report, an excerpt whose spanned text equals the text of the error's span. The existing test that compares reports with the LSP diagnostics compares range and message, as today.

`crates/ts_graphql_react_isograph_cli/tests/cli.rs`, the tests of compiler-errors.md changes 6 and 7: stdout is piped, so it is plain. `errors_with_the_daemon_stopped_starts_it_and_prints_the_error` asserts the block above for `src/a.ts` (the location line, the source line, the caret line under the space, a blank line), then `1 error`. `errors_are_sorted_by_path_then_line` reads the first line of each block.

## Changes in order

This is one change after compiler-errors.md changes 6 and 7.

1. `LineIndex::line_range`, with `byte_offset` calling it.
2. `Excerpt`, `excerpt`, `CompilerErrorReport.excerpt`, `ProjectErrorsError::SpanOutsideText`, `push_report`, and `run` and `run_watch` printing blocks.

## Docs this doc amends

- `compiler-errors.md`: "What the user does" (the output of `isograph errors`), change 6 (`report_lines`, `run` and its tests) and change 7 (`run_watch` and its tests).
- `refactors/pending/tests-only-functionality.md` no longer lists `text_with_carats`; nothing to change there.

## Open questions

1. Where the excerpt is made (decision 1). Options: (a) the daemon cuts it from the text it compiled and sends it as data in the report, and the CLI renders it; (b) the CLI reads the file from disk and renders it; (c) the daemon renders the whole block, with color codes, and the CLI prints it through `anstream`, which removes the codes when stdout is not a terminal. (b) can show text other than the text the error was computed from, when the file changes between the compile and the read, and needs its own line index in the CLI. (c) puts presentation and ANSI codes into the LSP response, which an editor that sends `isograph/errors` would receive too. Held: (a).
2. Restore `text_with_carats`. Options: (a) the new `excerpt` and `push_report` above; (b) restore the deleted file and call it in the daemon with `CaratColor::Plain`, sending the rendered string. (b) numbers lines by `\n` only, so its excerpt disagrees with `path:line:column` in a file with `\r` breaks; prints nothing for an empty span; aligns carets by bytes; and brings back `colored`. Held: (a).
3. An empty span (decision 4). Options: (a) one caret at the position; (b) upstream: no excerpt. Held: (a).
4. Caret alignment (decision 5). Options: (a) one column per character, tabs kept; (b) upstream: one column per byte; (c) the display width of each character, with the `unicode-width` crate (already in `Cargo.lock`), which also aligns wide characters such as CJK and emoji. (c) adds a dependency to `isograph_cli`. Held: (a).
5. Color (decision 6). Options: (a) `anstyle` and `anstream`; (b) restore `colored`, as upstream. (b) decides color from a process-wide setting. Held: (a).
6. The daemon's log. Upstream's watch mode logs every error with its excerpt after each compile. i2's daemon logs `compiled errors=N` (compiler-errors.md change 3), and `isograph errors --watch` is the command that prints errors as they change. Options: (a) keep the count; (b) also log each block at `info` after each compile, without color. (b) writes every error into the log file on every compile, including errors that did not change. Held: (a).
7. The format of a block (decision 7). Options: (a) compiler-errors.md's first line, then the excerpt, a blank line between blocks, and the count; (b) upstream's: "Error when compiling.", then each diagnostic as the message, the location on its own line, the excerpt, blank lines between, and "Compilation took X.". Held: (a).
8. `SpanOutsideText`. A span that is not inside its text is a broken invariant of the parser and the memos: the error and the text come from one database state. Options: (a) a variant of `ProjectErrorsError`, so `isograph errors` exits 2 with a message that names the file; (b) a panic in the daemon. `AGENTS.md` asks that a panic be raised with the user; (a) needs no panic. Held: (a).
9. One change or two. Options: (a) a change after compiler-errors.md changes 6 and 7, as above; (b) fold it into changes 6 and 7 before they are implemented, so that `report_lines` is never written. Not decided by this doc.
