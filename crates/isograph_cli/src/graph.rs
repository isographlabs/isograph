use std::io::{self, Write};
use std::process::ExitCode;

use isograph_compiler::{ClientId, CompilationProfile};
use prelude::Postfix;

use crate::ConfigFlag;
use crate::compile::client_with_same_files;
use crate::lsp_client::{self, RequestError};
use crate::lsp_request_dispatch::{ResponseBody, response_value, runtime_error_body};
use crate::mermaid::{Diagram, mermaid};
use crate::state::IsographState;

/// Returns a diagram of the files that are on disk when the request arrives.
/// The text of a file that the client has open is the text of its editor.
pub(crate) enum GraphRequest {}

impl lsp_types::request::Request for GraphRequest {
    type Params = ();
    type Result = Diagram;
    const METHOD: &'static str = "isograph/graph";
}

pub(crate) fn graph<TProfile: CompilationProfile>(
    state: &IsographState<TProfile>,
    client: ClientId,
) -> ResponseBody {
    let diagram = mermaid(state.db.reference(), client_with_same_files(state, client));
    response_value::<GraphRequest>(diagram)
        .map_or_else(runtime_error_body, serde_json::Value::wrap_ok)
}

#[derive(Debug, thiserror::Error)]
enum GraphCommandError {
    #[error("{0}")]
    Request(#[from] RequestError),
    #[error("could not decode the graph: {0}")]
    Decode(#[from] serde_json::Error),
    #[error("could not print the graph: {0}")]
    Print(#[from] io::Error),
}

#[expect(clippy::print_stderr)]
pub(crate) fn run(id: &ConfigFlag) -> ExitCode {
    match print_graph(id) {
        Ok(diagram) => {
            if let Some(warning) = diagram.limit_warning() {
                eprintln!("{warning}");
            }
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn print_graph(id: &ConfigFlag) -> Result<Diagram, GraphCommandError> {
    let (_, graph) = lsp_client::request::<GraphRequest>(id.config.as_deref())?;
    let diagram = serde_json::from_value::<Diagram>(graph)?;
    io::stdout().write_all(diagram.text.as_bytes())?;
    diagram.wrap_ok()
}
