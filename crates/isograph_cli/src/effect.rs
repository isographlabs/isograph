use freddie_timer::TimerEffect;

use crate::timer::TimerPayload;

pub struct SideEffectToken {
    _not_send: std::marker::PhantomData<*const ()>,
}

impl SideEffectToken {
    pub(crate) fn mint() -> Self {
        Self {
            _not_send: std::marker::PhantomData,
        }
    }
}

pub struct SendLspResponseEffect {
    pub send: Box<dyn FnOnce(&SideEffectToken) + Send>,
}

impl std::fmt::Debug for SendLspResponseEffect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("SendLspResponseEffect")
    }
}

#[derive(Debug)]
pub struct AssignClientIdEffect {
    pub assign: crossbeam::channel::Sender<isograph_compiler::ClientId>,
    pub client: isograph_compiler::ClientId,
}

#[derive(Debug)]
pub enum IsographEffect {
    LogHelloWorld,
    Kill,
    SendLspResponse(Box<SendLspResponseEffect>),
    PublishDiagnostics(Box<PublishDiagnosticsEffect>),
    AssignClientId(AssignClientIdEffect),
    Timer(TimerEffect<TimerPayload>),
    CompareArtifacts(CompareArtifactsEffect),
    WriteArtifacts(WriteArtifactsEffect),
    WriteBuiltIns(WriteBuiltInsEffect),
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

/// Writes the file of the built-in entities, and leaves the other files of the
/// folder as they are.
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
