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

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize, derive_more::From)]
#[serde(tag = "kind", content = "value")]
pub enum InternalEvent {
    HelloWorld,
    Quit,
    DiskChanged(DiskChanged),
}

#[derive(Clone, Debug)]
pub struct LiveSession {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub capabilities: lsp_types::ClientCapabilities,
    /// Each subscriber can receive its initial report between two compiles.
    pub(crate) errors_subscription: Option<Vec<crate::compile::CompilerErrorReport>>,
    pub published_diagnostics: crate::diagnostics::PublishedDiagnostics,
    pub outstanding: std::collections::BTreeSet<lsp_server::RequestId>,
}

#[derive(Debug, Default)]
pub struct LiveSessions(pub std::collections::BTreeMap<ClientId, LiveSession>);

pub struct BeforeCompute {
    client: ClientId,
    id: lsp_server::RequestId,
}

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
    pub fn reply(&mut self, client: ClientId, id: lsp_server::RequestId) -> Option<BeforeCompute> {
        let session = self.0.get_mut(&client)?;
        session.outstanding.insert(id.clone());
        BeforeCompute { client, id }.wrap_some()
    }

    pub fn before_compute(&mut self, before: BeforeCompute) -> Option<AfterCompute> {
        let session = self.0.get_mut(&before.client)?;
        if !session.outstanding.contains(&before.id) {
            return None;
        }
        AfterCompute {
            client: before.client,
            id: before.id,
        }
        .wrap_some()
    }

    #[expect(clippy::type_complexity)]
    pub fn after_compute(
        &mut self,
        after: AfterCompute,
        body: Result<serde_json::Value, lsp_server::ResponseError>,
    ) -> Option<Box<dyn FnOnce(&crate::effect::SideEffectToken) + Send>> {
        let session = self.0.get_mut(&after.client)?;
        if !session.outstanding.remove(&after.id) {
            return None;
        }
        let sender = session.sender.clone();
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
        let message = lsp_server::Message::Response(lsp_server::Response {
            id: after.id,
            result,
            error,
        });
        let send: Box<dyn FnOnce(&crate::effect::SideEffectToken) + Send> =
            (move |_token: &crate::effect::SideEffectToken| {
                let _ = sender.send(message);
            })
            .boxed();
        send.wrap_some()
    }
}

#[derive(Clone, Debug)]
pub struct ClientStartedEvent {
    pub session: LiveSession,
    pub assign: crossbeam::channel::Sender<ClientId>,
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

/// A new version of the config, and of the source files that its globs match.
#[derive(Clone, Debug)]
pub struct ConfigChangedEvent {
    pub config: isograph_compiler::ConfigFile,
    /// Empty if the config is invalid.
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

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum DiskChanged {
    File(DiskFileChanged),
    FolderRemoved(FolderRemoved),
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct DiskFileChanged {
    pub path: AbsolutePath,
    pub presence: Presence,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct FolderRemoved {
    pub path: AbsolutePath,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum Presence {
    Present(String),
    Absent,
}

#[cfg(test)]
mod tests {
    use super::DiskFileChanged;

    #[test]
    fn a_disk_file_changed_with_a_relative_path_is_a_parse_error() {
        let error = serde_json::from_value::<DiskFileChanged>(
            serde_json::json!({ "path": "src/a.ts", "presence": "Absent" }),
        )
        .expect_err("the path is relative");
        assert_eq!(error.to_string(), "src/a.ts is not an absolute path");
    }
}
