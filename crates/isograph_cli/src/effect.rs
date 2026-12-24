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
    WriteArtifacts(WriteArtifactsEffect),
    /// The next write reads the artifact folder.
    ForgetArtifacts,
    /// Reads the config and the source files for a compile request.
    ReadProject(crate::event::AfterCompute),
}

/// Makes the folder hold exactly `files`.
#[derive(Debug)]
pub struct WriteArtifactsEffect {
    pub folder: crate::state::ArtifactFolder,
    pub files: crate::state::ArtifactFiles,
    pub cause: WriteCause,
}

#[derive(Debug)]
pub enum WriteCause {
    Compile,
    /// Somebody changed these paths, which are relative to the folder.
    ArtifactsChanged(std::collections::BTreeSet<std::path::PathBuf>),
    /// The compile request that waits for the files.
    Request(crate::event::AfterCompute),
}

#[derive(Debug)]
pub struct PublishDiagnosticsEffect {
    pub sender: crossbeam::channel::Sender<lsp_server::Message>,
    pub notifications: Vec<lsp_server::Notification>,
}

pub fn no_effects() -> Vec<IsographEffect> {
    Vec::new()
}
