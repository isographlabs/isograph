use std::collections::BTreeSet;
use std::path::Path;

use common_lang_types::{
    DefinitionLocation, Diagnostic, FileSpan, Plugin, PluginName, PluginPath, ProvidedDeclarations,
    RelativePathToSourceFile, relative_path_from_absolute_and_working_directory,
};
use freddie_timer::{TimerEffect, TimerFired, TimerGuard};
use isograph_compiler::{ClientId, CompilationProfile, ConfigFile, ConfigText, IsographDb};
use isograph_extract_typescript::{NpmPackage, TypeScriptHostLanguage};
use pico::Database;
use prelude::Postfix;
use span::Span;

use crate::discover::{ProjectFiles, absolute_path_for_test, config_path_for_test};
use crate::effect::{IsographEffect, WriteArtifactsEffect};
use crate::event::{
    ClientConnectionEvent, ClientStartedEvent, ConfigChangedEvent, DiskScanEvent, IsographEvent,
    LiveSession,
};
use crate::state::{IsographState, handle};
use crate::timer::TimerPayload;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

/// Provides the text of `shapes.ts`. Each `?` in it is an error.
const SHAPES: Plugin<NpmPackage> = Plugin {
    name: PluginName("shapes"),
    library: NpmPackage("shapes"),
    files: |_| PluginPath("shapes.ts".to_owned()).wrap_vec().wrap_ok(),
    declarations: |_, files, _| ProvidedDeclarations {
        iso_text: files.iter().map(|file| file.contents).collect(),
        errors: files
            .iter()
            .flat_map(|file| {
                file.contents.match_indices('?').map(|(start, mark)| {
                    let span = FileSpan(Span::from_usize(start, start + mark.len()));
                    let path = file.path;
                    Diagnostic::new("This is not a shape.", DefinitionLocation { path, span })
                })
            })
            .collect(),
        ..Default::default()
    },
};

/// A project that uses the plugin `shapes`, with this text of `shapes.ts`.
pub(crate) fn state_with_shapes(shapes: &str) -> IsographState<TestProfile> {
    let config_path = config_path_for_test(Path::new("/tmp/proj"));
    let mut state = IsographState::new(config_path, ClientId(0), &[SHAPES]);
    state.db.set(ConfigFile::Readable(ConfigText::Json(
        r#"{ "source_files": ["**"], "plugins": { "shapes": null } }"#.to_owned(),
    )));
    state
        .db
        .insert_disk_file(source_path("shapes.ts"), shapes.to_owned());
    state
}

/// The event for the first config of the project `/tmp/proj`, without plugins.
pub(crate) fn first_config(config: ConfigFile, scan: DiskScanEvent) -> ConfigChangedEvent {
    let directory = config_path_for_test(Path::new("/tmp/proj")).directory();
    let files = ProjectFiles::new::<()>(config.reference(), None, directory, &[]);
    ConfigChangedEvent {
        config,
        last_valid: files.last_valid,
        scan,
    }
}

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
