use std::io::{self, Write};
use std::process::ExitCode;

use isograph_compiler::{ClientId, CompilationProfile};
use prelude::Postfix;

use crate::ConfigFlag;
use crate::compile::client_with_same_files;
use crate::diagram::{Diagram, diagram};
use crate::graphviz::graphviz;
use crate::lsp_client::{self, RequestError};
use crate::lsp_request_dispatch::{ResponseBody, response_value, runtime_error_body};
use crate::mermaid::{limit_warning, mermaid};
use crate::state::IsographState;

#[derive(clap::Args, Debug)]
pub(crate) struct GraphArgs {
    #[command(flatten)]
    pub id: ConfigFlag,

    /// The language of the diagram.
    #[arg(long, value_enum, default_value_t = GraphFormat::Mermaid)]
    pub format: GraphFormat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
pub(crate) enum GraphFormat {
    Mermaid,
    Graphviz,
}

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
    let diagram = diagram(state.db.reference(), client_with_same_files(state, client));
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
pub(crate) fn run(args: &GraphArgs) -> ExitCode {
    match print_graph(args) {
        Ok(warning) => {
            if let Some(warning) = warning {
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

/// Returns a warning when the format is Mermaid and Mermaid does not draw the
/// graph by default.
fn print_graph(GraphArgs { id, format }: &GraphArgs) -> Result<Option<String>, GraphCommandError> {
    let (_, graph) = lsp_client::request::<GraphRequest>(id.config.as_deref())?;
    let diagram = serde_json::from_value::<Diagram>(graph)?;
    let (text, warning) = match format {
        GraphFormat::Mermaid => {
            let text = mermaid(diagram.reference()).to_string();
            let warning = limit_warning(text.as_str(), diagram.arrows().len());
            (text, warning)
        }
        GraphFormat::Graphviz => (graphviz(diagram.reference()).to_string(), None),
    };
    io::stdout().write_all(text.as_bytes())?;
    warning.wrap_ok()
}
