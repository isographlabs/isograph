use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use common_lang_types::AbsolutePath;
use lsp_types::notification::Notification;
use lsp_types::request::Request;
use prelude::Postfix;

use crate::ConfigFlag;
use crate::compile::{
    CompileRequest, CompilerErrorReport, ErrorLocation, ErrorsChangedNotification,
    IsographErrorsRequest, WatchErrorsRequest,
};
use crate::excerpt::Excerpt;
use crate::lsp_client::{self, LspClientError, RequestError};

#[derive(clap::Args, Debug)]
pub(crate) struct ErrorsArgs {
    #[command(flatten)]
    pub id: ConfigFlag,

    /// Keep printing diagnostics whenever the list changes.
    #[arg(long)]
    watch: bool,
}

#[derive(Debug, thiserror::Error)]
enum ErrorsCommandError {
    #[error("{0}")]
    Request(#[from] RequestError),
    #[error("the daemon closed the connection")]
    Closed,
    #[error("could not decode compiler errors: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("could not read the current directory: {0}")]
    CurrentDir(io::Error),
    #[error("could not print compiler errors: {0}")]
    Print(#[from] io::Error),
}

pub(crate) fn run(args: &ErrorsArgs) -> ExitCode {
    exit_code(run_inner(args))
}

pub(crate) fn compile(id: &ConfigFlag) -> ExitCode {
    exit_code(compile_inner(id))
}

#[expect(clippy::print_stderr)]
fn exit_code(result: Result<ExitCode, ErrorsCommandError>) -> ExitCode {
    result.unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::from(2)
    })
}

fn run_inner(args: &ErrorsArgs) -> Result<ExitCode, ErrorsCommandError> {
    let cwd = current_dir()?;
    let (mut reader, reports) = if args.watch {
        request_reports::<WatchErrorsRequest>(args.id.reference())?
    } else {
        request_reports::<IsographErrorsRequest>(args.id.reference())?
    };
    print_reports(reports.as_slice(), cwd.reference())?;
    if args.watch {
        drop(reports);
        loop {
            let reports = read_errors_changed(&mut reader)?;
            writeln!(io::stdout())?;
            print_reports(reports.as_slice(), cwd.reference())?;
        }
    }
    reports_exit_code(reports.as_slice()).wrap_ok()
}

fn compile_inner(id: &ConfigFlag) -> Result<ExitCode, ErrorsCommandError> {
    let cwd = current_dir()?;
    let (_, reports) = request_reports::<CompileRequest>(id)?;
    print_reports(reports.as_slice(), cwd.reference())?;
    reports_exit_code(reports.as_slice()).wrap_ok()
}

fn current_dir() -> Result<AbsolutePath, ErrorsCommandError> {
    std::env::current_dir()
        .and_then(|directory| AbsolutePath::canonicalize(directory.as_path()))
        .map_err(ErrorsCommandError::CurrentDir)
}

fn request_reports<TRequest: Request<Params = (), Result = Vec<CompilerErrorReport>>>(
    id: &ConfigFlag,
) -> Result<(BufReader<TcpStream>, Vec<CompilerErrorReport>), ErrorsCommandError> {
    let (reader, reports) = lsp_client::request::<TRequest>(id.config.as_deref())?;
    (reader, serde_json::from_value(reports)?).wrap_ok()
}

fn read_errors_changed(
    reader: &mut impl BufRead,
) -> Result<Vec<CompilerErrorReport>, ErrorsCommandError> {
    loop {
        let message = lsp_server::Message::read(reader)
            .map_err(|error| RequestError::from(LspClientError::Read(error)))?
            .ok_or(ErrorsCommandError::Closed)?;
        if let lsp_server::Message::Notification(notification) = message
            && notification.method == ErrorsChangedNotification::METHOD
        {
            return serde_json::from_value(notification.params).map_err(ErrorsCommandError::Decode);
        }
    }
}

