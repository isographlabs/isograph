use std::collections::BTreeSet;

use common_lang_types::{AbsolutePath, DiagnosticResult, RelativePathToSourceFile};
use isograph_compiler::{ArtifactFolder, ClientId};
use prelude::Postfix;

use crate::timer::TimerPayload;

#[derive(Clone, Debug)]
pub struct LspRequest {
    pub client: ClientId,
    pub request: lsp_server::Request,
}

#[derive(Clone, Debug)]
pub struct LspNotification {
    pub client: ClientId,
    pub notification: lsp_server::Notification,
}

#[derive(Clone, Debug)]
pub struct LspResponse {
    pub client: ClientId,
    pub response: lsp_server::Response,
}

#[derive(Clone, Debug)]
pub enum LspEvent {
    Request(LspRequest),
    Notification(LspNotification),
    Response(LspResponse),
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(tag = "kind")]
pub enum InternalEvent {
    Quit,
}

#[derive(Clone, Debug)]
pub struct LiveSession {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub capabilities: lsp_types::ClientCapabilities,
    /// Each subscriber can receive its initial report between two compiles.
    pub(crate) errors_subscription: Option<Vec<crate::compile::CompilerErrorReport>>,
    pub published_diagnostics: crate::diagnostics::PublishedDiagnostics,
}

#[derive(Debug, Default)]
pub struct LiveSessions(pub std::collections::BTreeMap<ClientId, LiveSession>);

#[derive(Debug, PartialEq, Eq)]
pub struct AfterCompute {
    client: ClientId,
    id: lsp_server::RequestId,
}

impl AfterCompute {
    pub fn client(&self) -> ClientId {
        self.client
    }
}

impl LiveSessions {
    pub fn reply(&self, client: ClientId, id: lsp_server::RequestId) -> Option<AfterCompute> {
        self.0
            .contains_key(&client)
            .to_option()
            .map(|()| AfterCompute { client, id })
    }

    pub fn after_compute(
        &self,
        after: AfterCompute,
        body: Result<serde_json::Value, lsp_server::ResponseError>,
    ) -> Option<crate::effect::SendLspResponseEffect> {
        let sender = self.0.get(&after.client)?.sender.clone();
        let (result, error) = match body {
            Ok(value) => (value.wrap_some(), None),
            Err(error) => (None, error.wrap_some()),
        };
        tracing::debug!(
            client = after.client.0,
            id = %after.id,
            error_code = error.as_ref().map(|error| error.code),
            "LSP response to client"
        );
        crate::effect::SendLspResponseEffect {
            sender,
            response: lsp_server::Response {
                id: after.id,
                result,
                error,
            },
        }
        .wrap_some()
    }
}

#[derive(Clone, Debug)]
pub struct ClientStartedEvent {
    pub client: ClientId,
    pub session: LiveSession,
}

#[derive(Clone, Debug)]
#[expect(clippy::large_enum_variant)]
pub enum ClientConnectionEvent {
    Started(ClientStartedEvent),
    Gone(ClientId),
}

/// A request that is answered from the files on disk.
#[derive(Debug)]
pub enum ProjectRequest {
    Compile(AfterCompute),
    Errors(AfterCompute),
    Graph(AfterCompute),
}

/// The project on disk at one moment after `request` arrived.
#[derive(Debug)]
pub(crate) struct ProjectReadEvent {
    pub request: ProjectRequest,
    pub read: Result<ConfigChangedEvent, crate::watch::ReadProjectError>,
}

#[derive(Debug)]
pub(crate) struct ArtifactsReplacedEvent {
    pub request: AfterCompute,
    pub result: Result<(), crate::write_artifacts::WriteArtifactsError>,
}

/// From the watcher, which reports the writes of the daemon too.
#[derive(Debug)]
pub struct ArtifactsChangedEvent {
    pub folder: ArtifactFolder,
    /// The path of the folder stands for everything in it.
    pub paths: BTreeSet<AbsolutePath>,
}

/// Another program changed this generated file in the same way after each of
/// the last writes, so the writer stopped.
#[derive(Debug)]
pub struct ArtifactCycleEvent {
    pub path: AbsolutePath,
    /// The version of the refused write.
    pub version: crate::state::ProjectVersion,
}

#[derive(Debug, derive_more::From)]
#[expect(clippy::large_enum_variant)]
pub enum IsographEvent {
    #[from]
    Lsp(LspEvent),
    #[from]
    Internal(InternalEvent),
    #[from]
    DiskScan(DiskScanEvent),
    #[from]
    ConfigChanged(ConfigChangedEvent),
    #[from]
    ProjectRead(ProjectReadEvent),
    #[from]
    ArtifactsReplaced(ArtifactsReplacedEvent),
    #[from]
    ArtifactsChanged(ArtifactsChangedEvent),
    /// The artifact folder is not as the last write left it.
    ArtifactsDiffer,
    #[from]
    ArtifactCycle(ArtifactCycleEvent),
    #[from]
    ClientConnection(ClientConnectionEvent),
    #[from]
    Timer(freddie_timer::TimerFired<TimerPayload>),
}

/// A new version of the config, of the source files that its globs match and of
/// the files that its plugins need.
#[derive(Clone, Debug)]
pub struct ConfigChangedEvent {
    pub config: isograph_compiler::ConfigFile,
    /// The text of the last config without an error. `None` if every version
    /// had one.
    pub last_valid: Option<isograph_compiler::ConfigText>,
    /// The files of `last_valid`, or those of the valid parts of `config`.
    pub scan: DiskScanEvent,
}

#[derive(Clone, Debug, Default)]
pub struct DiskScanEvent {
    /// Relative to the config directory. Only a complete walk proves that
    /// unlisted files disappeared.
    pub complete_subtrees: BTreeSet<RelativePathToSourceFile>,
    /// The text of each file, or the error of reading it.
    pub files: Vec<(RelativePathToSourceFile, DiagnosticResult<String>)>,
}
