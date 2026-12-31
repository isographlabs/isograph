use freddie_timer::TimerEffect;

use crate::timer::TimerPayload;

#[derive(Debug)]
pub struct SendLspResponseEffect {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub response: lsp_server::Response,
}

#[derive(Debug)]
pub struct RefreshSemanticTokensEffect {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub request: lsp_server::Request,
}

#[derive(Debug)]
pub enum IsographEffect {
    Kill,
    SendLspResponse(Box<SendLspResponseEffect>),
    PublishDiagnostics(Box<PublishDiagnosticsEffect>),
    RefreshSemanticTokens(Box<RefreshSemanticTokensEffect>),
    Timer(TimerEffect<TimerPayload>),
    CompareArtifacts(CompareArtifactsEffect),
    WriteArtifacts(WriteArtifactsEffect),
    WriteBuiltIns(WriteBuiltInsEffect),
    ReadProject(crate::event::ProjectRequest),
}

#[derive(Debug)]
pub struct CompareArtifactsEffect {
    pub folder: isograph_compiler::ArtifactFolder,
    /// The path of the folder stands for everything in it.
    pub paths: std::collections::BTreeSet<common_lang_types::AbsolutePath>,
}

#[derive(Debug)]
pub struct WriteArtifactsEffect {
    pub folder: isograph_compiler::ArtifactFolder,
    pub files: crate::state::ArtifactFiles,
    pub version: crate::state::ProjectVersion,
    pub request: Option<crate::event::AfterCompute>,
}

#[derive(Debug)]
pub struct WriteBuiltInsEffect {
    pub folder: isograph_compiler::ArtifactFolder,
    pub file: (isograph_compiler::ArtifactPath, String),
    pub version: crate::state::ProjectVersion,
}

#[derive(Debug)]
pub struct PublishDiagnosticsEffect {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub notifications: Vec<lsp_server::Notification>,
}

pub fn no_effects() -> Vec<IsographEffect> {
    Vec::new()
}
