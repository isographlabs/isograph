use std::io::{self, BufReader, Write};
use std::path::Path;
use std::process::ExitCode;

use lsp_types::request::Request;
use prelude::Postfix;

use crate::ConfigFlag;
use crate::compile::{CompilerErrorReport, IsographErrorsRequest};
use crate::lsp_client::{self, LspClientError, LspError};

#[derive(clap::Args, Debug)]
pub(crate) struct ErrorsArgs {
    #[command(flatten)]
    id: ConfigFlag,
}

#[derive(Debug, thiserror::Error)]
enum ErrorsCommandError {
    #[error("{0}")]
    Connect(#[from] LspError),
    #[error("{0}")]
    Client(#[from] LspClientError),
    #[error("the daemon answered isograph/errors with no result")]
    NoResult,
    #[error("could not decode compiler errors: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("could not read the current directory: {0}")]
    CurrentDir(io::Error),
    #[error("could not print compiler errors: {0}")]
    Print(#[from] io::Error),
}

#[expect(clippy::print_stderr)]
pub(crate) fn run(args: &ErrorsArgs) -> ExitCode {
    run_inner(args).unwrap_or_else(|error| {
        eprintln!("{error}");
        ExitCode::from(2)
    })
}

fn run_inner(args: &ErrorsArgs) -> Result<ExitCode, ErrorsCommandError> {
    let cwd = std::env::current_dir()
        .and_then(|cwd| cwd.canonicalize())
        .map_err(ErrorsCommandError::CurrentDir)?;
    let (mut writer, stream) = lsp_client::connect(args.id.config.as_deref())?;
    let mut reader = BufReader::new(stream);
    lsp_client::initialize(&mut writer, &mut reader)?;

    let id = lsp_server::RequestId::from(2);
    lsp_server::Message::Request(lsp_server::Request {
        id: id.clone(),
        method: IsographErrorsRequest::METHOD.to_owned(),
        params: serde_json::Value::Null,
    })
    .write(&mut writer)
    .map_err(LspClientError::Write)?;
    let result = lsp_client::read_response(&mut reader, id.reference())?
        .ok_or(ErrorsCommandError::NoResult)?;
    let reports = serde_json::from_value::<Vec<CompilerErrorReport>>(result)?;
    print_reports(reports.as_slice(), cwd.as_path())?;
    if reports.is_empty() {
        ExitCode::SUCCESS.wrap_ok()
    } else {
        ExitCode::FAILURE.wrap_ok()
    }
}

fn print_reports(reports: &[CompilerErrorReport], cwd: &Path) -> io::Result<()> {
    let mut out = io::stdout().lock();
    reports.iter().try_for_each(|report| {
        let path =
            pathdiff::diff_paths(report.path.as_path(), cwd).unwrap_or_else(|| report.path.clone());
        writeln!(
            out,
            "{}:{}:{}: {}",
            path.display(),
            report.range.start.line + 1,
            report.range.start.character + 1,
            report.message
        )
    })?;
    match reports.len() {
        1 => writeln!(out, "1 error"),
        n => writeln!(out, "{n} errors"),
    }
}
