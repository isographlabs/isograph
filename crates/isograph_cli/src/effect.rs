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
    WriteProvidedFiles(WriteProvidedFilesEffect),
    /// Reads the config and the source files.
    ReadProject(crate::event::ProjectRequest),
}

/// Posts `ArtifactsDiffer` if something at or below `paths` is not as the last
/// write left it.
#[derive(Debug)]
pub struct CompareArtifactsEffect {
    pub folder: isograph_compiler::ArtifactFolder,
    /// The path of the folder stands for everything in it.
    pub paths: std::collections::BTreeSet<common_lang_types::AbsolutePath>,
}

/// Makes the folder hold exactly `files`.
#[derive(Debug)]
pub struct WriteArtifactsEffect {
    pub folder: isograph_compiler::ArtifactFolder,
    pub files: crate::state::ArtifactFiles,
    pub version: crate::state::ProjectVersion,
    /// Waits for the files. Its write first compares the whole folder.
    pub request: Option<crate::event::AfterCompute>,
}

/// Writes the iso files that the compiler provides, and leaves the other files
/// of the folder as they are.
#[derive(Debug)]
pub struct WriteProvidedFilesEffect {
    pub folder: isograph_compiler::ArtifactFolder,
    pub files: crate::state::ArtifactFiles,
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
