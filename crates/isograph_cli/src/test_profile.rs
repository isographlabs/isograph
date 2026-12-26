use std::path::Path;

use common_lang_types::{
    DefinitionLocation, FileSpan, Plugin, PluginName, ProvidedDeclaration,
    RelativePathToSourceFile, relative_path_from_absolute_and_working_directory,
};
use freddie_timer::{TimerEffect, TimerFired, TimerGuard};
use isograph_compiler::{ClientId, CompilationProfile};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use span::Span;

use crate::discover::{absolute_path_for_test, config_path_for_test};
use crate::effect::{IsographEffect, WriteArtifactsEffect};
use crate::state::{IsographState, handle};
use crate::timer::TimerPayload;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

/// The file that the plugin of `PluginTestProfile` provides `Shape` from.
pub(crate) const SHAPES_FILE: &str = "\nMissing";

/// A project with a plugin whose declaration has an error in the second line of
/// `shapes.ts`.
pub(crate) struct PluginTestProfile;

impl CompilationProfile for PluginTestProfile {
    type HostLanguage = TypeScriptHostLanguage;

    const PLUGINS: &'static [Plugin] = &[Plugin {
        name: PluginName("shapes"),
        declarations: |_| {
            let mut declaration = ProvidedDeclaration::new(DefinitionLocation {
                path: source_path("shapes.ts"),
                span: FileSpan(Span::new(1, 8)),
            });
            declaration.push("struct Shape(Missing)");
            (declaration.wrap_vec(), Vec::new())
        },
    }];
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

pub(crate) fn assigned_client(effects: &[IsographEffect]) -> ClientId {
    effects
        .iter()
        .find_map(|effect| match effect {
            IsographEffect::AssignClientId(assign) => assign.client.wrap_some(),
            _ => None,
        })
        .expect("the effects assign a client")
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