fn reports_exit_code(reports: &[CompilerErrorReport]) -> ExitCode {
    if reports.is_empty() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn print_reports(reports: &[CompilerErrorReport], cwd: &AbsolutePath) -> io::Result<()> {
    write_reports(&mut anstream::stdout().lock(), reports, cwd)
}

pub(crate) fn write_reports(
    out: &mut impl Write,
    reports: &[CompilerErrorReport],
    cwd: &AbsolutePath,
) -> io::Result<()> {
    reports.iter().try_for_each(|report| {
        let path = displayed_path(cwd, report.path.reference());
        match report.location.reference() {
            Some(location) => {
                write_location(out, path.as_path(), location, report.message.as_str())?;
            }
            None => writeln!(
                out,
                "{LOCATION}{}{LOCATION:#}: {}",
                path.display(),
                report.message
            )?,
        }
        writeln!(out)?;
        report.related_information.iter().try_for_each(|related| {
            write_location(
                out,
                displayed_path(cwd, related.path.reference()).as_path(),
                related.location.reference(),
                related.message.as_str(),
            )?;
            writeln!(out)
        })
    })?;
    match reports.len() {
        1 => writeln!(out, "1 error"),
        n => writeln!(out, "{n} errors"),
    }
}

fn displayed_path(cwd: &AbsolutePath, path: &AbsolutePath) -> PathBuf {
    path.relative_to(cwd)
        .unwrap_or_else(|_| path.as_path().to_owned())
}

fn write_location(
    out: &mut impl Write,
    path: &Path,
    ErrorLocation { range, excerpt }: &ErrorLocation,
    message: &str,
) -> io::Result<()> {
    writeln!(
        out,
        "{LOCATION}{}:{}:{}{LOCATION:#}: {message}",
        path.display(),
        range.start.line + 1,
        range.start.character + 1,
    )?;
    print_excerpt(out, excerpt)
}

const LOCATION: anstyle::Style = anstyle::AnsiColor::BrightBlue.on_default();
const SPANNED: anstyle::Style = anstyle::AnsiColor::BrightRed.on_default();

fn print_excerpt(out: &mut impl Write, excerpt: &Excerpt) -> io::Result<()> {
    excerpt
        .lines_before
        .iter()
        .try_for_each(|line| writeln!(out, "{line}"))?;
    excerpt.spanned_lines.iter().try_for_each(|line| {
        writeln!(
            out,
            "{}{SPANNED}{}{SPANNED:#}{}",
            line.before, line.highlight, line.after
        )?;
        if line.highlight.is_empty() && !excerpt.spanned_lines.tail.is_empty() {
            return ().wrap_ok();
        }
        let indent = line
            .before
            .chars()
            .map(|c| if c == '\t' { '\t' } else { ' ' })
            .collect::<String>();
        let carets = "^".repeat(line.highlight.chars().count().max(1));
        writeln!(out, "{indent}{SPANNED}{carets}{SPANNED:#}")
    })?;
    excerpt
        .lines_after
        .iter()
        .try_for_each(|line| writeln!(out, "{line}"))
}

#[cfg(test)]
mod tests {
    use anstream::StripStream;
    use isograph_compiler::FileSpan;
    use isograph_lsp::LineIndex;
    use prelude::Postfix;
    use span::Span;

    use super::{CompilerErrorReport, ErrorLocation, Excerpt, print_excerpt, write_reports};
    use crate::compile::RelatedReport;
    use crate::discover::absolute_path_for_test;

    #[test]
    fn an_empty_span_after_a_tab_prints_a_tab_and_one_caret() {
        let text = "\tx";
        let span = FileSpan(Span::new(1, 1));
        let excerpt = Excerpt::new(text, LineIndex::new(text).reference(), span)
            .expect("the empty span starts between the tab and x");
        let mut out = StripStream::new(Vec::new());
        print_excerpt(&mut out, excerpt.reference()).expect("writing to a Vec succeeds");
        assert_eq!(out.into_inner(), b"\tx\n\t^\n");
    }

    #[test]
    fn an_error_without_a_location_prints_its_path_and_message() {
        let report = CompilerErrorReport {
            path: absolute_path_for_test("/project/isograph.config.json"),
            message: "The config is not valid".to_owned(),
            location: None,
            related_information: Vec::new(),
        };
        let mut out = StripStream::new(Vec::new());
        write_reports(
            &mut out,
            report.wrap_vec().as_slice(),
            absolute_path_for_test("/project").reference(),
        )
        .expect("writing to a Vec succeeds");
        assert_eq!(
            out.into_inner(),
            b"isograph.config.json: The config is not valid\n\n1 error\n"
        );
    }

    #[test]
    fn a_related_location_is_printed_with_carets_below_its_error() {
        let text = "field User.name";
        let line_index = LineIndex::new(text);
        let span = FileSpan(Span::new(11, 15));
        let report = CompilerErrorReport {
            path: absolute_path_for_test("/project/b.ts"),
            message: "Defined more than once.".to_owned(),
            location: None,
            related_information: RelatedReport {
                path: absolute_path_for_test("/project/a.ts"),
                message: "The earlier declaration.".to_owned(),
                location: ErrorLocation {
                    range: line_index.range(span),
                    excerpt: Excerpt::new(text, line_index.reference(), span)
                        .expect("the span covers name"),
                },
            }
            .wrap_vec(),
        };
        let mut out = StripStream::new(Vec::new());
        write_reports(
            &mut out,
            report.wrap_vec().as_slice(),
            absolute_path_for_test("/project").reference(),
        )
        .expect("writing to a Vec succeeds");
        assert_eq!(
            String::from_utf8(out.into_inner()).expect("the output is UTF-8"),
            "\
b.ts: Defined more than once.

a.ts:1:12: The earlier declaration.
field User.name
           ^^^^

1 error
"
        );
    }
}
