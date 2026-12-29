use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use common_lang_types::{
    RelativePathToSourceFile, SelectableName, relative_path_from_absolute_and_working_directory,
};
use freddie_timer::{TimerEffect, TimerFired, TimerGuard};
use isograph_compiler::{
    ClientId, CompilationProfile, Field, FieldOwner, IsographDb, Plugin, Plugins,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;

use crate::discover::{absolute_path_for_test, config_path_for_test};
use crate::effect::{IsographEffect, WriteArtifactsEffect};
use crate::event::{
    ClientConnectionEvent, ClientStartedEvent, DiskScanEvent, IsographEvent, LiveSession,
};
use crate::state::{IsographState, handle};
use crate::timer::TimerPayload;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

/// The config is the path of the file of the plugin.
#[derive(Debug)]
struct FilePlugin;

impl Plugin<TypeScriptHostLanguage> for FilePlugin {
    const NAME: &'static str = "file";

    type Config = PathBuf;

    fn files(config: &PathBuf) -> Vec<PathBuf> {
        config.clone().wrap_vec()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &PathBuf,
        _: FieldOwner,
        _: SelectableName,
    ) -> Option<Field<TypeScriptHostLanguage>> {
        None
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &PathBuf,
        _: FieldOwner,
    ) -> Vec<SelectableName> {
        Vec::new()
    }
}

pub(crate) const PLUGINS: Plugins<TestProfile> = &[&FilePlugin];

/// Returns the timer that `guard` belongs to.
pub(crate) fn armed_timer<'a>(
    effects: &'a [IsographEffect],
    guard: Option<&TimerGuard>,
) -> &'a TimerEffect<TimerPayload> {
    effects
        .iter()
        .find_map(|effect| match effect {
            IsographEffect::Timer(timer) => timer.event.trigger_if_matching(guard).map(|_| timer),
            _ => None,
        })
        .expect("the effects contain the timer of the guard")
}

pub(crate) fn assert_diagnostics_timers(
    state: &IsographState<TestProfile>,
    effects: &[IsographEffect],
) {
    armed_timer(
        effects,
        state.timers.guard(TimerPayload::DiagnosticsDebounce),
    );
    armed_timer(
        effects,
        state.timers.guard(TimerPayload::ProjectDiagnosticsDebounce),
    );
}

pub(crate) fn diagnostics_capabilities() -> lsp_types::ClientCapabilities {
    lsp_types::ClientCapabilities {
        text_document: lsp_types::TextDocumentClientCapabilities {
            publish_diagnostics: lsp_types::PublishDiagnosticsClientCapabilities::default()
                .wrap_some(),
            ..Default::default()
        }
        .wrap_some(),
        ..Default::default()
    }
}

/// Starts a session whose ID neither another session nor the compiler has.
pub(crate) fn start_session(
    state: &mut IsographState<TestProfile>,
    sender: crossbeam::channel::Sender<lsp_server::Message>,
    capabilities: lsp_types::ClientCapabilities,
) -> (ClientId, Vec<IsographEffect>) {
    let last = state.live_sessions.0.keys().next_back().copied();
    let client = ClientId(last.unwrap_or(state.compile_input().client).0 + 1);
    let started = ClientConnectionEvent::Started(ClientStartedEvent {
        client,
        session: LiveSession {
            sender,
            capabilities,
            errors_subscription: None,
            published_diagnostics: Default::default(),
            next_daemon_request: 0,
        },
    });
    (client, handle(state, started.to()))
}

pub(crate) fn written(effects: Vec<IsographEffect>) -> WriteArtifactsEffect {
    effects
        .into_iter()
        .find_map(|effect| match effect {
            IsographEffect::WriteArtifacts(write) => write.wrap_some(),
            _ => None,
        })
        .expect("the effects write the artifacts")
}

/// Fires a timer and returns the effects without the timers of the garbage
/// collection.
pub(crate) fn fire_timer(
    state: &mut IsographState<TestProfile>,
    event: TimerFired<TimerPayload>,
) -> Vec<IsographEffect> {
    handle(state, event.to())
        .into_iter()
        .filter(|effect| !matches!(effect, IsographEffect::Timer(_)))
        .collect()
}

pub(crate) fn source_path(path: &str) -> RelativePathToSourceFile {
    let directory = config_path_for_test(Path::new("/tmp/proj")).directory();
    let path = absolute_path_for_test(directory.as_path().join(path));
    relative_path_from_absolute_and_working_directory(directory, path.reference())
        .expect("the test path is UTF-8")
}

/// What the watcher posts for a file whose text changed.
pub(crate) fn file_saved(path: &str, text: &str) -> IsographEvent {
    DiskScanEvent {
        complete_subtrees: BTreeSet::new(),
        files: (source_path(path), text.to_owned().wrap_ok()).wrap_vec(),
    }
    .to()
}

/// What the watcher posts for a file or a folder that was deleted.
pub(crate) fn path_deleted(path: &str) -> IsographEvent {
    DiskScanEvent {
        complete_subtrees: BTreeSet::from([source_path(path)]),
        files: Vec::new(),
    }
    .to()
}

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    db.set(config_path_for_test(Path::new("/tmp/proj")).directory());
    for (path, contents) in files {
        db.insert_disk_file(source_path(path), contents.dereference().to_owned());
    }
    db
}
