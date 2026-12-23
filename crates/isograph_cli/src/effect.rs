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
    WriteArtifacts(Box<WriteArtifactsEffect>),
    /// Reads the generated files in the folder, or deletes the folder if it
    /// holds anything else.
    ReadArtifactFiles(ReadArtifactFilesEffect),
    /// Reads the config and the source files for a compile request.
    ReadProject(crate::event::AfterCompute),
    ReplaceArtifacts(ReplaceArtifactsEffect),
}

#[derive(Debug)]
pub struct ReadArtifactFilesEffect {
    pub folder: crate::state::ArtifactFolder,
    /// The writes that come before the read.
    pub write_count: crate::state::ArtifactWriteCount,
}

/// Makes the folder hold exactly `files`, whatever it holds now.
#[derive(Debug)]
pub struct ReplaceArtifactsEffect {
    /// Includes this write.
    pub write_count: crate::state::ArtifactWriteCount,
    pub folder: crate::state::ArtifactFolder,
    pub files: Vec<(isograph_compiler::ArtifactPath, String)>,
    /// The compile request that waits for the files.
    pub request: crate::event::AfterCompute,
}

#[derive(Debug)]
pub struct WriteArtifactsEffect {
    /// Includes this write.
    pub write_count: crate::state::ArtifactWriteCount,
    pub folder: crate::state::ArtifactFolder,
    pub changes: ArtifactChanges,
}

#[derive(Debug, PartialEq, Eq)]
pub struct ArtifactChanges {
    pub writes: std::collections::BTreeMap<isograph_compiler::ArtifactPath, String>,
    pub deletes: std::collections::BTreeSet<isograph_compiler::ArtifactPath>,
}

#[derive(Debug)]
pub struct PublishDiagnosticsEffect {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub notifications: Vec<lsp_server::Notification>,
}

pub fn no_effects() -> Vec<IsographEffect> {
    Vec::new()
}
