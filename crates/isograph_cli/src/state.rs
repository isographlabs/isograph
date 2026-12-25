use std::collections::BTreeMap;
use std::ops::ControlFlow;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, RelativePathError, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_compiler::{ArtifactPath, ClientId, CompilationProfile, DiskFile, artifact_folder};
use pico::Database;
use prelude::Postfix;

use crate::diagnostics::{DiagnosticsScope, arm_diagnostics};
use crate::discover::ConfigPath;
use crate::effect::{CompareArtifactsEffect, IsographEffect, no_effects};
use crate::event::{
    ArtifactCycleEvent, ArtifactsChangedEvent, ClientConnectionEvent, ConfigChangedEvent,
    DiskChanged, DiskScanEvent, InternalEvent, IsographEvent, LiveSessions, Presence,
    ProjectReadEvent, ProjectRequest,
};
use crate::timer::{TimerPayload, Timers};

pub use isograph_compiler::IsographDb;

/// A source that returns each `ClientId` only once.
#[derive(Debug, Default)]
pub(crate) struct ClientIdSource(u64);

impl ClientIdSource {
    pub(crate) fn mint(&mut self) -> ClientId {
        let client = ClientId(self.0);
        self.0 += 1;
        client
    }
}

/// Increases with each change of a source file on disk or of the config, and
/// with each compile request.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ProjectVersion(pub(crate) u64);

/// The files of the artifact folder and their text.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArtifactFiles(pub std::collections::BTreeMap<ArtifactPath, String>);

pub struct IsographState<TProfile: CompilationProfile> {
    pub db: IsographDb<TProfile>,
    pub live_sessions: LiveSessions,
    pub(crate) timers: Timers,
    client_ids: ClientIdSource,
    /// No `LiveSession` and no `EditorBuffer` has this `ClientId`, so the
    /// compiler reads only the files on disk.
    compiler_client: ClientId,
    pub(crate) config_path: ConfigPath,
    pub(crate) version: ProjectVersion,
    /// An error of the project while it has the version of the refused write.
    pub(crate) artifact_cycle: Option<ArtifactCycleEvent>,
}

impl<TProfile: CompilationProfile> IsographState<TProfile> {
    pub(crate) fn new(config_path: ConfigPath) -> Self {
        let mut db = IsographDb::default();
        db.set(config_path.directory());
        let mut client_ids = ClientIdSource::default();
        let compiler_client = client_ids.mint();
        Self {
            db,
            live_sessions: LiveSessions::default(),
            timers: Timers::default(),
            client_ids,
            compiler_client,
            config_path,
            version: ProjectVersion::default(),
            artifact_cycle: None,
        }
    }

    #[cfg(test)]
    pub(crate) fn for_test(
        directory: &std::path::Path,
        source_files: &[&str],
        output_directory: &str,
    ) -> Self {
        let mut state = Self::new(crate::discover::config_path_for_test(directory));
        state.db.set(crate::discover::config_for_test(
            source_files,
            output_directory,
        ));
        state
    }

    pub(crate) fn compile_input(&self) -> crate::compile::CompileInput<'_, TProfile> {
        crate::compile::CompileInput {
            db: self.db.reference(),
            client: self.compiler_client,
            config_path: self.config_path.reference(),
            artifact_cycle: self
                .artifact_cycle
                .as_ref()
                .filter(|cycle| cycle.version == self.version)
                .map(|cycle| cycle.path.reference()),
        }
    }
}

pub fn handle<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    event: IsographEvent,
) -> Vec<IsographEffect> {
    match event {
        IsographEvent::Lsp(lsp) => dispatch_lsp(state, lsp),
        IsographEvent::Internal(internal) => handle_internal_event(state, internal),
        IsographEvent::DiskScan(scan) => handle_disk_scan(state, scan),
        IsographEvent::ConfigChanged(change) => handle_config_changed(state, change),
        IsographEvent::ProjectRead(read) => handle_project_read(state, read),
        IsographEvent::ArtifactsReplaced(replaced) => {
            crate::compile::finish_compile_request(state, replaced)
        }
        IsographEvent::ArtifactsChanged(ArtifactsChangedEvent { folder, paths }) => {
            IsographEffect::CompareArtifacts(CompareArtifactsEffect { folder, paths }).wrap_vec()
        }
        // Waits until the folder is quiet. A file that is written while
        // somebody deletes the folder can be deleted without an event.
        IsographEvent::ArtifactsDiffer => state.timers.arm(TimerPayload::CompileDebounce),
        IsographEvent::ArtifactCycle(cycle) => crate::compile::stop_writing(state, cycle),
        IsographEvent::Timer(fired) => handle_timer_fired(state, fired),
        IsographEvent::ClientConnection(client) => handle_client_connection(state, client),
    }
}

fn handle_client_connection<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    event: ClientConnectionEvent,
) -> Vec<IsographEffect> {
    match event {
        ClientConnectionEvent::Started(started) => {
            let client = state.client_ids.mint();
            state.timers.cancel(TimerPayload::IdleShutdown);
            let accepts_diagnostics = crate::diagnostics::diagnostics_capabilities(
                started.session.capabilities.reference(),
            )
            .is_some();
            state.live_sessions.0.insert(client, started.session);
            let assign = IsographEffect::AssignClientId(crate::effect::AssignClientIdEffect {
                assign: started.assign,
                client,
            });
            let timers = if accepts_diagnostics {
                arm_diagnostics(&mut state.timers)
            } else {
                no_effects()
            };
            std::iter::once(assign).chain(timers).collect()
        }
        ClientConnectionEvent::Gone(client) => end_session(state, client),
    }
}

fn end_session<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    client: ClientId,
) -> Vec<IsographEffect> {
    let ended = state.live_sessions.0.remove(&client);
    state.db.remove_editor_buffers_of_client(client);
    if ended.is_some() && state.live_sessions.0.is_empty() {
        state.timers.arm(TimerPayload::IdleShutdown)
    } else {
        no_effects()
    }
}

fn dispatch_lsp<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    lsp: crate::event::LspEvent,
) -> Vec<IsographEffect> {
    match lsp {
        crate::event::LspEvent::Request(incoming) => {
            let client = incoming.client;
            let id = incoming.request.id.clone();
            let Some(before_compute) = state.live_sessions.reply(client, id) else {
                return no_effects();
            };
            dispatch_lsp_request(state, incoming, before_compute)
        }
        crate::event::LspEvent::Notification(notification) => {
            if !state.live_sessions.0.contains_key(&notification.client) {
                return no_effects();
            }
            dispatch_lsp_notification(state, notification)
        }
        crate::event::LspEvent::Response(crate::event::LspResponse {
            client: _client,
            response: _response,
        }) => no_effects(),
    }
}

fn dispatch_lsp_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    incoming: crate::event::LspRequest,
    before: crate::event::BeforeCompute,
) -> Vec<IsographEffect> {
    let Some(after) = state.live_sessions.before_compute(before) else {
        return no_effects();
    };
    if incoming.request.method
        == <lsp_types::request::Shutdown as lsp_types::request::Request>::METHOD
    {
        return shut_down(state, after);
    }
    if incoming.request.method
        == <crate::compile::WatchErrorsRequest as lsp_types::request::Request>::METHOD
    {
        let body = crate::compile::watch_errors(state, after.client(), incoming.request.params);
        return send_errors(state, after, body);
    }
    if incoming.request.method
        == <crate::compile::CompileRequest as lsp_types::request::Request>::METHOD
    {
        return crate::compile::read_project_for_request::<crate::compile::CompileRequest, _>(
            state,
            after,
            incoming.request.params,
            ProjectRequest::Compile,
        );
    }
    if incoming.request.method
        == <crate::compile::IsographErrorsRequest as lsp_types::request::Request>::METHOD
    {
        return crate::compile::read_project_for_request::<crate::compile::IsographErrorsRequest, _>(
            state,
            after,
            incoming.request.params,
            ProjectRequest::Errors,
        );
    }
    if incoming.request.method
        == <crate::graph::GraphRequest as lsp_types::request::Request>::METHOD
    {
        return crate::compile::read_project_for_request::<crate::graph::GraphRequest, _>(
            state,
            after,
            incoming.request.params,
            ProjectRequest::Graph,
        );
    }
    let get_response = || {
        let request = crate::lsp_request_dispatch::LSPRequestDispatch::new(incoming, &state.db)
            .on_request_sync::<lsp_types::request::SemanticTokensFullRequest>(
                crate::adapter::semantic_tokens_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::FoldingRangeRequest>(|db, client, params| {
                let capabilities = state
                    .live_sessions
                    .0
                    .get(client.reference())
                    .and_then(|session| session.capabilities.text_document.as_ref())
                    .and_then(|document| document.folding_range.as_ref());
                crate::adapter::folding_range_response(db, client, params, capabilities)
            })?
            .on_request_sync::<lsp_types::request::Formatting>(
                crate::adapter::formatting_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::WillSaveWaitUntil>(
                crate::adapter::will_save_wait_until_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::HoverRequest>(
                crate::adapter::hover_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::GotoDefinition>(
                crate::adapter::definition_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::DocumentHighlightRequest>(
                crate::adapter::document_highlight_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::CodeActionRequest>(
                crate::adapter::code_action_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::Completion>(
                crate::adapter::completion_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::References>(
                crate::adapter::references_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::PrepareRenameRequest>(
                crate::adapter::prepare_rename_response::<TProfile>,
            )?
            .on_request_sync::<lsp_types::request::Rename>(
                crate::adapter::rename_response::<TProfile>,
            )?
            .request();
        ControlFlow::Continue(request)
    };
    match get_response() {
        ControlFlow::Break(body) => send_lsp_response(&mut state.live_sessions, after, body),
        ControlFlow::Continue(request) => {
            method_not_found(&mut state.live_sessions, after, request)
        }
    }
}

/// Sends the errors of the project and schedules a garbage collection.
fn send_errors<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    after: crate::event::AfterCompute,
    body: crate::lsp_request_dispatch::ResponseBody,
) -> Vec<IsographEffect> {
    let mut effects = send_lsp_response(&mut state.live_sessions, after, body);
    effects.extend(crate::garbage_collection::arm_garbage_collection(state));
    effects
}

pub(crate) fn send_lsp_response(
    sessions: &mut crate::event::LiveSessions,
    after: crate::event::AfterCompute,
    body: crate::lsp_request_dispatch::ResponseBody,
) -> Vec<IsographEffect> {
    let Some(send) = sessions.after_compute(after, body) else {
        return no_effects();
    };
    crate::effect::IsographEffect::SendLspResponse(
        crate::effect::SendLspResponseEffect { send }.boxed(),
    )
    .wrap_vec()
}

fn shut_down<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    after: crate::event::AfterCompute,
) -> Vec<IsographEffect> {
    let client = after.client();
    let mut effects = send_lsp_response(
        &mut state.live_sessions,
        after,
        serde_json::Value::Null.wrap_ok(),
    );
    effects.extend(end_session(state, client));
    effects
}

fn method_not_found(
    sessions: &mut crate::event::LiveSessions,
    after: crate::event::AfterCompute,
    request: lsp_server::Request,
) -> Vec<IsographEffect> {
    send_lsp_response(
        sessions,
        after,
        lsp_server::ResponseError {
            code: lsp_server::ErrorCode::MethodNotFound as i32,
            data: None,
            message: format!("No handler registered for method '{}'", request.method),
        }
        .wrap_err(),
    )
}

fn handle_internal_event<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    internal: InternalEvent,
) -> Vec<IsographEffect> {
    match internal {
        InternalEvent::HelloWorld => IsographEffect::LogHelloWorld.wrap_vec(),
        InternalEvent::Quit => IsographEffect::Kill.wrap_vec(),
        InternalEvent::DiskChanged(change) => handle_disk_changed(state, change),
    }
}

fn handle_timer_fired<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    fired: freddie_timer::TimerFired<TimerPayload>,
) -> Vec<IsographEffect> {
    let Some(payload) = state.timers.remove_fired(fired.reference()) else {
        return no_effects();
    };
    let mut effects = match payload {
        TimerPayload::DiagnosticsDebounce => {
            crate::diagnostics::publish_diagnostics(state, DiagnosticsScope::OpenFiles)
        }
        TimerPayload::ProjectDiagnosticsDebounce => {
            crate::diagnostics::publish_diagnostics(state, DiagnosticsScope::Project)
        }
        TimerPayload::CompileDebounce => crate::compile::compile(state),
        TimerPayload::IdleShutdown => {
            tracing::info!("no client and no source change for the idle period: quitting");
            return IsographEffect::Kill.wrap_vec();
        }
        TimerPayload::GarbageCollection => {
            state.db.run_garbage_collection();
            return no_effects();
        }
    };
    effects.extend(crate::garbage_collection::arm_garbage_collection(state));
    effects
}

fn dispatch_lsp_notification<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    notification: crate::event::LspNotification,
) -> Vec<IsographEffect> {
    let dispatch = || {
        crate::lsp_notification_dispatch::LSPNotificationDispatch::new(notification, state)
            .on_notification_sync::<crate::lsp_socket::IsographEventNotification>(
                on_isograph_event_notification::<TProfile>,
            )?
            .on_notification_sync::<lsp_types::notification::DidOpenTextDocument>(
                crate::adapter::on_did_open::<TProfile>,
            )?
            .on_notification_sync::<lsp_types::notification::DidChangeTextDocument>(
                crate::adapter::on_did_change::<TProfile>,
            )?
            .on_notification_sync::<lsp_types::notification::DidCloseTextDocument>(
                crate::adapter::on_did_close::<TProfile>,
            )?
            .notification();
        ControlFlow::Continue(())
    };
    match dispatch() {
        ControlFlow::Break(effects) => effects,
        ControlFlow::Continue(()) => no_effects(),
    }
}

fn on_isograph_event_notification<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    _client: ClientId,
    internal: InternalEvent,
) -> Vec<IsographEffect> {
    handle_internal_event(state, internal)
}

#[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
#[error("{}: {error}", .path.as_path().display())]
struct DiskChangedPathError {
    path: AbsolutePath,
    error: RelativePathError,
}

fn relative_path_to_source_file(
    state: &IsographDb<impl CompilationProfile>,
    absolute: &AbsolutePath,
) -> Result<RelativePathToSourceFile, DiskChangedPathError> {
    let cwd = *state
        .get_singleton::<CurrentWorkingDirectory>()
        .expect("CurrentWorkingDirectory is interned from the config path before DiskChanged");
    relative_path_from_absolute_and_working_directory(cwd, absolute).map_err(|error| {
        DiskChangedPathError {
            path: absolute.clone(),
            error,
        }
    })
}

fn handle_disk_scan<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    scan: DiskScanEvent,
) -> Vec<IsographEffect> {
    match apply_disk_scan(&mut state.db, scan) {
        DiskScanResult::Changed => schedule_diagnostics_and_compile(state),
        DiskScanResult::Unchanged => no_effects(),
    }
}

enum DiskScanResult {
    Changed,
    Unchanged,
}

fn apply_disk_scan<TProfile: CompilationProfile>(
    db: &mut IsographDb<TProfile>,
    scan: DiskScanEvent,
) -> DiskScanResult {
    let roots = scan.complete_subtrees;
    let files = scan
        .files
        .into_iter()
        .map(|(path, contents)| {
            let updated = contents.wrap_some().filter(|contents| {
                db.try_get(DiskFile::id_for_key(path.reference()))
                    .is_none_or(|old| old.contents != *contents)
            });
            (path, updated)
        })
        .collect::<BTreeMap<_, _>>();
    let removed = if roots.is_empty() {
        Vec::new()
    } else {
        db.get_disk_file_map()
            .tracked()
            .0
            .keys()
            .copied()
            .filter(|path| {
                !files.contains_key(path)
                    && path
                        .ancestors()
                        .any(|ancestor| roots.contains(ancestor.reference()))
            })
            .collect::<Vec<_>>()
    };
    let mut writes = files
        .into_iter()
        .filter_map(|(path, updated)| (path, updated?).wrap_some())
        .peekable();
    if removed.is_empty() && writes.peek().is_none() {
        return DiskScanResult::Unchanged;
    }
    for path in removed {
        db.remove_disk_file(path);
    }
    for (path, contents) in writes {
        db.set_disk_file(path, contents);
    }
    DiskScanResult::Changed
}

fn handle_config_changed<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    change: ConfigChangedEvent,
) -> Vec<IsographEffect> {
    let result = apply_project(&mut state.db, change);
    // The watcher does not report changes in the folder of a previous config,
    // and this config can name that folder again. This event also follows lost
    // file events.
    let compare = artifact_folder(state.db.reference())
        .as_ref()
        .ok()
        .cloned()
        .map(crate::compile::compare_whole_artifact_folder);
    let scheduled = match result {
        DiskScanResult::Unchanged => no_effects(),
        DiskScanResult::Changed => schedule_diagnostics_and_compile(state),
    };
    compare.into_iter().chain(scheduled).collect()
}

fn apply_project<TProfile: CompilationProfile>(
    db: &mut IsographDb<TProfile>,
    ConfigChangedEvent { config, scan }: ConfigChangedEvent,
) -> DiskScanResult {
    let is_same_config = db.get_singleton() == config.reference().wrap_some();
    db.set(config);
    let scanned = apply_disk_scan(db, scan);
    if is_same_config {
        scanned
    } else {
        DiskScanResult::Changed
    }
}

fn handle_project_read<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    event: ProjectReadEvent,
) -> Vec<IsographEffect> {
    let ProjectReadEvent { request, read } = event;
    let project = match read {
        Ok(project) => project,
        Err(error) => {
            let (ProjectRequest::Compile(request)
            | ProjectRequest::Errors(request)
            | ProjectRequest::Graph(request)) = request;
            return crate::compile::fail_request(state, request, error);
        }
    };
    let result = apply_project(&mut state.db, project);
    match request {
        ProjectRequest::Compile(request) => {
            state.version.0 += 1;
            let mut effects = arm_diagnostics(&mut state.timers);
            effects.extend(crate::compile::compile_for_request(state, request));
            effects
        }
        ProjectRequest::Errors(request) => {
            answer_after_read(state, result, request, crate::compile::errors)
        }
        ProjectRequest::Graph(request) => {
            answer_after_read(state, result, request, crate::graph::graph)
        }
    }
}

fn answer_after_read<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    result: DiskScanResult,
    request: crate::event::AfterCompute,
    body: fn(&IsographState<TProfile>, ClientId) -> crate::lsp_request_dispatch::ResponseBody,
) -> Vec<IsographEffect> {
    // The watcher reports the same changes later, and `handle` then finds no
    // difference.
    let mut effects = match result {
        DiskScanResult::Unchanged => no_effects(),
        DiskScanResult::Changed => schedule_diagnostics_and_compile(state),
    };
    let body = body(state, request.client());
    effects.extend(send_lsp_response(&mut state.live_sessions, request, body));
    effects.extend(crate::garbage_collection::arm_garbage_collection(state));
    effects
}

/// Follows each change of a source file on disk or of the config.
fn schedule_diagnostics_and_compile<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    state.version.0 += 1;
    let mut effects = arm_diagnostics(&mut state.timers);
    effects.extend(state.timers.arm(TimerPayload::CompileDebounce));
    effects.extend(state.timers.rearm(TimerPayload::IdleShutdown));
    effects
}

fn handle_disk_changed<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    change: DiskChanged,
) -> Vec<IsographEffect> {
    apply_disk_changed(&mut state.db, change).map_or_else(
        |error| {
            tracing::warn!(%error, "DiskChanged path");
            no_effects()
        },
        |()| schedule_diagnostics_and_compile(state),
    )
}

fn apply_disk_changed<TProfile: CompilationProfile>(
    db: &mut IsographDb<TProfile>,
    change: DiskChanged,
) -> Result<(), DiskChangedPathError> {
    match change {
        DiskChanged::File(change) => {
            let path = relative_path_to_source_file(db, &change.path)?;
            match change.presence {
                Presence::Present(contents) => db.insert_disk_file(path, contents),
                Presence::Absent => db.remove_disk_file(path),
            }
        }
        DiskChanged::FolderRemoved(folder) => {
            let path = relative_path_to_source_file(db, &folder.path)?;
            db.remove_disk_files_from_path(path);
        }
    }
    ().wrap_ok()
}

#[cfg(test)]
mod tests {
    mod code_actions;
    mod lsp_fixtures;

    use std::path::Path;

    use common_lang_types::Diagnostic;
    use intern::Lookup;
    use lsp_types::notification::Notification;
    use lsp_types::request::Request;
    use prelude::Postfix;

    use crate::test_profile::{
        TestProfile, armed_timer, assert_diagnostics_timers, assigned_client,
        diagnostics_capabilities, fire_timer, source_path,
    };
    use crate::timer::TimerPayload;

    use super::{IsographState, handle};
    use crate::diagnostics::PublishedDiagnostics;
    use crate::discover::absolute_path_for_test;
    use crate::effect::IsographEffect;
    use crate::event::{
        ClientConnectionEvent, ClientStartedEvent, DiskChanged, DiskFileChanged, DiskScanEvent,
        FolderRemoved, InternalEvent, IsographEvent, LiveSession, LiveSessions, LspEvent,
        LspNotification, LspResponse, Presence,
    };
    use isograph_compiler::ClientId;
    use pico::Database;
    use std::collections::{HashMap, HashSet};

    fn interned(s: &str) -> common_lang_types::RelativePathToSourceFile {
        source_path(s)
    }

    fn empty() -> IsographState<TestProfile> {
        let mut state = with_config();
        state
            .db
            .remove_singleton::<common_lang_types::CurrentWorkingDirectory>();
        state
    }

    fn with_config() -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], ".")
    }

    fn contents(
        state: &IsographState<TestProfile>,
        path: common_lang_types::RelativePathToSourceFile,
    ) -> Option<&str> {
        isograph_compiler::file_contents(state.db.reference(), state.compiler_client, path)
            .as_deref()
    }

    #[test]
    fn hello_world_returns_log_hello_world() {
        let mut state = empty();
        let effects = handle(&mut state, InternalEvent::HelloWorld.to());
        assert!(matches!(
            effects.as_slice(),
            [IsographEffect::LogHelloWorld]
        ));
    }

    #[test]
    fn timer_fired_on_a_never_armed_state_returns_no_effects() {
        let mut armed = with_config();
        let client_1 = started(&mut armed);
        let effects = handle(&mut armed, did_open(client_1, X_URI, "open"));
        let timer = armed_timer(
            effects.as_slice(),
            armed.timers.guard(TimerPayload::DiagnosticsDebounce),
        )
        .event;
        let mut state = empty();
        let effects = handle(&mut state, timer.to());
        assert!(effects.is_empty());
    }

    #[test]
    fn quit_returns_kill() {
        let mut state = empty();
        let effects = handle(&mut state, InternalEvent::Quit.to());
        assert!(matches!(effects.as_slice(), [IsographEffect::Kill]));
    }

    #[test]
    fn disk_changed_present_interns_a_path_relative_to_the_config() {
        let mut state = with_config();
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Present("export const a = 1;\n".to_owned()),
            }))
            .to(),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert_eq!(
            contents(state.reference(), interned("src/a.ts")),
            "export const a = 1;\n".wrap_some()
        );
    }

    #[test]
    fn disk_changed_present_outside_the_config_dir_is_a_parent_relative_path() {
        let mut state = with_config();
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/other/a.ts"),
                presence: Presence::Present("outside".to_owned()),
            }))
            .to(),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert_eq!(
            contents(state.reference(), interned("../other/a.ts")),
            "outside".wrap_some()
        );
    }

    #[test]
    fn disk_changed_absent_removes_the_relative_path() {
        let mut state = with_config();
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Present("export const a = 1;\n".to_owned()),
            }))
            .to(),
        );
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Absent,
            }))
            .to(),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert!(contents(state.reference(), interned("src/a.ts")).is_none());
    }

    fn started_event(
        sender: crossbeam::channel::Sender<lsp_server::Message>,
        capabilities: lsp_types::ClientCapabilities,
    ) -> IsographEvent {
        let (assign, _assigned) = crossbeam::channel::bounded(1);
        ClientConnectionEvent::Started(ClientStartedEvent {
            session: dummy_session(sender, capabilities),
            assign,
        })
        .to()
    }

    fn start_client(
        state: &mut IsographState<TestProfile>,
        sender: crossbeam::channel::Sender<lsp_server::Message>,
    ) -> ClientId {
        let started = started_event(sender, lsp_types::ClientCapabilities::default());
        assigned_client(handle(state, started).as_slice())
    }

    fn lsp_request(
        client: ClientId,
        id: lsp_server::RequestId,
        method: &str,
        params: serde_json::Value,
    ) -> IsographEvent {
        LspEvent::Request(crate::event::LspRequest {
            client,
            request: lsp_server::Request {
                id,
                method: method.to_owned(),
                params,
            },
        })
        .to()
    }

    fn formatting_params() -> serde_json::Value {
        serde_json::json!({
            "textDocument": { "uri": "file:///tmp/proj/src/x.ts" },
            "options": { "tabSize": 2, "insertSpaces": true }
        })
    }

    #[test]
    fn lsp_request_returns_method_not_found() {
        let mut state = empty();
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = start_client(&mut state, tx);
        let id = lsp_server::RequestId::from(1);
        let effects = handle(
            &mut state,
            lsp_request(
                client,
                id.clone(),
                "textDocument/unsupported",
                serde_json::json!({}),
            ),
        );
        assert_eq!(effects.len(), 1);
        let effect = effects
            .into_iter()
            .next()
            .expect("handle returned one effect");
        assert!(
            matches!(effect, crate::effect::IsographEffect::SendLspResponse(_)),
            "handle of LspRequest returns SendLspResponseEffect"
        );
        let (event_tx, _event_rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = crate::daemon::perform(
            &crate::effect::SideEffectToken::mint(),
            effect,
            &mut crate::write_artifacts::ArtifactWriter::default(),
            event_tx.reference(),
            tokio::sync::mpsc::unbounded_channel().0.reference(),
        );
        let lsp_server::Message::Response(response) = rx.recv().expect("perform sends on reply")
        else {
            panic!("perform sends Message::Response");
        };
        assert_eq!(response.id, id);
        assert!(response.result.is_none());
        let error = response.error.as_ref().expect("MethodNotFound is an error");
        assert_eq!(error.code, lsp_server::ErrorCode::MethodNotFound as i32);
        assert_eq!(
            error.message,
            "No handler registered for method 'textDocument/unsupported'"
        );
        assert!(
            state
                .live_sessions
                .0
                .get(&client)
                .expect("the client is live")
                .outstanding
                .is_empty()
        );
    }

    #[test]
    fn lsp_formatting_of_a_live_client_without_a_file_is_null() {
        let mut state = with_config();
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = start_client(&mut state, tx);
        let id = lsp_server::RequestId::from(1);
        let effects = handle(
            &mut state,
            lsp_request(
                client,
                id.clone(),
                lsp_types::request::Formatting::METHOD,
                formatting_params(),
            ),
        );
        assert_eq!(effects.len(), 1);
        let effect = effects
            .into_iter()
            .next()
            .expect("handle returned one effect");
        assert!(
            matches!(effect, crate::effect::IsographEffect::SendLspResponse(_)),
            "handle of Formatting returns SendLspResponseEffect"
        );
        let (event_tx, _event_rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = crate::daemon::perform(
            &crate::effect::SideEffectToken::mint(),
            effect,
            &mut crate::write_artifacts::ArtifactWriter::default(),
            event_tx.reference(),
            tokio::sync::mpsc::unbounded_channel().0.reference(),
        );
        let lsp_server::Message::Response(response) = rx.recv().expect("perform sends on reply")
        else {
            panic!("perform sends Message::Response");
        };
        assert_eq!(response.id, id);
        assert_eq!(response.result, serde_json::Value::Null.wrap_some());
        assert!(
            state
                .live_sessions
                .0
                .get(&client)
                .expect("the client is live")
                .outstanding
                .is_empty()
        );
    }

    #[test]
    fn lsp_formatting_of_a_live_client_with_empty_params_returns_an_error() {
        let mut state = empty();
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = start_client(&mut state, tx);
        let id = lsp_server::RequestId::from(1);
        let effects = handle(
            &mut state,
            lsp_request(
                client,
                id.clone(),
                lsp_types::request::Formatting::METHOD,
                serde_json::json!({}),
            ),
        );
        assert_eq!(effects.len(), 1);
        let effect = effects
            .into_iter()
            .next()
            .expect("handle returned one effect");
        assert!(
            matches!(effect, crate::effect::IsographEffect::SendLspResponse(_)),
            "handle of Formatting with empty params returns SendLspResponseEffect"
        );
        let (event_tx, _event_rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = crate::daemon::perform(
            &crate::effect::SideEffectToken::mint(),
            effect,
            &mut crate::write_artifacts::ArtifactWriter::default(),
            event_tx.reference(),
            tokio::sync::mpsc::unbounded_channel().0.reference(),
        );
        let lsp_server::Message::Response(response) = rx.recv().expect("perform sends on reply")
        else {
            panic!("perform sends Message::Response");
        };
        assert_eq!(response.id, id);
        assert!(response.result.is_none());
        assert!(response.error.is_some());
        assert!(
            state
                .live_sessions
                .0
                .get(&client)
                .expect("the client is live")
                .outstanding
                .is_empty()
        );
    }

    const REQUEST_METHODS: [&str; 11] = [
        lsp_types::request::SemanticTokensFullRequest::METHOD,
        lsp_types::request::Formatting::METHOD,
        lsp_types::request::WillSaveWaitUntil::METHOD,
        lsp_types::request::HoverRequest::METHOD,
        lsp_types::request::GotoDefinition::METHOD,
        lsp_types::request::DocumentHighlightRequest::METHOD,
        lsp_types::request::CodeActionRequest::METHOD,
        lsp_types::request::Completion::METHOD,
        lsp_types::request::References::METHOD,
        lsp_types::request::PrepareRenameRequest::METHOD,
        lsp_types::request::Rename::METHOD,
    ];

    #[test]
    fn a_request_whose_params_do_not_deserialize_returns_invalid_params() {
        let mut state = with_config();
        let client = live_client(&mut state);
        let malformed = [
            serde_json::json!({}),
            serde_json::json!({ "textDocument": 5, "position": "start" }),
            serde_json::Value::Null,
            serde_json::json!([]),
        ];
        for method in REQUEST_METHODS {
            for (index, params) in malformed.iter().enumerate() {
                let id = lsp_server::RequestId::from(format!("{method}#{index}"));
                let effects = handle(
                    &mut state,
                    lsp_request(client.client, id.clone(), method, params.clone()),
                );
                let response = only_response(effects, client.rx.reference());
                assert_eq!(response.id, id);
                assert!(response.result.is_none(), "{method} {params}");
                let error = response.error.expect("malformed params are an error");
                assert_eq!(
                    error.code,
                    lsp_server::ErrorCode::InvalidParams as i32,
                    "{method} {params}"
                );
                assert!(
                    error
                        .message
                        .starts_with(format!("invalid params for `{method}`: ").as_str()),
                    "{method} {params}: {}",
                    error.message
                );
            }
        }
        assert!(
            state
                .live_sessions
                .0
                .get(&client.client)
                .expect("the client is live")
                .outstanding
                .is_empty()
        );
    }

    #[test]
    fn a_notification_whose_params_do_not_deserialize_is_dropped() {
        let mut state = with_disk_x();
        let client = started(&mut state);
        let malformed = [
            serde_json::json!({}),
            serde_json::json!({ "textDocument": 5, "kind": "Nope" }),
            serde_json::Value::Null,
            serde_json::json!([]),
        ];
        for method in [
            crate::lsp_socket::IsographEventNotification::METHOD,
            lsp_types::notification::DidOpenTextDocument::METHOD,
            lsp_types::notification::DidChangeTextDocument::METHOD,
            lsp_types::notification::DidCloseTextDocument::METHOD,
        ] {
            for params in malformed.reference() {
                let effects = handle(
                    &mut state,
                    document_notification(client, method, params.clone()),
                );
                assert!(effects.is_empty(), "{method} {params}");
            }
        }
        assert_eq!(
            read(state.reference(), client, "src/x.ts"),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn lsp_request_without_a_live_session_returns_no_effects() {
        let mut state = empty();
        let effects = handle(
            &mut state,
            lsp_request(
                ClientId(1),
                lsp_server::RequestId::from(1),
                "textDocument/hover",
                serde_json::json!({}),
            ),
        );
        assert!(effects.is_empty());
    }

    #[test]
    fn lsp_request_from_a_sibling_client_returns_no_effects() {
        let mut state = empty();
        let (tx, rx) = crossbeam::channel::unbounded();
        start_client(&mut state, tx);
        let effects = handle(
            &mut state,
            lsp_request(
                ClientId(2),
                lsp_server::RequestId::from(1),
                "textDocument/hover",
                serde_json::json!({}),
            ),
        );
        assert!(effects.is_empty());
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn lsp_request_after_gone_returns_no_effects() {
        let mut state = empty();
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = start_client(&mut state, tx);
        handle(&mut state, ClientConnectionEvent::Gone(client).to());
        let effects = handle(
            &mut state,
            lsp_request(
                client,
                lsp_server::RequestId::from(1),
                "textDocument/hover",
                serde_json::json!({}),
            ),
        );
        assert!(effects.is_empty());
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn lsp_formatting_from_a_client_that_is_not_live_returns_no_effects() {
        let mut state = empty();
        let effects = handle(
            &mut state,
            lsp_request(
                ClientId(1),
                lsp_server::RequestId::from(1),
                lsp_types::request::Formatting::METHOD,
                formatting_params(),
            ),
        );
        assert!(effects.is_empty());
    }

    #[test]
    #[should_panic(
        expected = "CurrentWorkingDirectory is interned from the config path before DiskChanged"
    )]
    fn disk_changed_without_a_config_directory_panics() {
        let mut state = empty();
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Present("export const a = 1;\n".to_owned()),
            }))
            .to(),
        );
    }

    #[test]
    fn folder_removed_of_src_removes_files_under_src_not_src2() {
        let mut state = with_config();
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Present("a".to_owned()),
            }))
            .to(),
        );
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/b.ts"),
                presence: Presence::Present("b".to_owned()),
            }))
            .to(),
        );
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src2/c.ts"),
                presence: Presence::Present("c".to_owned()),
            }))
            .to(),
        );
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::FolderRemoved(FolderRemoved {
                path: absolute_path_for_test("/tmp/proj/src"),
            }))
            .to(),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert!(contents(state.reference(), interned("src/a.ts")).is_none());
        assert!(contents(state.reference(), interned("src/b.ts")).is_none());
        assert_eq!(
            contents(state.reference(), interned("src2/c.ts")),
            "c".wrap_some()
        );
    }

    #[test]
    fn folder_removed_of_the_config_directory_removes_every_interned_file() {
        let mut state = with_config();
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Present("a".to_owned()),
            }))
            .to(),
        );
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src2/c.ts"),
                presence: Presence::Present("c".to_owned()),
            }))
            .to(),
        );
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::FolderRemoved(FolderRemoved {
                path: absolute_path_for_test("/tmp/proj"),
            }))
            .to(),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert!(contents(state.reference(), interned("src/a.ts")).is_none());
        assert!(contents(state.reference(), interned("src2/c.ts")).is_none());
    }

    #[test]
    fn folder_removed_of_a_never_interned_path_is_a_noop() {
        let mut state = with_config();
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Present("a".to_owned()),
            }))
            .to(),
        );
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::FolderRemoved(FolderRemoved {
                path: absolute_path_for_test("/tmp/proj/never"),
            }))
            .to(),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert_eq!(
            contents(state.reference(), interned("src/a.ts")),
            "a".wrap_some()
        );
    }

    fn only_response(
        effects: Vec<IsographEffect>,
        rx: &crossbeam::channel::Receiver<lsp_server::Message>,
    ) -> lsp_server::Response {
        let [effect] = <[IsographEffect; 1]>::try_from(effects)
            .unwrap_or_else(|effects| panic!("expected one effect, got {}", effects.len()));
        perform_send(effect);
        let lsp_server::Message::Response(response) = rx.recv().expect("perform sends on reply")
        else {
            panic!("perform sends Message::Response");
        };
        response
    }

    #[cfg(unix)]
    #[test]
    fn disk_changed_of_a_non_utf8_path_returns_no_effects_and_interns_nothing() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let mut state = with_config();
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test(OsStr::from_bytes(b"/tmp/proj/\xFF.ts")),
                presence: Presence::Present("a".to_owned()),
            }))
            .to(),
        );
        assert!(effects.is_empty());
        assert!(state.db.get_disk_file_map().untracked().0.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn semantic_tokens_of_a_non_utf8_file_uri_is_an_error_response() {
        let mut state = with_config();
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = start_client(&mut state, tx);
        let effects = handle(
            &mut state,
            lsp_request(
                client,
                lsp_server::RequestId::from(1),
                lsp_types::request::SemanticTokensFullRequest::METHOD,
                serde_json::json!({ "textDocument": { "uri": "file:///tmp/proj/%FF.ts" } }),
            ),
        );
        let response = only_response(effects, rx.reference());
        let error = response.error.expect("a non-UTF-8 path is an error");
        assert_eq!(error.code, lsp_server::ErrorCode::UnknownErrorCode as i32);
        assert_eq!(error.message, "the relative path is not UTF-8");
    }

    #[test]
    fn formatting_without_a_working_directory_is_an_error_response() {
        let mut state = empty();
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = start_client(&mut state, tx);
        let effects = handle(
            &mut state,
            lsp_request(
                client,
                lsp_server::RequestId::from(1),
                lsp_types::request::Formatting::METHOD,
                formatting_params(),
            ),
        );
        let response = only_response(effects, rx.reference());
        let error = response
            .error
            .expect("a missing working directory is an error");
        assert_eq!(error.message, "CurrentWorkingDirectory is not interned");
    }

    const X_URI: &str = "file:///tmp/proj/src/x.ts";

    fn document_notification(
        client: ClientId,
        method: &str,
        params: serde_json::Value,
    ) -> IsographEvent {
        LspEvent::Notification(LspNotification {
            client,
            notification: lsp_server::Notification {
                method: method.to_owned(),
                params,
            },
        })
        .to()
    }

    fn did_open(client: ClientId, uri: &str, text: &str) -> IsographEvent {
        did_open_with_language(client, uri, "typescript", text)
    }

    fn did_open_markdown(client: ClientId, uri: &str, text: &str) -> IsographEvent {
        did_open_with_language(client, uri, "markdown", text)
    }

    fn did_open_with_language(
        client: ClientId,
        uri: &str,
        language_id: &str,
        text: &str,
    ) -> IsographEvent {
        document_notification(
            client,
            lsp_types::notification::DidOpenTextDocument::METHOD,
            serde_json::json!({
                "textDocument": { "uri": uri, "languageId": language_id, "version": 1, "text": text }
            }),
        )
    }

    fn did_change(client: ClientId, uri: &str, changes: serde_json::Value) -> IsographEvent {
        document_notification(
            client,
            lsp_types::notification::DidChangeTextDocument::METHOD,
            serde_json::json!({
                "textDocument": { "uri": uri, "version": 2 },
                "contentChanges": changes
            }),
        )
    }

    fn did_close(client: ClientId, uri: &str) -> IsographEvent {
        document_notification(
            client,
            lsp_types::notification::DidCloseTextDocument::METHOD,
            serde_json::json!({ "textDocument": { "uri": uri } }),
        )
    }

    fn with_disk_x() -> IsographState<TestProfile> {
        let mut state = with_config();
        state
            .db
            .insert_disk_file(interned("src/x.ts"), "disk".to_owned());
        state
    }

    fn started(state: &mut IsographState<TestProfile>) -> ClientId {
        let (tx, _rx) = crossbeam::channel::unbounded();
        start_client(state, tx)
    }

    fn read(state: &IsographState<TestProfile>, client: ClientId, path: &str) -> Option<String> {
        isograph_compiler::file_contents(state.db.reference(), client, interned(path)).clone()
    }

    #[test]
    fn did_open_stores_the_buffer_for_that_client_only() {
        let mut state = with_disk_x();
        let client_1 = started(&mut state);
        let effects = handle(&mut state, did_open(client_1, X_URI, "open"));
        assert_diagnostics_timers(state.reference(), effects.as_slice());
        assert_eq!(
            read(state.reference(), client_1, "src/x.ts"),
            "open".to_owned().wrap_some()
        );
        assert_eq!(
            read(state.reference(), ClientId(2), "src/x.ts"),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn did_change_with_one_full_change_replaces_the_buffer() {
        let mut state = with_disk_x();
        let client_1 = started(&mut state);
        handle(&mut state, did_open(client_1, X_URI, "open"));
        let effects = handle(
            &mut state,
            did_change(client_1, X_URI, serde_json::json!([{ "text": "changed" }])),
        );
        assert_diagnostics_timers(state.reference(), effects.as_slice());
        assert_eq!(
            read(state.reference(), client_1, "src/x.ts"),
            "changed".to_owned().wrap_some()
        );
    }

    #[test]
    fn did_change_that_is_not_one_full_change_leaves_the_buffer() {
        let mut state = with_disk_x();
        let client_1 = started(&mut state);
        handle(&mut state, did_open(client_1, X_URI, "open"));
        let ranged = serde_json::json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": 0, "character": 1 }
            },
            "text": "ranged"
        }]);
        for changes in [
            serde_json::json!([]),
            serde_json::json!([{ "text": "first" }, { "text": "second" }]),
            ranged,
        ] {
            let effects = handle(&mut state, did_change(client_1, X_URI, changes.clone()));
            assert!(effects.is_empty(), "{changes}");
            assert_eq!(
                read(state.reference(), client_1, "src/x.ts"),
                "open".to_owned().wrap_some(),
                "{changes}"
            );
        }
    }

    #[test]
    fn did_close_falls_back_to_disk() {
        let mut state = with_disk_x();
        let client_1 = started(&mut state);
        handle(&mut state, did_open(client_1, X_URI, "open"));
        assert_eq!(
            read(state.reference(), client_1, "src/x.ts"),
            "open".to_owned().wrap_some()
        );
        let effects = handle(&mut state, did_close(client_1, X_URI));
        assert_diagnostics_timers(state.reference(), effects.as_slice());
        assert_eq!(
            read(state.reference(), client_1, "src/x.ts"),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn two_clients_that_open_one_uri_each_read_their_own() {
        let mut state = with_disk_x();
        let client_1 = started(&mut state);
        let client_2 = started(&mut state);
        handle(&mut state, did_open(client_1, X_URI, "one"));
        handle(&mut state, did_open(client_2, X_URI, "two"));
        assert_eq!(
            read(state.reference(), client_1, "src/x.ts"),
            "one".to_owned().wrap_some()
        );
        assert_eq!(
            read(state.reference(), client_2, "src/x.ts"),
            "two".to_owned().wrap_some()
        );
    }

    #[test]
    fn gone_removes_only_that_clients_buffers() {
        let mut state = with_disk_x();
        let client_1 = started(&mut state);
        let client_2 = started(&mut state);
        handle(&mut state, did_open(client_1, X_URI, "one"));
        handle(&mut state, did_open(client_2, X_URI, "two"));
        assert_eq!(
            read(state.reference(), client_1, "src/x.ts"),
            "one".to_owned().wrap_some()
        );
        let effects = handle(&mut state, ClientConnectionEvent::Gone(client_1).to());
        assert!(effects.is_empty());
        assert_eq!(
            read(state.reference(), client_1, "src/x.ts"),
            "disk".to_owned().wrap_some()
        );
        assert_eq!(
            read(state.reference(), client_2, "src/x.ts"),
            "two".to_owned().wrap_some()
        );
    }

    #[test]
    fn shutdown_drops_the_clients_buffers_and_its_diagnostics() {
        let mut state = with_disk_x();
        let (client_1, rx_1) = diagnostics_client(&mut state);
        let (client_2, _rx_2) = diagnostics_client(&mut state);
        let one = TestClient {
            client: client_1,
            rx: rx_1,
        };
        let armed = handle(&mut state, did_open(one.client, X_URI, BROKEN));
        published(fire(&mut state, armed), one.rx.reference());
        let result = request_result(
            &mut state,
            one.reference(),
            lsp_types::request::Shutdown::METHOD,
            serde_json::Value::Null,
        );
        assert_eq!(result, serde_json::Value::Null);
        assert_eq!(
            read(state.reference(), one.client, "src/x.ts"),
            "disk".to_owned().wrap_some()
        );
        let armed = handle(&mut state, did_open(client_2, X_URI, BROKEN));
        let effects = fire(&mut state, armed);
        assert!(published(effects, one.rx.reference()).is_empty());
    }

    #[test]
    fn gone_of_a_client_that_never_started_leaves_other_buffers() {
        let mut state = with_disk_x();
        let client_2 = started(&mut state);
        handle(&mut state, did_open(client_2, X_URI, "two"));
        let effects = handle(&mut state, ClientConnectionEvent::Gone(ClientId(7)).to());
        assert!(effects.is_empty());
        assert_eq!(
            read(state.reference(), client_2, "src/x.ts"),
            "two".to_owned().wrap_some()
        );
    }

    fn disk_file_changed(path: &str, presence: Presence) -> IsographEvent {
        InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
            path: absolute_path_for_test(path),
            presence,
        }))
        .to()
    }

    fn source_disk_paths(state: &IsographState<TestProfile>) -> Vec<&'static str> {
        isograph_compiler::source_file_paths(state.db.reference(), state.compiler_client)
            .iter()
            .map(|path| path.lookup())
            .collect()
    }

    #[test]
    fn disk_changed_lists_a_source_path_by_the_globs() {
        let mut state = with_config();
        handle(
            &mut state,
            disk_file_changed("/tmp/proj/src/a.ts", Presence::Present("a".to_owned())),
        );
        handle(
            &mut state,
            disk_file_changed("/tmp/proj/other/a.ts", Presence::Present("b".to_owned())),
        );
        assert_eq!(source_disk_paths(state.reference()), "src/a.ts".wrap_vec());
        handle(
            &mut state,
            disk_file_changed("/tmp/proj/src/a.ts", Presence::Absent),
        );
        assert_eq!(source_disk_paths(state.reference()), Vec::<&str>::new());
    }

    #[test]
    fn did_open_lists_only_a_source_file_and_did_close_and_gone_drop_it() {
        let mut state = with_config();
        let client_1 = started(&mut state);
        handle(&mut state, did_open(client_1, X_URI, "open"));
        handle(
            &mut state,
            did_open(client_1, "file:///tmp/proj/other/a.ts", "open"),
        );
        assert_eq!(
            state.db.editor_buffer_paths_of_client(client_1),
            std::collections::BTreeSet::from([interned("src/x.ts")])
        );
        handle(&mut state, did_close(client_1, X_URI));
        assert_eq!(
            state.db.editor_buffer_paths_of_client(client_1),
            std::collections::BTreeSet::new()
        );
        handle(&mut state, did_open(client_1, X_URI, "open"));
        handle(&mut state, ClientConnectionEvent::Gone(client_1).to());
        assert_eq!(
            state.db.editor_buffer_paths_of_client(client_1),
            std::collections::BTreeSet::new()
        );
    }

    #[test]
    fn did_open_from_a_client_that_never_started_stores_nothing() {
        let mut state = with_disk_x();
        let effects = handle(&mut state, did_open(ClientId(1), X_URI, "open"));
        assert!(effects.is_empty());
        assert_eq!(
            read(state.reference(), ClientId(1), "src/x.ts"),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn did_open_of_a_non_file_uri_stores_nothing() {
        let mut state = with_config();
        let client_1 = started(&mut state);
        let effects = handle(
            &mut state,
            did_open(client_1, "https://example.net/a.ts", "open"),
        );
        assert!(effects.is_empty());
        assert!(state.db.get_editor_buffer_map().untracked().0.is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn did_open_of_a_non_utf8_file_uri_stores_nothing() {
        let mut state = with_config();
        let client_1 = started(&mut state);
        let effects = handle(
            &mut state,
            did_open(client_1, "file:///tmp/proj/%FF.ts", "open"),
        );
        assert!(effects.is_empty());
        assert!(state.db.get_editor_buffer_map().untracked().0.is_empty());
    }

    #[test]
    fn did_open_without_a_working_directory_stores_nothing() {
        let mut state = empty();
        let client_1 = started(&mut state);
        let effects = handle(&mut state, did_open(client_1, X_URI, "open"));
        assert!(effects.is_empty());
        assert!(state.db.get_editor_buffer_map().untracked().0.is_empty());
    }

    const HOME_URI: &str = "file:///tmp/proj/src/Home.ts";
    const HOME_DISK: &str = "export const Home = iso(`fn() => HomeRoute`)";
    const FIELD_X: &str = "iso(`field Root.x{id}`)";
    const LOADABLE_A: &str = "iso(`fn() => A`)";

    fn lsp_type(token: lsp_types::SemanticToken) -> lsp_types::SemanticTokenType {
        isograph_lsp::semantic_token_legend().token_types[token.token_type as usize].clone()
    }

    fn disk_changed(state: &mut IsographState<TestProfile>, path: &str, text: &str) {
        handle(
            state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test(path),
                presence: Presence::Present(text.to_owned()),
            }))
            .to(),
        );
    }

    struct TestClient {
        client: ClientId,
        rx: crossbeam::channel::Receiver<lsp_server::Message>,
    }

    fn live_client(state: &mut IsographState<TestProfile>) -> TestClient {
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = start_client(state, tx);
        TestClient { client, rx }
    }

    fn request_result(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        method: &str,
        params: serde_json::Value,
    ) -> serde_json::Value {
        let effects = handle(
            state,
            lsp_request(
                client.client,
                lsp_server::RequestId::from(1),
                method,
                params,
            ),
        );
        only_response(effects, client.rx.reference())
            .result
            .expect("the request succeeds")
    }

    fn formatting_edits(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        uri: &str,
    ) -> Option<Vec<lsp_types::TextEdit>> {
        let result = request_result(
            state,
            client,
            lsp_types::request::Formatting::METHOD,
            serde_json::json!({
                "textDocument": { "uri": uri },
                "options": { "tabSize": 2, "insertSpaces": true }
            }),
        );
        serde_json::from_value(result).expect("Formatting returns TextEdit[] | null")
    }

    fn will_save_edits(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        uri: &str,
    ) -> Option<Vec<lsp_types::TextEdit>> {
        let result = request_result(
            state,
            client,
            lsp_types::request::WillSaveWaitUntil::METHOD,
            serde_json::json!({ "textDocument": { "uri": uri }, "reason": 1 }),
        );
        serde_json::from_value(result).expect("willSaveWaitUntil returns TextEdit[] | null")
    }

    fn semantic_tokens(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        uri: &str,
    ) -> Option<Vec<lsp_types::SemanticToken>> {
        let result = request_result(
            state,
            client,
            lsp_types::request::SemanticTokensFullRequest::METHOD,
            serde_json::json!({ "textDocument": { "uri": uri } }),
        );
        serde_json::from_value::<Option<lsp_types::SemanticTokens>>(result)
            .expect("semanticTokens/full returns SemanticTokens | null")
            .map(|tokens| tokens.data)
    }

    fn with_disk_home() -> IsographState<TestProfile> {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Home.ts", HOME_DISK);
        state
    }

    fn first_token(tokens: Option<Vec<lsp_types::SemanticToken>>) -> lsp_types::SemanticToken {
        *tokens
            .expect("the file has text")
            .first()
            .expect("the literal has a token")
    }

    #[test]
    fn formatting_reads_the_clients_buffer_over_disk() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", "const x = 1;\n");
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, X_URI, FIELD_X));
        let edits = formatting_edits(&mut state, &one, X_URI).expect("the buffer has text");
        let [edit] = edits.as_slice() else {
            panic!("expected one edit, got {edits:?}");
        };
        assert_eq!(edit.new_text, "\n  field Root.x {\n    id\n  }\n");
    }

    #[test]
    fn will_save_wait_until_returns_the_formatting_edits_of_the_buffer() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", "const x = 1;\n");
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, X_URI, FIELD_X));
        let formatting = formatting_edits(&mut state, &one, X_URI);
        let will_save = will_save_edits(&mut state, &one, X_URI);
        assert_eq!(will_save, formatting);
        assert_eq!(will_save.map(|edits| edits.len()), 1.wrap_some());
    }

    #[test]
    fn formatting_after_did_close_reads_disk() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", "const x = 1;\n");
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, X_URI, FIELD_X));
        assert_eq!(
            formatting_edits(&mut state, &one, X_URI).map(|edits| edits.len()),
            1.wrap_some()
        );
        handle(&mut state, did_close(one.client, X_URI));
        assert_eq!(
            formatting_edits(&mut state, &one, X_URI),
            Vec::new().wrap_some()
        );
    }

    /// Client 1 opens `buffer` over a disk file that has no literals. Returns
    /// `buffer` with the edits of `request` applied.
    fn buffer_after_edits(
        buffer: &str,
        request: fn(
            &mut IsographState<TestProfile>,
            &TestClient,
            &str,
        ) -> Option<Vec<lsp_types::TextEdit>>,
    ) -> String {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", "const x = 1;\n");
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, X_URI, buffer));
        let edits = request(&mut state, &one, X_URI).expect("the buffer has text");
        crate::adapter::tests::assert_edits_replace_disjoint_interiors(buffer, &edits);
        crate::adapter::tests::apply_text_edits(buffer, &edits)
    }

    #[test]
    fn formatting_two_literals_in_a_buffer_leaves_the_javascript_around_them() {
        use crate::adapter::tests::{TWO_LITERALS, TWO_LITERALS_PRETTY};
        assert_eq!(
            buffer_after_edits(TWO_LITERALS, formatting_edits),
            TWO_LITERALS_PRETTY
        );
        assert_eq!(
            buffer_after_edits(TWO_LITERALS_PRETTY, formatting_edits),
            TWO_LITERALS_PRETTY
        );
    }

    #[test]
    fn formatting_three_literals_in_a_buffer_leaves_the_javascript_around_them() {
        use crate::adapter::tests::{THREE_LITERALS, THREE_LITERALS_PRETTY};
        assert_eq!(
            buffer_after_edits(THREE_LITERALS, formatting_edits),
            THREE_LITERALS_PRETTY
        );
        assert_eq!(
            buffer_after_edits(THREE_LITERALS_PRETTY, formatting_edits),
            THREE_LITERALS_PRETTY
        );
    }

    #[test]
    fn will_save_wait_until_of_two_literals_in_a_buffer_formats_both() {
        use crate::adapter::tests::{TWO_LITERALS, TWO_LITERALS_PRETTY};
        assert_eq!(
            buffer_after_edits(TWO_LITERALS, will_save_edits),
            TWO_LITERALS_PRETTY
        );
    }

    #[test]
    fn will_save_wait_until_of_three_literals_in_a_buffer_formats_all_three() {
        use crate::adapter::tests::{THREE_LITERALS, THREE_LITERALS_PRETTY};
        assert_eq!(
            buffer_after_edits(THREE_LITERALS, will_save_edits),
            THREE_LITERALS_PRETTY
        );
    }

    #[test]
    fn semantic_tokens_follow_did_open_did_change_and_did_close() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        let two = live_client(&mut state);
        handle(&mut state, did_open(one.client, HOME_URI, FIELD_X));
        let opened = first_token(semantic_tokens(&mut state, &one, HOME_URI));
        assert_eq!(lsp_type(opened), lsp_types::SemanticTokenType::KEYWORD);
        assert_eq!(opened.length, 5);
        handle(
            &mut state,
            did_change(
                one.client,
                HOME_URI,
                serde_json::json!([{ "text": LOADABLE_A }]),
            ),
        );
        let changed = first_token(semantic_tokens(&mut state, &one, HOME_URI));
        assert_eq!(lsp_type(changed), lsp_types::SemanticTokenType::KEYWORD);
        assert_eq!(changed.length, 2);
        handle(&mut state, did_close(one.client, HOME_URI));
        assert_eq!(
            semantic_tokens(&mut state, &one, HOME_URI),
            semantic_tokens(&mut state, &two, HOME_URI)
        );
    }

    #[test]
    fn two_clients_with_one_uri_open_get_tokens_of_their_own_buffers() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        let two = live_client(&mut state);
        handle(&mut state, did_open(one.client, HOME_URI, FIELD_X));
        handle(&mut state, did_open(two.client, HOME_URI, LOADABLE_A));
        assert_eq!(
            first_token(semantic_tokens(&mut state, &one, HOME_URI)).length,
            5
        );
        assert_eq!(
            first_token(semantic_tokens(&mut state, &two, HOME_URI)).length,
            2
        );
    }

    #[test]
    fn a_client_that_never_opened_the_uri_gets_disk_tokens() {
        let mut disk_only = with_disk_home();
        let reader = live_client(&mut disk_only);
        let disk_tokens = semantic_tokens(&mut disk_only, &reader, HOME_URI);
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        let two = live_client(&mut state);
        handle(&mut state, did_open(one.client, HOME_URI, FIELD_X));
        assert_eq!(
            first_token(semantic_tokens(&mut state, &one, HOME_URI)).length,
            5
        );
        assert_eq!(semantic_tokens(&mut state, &two, HOME_URI), disk_tokens);
        assert_eq!(first_token(disk_tokens).length, 2);
    }

    #[test]
    fn semantic_tokens_of_an_editor_buffer_with_no_disk_file_are_null_after_did_close() {
        const NEW_URI: &str = "file:///tmp/proj/src/new.ts";
        let mut state = with_config();
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, NEW_URI, FIELD_X));
        assert!(semantic_tokens(&mut state, &one, NEW_URI).is_some());
        handle(&mut state, did_close(one.client, NEW_URI));
        assert_eq!(semantic_tokens(&mut state, &one, NEW_URI), None);
    }

    #[test]
    fn an_empty_buffer_over_a_disk_literal_has_no_tokens() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, HOME_URI, ""));
        assert_eq!(
            semantic_tokens(&mut state, &one, HOME_URI),
            Vec::new().wrap_some()
        );
    }

    const README_URI: &str = "file:///tmp/proj/README.md";

    #[test]
    fn semantic_tokens_of_a_markdown_buffer_come_from_its_iso_block() {
        let mut state = with_config();
        let one = live_client(&mut state);
        handle(
            &mut state,
            did_open_markdown(
                one.client,
                README_URI,
                "# Home\n\n```iso\nfn() => HomeRoute\n```\n",
            ),
        );
        let token = first_token(semantic_tokens(&mut state, &one, README_URI));
        assert_eq!(
            (
                token.delta_line,
                token.delta_start,
                lsp_type(token),
                token.length
            ),
            (3, 0, lsp_types::SemanticTokenType::KEYWORD, 2)
        );
    }

    #[test]
    fn the_language_id_and_not_the_extension_decides_markdown() {
        let mut state = with_config();
        let one = live_client(&mut state);
        let notes = "file:///tmp/proj/notes.mdown";
        let a = "file:///tmp/proj/a.md";
        let text = "```iso\nfn() => HomeRoute\n```\n";
        handle(&mut state, did_open_markdown(one.client, notes, text));
        handle(&mut state, did_open(one.client, a, text));
        assert_eq!(
            (
                lsp_type(first_token(semantic_tokens(&mut state, &one, notes))),
                semantic_tokens(&mut state, &one, a)
            ),
            (
                lsp_types::SemanticTokenType::KEYWORD,
                Vec::new().wrap_some()
            )
        );
    }

    #[test]
    fn formatting_an_iso_block_is_the_edit_of_the_same_literal_in_typescript() {
        let mut state = with_config();
        let one = live_client(&mut state);
        handle(
            &mut state,
            did_open(one.client, X_URI, "iso(`field Root.x{id}\n`)"),
        );
        handle(
            &mut state,
            did_open_markdown(one.client, README_URI, "```iso\nfield Root.x{id}\n```\n"),
        );
        let typescript = formatting_edits(&mut state, &one, X_URI).expect("the buffer has text");
        let markdown = formatting_edits(&mut state, &one, README_URI).expect("the buffer has text");
        let [typescript_edit] = typescript.as_slice() else {
            panic!("expected one edit, got {typescript:?}");
        };
        assert_eq!(
            markdown,
            lsp_types::TextEdit {
                range: lsp_types::Range::new(
                    lsp_types::Position::new(1, 0),
                    lsp_types::Position::new(2, 0)
                ),
                new_text: typescript_edit.new_text.clone(),
            }
            .wrap_vec()
        );
    }

    fn hover_params(uri: &str, line: u32, character: u32) -> serde_json::Value {
        serde_json::json!({
            "textDocument": { "uri": uri },
            "position": { "line": line, "character": character }
        })
    }

    fn hover(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        uri: &str,
        line: u32,
        character: u32,
    ) -> Option<lsp_types::Hover> {
        let result = request_result(
            state,
            client,
            lsp_types::request::HoverRequest::METHOD,
            hover_params(uri, line, character),
        );
        serde_json::from_value::<Option<lsp_types::Hover>>(result)
            .expect("hover returns Hover | null")
    }

    fn markup_value(hover: lsp_types::Hover) -> String {
        match hover.contents {
            lsp_types::HoverContents::Markup(markup) => markup.value,
            contents => panic!("expected markup contents, got {contents:?}"),
        }
    }

    fn hover_text(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        uri: &str,
        line: u32,
        character: u32,
    ) -> Option<String> {
        hover(state, client, uri, line, character).map(markup_value)
    }

    fn column(line: &str, needle: &str) -> u32 {
        let byte = line.find(needle).expect("the fixture contains the needle");
        line[..byte].encode_utf16().count() as u32
    }

    /// Returns client 1's hover at `line:character` of `src/x.ts`, whose text
    /// on disk is `text`.
    fn disk_hover(text: &str, line: u32, character: u32) -> Option<lsp_types::Hover> {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", text);
        let one = live_client(&mut state);
        hover(&mut state, &one, X_URI, line, character)
    }

    fn hover_on_disk(text: &str, line: u32, character: u32) -> Option<String> {
        disk_hover(text, line, character).map(markup_value)
    }

    /// Returns the range of client 1's hover at `line:character` of `src/x.ts`,
    /// whose text on disk is `text`.
    fn hover_range_on_disk(text: &str, line: u32, character: u32) -> Option<lsp_types::Range> {
        disk_hover(text, line, character).and_then(|hover| hover.range)
    }

    fn hover_char_range(line: u32, start: u32, end: u32) -> Option<lsp_types::Range> {
        lsp_types::Range {
            start: lsp_types::Position {
                line,
                character: start,
            },
            end: lsp_types::Position {
                line,
                character: end,
            },
        }
        .wrap_some()
    }

    fn some(text: &str) -> Option<String> {
        text.to_owned().wrap_some()
    }

    #[test]
    fn hover_on_a_loadable_links_to_its_generated_file() {
        let text = "export const a = iso(`field Root.a`)(f); iso(`fn() => a`);";
        let mut state = IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], "./src");
        disk_changed(&mut state, "/tmp/proj/src/x.ts", text);
        let one = live_client(&mut state);
        let hover = hover_text(&mut state, &one, X_URI, 0, column(text, "fn"))
            .expect("the keyword has a hover");
        assert!(
            hover.ends_with(
                "Generated file: [__isograph/loadables/c7c54f08a65ed4da/loadable.ts]\
                 (file:///tmp/proj/src/__isograph/loadables/c7c54f08a65ed4da/loadable.ts)\n\
                 The compiler writes it when the project has no errors."
            ),
            "{hover}"
        );
    }

    #[test]
    fn hover_on_a_loadable_in_a_file_outside_the_globs_shows_no_generated_file() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", "iso(`field Root.a`)");
        let one = live_client(&mut state);
        let uri = "file:///tmp/proj/other/x.ts";
        let text = "iso(`fn() => a`)";
        handle(&mut state, did_open(one.client, uri, text));
        let hover = hover_text(&mut state, &one, uri, 0, column(text, "fn"))
            .expect("the keyword has a hover");
        assert!(!hover.contains("Generated file"), "{hover}");
    }

    #[test]
    fn an_unresolved_field_of_a_loadable_has_no_hover() {
        let text = "iso(`fn() => HomeRoute`)";
        assert_eq!(hover_on_disk(text, 0, column(text, "HomeRoute")), None);
    }

    #[test]
    fn hover_outside_the_interior_is_null() {
        let text = "iso(`field Root.x`)";
        let opening = column(text, "`");
        let closing = column(text, "`)");
        assert_eq!(hover_on_disk(text, 0, 1), None);
        assert_eq!(hover_on_disk(text, 0, opening), None);
        assert_eq!(
            hover_on_disk(text, 0, closing - 1),
            some("field **Root.x**")
        );
        assert_eq!(hover_on_disk(text, 0, closing), None);
    }

    #[test]
    fn hover_contents_are_markdown() {
        let mut state = with_config();
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, HOME_URI, FIELD_X));
        let result = request_result(
            &mut state,
            one.reference(),
            lsp_types::request::HoverRequest::METHOD,
            hover_params(HOME_URI, 0, column(FIELD_X, "x")),
        );
        assert_eq!(result["contents"]["kind"], serde_json::json!("markdown"));
        assert_eq!(
            result["contents"]["value"],
            serde_json::json!("field **Root.x**")
        );
    }

    #[test]
    fn hover_reads_the_clients_buffer_and_disk_after_did_close() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Home.ts", FIELD_X);
        let one = live_client(&mut state);
        let two = live_client(&mut state);
        handle(
            &mut state,
            did_open(one.client, HOME_URI, "iso(`field Root.z`)"),
        );
        let character = column(FIELD_X, "x");
        assert_eq!(
            hover_text(&mut state, one.reference(), HOME_URI, 0, character),
            some("field **Root.z**")
        );
        assert_eq!(
            hover_text(&mut state, two.reference(), HOME_URI, 0, character),
            some("field **Root.x**")
        );
        handle(&mut state, did_close(one.client, HOME_URI));
        assert_eq!(
            hover_text(&mut state, one.reference(), HOME_URI, 0, character),
            some("field **Root.x**")
        );
    }

    #[test]
    fn hover_after_did_change_reads_the_changed_buffer() {
        let mut state = with_config();
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, HOME_URI, FIELD_X));
        let character = column(FIELD_X, "x");
        assert_eq!(
            hover_text(&mut state, one.reference(), HOME_URI, 0, character),
            some("field **Root.x**")
        );
        handle(
            &mut state,
            did_change(
                one.client,
                HOME_URI,
                serde_json::json!([{ "text": "iso(`field Root.z`)" }]),
            ),
        );
        assert_eq!(
            hover_text(&mut state, one.reference(), HOME_URI, 0, character),
            some("field **Root.z**")
        );
    }

    #[test]
    fn hover_in_two_literals_on_two_lines_resolves_in_each() {
        let first = "iso(`struct Box<T>(T)`)";
        let text = format!("{first}\n{FIELD_X}");
        assert_eq!(
            hover_on_disk(text.reference(), 0, column(first, "T")),
            some("type parameter **T**")
        );
        assert_eq!(
            hover_on_disk(text.reference(), 1, column(FIELD_X, "x")),
            some("field **Root.x**")
        );
    }

    #[test]
    fn hover_in_two_literals_on_one_line_resolves_in_each() {
        let text = format!("{FIELD_X} iso(`struct Box<T>(T)`)");
        assert_eq!(
            hover_on_disk(text.reference(), 0, column(text.reference(), "x")),
            some("field **Root.x**")
        );
        assert_eq!(
            hover_on_disk(text.reference(), 0, column(text.reference(), "T)")),
            some("type parameter **T**")
        );
        assert_eq!(
            hover_on_disk(text.reference(), 0, column(text.reference(), ") iso")),
            None
        );
    }

    const DECLARED: &str = "iso(`field Pet.x(id: ID) { id }`)";
    const LOADABLE_X: &str = "iso(`fn() => X`)";
    const NESTED: &str = "iso(`field Pet.fullName { owner { name } }`)";
    const ALIASED: &str = "iso(`field Pet.fullName { b: bar }`)";

    /// Returns each one-line fixture with the UTF-16 column of every entity,
    /// selectable and selection name in it that no declaration in the fixture
    /// defines.
    fn undeclared_schema_name_positions() -> impl Iterator<Item = (&'static str, u32)> {
        [
            (DECLARED, column(DECLARED, "Pet")),
            (DECLARED, column(DECLARED, "ID")),
            (DECLARED, column(DECLARED, "{ id") + 2),
            (LOADABLE_X, column(LOADABLE_X, "X")),
            (NESTED, column(NESTED, "owner")),
            (NESTED, column(NESTED, "name")),
            (ALIASED, column(ALIASED, "b:")),
            (ALIASED, column(ALIASED, "bar")),
        ]
        .into_iter()
    }

    #[test]
    fn hover_on_an_undeclared_schema_name_is_null() {
        assert_eq!(
            hover_on_disk(DECLARED, 0, column(DECLARED, "id:")),
            some("`id: ID`")
        );
        for (text, character) in undeclared_schema_name_positions() {
            assert_eq!(
                hover_on_disk(text, 0, character),
                None,
                "{text:?} at {character}"
            );
        }
    }

    /// Returns client 1's `textDocument/definition` result at `line:character`
    /// of `src/x.ts`, whose text on disk is `text`.
    fn definition_on_disk(text: &str, line: u32, character: u32) -> serde_json::Value {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", text);
        let one = live_client(&mut state);
        request_result(
            &mut state,
            &one,
            lsp_types::request::GotoDefinition::METHOD,
            hover_params(X_URI, line, character),
        )
    }

    #[test]
    fn definition_of_an_undeclared_schema_name_is_null() {
        let others = [
            (DECLARED, column(DECLARED, "field")),
            (DECLARED, column(DECLARED, "{")),
            (LOADABLE_X, column(LOADABLE_X, "fn")),
        ];
        for (text, character) in undeclared_schema_name_positions().chain(others) {
            assert_eq!(
                definition_on_disk(text, 0, character),
                serde_json::Value::Null,
                "{text:?} at {character}"
            );
        }
    }

    const PET_FILE: &str = "iso(`entity Pet`) iso(`field Pet.owner to Pet { id }`)";
    const FULL_NAME_FILE: &str = "iso(`field Pet.fullName { id }`)";
    const SELECTING_FILE: &str = "iso(`field Pet.x { owner { fullName } }`)";

    /// The response that lists the one definition at `needle` in `file`.
    fn definition_json(file: &str, text: &str, needle: &str) -> serde_json::Value {
        let start = column(text, needle);
        serde_json::json!([{
            "uri": format!("file:///tmp/proj/src/{file}"),
            "range": {
                "start": { "line": 0, "character": start },
                "end": { "line": 0, "character": start + needle.encode_utf16().count() as u32 },
            },
        }])
    }

    #[test]
    fn hover_and_definition_read_declarations_across_source_files() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Pet.ts", PET_FILE);
        disk_changed(&mut state, "/tmp/proj/src/fullName.ts", FULL_NAME_FILE);
        disk_changed(&mut state, "/tmp/proj/src/x.ts", SELECTING_FILE);
        let one = live_client(&mut state);
        let at = |needle: &str| hover_params(X_URI, 0, column(SELECTING_FILE, needle));
        let definition = |state: &mut IsographState<TestProfile>, needle: &str| {
            request_result(
                state,
                &one,
                lsp_types::request::GotoDefinition::METHOD,
                at(needle),
            )
        };
        assert_eq!(
            hover_text(
                &mut state,
                &one,
                X_URI,
                0,
                column(SELECTING_FILE, "fullName")
            ),
            some("field **Pet.fullName**")
        );
        assert_eq!(
            definition(&mut state, "fullName"),
            definition_json("fullName.ts", FULL_NAME_FILE, "fullName")
        );
        assert_eq!(
            hover_text(&mut state, &one, X_URI, 0, column(SELECTING_FILE, "owner")),
            some("field **Pet.owner**: **Pet**")
        );
        assert_eq!(
            definition(&mut state, "owner"),
            definition_json("Pet.ts", PET_FILE, "owner")
        );
        assert_eq!(
            hover_text(&mut state, &one, X_URI, 0, column(SELECTING_FILE, "Pet")),
            some("entity **Pet**")
        );
        assert_eq!(
            definition(&mut state, "Pet"),
            definition_json("Pet.ts", PET_FILE, "Pet")
        );
    }

    #[test]
    fn completion_in_a_selection_set_returns_the_fields_of_its_entity() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Pet.ts", PET_FILE);
        disk_changed(&mut state, "/tmp/proj/src/fullName.ts", FULL_NAME_FILE);
        disk_changed(&mut state, "/tmp/proj/src/x.ts", SELECTING_FILE);
        let one = live_client(&mut state);
        let in_owner = column(SELECTING_FILE, "fullName");
        let labels = |result: serde_json::Value| -> Vec<String> {
            result
                .as_array()
                .expect("completion returns an array")
                .iter()
                .map(|item| {
                    item["label"]
                        .as_str()
                        .expect("an item has a label")
                        .to_owned()
                })
                .collect()
        };
        assert_eq!(
            labels(request_result(
                &mut state,
                &one,
                lsp_types::request::Completion::METHOD,
                hover_params(X_URI, 0, in_owner),
            )),
            vec!["fullName", "owner", "x"]
        );
        assert_eq!(
            request_result(
                &mut state,
                &one,
                lsp_types::request::Completion::METHOD,
                hover_params(X_URI, 0, 0),
            ),
            serde_json::Value::Null
        );
    }

    #[test]
    fn completion_from_a_trigger_character_returns_the_items_of_an_invoked_completion() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Pet.ts", PET_FILE);
        disk_changed(&mut state, "/tmp/proj/src/fullName.ts", FULL_NAME_FILE);
        disk_changed(&mut state, "/tmp/proj/src/x.ts", SELECTING_FILE);
        let one = live_client(&mut state);
        let in_owner = column(SELECTING_FILE, "fullName");
        let with_context = |context: lsp_types::CompletionContext| {
            let mut params = hover_params(X_URI, 0, in_owner);
            params["context"] =
                serde_json::to_value(context).expect("a CompletionContext serializes to JSON");
            params
        };
        let invoked = request_result(
            &mut state,
            &one,
            lsp_types::request::Completion::METHOD,
            with_context(lsp_types::CompletionContext {
                trigger_kind: lsp_types::CompletionTriggerKind::INVOKED,
                trigger_character: None,
            }),
        );
        let triggered = request_result(
            &mut state,
            &one,
            lsp_types::request::Completion::METHOD,
            with_context(lsp_types::CompletionContext {
                trigger_kind: lsp_types::CompletionTriggerKind::TRIGGER_CHARACTER,
                trigger_character: "f".to_owned().wrap_some(),
            }),
        );
        assert_ne!(invoked, serde_json::Value::Null);
        assert_eq!(triggered, invoked);
    }

    #[test]
    fn a_declarations_own_name_resolves_to_that_declaration() {
        let character = column(DECLARED, "x(");
        assert_eq!(
            hover_on_disk(DECLARED, 0, character),
            some("`field Pet.x(id: ID)`")
        );
        assert_eq!(
            definition_on_disk(DECLARED, 0, character),
            serde_json::json!([{
                "uri": X_URI,
                "range": {
                    "start": { "line": 0, "character": character },
                    "end": { "line": 0, "character": character + 1 },
                },
            }])
        );
    }

    #[test]
    fn hover_in_an_empty_or_whitespace_only_literal_is_null() {
        assert_eq!(hover_on_disk("iso(``)", 0, 4), None);
        assert_eq!(hover_on_disk("iso(``)", 0, 5), None);
        assert_eq!(hover_on_disk("iso(`  `)", 0, 5), None);
        assert_eq!(hover_on_disk("iso(`  `)", 0, 6), None);
    }

    #[test]
    fn hover_after_wide_chars_uses_utf16_columns() {
        for prefix in ["const s = \"😀\"; ", "const s = \"é\"; "] {
            let text = format!("{prefix}{FIELD_X}");
            assert_eq!(
                hover_on_disk(text.reference(), 0, column(text.reference(), "x")),
                some("field **Root.x**"),
                "after {prefix:?}"
            );
        }
    }

    #[test]
    fn hover_after_crlf_and_cr_is_on_the_next_line() {
        for line_break in ["\r\n", "\r"] {
            let text = format!("const x = 1;{line_break}{FIELD_X}");
            assert_eq!(
                hover_on_disk(text.reference(), 1, column(FIELD_X, "x")),
                some("field **Root.x**"),
                "after {line_break:?}"
            );
        }
    }

    const PET_MULTILINE: &str = "import { iso } from '@iso';\n\nexport const fullName = iso(`\n    field Pet.fullName @foo(123, qux)\n    {\n        id\n    }\n`);\n";
    const PET_ONE_LINE: &str =
        "export const fullName = iso(`field Pet.fullName @foo(123, qux) { id, name }`);\n";

    fn position_of(text: &str, after: &str, needle: &str, nth: usize) -> (u32, u32) {
        let from = text.find(after).expect("the fixture contains `after`");
        let (byte, _) = text[from..]
            .match_indices(needle)
            .nth(nth)
            .expect("the fixture contains the needle");
        let byte = from + byte;
        let line_start = text[..byte].rfind('\n').map_or(0, |newline| newline + 1);
        (
            text[..byte].matches('\n').count() as u32,
            text[line_start..byte].encode_utf16().count() as u32,
        )
    }

    /// Returns client 1's hover at the `nth` `needle` after `after`, with
    /// `text` opened as an editor buffer.
    fn buffer_hover(text: &str, after: &str, needle: &str, nth: usize) -> Option<lsp_types::Hover> {
        let mut state = with_config();
        let one = live_client(&mut state);
        handle(&mut state, did_open(one.client, X_URI, text));
        let (line, character) = position_of(text, after, needle, nth);
        hover(&mut state, &one, X_URI, line, character)
    }

    fn hover_in_buffer(text: &str, after: &str, needle: &str, nth: usize) -> Option<String> {
        buffer_hover(text, after, needle, nth).map(markup_value)
    }

    #[test]
    fn hover_on_argument_commas_of_the_pet_literal() {
        for text in [PET_MULTILINE, PET_ONE_LINE] {
            let (line, character) = position_of(text, "iso(`", ",", 0);
            assert_eq!(
                hover_on_disk(text, line, character),
                None,
                "argument comma of {text:?}"
            );
            assert_eq!(
                hover_in_buffer(text, "iso(`", ",", 0),
                None,
                "argument comma of the buffer {text:?}"
            );
        }
    }

    #[test]
    fn hover_range_on_a_numeric_argument_is_the_character_under_the_cursor() {
        for text in [PET_MULTILINE, PET_ONE_LINE] {
            let (line, character) = position_of(text, "iso(`", "2", 0);
            let expected = hover_char_range(line, character, character + 1);
            assert_eq!(
                hover_range_on_disk(text, line, character),
                expected,
                "numeric argument of {text:?}"
            );
            assert_eq!(
                buffer_hover(text, "iso(`", "2", 0).and_then(|hover| hover.range),
                expected,
                "numeric argument of the buffer {text:?}"
            );
        }
    }

    #[test]
    fn hover_range_on_the_first_and_last_characters_of_a_field_name() {
        let text = "iso(`field Root.fullName`)";
        let first = column(text, "fullName");
        let last = column(text, "`)") - 1;
        assert_eq!(
            hover_range_on_disk(text, 0, first),
            hover_char_range(0, first, first + 1)
        );
        assert_eq!(
            hover_range_on_disk(text, 0, last),
            hover_char_range(0, last, last + 1)
        );
    }

    #[test]
    fn hover_range_after_wide_chars_is_in_utf16_columns() {
        for prefix in ["const s = \"😀\"; ", "const s = \"é\"; "] {
            let text = format!("{prefix}{FIELD_X}");
            let x = column(text.reference(), "x");
            assert_eq!(
                hover_range_on_disk(text.reference(), 0, x),
                hover_char_range(0, x, x + 1),
                "after {prefix:?}"
            );
        }
    }

    #[test]
    fn hover_range_on_a_two_byte_character_in_a_string_spans_one_utf16_unit() {
        let text = "iso(`field Pet.fullName @foo(\"é\") { id }`)";
        let e_acute = column(text, "é");
        assert_eq!(
            hover_range_on_disk(text, 0, e_acute),
            hover_char_range(0, e_acute, e_acute + 1)
        );
    }

    #[test]
    fn hover_range_after_crlf_and_cr_is_on_the_next_line() {
        for line_break in ["\r\n", "\r"] {
            let text = format!("const x = 1;{line_break}{FIELD_X}");
            let x = column(FIELD_X, "x");
            assert_eq!(
                hover_range_on_disk(text.reference(), 1, x),
                hover_char_range(1, x, x + 1),
                "after {line_break:?}"
            );
        }
    }

    #[test]
    fn hover_on_a_comma_between_selections_is_null() {
        let (line, character) = position_of(PET_ONE_LINE, "{ id", ",", 0);
        assert_eq!(hover_on_disk(PET_ONE_LINE, line, character), None);
        assert_eq!(hover_in_buffer(PET_ONE_LINE, "{ id", ",", 0), None);
    }

    #[test]
    fn hover_on_an_unparsed_declaration_is_null() {
        let text = "iso(`fieldd Root.foo`)";
        assert_eq!(hover_on_disk(text, 0, column(text, "fieldd")), None);
        assert_eq!(hover_on_disk(text, 0, column(text, "Root")), None);
    }

    #[test]
    fn hover_past_the_line_end_or_the_last_line_is_null() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        let end = HOME_DISK.len() as u32;
        assert_eq!(hover_text(&mut state, &one, HOME_URI, 0, end), None);
        assert_eq!(hover_text(&mut state, &one, HOME_URI, 0, end + 1), None);
        assert_eq!(hover_text(&mut state, &one, HOME_URI, 1, 0), None);
    }

    #[test]
    fn hover_of_a_path_without_text_is_null() {
        let mut state = with_config();
        let one = live_client(&mut state);
        assert_eq!(hover_text(&mut state, &one, HOME_URI, 0, 0), None);
    }

    #[test]
    fn hover_of_a_non_file_uri_is_null() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        assert_eq!(
            hover_text(&mut state, &one, "untitled:Untitled-1", 0, 0),
            None
        );
    }

    fn highlights(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        uri: &str,
        line: u32,
        character: u32,
    ) -> Option<Vec<lsp_types::DocumentHighlight>> {
        let result = request_result(
            state,
            client,
            lsp_types::request::DocumentHighlightRequest::METHOD,
            hover_params(uri, line, character),
        );
        serde_json::from_value(result)
            .expect("documentHighlight returns DocumentHighlight[] | null")
    }

    fn text_highlight(
        line: u32,
        start: u32,
        end: u32,
    ) -> Option<Vec<lsp_types::DocumentHighlight>> {
        lsp_types::DocumentHighlight {
            range: lsp_types::Range {
                start: lsp_types::Position {
                    line,
                    character: start,
                },
                end: lsp_types::Position {
                    line,
                    character: end,
                },
            },
            kind: lsp_types::DocumentHighlightKind::TEXT.wrap_some(),
        }
        .wrap_vec()
        .wrap_some()
    }

    fn highlight_of(
        line: u32,
        line_text: &str,
        needle: &str,
    ) -> Option<Vec<lsp_types::DocumentHighlight>> {
        let start = column(line_text, needle);
        text_highlight(line, start, start + needle.encode_utf16().count() as u32)
    }

    /// Returns client 1's highlights at `line:character` of `src/x.ts`, whose
    /// text on disk is `text`.
    fn highlights_on_disk(
        text: &str,
        line: u32,
        character: u32,
    ) -> Option<Vec<lsp_types::DocumentHighlight>> {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", text);
        let one = live_client(&mut state);
        highlights(&mut state, &one, X_URI, line, character)
    }

    #[test]
    fn highlight_on_a_name_is_exactly_that_token() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        let expected = highlight_of(0, HOME_DISK, "HomeRoute");
        let first = column(HOME_DISK, "HomeRoute");
        let last = first + "HomeRoute".len() as u32 - 1;
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, first), expected);
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, last), expected);
    }

    #[test]
    fn highlight_on_a_period_is_the_period() {
        assert_eq!(
            highlights_on_disk(FIELD_X, 0, column(FIELD_X, ".")),
            highlight_of(0, FIELD_X, ".")
        );
    }

    #[test]
    fn highlight_between_tokens_inside_a_literal_is_empty() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        assert_eq!(
            highlights(
                &mut state,
                &one,
                HOME_URI,
                0,
                column(HOME_DISK, " HomeRoute")
            ),
            Vec::new().wrap_some()
        );
        let trailing = "iso(`fn() => A  `)";
        assert_eq!(
            highlights_on_disk(trailing, 0, column(trailing, "  `") + 1),
            Vec::new().wrap_some()
        );
        let comma = "iso(`field Root.x { a, b }`)";
        assert_eq!(
            highlights_on_disk(comma, 0, column(comma, ",")),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn highlight_outside_every_literal_is_null() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        let opening = column(HOME_DISK, "`");
        let closing = HOME_DISK
            .rfind('`')
            .expect("the fixture has a closing backtick") as u32;
        let end = HOME_DISK.len() as u32;
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, 1), None);
        assert_eq!(
            highlights(&mut state, &one, HOME_URI, 0, column(HOME_DISK, "iso(")),
            None
        );
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, opening), None);
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, closing), None);
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, end), None);
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, end + 1), None);
        assert_eq!(highlights(&mut state, &one, HOME_URI, 1, 0), None);
    }

    #[test]
    fn highlight_of_a_path_without_text_is_null() {
        let mut state = with_config();
        let one = live_client(&mut state);
        assert_eq!(highlights(&mut state, &one, HOME_URI, 0, 0), None);
    }

    #[test]
    fn highlight_in_two_literals_is_each_literals_token() {
        let text = format!("{LOADABLE_A}\n{FIELD_X}");
        assert_eq!(
            highlights_on_disk(&text, 0, column(LOADABLE_A, "A")),
            highlight_of(0, LOADABLE_A, "A")
        );
        assert_eq!(
            highlights_on_disk(&text, 1, column(FIELD_X, "id")),
            highlight_of(1, FIELD_X, "id")
        );
        let one_line = format!("{LOADABLE_A} {FIELD_X}");
        assert_eq!(
            highlights_on_disk(&one_line, 0, column(&one_line, "id")),
            highlight_of(0, &one_line, "id")
        );
    }

    #[test]
    fn highlight_after_a_wide_char_is_in_utf16_columns() {
        let text = format!("const s = \"😀\"; {LOADABLE_A}");
        let start = column(&text, "A");
        assert_eq!(start, text.find('A').expect("the fixture has A") as u32 - 2);
        assert_eq!(
            highlights_on_disk(&text, 0, start),
            text_highlight(0, start, start + 1)
        );
    }

    #[test]
    fn highlight_reads_the_clients_buffer_and_another_client_reads_disk() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        let two = live_client(&mut state);
        handle(&mut state, did_open(one.client, HOME_URI, FIELD_X));
        let id = column(FIELD_X, "id");
        assert_eq!(
            highlights(&mut state, &one, HOME_URI, 0, id),
            highlight_of(0, FIELD_X, "id")
        );
        assert_eq!(highlights(&mut state, &two, HOME_URI, 0, id), None);
        assert_eq!(
            highlights(
                &mut state,
                &two,
                HOME_URI,
                0,
                column(HOME_DISK, "HomeRoute")
            ),
            highlight_of(0, HOME_DISK, "HomeRoute")
        );
    }

    #[test]
    fn highlight_of_a_non_file_uri_is_null() {
        let mut state = with_disk_home();
        let one = live_client(&mut state);
        assert_eq!(
            highlights(&mut state, &one, "untitled:Untitled-1", 0, 0),
            None
        );
    }

    #[test]
    fn hover_from_a_client_that_never_started_returns_no_effects() {
        let mut state = with_disk_home();
        let effects = handle(
            &mut state,
            lsp_request(
                ClientId(1),
                lsp_server::RequestId::from(1),
                lsp_types::request::HoverRequest::METHOD,
                hover_params(HOME_URI, 0, column(HOME_DISK, "HomeRoute")),
            ),
        );
        assert!(effects.is_empty());
    }

    #[test]
    fn file_absent_of_a_directory_path_does_not_remove_files_under_it() {
        let mut state = with_config();
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Present("a".to_owned()),
            }))
            .to(),
        );
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src"),
                presence: Presence::Absent,
            }))
            .to(),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert_eq!(
            contents(state.reference(), interned("src/a.ts")),
            "a".wrap_some()
        );
    }

    fn event_notification(client: ClientId, params: serde_json::Value) -> IsographEvent {
        LspEvent::Notification(LspNotification {
            client,
            notification: lsp_server::Notification {
                method: crate::lsp_socket::IsographEventNotification::METHOD.to_owned(),
                params,
            },
        })
        .to()
    }

    fn start_a_client(state: &mut IsographState<TestProfile>) -> ClientId {
        let (tx, _rx) = crossbeam::channel::unbounded();
        start_client(state, tx)
    }

    #[test]
    fn lsp_isograph_event_hello_world_returns_log_hello_world() {
        let mut state = empty();
        let client = start_a_client(&mut state);
        let effects = handle(
            &mut state,
            event_notification(
                client,
                serde_json::to_value(InternalEvent::HelloWorld).expect("serializes"),
            ),
        );
        assert!(matches!(
            effects.as_slice(),
            [IsographEffect::LogHelloWorld]
        ));
    }

    #[test]
    fn lsp_isograph_event_quit_returns_kill() {
        let mut state = empty();
        let client = start_a_client(&mut state);
        let effects = handle(
            &mut state,
            event_notification(
                client,
                serde_json::to_value(InternalEvent::Quit).expect("serializes"),
            ),
        );
        assert!(matches!(effects.as_slice(), [IsographEffect::Kill]));
    }

    #[test]
    fn lsp_isograph_event_disk_changed_interns() {
        let mut state = with_config();
        let client = start_a_client(&mut state);
        let effects = handle(
            &mut state,
            event_notification(
                client,
                serde_json::to_value(InternalEvent::DiskChanged(DiskChanged::File(
                    DiskFileChanged {
                        path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                        presence: Presence::Present("export const a = 1;\n".to_owned()),
                    },
                )))
                .expect("serializes"),
            ),
        );
        assert_disk_changed_timers(state.reference(), effects.as_slice());
        assert_eq!(
            contents(state.reference(), interned("src/a.ts")),
            "export const a = 1;\n".wrap_some()
        );
    }

    #[test]
    fn lsp_unknown_notification_returns_no_effects() {
        let mut state = empty();
        let client = start_a_client(&mut state);
        let effects = handle(
            &mut state,
            LspEvent::Notification(LspNotification {
                client,
                notification: lsp_server::Notification {
                    method: "window/logMessage".to_owned(),
                    params: serde_json::json!({}),
                },
            })
            .to(),
        );
        assert!(effects.is_empty());
    }

    fn lsp_response(client: ClientId) -> IsographEvent {
        LspEvent::Response(LspResponse {
            client,
            response: lsp_server::Response {
                id: lsp_server::RequestId::from(1),
                result: None,
                error: None,
            },
        })
        .to()
    }

    #[test]
    fn lsp_response_from_a_live_client_returns_no_effects() {
        let mut state = empty();
        let client = start_a_client(&mut state);
        let effects = handle(&mut state, lsp_response(client));
        assert!(effects.is_empty());
    }

    #[test]
    fn lsp_response_from_a_client_that_never_started_returns_no_effects() {
        let mut state = empty();
        let effects = handle(&mut state, lsp_response(ClientId(1)));
        assert!(effects.is_empty());
    }

    #[test]
    fn lsp_isograph_event_bad_params_returns_no_effects() {
        let mut state = empty();
        let client = start_a_client(&mut state);
        let effects = handle(
            &mut state,
            event_notification(client, serde_json::json!({"kind":"Nope"})),
        );
        assert!(effects.is_empty());
    }

    #[test]
    fn lsp_notification_from_a_client_that_never_started_returns_no_effects() {
        let mut state = empty();
        let effects = handle(
            &mut state,
            event_notification(
                ClientId(1),
                serde_json::to_value(InternalEvent::HelloWorld).expect("serializes"),
            ),
        );
        assert!(effects.is_empty());
        assert!(
            state
                .timers
                .guard(TimerPayload::DiagnosticsDebounce)
                .is_none()
        );
    }

    #[test]
    fn lsp_notification_disk_changed_from_a_client_that_never_started_does_not_intern() {
        let mut state = with_config();
        let effects = handle(
            &mut state,
            event_notification(
                ClientId(1),
                serde_json::to_value(InternalEvent::DiskChanged(DiskChanged::File(
                    DiskFileChanged {
                        path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                        presence: Presence::Present("export const a = 1;\n".to_owned()),
                    },
                )))
                .expect("serializes"),
            ),
        );
        assert!(effects.is_empty());
        assert!(contents(state.reference(), interned("src/a.ts")).is_none());
    }

    #[test]
    fn lsp_notification_after_gone_returns_no_effects() {
        let mut state = empty();
        let client = start_a_client(&mut state);
        handle(&mut state, ClientConnectionEvent::Gone(client).to());
        let effects = handle(
            &mut state,
            event_notification(
                client,
                serde_json::to_value(InternalEvent::HelloWorld).expect("serializes"),
            ),
        );
        assert!(effects.is_empty());
    }

    fn dummy_session(
        sender: crossbeam::channel::Sender<lsp_server::Message>,
        capabilities: lsp_types::ClientCapabilities,
    ) -> LiveSession {
        LiveSession {
            sender,
            capabilities,
            errors_subscription: None,
            published_diagnostics: PublishedDiagnostics::default(),
            outstanding: std::collections::BTreeSet::new(),
        }
    }

    #[test]
    fn client_started_stores_the_session() {
        let mut state = empty();
        let (tx, rx) = crossbeam::channel::unbounded();
        let capabilities = lsp_types::ClientCapabilities::default();
        let effects = handle(&mut state, started_event(tx, capabilities.clone()));
        let client = assigned_client(effects.as_slice());
        let session = state
            .live_sessions
            .0
            .get(&client)
            .expect("Started inserts a row");
        assert_eq!(session.capabilities, capabilities);
        assert_eq!(
            session.published_diagnostics,
            PublishedDiagnostics::default()
        );
        session
            .sender
            .send(lsp_server::Message::Notification(
                lsp_server::Notification {
                    method: "textDocument/publishDiagnostics".to_owned(),
                    params: serde_json::json!({}),
                },
            ))
            .expect("the stored sender is live");
        let lsp_server::Message::Notification(received) =
            rx.recv().expect("the test receives the notification")
        else {
            panic!("the stored sender carries Message::Notification");
        };
        assert_eq!(received.method, "textDocument/publishDiagnostics");
        assert_eq!(received.params, serde_json::json!({}));
    }

    #[test]
    fn client_gone_removes_the_session() {
        let mut state = empty();
        let (tx, _rx) = crossbeam::channel::unbounded();
        let client = start_client(&mut state, tx);
        handle(&mut state, ClientConnectionEvent::Gone(client).to());
        assert!(!state.live_sessions.0.contains_key(&client));
    }

    #[test]
    fn client_gone_of_an_unknown_id_is_a_noop() {
        let mut state = empty();
        let effects = handle(&mut state, ClientConnectionEvent::Gone(ClientId(1)).to());
        assert!(effects.is_empty());
        assert!(state.live_sessions.0.is_empty());
    }

    #[test]
    fn two_started_clients_get_different_ids() {
        let mut state = empty();
        let one = started(&mut state);
        let two = started(&mut state);
        assert_ne!(one, two);
        assert_eq!(
            state
                .live_sessions
                .0
                .keys()
                .copied()
                .collect::<HashSet<_>>(),
            HashSet::from([one, two])
        );
    }

    #[test]
    fn performing_assign_client_id_sends_the_id_to_the_session() {
        let mut state = empty();
        let (tx, _rx) = crossbeam::channel::unbounded();
        let (assign, assigned_rx) = crossbeam::channel::bounded(1);
        let effects = handle(
            &mut state,
            ClientConnectionEvent::Started(ClientStartedEvent {
                session: dummy_session(tx, lsp_types::ClientCapabilities::default()),
                assign,
            })
            .to(),
        );
        let client = assigned_client(effects.as_slice());
        let assign = effects
            .into_iter()
            .find(|effect| matches!(effect, IsographEffect::AssignClientId(_)))
            .expect("the effects assign a client");
        perform_send(assign);
        assert_eq!(assigned_rx.try_recv(), client.wrap_ok());
    }

    fn insert_live_session(
        sessions: &mut LiveSessions,
        client: ClientId,
    ) -> crossbeam::channel::Receiver<lsp_server::Message> {
        let (tx, rx) = crossbeam::channel::unbounded();
        sessions.0.insert(
            client,
            dummy_session(tx, lsp_types::ClientCapabilities::default()),
        );
        rx
    }

    fn perform_send(effect: crate::effect::IsographEffect) {
        let (event_tx, _event_rx) = tokio::sync::mpsc::unbounded_channel();
        let _ = crate::daemon::perform(
            &crate::effect::SideEffectToken::mint(),
            effect,
            &mut crate::write_artifacts::ArtifactWriter::default(),
            event_tx.reference(),
            tokio::sync::mpsc::unbounded_channel().0.reference(),
        );
    }

    #[test]
    fn reply_of_a_client_that_is_not_in_the_map_is_none() {
        let mut sessions = LiveSessions::default();
        assert!(
            sessions
                .reply(ClientId(1), lsp_server::RequestId::from(1))
                .is_none()
        );
    }

    #[test]
    fn reply_then_after_compute_of_a_live_client_sends_the_closed_over_id() {
        let mut sessions = LiveSessions::default();
        let client = ClientId(1);
        let id = lsp_server::RequestId::from(1);
        let rx = insert_live_session(&mut sessions, client);
        let before = sessions
            .reply(client, id.clone())
            .expect("reply of a live client is Some");
        assert!(
            sessions
                .0
                .get(&client)
                .expect("the client is live")
                .outstanding
                .contains(&id)
        );
        let after = sessions
            .before_compute(before)
            .expect("before_compute of an outstanding id is Some");
        let send = sessions
            .after_compute(after, serde_json::json!([]).wrap_ok())
            .expect("after_compute of an outstanding id is Some");
        assert!(
            sessions
                .0
                .get(&client)
                .expect("the client is live")
                .outstanding
                .is_empty()
        );
        perform_send(crate::effect::IsographEffect::SendLspResponse(
            crate::effect::SendLspResponseEffect { send }.boxed(),
        ));
        let lsp_server::Message::Response(response) = rx.recv().expect("perform sends on reply")
        else {
            panic!("perform sends Message::Response");
        };
        assert_eq!(response.id, id);
        assert_eq!(response.result, serde_json::json!([]).wrap_some());
        assert!(response.error.is_none());
    }

    #[test]
    fn before_compute_after_removing_the_client_is_none() {
        let mut sessions = LiveSessions::default();
        let client = ClientId(1);
        let rx = insert_live_session(&mut sessions, client);
        let before = sessions
            .reply(client, lsp_server::RequestId::from(1))
            .expect("reply of a live client is Some");
        sessions.0.remove(&client);
        assert!(sessions.before_compute(before).is_none());
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn after_compute_after_removing_the_client_is_none() {
        let mut sessions = LiveSessions::default();
        let client = ClientId(1);
        let rx = insert_live_session(&mut sessions, client);
        let before = sessions
            .reply(client, lsp_server::RequestId::from(1))
            .expect("reply of a live client is Some");
        let after = sessions
            .before_compute(before)
            .expect("before_compute of an outstanding id is Some");
        sessions.0.remove(&client);
        assert!(
            sessions
                .after_compute(after, serde_json::json!([]).wrap_ok())
                .is_none()
        );
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn before_compute_after_removing_the_id_is_none() {
        let mut sessions = LiveSessions::default();
        let client = ClientId(1);
        let id = lsp_server::RequestId::from(1);
        let rx = insert_live_session(&mut sessions, client);
        let before = sessions
            .reply(client, id.clone())
            .expect("reply of a live client is Some");
        sessions
            .0
            .get_mut(&client)
            .expect("the client is live")
            .outstanding
            .remove(&id);
        assert!(sessions.before_compute(before).is_none());
        assert!(rx.try_recv().is_err());
    }

    #[test]
    fn after_compute_after_removing_the_id_is_none() {
        let mut sessions = LiveSessions::default();
        let client = ClientId(1);
        let id = lsp_server::RequestId::from(1);
        let rx = insert_live_session(&mut sessions, client);
        let before = sessions
            .reply(client, id.clone())
            .expect("reply of a live client is Some");
        let after = sessions
            .before_compute(before)
            .expect("before_compute of an outstanding id is Some");
        sessions
            .0
            .get_mut(&client)
            .expect("the client is live")
            .outstanding
            .remove(&id);
        assert!(
            sessions
                .after_compute(after, serde_json::json!([]).wrap_ok())
                .is_none()
        );
        assert!(rx.try_recv().is_err());
    }

    fn start_with_capabilities(
        state: &mut IsographState<TestProfile>,
        capabilities: lsp_types::ClientCapabilities,
    ) -> (ClientId, crossbeam::channel::Receiver<lsp_server::Message>) {
        let (tx, rx) = crossbeam::channel::unbounded();
        let client = assigned_client(handle(state, started_event(tx, capabilities)).as_slice());
        (client, rx)
    }

    fn diagnostics_client(
        state: &mut IsographState<TestProfile>,
    ) -> (ClientId, crossbeam::channel::Receiver<lsp_server::Message>) {
        start_with_capabilities(state, diagnostics_capabilities())
    }

    fn assert_disk_changed_timers(state: &IsographState<TestProfile>, effects: &[IsographEffect]) {
        assert_diagnostics_timers(state, effects);
        armed_timer(effects, state.timers.guard(TimerPayload::CompileDebounce));
    }

    fn fire(
        state: &mut IsographState<TestProfile>,
        effects: Vec<IsographEffect>,
    ) -> Vec<IsographEffect> {
        let timer = armed_timer(
            effects.as_slice(),
            state.timers.guard(TimerPayload::DiagnosticsDebounce),
        )
        .event;
        fire_timer(state, timer)
    }

    /// Fires the timer of the diagnostics of the whole project.
    fn fire_project(
        state: &mut IsographState<TestProfile>,
        effects: Vec<IsographEffect>,
    ) -> Vec<IsographEffect> {
        let guard = state.timers.guard(TimerPayload::ProjectDiagnosticsDebounce);
        let timer = armed_timer(effects.as_slice(), guard).event;
        fire_timer(state, timer)
    }

    /// Performs every effect and returns every notification that `rx` received,
    /// keyed by URI.
    fn published(
        effects: Vec<IsographEffect>,
        rx: &crossbeam::channel::Receiver<lsp_server::Message>,
    ) -> HashMap<String, Vec<lsp_types::Diagnostic>> {
        perform_all(effects);
        drained(rx)
    }

    fn perform_all(effects: Vec<IsographEffect>) {
        effects.into_iter().for_each(perform_send);
    }

    fn uris(sent: &HashMap<String, Vec<lsp_types::Diagnostic>>) -> HashSet<&str> {
        sent.keys().map(String::as_str).collect()
    }

    fn drained(
        rx: &crossbeam::channel::Receiver<lsp_server::Message>,
    ) -> HashMap<String, Vec<lsp_types::Diagnostic>> {
        rx.try_iter()
            .map(|message| {
                let lsp_server::Message::Notification(notification) = message else {
                    panic!("diagnostics arrive as notifications");
                };
                assert_eq!(
                    notification.method,
                    <lsp_types::notification::PublishDiagnostics as Notification>::METHOD
                );
                let params: lsp_types::PublishDiagnosticsParams =
                    serde_json::from_value(notification.params)
                        .expect("the notification carries PublishDiagnosticsParams");
                assert_eq!(params.version, None);
                (params.uri.as_str().to_owned(), params.diagnostics)
            })
            .collect()
    }

    fn change(client: ClientId, uri: &str, text: &str) -> IsographEvent {
        did_change(client, uri, serde_json::json!([{ "text": text }]))
    }

    const BROKEN: &str = "iso(`fn`)";
    const EMPTY_LITERAL: &str = "iso(` `)";
    const CLEAN: &str = "export const User = iso(`entity User`)()";

    fn empty_literal_message() -> String {
        "Expected a declaration. An isograph literal cannot be empty.".to_owned()
    }

    #[test]
    fn did_open_of_a_broken_literal_publishes_its_errors_when_the_timer_fires() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let effects = fire(&mut state, armed);
        assert!(matches!(
            effects.as_slice(),
            [IsographEffect::PublishDiagnostics(_)]
        ));
        let sent = published(effects, rx.reference());
        assert_eq!(uris(sent.reference()), HashSet::from([X_URI]));
        let diagnostics = sent.get(X_URI).expect("the open file is published");
        assert!(!diagnostics.is_empty());
        assert!(diagnostics.iter().all(|diagnostic| {
            diagnostic.severity == lsp_types::DiagnosticSeverity::ERROR.wrap_some()
                && diagnostic.source == "isograph".to_owned().wrap_some()
                && diagnostic.code.is_none()
        }));
    }

    #[test]
    fn an_unreadable_file_has_a_diagnostic_until_the_editor_opens_it() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let error = Diagnostic::new("The file could not be read.", None);
        let scan = DiskScanEvent {
            complete_subtrees: Default::default(),
            files: (interned("src/x.ts"), error.wrap_err()).wrap_vec(),
        };
        let armed = handle(&mut state, scan.to());
        let sent = published(fire_project(&mut state, armed), rx.reference());
        let [diagnostic] = sent[X_URI].as_slice() else {
            panic!("the file has one error");
        };
        assert_eq!(diagnostic.message, "The file could not be read.");
        let armed = handle(&mut state, did_open(client_1, X_URI, CLEAN));
        let sent = published(fire(&mut state, armed), rx.reference());
        assert!(sent[X_URI].is_empty());
    }

    #[test]
    fn diagnostic_columns_are_utf16_code_units() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(
            &mut state,
            did_open(client_1, X_URI, "const é = 1;\nconst 😀 = iso(`fn`)"),
        );
        let effects = fire(&mut state, armed);
        let sent = published(effects, rx.reference());
        let parsed = isograph_parser::parse_iso_literal("fn");
        let first = sent.get(X_URI).expect("the open file is published")[0]
            .range
            .start;
        assert_eq!(first.line, 1);
        assert_eq!(
            first.character,
            "const 😀 = iso(`".encode_utf16().count() as u32 + parsed.errors[0].location.0.start
        );
    }

    #[test]
    fn crlf_before_the_literal_puts_its_diagnostics_on_line_one() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(
            &mut state,
            did_open(client_1, X_URI, "const a = 1;\r\niso(`fn`)"),
        );
        let effects = fire(&mut state, armed);
        let sent = published(effects, rx.reference());
        let diagnostics = sent.get(X_URI).expect("the open file is published");
        assert!(!diagnostics.is_empty());
        assert!(
            diagnostics
                .iter()
                .all(|diagnostic| diagnostic.range.start.line == 1)
        );
    }

    #[test]
    fn a_file_with_no_literals_publishes_nothing() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, "const a = 1;"));
        assert!(fire(&mut state, armed).is_empty());
    }

    #[test]
    fn a_whitespace_only_literal_publishes_the_empty_literal_error() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, EMPTY_LITERAL));
        let effects = fire(&mut state, armed);
        let sent = published(effects, rx.reference());
        let diagnostics = sent.get(X_URI).expect("the open file is published");
        assert_eq!(
            diagnostics
                .iter()
                .map(|diagnostic| diagnostic.message.clone())
                .collect::<Vec<_>>(),
            empty_literal_message().wrap_vec()
        );
    }

    #[test]
    fn an_editor_buffer_selecting_an_undefined_field_publishes_that_validation_error() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let text = "export const x = iso(`field Root.x { nope }`)(() => null)";
        let armed = handle(&mut state, did_open(client_1, X_URI, text));
        let effects = fire(&mut state, armed);
        let start = text.find("nope").expect("the fixture selects nope") as u32;
        assert_eq!(
            published(effects, rx.reference()),
            HashMap::from([(
                X_URI.to_owned(),
                lsp_types::Diagnostic {
                    range: lsp_types::Range::new(
                        lsp_types::Position::new(0, start),
                        lsp_types::Position::new(0, start + 4)
                    ),
                    severity: lsp_types::DiagnosticSeverity::ERROR.wrap_some(),
                    source: "isograph".to_owned().wrap_some(),
                    message: "Field `Root.nope` is not defined.".to_owned(),
                    ..Default::default()
                }
                .wrap_vec()
            )])
        );
    }

    #[test]
    fn a_redeclared_name_publishes_the_earlier_declaration_as_related_information() {
        let mut state = with_config();
        let capabilities = lsp_types::ClientCapabilities {
            text_document: lsp_types::TextDocumentClientCapabilities {
                publish_diagnostics: lsp_types::PublishDiagnosticsClientCapabilities {
                    related_information: true.wrap_some(),
                    ..Default::default()
                }
                .wrap_some(),
                ..Default::default()
            }
            .wrap_some(),
            ..Default::default()
        };
        let (client_1, rx) = start_with_capabilities(&mut state, capabilities);
        let text = "iso(`struct Cursor(String)`); iso(`struct Cursor(String)`);";
        let armed = handle(&mut state, did_open(client_1, X_URI, text));
        let effects = fire(&mut state, armed);
        let first = text.find("Cursor").expect("the fixture declares Cursor") as u32;
        let sent = published(effects, rx.reference());
        let diagnostics = sent.get(X_URI).expect("the open file is published");
        assert_eq!(
            diagnostics[0].related_information,
            lsp_types::DiagnosticRelatedInformation {
                location: lsp_types::Location {
                    uri: X_URI.parse().expect("X_URI is a URI"),
                    range: lsp_types::Range::new(
                        lsp_types::Position::new(0, first),
                        lsp_types::Position::new(0, first + "Cursor".len() as u32)
                    ),
                },
                message: "The earlier declaration.".to_owned(),
            }
            .wrap_vec()
            .wrap_some()
        );
    }

    #[test]
    fn a_literal_with_only_a_host_language_problem_publishes_that_problem() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(
            &mut state,
            did_open(client_1, X_URI, "export const User = iso`entity User`"),
        );
        let effects = fire(&mut state, armed);
        assert_eq!(
            published(effects, rx.reference())[X_URI]
                .iter()
                .map(|diagnostic| diagnostic.message.as_str())
                .collect::<Vec<_>>(),
            "You must call the iso function with parentheses. \"iso`...`\" is not supported"
                .wrap_vec()
        );
    }

    #[test]
    fn fixing_a_published_file_publishes_an_empty_list_once() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let effects = fire(&mut state, armed);
        assert!(!published(effects, rx.reference())[X_URI].is_empty());
        let armed = handle(&mut state, change(client_1, X_URI, CLEAN));
        let effects = fire(&mut state, armed);
        assert_eq!(
            published(effects, rx.reference()),
            HashMap::from([(X_URI.to_owned(), Vec::new())])
        );
        let armed = handle(&mut state, change(client_1, X_URI, CLEAN));
        assert!(fire(&mut state, armed).is_empty());
    }

    #[test]
    fn breaking_a_clean_file_publishes_its_errors() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, CLEAN));
        assert!(fire(&mut state, armed).is_empty());
        let armed = handle(&mut state, change(client_1, X_URI, BROKEN));
        let effects = fire(&mut state, armed);
        assert!(!published(effects, rx.reference())[X_URI].is_empty());
    }

    #[test]
    fn an_identical_change_after_a_publish_publishes_nothing() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let effects = fire(&mut state, armed);
        assert_eq!(
            uris(published(effects, rx.reference()).reference()),
            HashSet::from([X_URI])
        );
        let armed = handle(&mut state, change(client_1, X_URI, BROKEN));
        assert!(fire(&mut state, armed).is_empty());
    }

    #[test]
    fn two_changes_before_a_fire_publish_the_second_text_once() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let first = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let first = armed_timer(
            first.as_slice(),
            state.timers.guard(TimerPayload::DiagnosticsDebounce),
        )
        .event;
        let second = handle(&mut state, change(client_1, X_URI, EMPTY_LITERAL));
        assert!(handle(&mut state, first.to()).is_empty());
        let effects = fire(&mut state, second);
        let sent = published(effects, rx.reference());
        assert_eq!(
            sent[X_URI]
                .iter()
                .map(|diagnostic| diagnostic.message.clone())
                .collect::<Vec<_>>(),
            empty_literal_message().wrap_vec()
        );
    }

    #[test]
    fn the_same_firing_delivered_twice_publishes_once() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let timer = armed_timer(
            armed.as_slice(),
            state.timers.guard(TimerPayload::DiagnosticsDebounce),
        )
        .event;
        assert_eq!(fire_timer(&mut state, timer).len(), 1);
        assert!(handle(&mut state, timer.to()).is_empty());
    }

    #[test]
    fn closing_a_file_replaces_its_errors_only_with_those_of_the_whole_project() {
        for (disk, expected) in [
            (None, Vec::new()),
            (CLEAN.wrap_some(), Vec::new()),
            (
                EMPTY_LITERAL.wrap_some(),
                empty_literal_message().wrap_vec(),
            ),
        ] {
            let mut state = with_config();
            if let Some(disk) = disk {
                state
                    .db
                    .insert_disk_file(interned("src/x.ts"), disk.to_owned());
            }
            let (client_1, rx) = diagnostics_client(&mut state);
            let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
            let effects = fire(&mut state, armed);
            assert_eq!(
                uris(published(effects, rx.reference()).reference()),
                HashSet::from([X_URI]),
                "{disk:?}"
            );
            let armed = handle(&mut state, did_close(client_1, X_URI));
            let short = armed_timer(
                armed.as_slice(),
                state.timers.guard(TimerPayload::DiagnosticsDebounce),
            )
            .event;
            assert!(fire_timer(&mut state, short).is_empty());
            let effects = fire_project(&mut state, armed);
            let sent = published(effects, rx.reference());
            assert_eq!(uris(sent.reference()), HashSet::from([X_URI]));
            assert_eq!(
                sent[X_URI]
                    .iter()
                    .map(|diagnostic| diagnostic.message.clone())
                    .collect::<Vec<_>>(),
                expected,
                "{disk:?}"
            );
        }
    }

    const UNOPENED_URI: &str = "file:///tmp/proj/src/y.ts";

    /// A project in which `src/y.ts` is not open and selects a field that
    /// `src/x.ts`, which is open, no longer declares.
    fn renamed_in_an_editor() -> (IsographState<TestProfile>, TestClient, Vec<IsographEffect>) {
        let mut state = with_config();
        let y = "export const b = iso(`field Root.b { a }`)(() => null)";
        disk_changed(&mut state, "/tmp/proj/src/y.ts", y);
        let (client, rx) = diagnostics_client(&mut state);
        handle(&mut state, did_open(client, X_URI, DECLARATION));
        let armed = handle(&mut state, change(client, X_URI, RENAMED));
        (state, TestClient { client, rx }, armed)
    }

    const DECLARATION: &str = "export const a = iso(`field Root.a`)(() => null)";
    const RENAMED: &str = "export const c = iso(`field Root.c`)(() => null)";

    #[test]
    fn the_short_timer_publishes_nothing_for_a_file_that_is_not_open() {
        let (mut state, _client, armed) = renamed_in_an_editor();
        assert!(fire(&mut state, armed).is_empty());
    }

    #[test]
    fn the_long_timer_publishes_the_errors_of_a_compile_for_a_file_that_is_not_open() {
        let (mut state, TestClient { rx, .. }, armed) = renamed_in_an_editor();
        let effects = fire_project(&mut state, armed);
        let sent = published(effects, rx.reference());
        assert_eq!(uris(sent.reference()), HashSet::from([UNOPENED_URI]));

        disk_changed(&mut state, "/tmp/proj/src/x.ts", RENAMED);
        let compiled = crate::compile::project_errors(state.compile_input().reference())
            .expect("the config directory is set");
        assert_eq!(
            sent[UNOPENED_URI]
                .iter()
                .map(|diagnostic| (diagnostic.range.wrap_some(), diagnostic.message.as_str()))
                .collect::<Vec<_>>(),
            compiled
                .iter()
                .map(|report| {
                    let range = report.location.as_ref().map(|location| location.range);
                    (range, report.message.as_str())
                })
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_change_replaces_the_long_timer() {
        let (mut state, TestClient { client, .. }, armed) = renamed_in_an_editor();
        let guard = state.timers.guard(TimerPayload::ProjectDiagnosticsDebounce);
        let first = armed_timer(armed.as_slice(), guard).event;
        handle(&mut state, change(client, X_URI, RENAMED));
        assert!(handle(&mut state, first.to()).is_empty());
        assert!(
            state
                .timers
                .guard(TimerPayload::ProjectDiagnosticsDebounce)
                .is_some()
        );
    }

    #[test]
    fn the_short_timer_keeps_the_errors_of_a_file_that_is_not_open() {
        let (mut state, TestClient { client, rx }, armed) = renamed_in_an_editor();
        let effects = fire_project(&mut state, armed);
        published(effects, rx.reference());
        let armed = handle(&mut state, change(client, X_URI, BROKEN));
        let effects = fire(&mut state, armed);
        assert_eq!(
            uris(published(effects, rx.reference()).reference()),
            HashSet::from([X_URI])
        );
        let armed = handle(&mut state, change(client, X_URI, DECLARATION));
        let effects = fire_project(&mut state, armed);
        assert_eq!(
            published(effects, rx.reference()),
            HashMap::from([
                (X_URI.to_owned(), Vec::new()),
                (UNOPENED_URI.to_owned(), Vec::new())
            ])
        );
    }

    #[test]
    fn deleting_a_file_that_is_not_open_clears_its_errors() {
        let (mut state, TestClient { rx, .. }, armed) = renamed_in_an_editor();
        let effects = fire_project(&mut state, armed);
        published(effects, rx.reference());
        let deleted = handle(
            &mut state,
            disk_file_changed("/tmp/proj/src/y.ts", Presence::Absent),
        );
        let effects = fire_project(&mut state, deleted);
        assert_eq!(
            published(effects, rx.reference()),
            HashMap::from([(UNOPENED_URI.to_owned(), Vec::new())])
        );
    }

    fn present(path: &str, contents: &str) -> IsographEvent {
        InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
            path: absolute_path_for_test(path),
            presence: Presence::Present(contents.to_owned()),
        }))
        .to()
    }

    #[test]
    fn an_applied_disk_changed_arms_the_diagnostics_and_compile_debounces() {
        let mut state = with_config();
        let removed = DiskChanged::FolderRemoved(FolderRemoved {
            path: absolute_path_for_test("/tmp/proj/src"),
        });
        for change in [
            present("/tmp/proj/src/x.ts", CLEAN),
            disk_file_changed("/tmp/proj/src/x.ts", Presence::Absent),
            InternalEvent::DiskChanged(removed).to(),
        ] {
            let effects = handle(&mut state, change);
            assert_disk_changed_timers(state.reference(), effects.as_slice());
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_disk_changed_whose_path_is_rejected_does_not_arm_either_debounce() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let mut state = with_config();
        let (_, _rx) = diagnostics_client(&mut state);
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test(OsStr::from_bytes(b"/tmp/proj/src/\xFF.ts")),
                presence: Presence::Present(CLEAN.to_owned()),
            }))
            .to(),
        );
        assert!(effects.is_empty());
    }

    #[test]
    fn firing_the_compile_debounce_compiles_and_clears_it() {
        let mut state = with_config();
        let armed = handle(&mut state, present("/tmp/proj/src/a.ts", BROKEN));
        let timer = armed_timer(
            armed.as_slice(),
            state.timers.guard(TimerPayload::CompileDebounce),
        )
        .event;
        assert!(matches!(
            fire_timer(&mut state, timer).as_slice(),
            [IsographEffect::WriteBuiltIns(_)]
        ));
        assert!(state.timers.guard(TimerPayload::CompileDebounce).is_none());
    }

    #[test]
    fn a_superseded_compile_firing_returns_no_effects() {
        let mut state = with_config();
        let first = handle(&mut state, present("/tmp/proj/src/a.ts", CLEAN));
        let first = armed_timer(
            first.as_slice(),
            state.timers.guard(TimerPayload::CompileDebounce),
        )
        .event;
        handle(&mut state, present("/tmp/proj/src/b.ts", CLEAN));
        assert!(handle(&mut state, first.to()).is_empty());
        assert!(state.timers.guard(TimerPayload::CompileDebounce).is_some());
    }

    #[test]
    fn a_compile_firing_does_not_clear_the_diagnostics_debounce() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let armed = handle(&mut state, present("/tmp/proj/src/a.ts", CLEAN));
        let compile = armed_timer(
            armed.as_slice(),
            state.timers.guard(TimerPayload::CompileDebounce),
        )
        .event;
        handle(&mut state, compile.to());
        assert!(
            state
                .timers
                .guard(TimerPayload::DiagnosticsDebounce)
                .is_some()
        );
    }

    #[test]
    fn a_diagnostics_firing_does_not_clear_the_compile_debounce() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        handle(&mut state, present("/tmp/proj/src/a.ts", CLEAN));
        let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        fire(&mut state, armed);
        assert!(state.timers.guard(TimerPayload::CompileDebounce).is_some());
    }

    #[test]
    fn a_watch_errors_request_schedules_a_collection() {
        let mut state = with_config();
        let client = started(&mut state);
        handle(
            &mut state,
            lsp_request(
                client,
                lsp_server::RequestId::from(1),
                "isograph/watchErrors",
                serde_json::Value::Null,
            ),
        );
        assert!(
            state
                .timers
                .guard(TimerPayload::GarbageCollection)
                .is_some()
        );
    }

    #[test]
    fn did_open_does_not_arm_the_compile_debounce() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        handle(&mut state, did_open(client_1, X_URI, BROKEN));
        assert!(state.timers.guard(TimerPayload::CompileDebounce).is_none());
    }

    #[test]
    fn a_client_without_an_open_document_receives_the_errors_of_the_project() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", BROKEN);
        let (tx, rx) = crossbeam::channel::unbounded();
        let armed = handle(&mut state, started_event(tx, diagnostics_capabilities()));
        let effects = fire_project(&mut state, armed);
        assert_eq!(
            uris(published(effects, rx.reference()).reference()),
            HashSet::from([X_URI])
        );
    }

    #[test]
    fn a_client_that_does_not_accept_diagnostics_starts_no_timer() {
        let mut state = with_config();
        started(&mut state);
        assert!(
            state
                .timers
                .guard(TimerPayload::DiagnosticsDebounce)
                .is_none()
        );
        assert!(
            state
                .timers
                .guard(TimerPayload::ProjectDiagnosticsDebounce)
                .is_none()
        );
    }

    #[test]
    fn a_client_that_connects_receives_the_read_errors() {
        let mut state = with_config();
        let error = Diagnostic::new("The file could not be read.", None);
        state
            .db
            .set_disk_file(interned("src/x.ts"), error.wrap_err());
        let (tx, rx) = crossbeam::channel::unbounded();
        let armed = handle(&mut state, started_event(tx, diagnostics_capabilities()));
        let sent = published(fire_project(&mut state, armed), rx.reference());
        assert_eq!(uris(sent.reference()), HashSet::from([X_URI]));
    }

    #[test]
    fn editor_buffers_outside_the_globs_or_skipped_by_the_host_publish_nothing() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        handle(
            &mut state,
            did_open(client_1, "file:///tmp/proj/other/x.ts", BROKEN),
        );
        let armed = handle(
            &mut state,
            did_open(client_1, "file:///tmp/proj/src/README.md", BROKEN),
        );
        assert!(fire(&mut state, armed).is_empty());
    }

    #[test]
    fn a_parse_error_in_an_iso_block_publishes_at_its_range_in_the_markdown_buffer() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let literal = "fn\n";
        let armed = handle(
            &mut state,
            did_open_markdown(
                client_1,
                README_URI,
                &format!("Intro\n\n```iso\n{literal}```\n"),
            ),
        );
        let effects = fire(&mut state, armed);
        let position = |offset: u32| {
            let before = &literal[..offset as usize];
            let line_start = before.rfind('\n').map_or(0, |index| index + 1);
            lsp_types::Position::new(
                3 + before.matches('\n').count() as u32,
                (before.len() - line_start) as u32,
            )
        };
        let expected = isograph_parser::parse_iso_literal(literal)
            .errors
            .iter()
            .map(|error| {
                (
                    lsp_types::Range::new(
                        position(error.location.0.start),
                        position(error.location.0.end),
                    ),
                    error.message.to_string(),
                )
            })
            .collect::<Vec<_>>();
        assert!(!expected.is_empty());
        assert_eq!(
            published(effects, rx.reference())[README_URI]
                .iter()
                .map(|diagnostic| (diagnostic.range, diagnostic.message.clone()))
                .collect::<Vec<_>>(),
            expected
        );
    }

    #[test]
    fn an_undeclared_entity_or_a_missing_export_in_a_markdown_buffer_publishes_nothing() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        let armed = handle(
            &mut state,
            did_open_markdown(
                client_1,
                README_URI,
                "```iso\nfield User.Avatar { name }\n```\n\n```ts\niso(`field User.Badge { name }`)\n```\n",
            ),
        );
        assert!(fire(&mut state, armed).is_empty());
    }

    #[test]
    fn two_clients_with_one_path_each_receive_diagnostics_of_their_own_buffer() {
        let mut state = with_config();
        let (client_1, rx_1) = diagnostics_client(&mut state);
        let (client_2, rx_2) = diagnostics_client(&mut state);
        handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let armed = handle(&mut state, did_open(client_2, X_URI, EMPTY_LITERAL));
        let effects = fire(&mut state, armed);
        assert_eq!(effects.len(), 2);
        let expected_1 = isograph_lsp::lsp_diagnostics_for_file(
            state.db.reference(),
            client_1,
            interned("src/x.ts"),
        )
        .clone()
        .expect("client 1 has a buffer")
        .into_iter()
        .map(|error| error.into_lsp(|_| None))
        .collect::<Vec<_>>();
        perform_all(effects);
        let sent_1 = drained(rx_1.reference());
        let sent_2 = drained(rx_2.reference());
        assert_eq!(sent_1, HashMap::from([(X_URI.to_owned(), expected_1)]));
        assert!(
            sent_1[X_URI]
                .iter()
                .all(|diagnostic| diagnostic.message != empty_literal_message())
        );
        assert_eq!(
            sent_2[X_URI]
                .iter()
                .map(|diagnostic| diagnostic.message.clone())
                .collect::<Vec<_>>(),
            empty_literal_message().wrap_vec()
        );
        let armed = handle(&mut state, change(client_2, X_URI, CLEAN));
        let effects = fire(&mut state, armed);
        assert_eq!(effects.len(), 1);
        perform_all(effects);
        assert_eq!(
            drained(rx_2.reference()),
            HashMap::from([(X_URI.to_owned(), Vec::new())])
        );
        assert!(matches!(
            rx_1.try_recv(),
            Err(crossbeam::channel::TryRecvError::Empty)
        ));
    }

    #[test]
    fn another_clients_editor_buffer_is_not_published_to_a_client() {
        let mut state = with_config();
        let (client_1, rx_1) = diagnostics_client(&mut state);
        let (_, rx_2) = diagnostics_client(&mut state);
        let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        let effects = fire(&mut state, armed);
        assert_eq!(effects.len(), 1);
        perform_all(effects);
        assert_eq!(
            uris(drained(rx_1.reference()).reference()),
            HashSet::from([X_URI])
        );
        assert!(matches!(
            rx_2.try_recv(),
            Err(crossbeam::channel::TryRecvError::Empty)
        ));
    }

    #[test]
    fn a_client_gone_before_the_fire_receives_nothing() {
        let mut state = with_config();
        let (client_1, _rx_1) = diagnostics_client(&mut state);
        let (client_2, rx_2) = diagnostics_client(&mut state);
        handle(&mut state, did_open(client_2, X_URI, BROKEN));
        let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
        handle(&mut state, ClientConnectionEvent::Gone(client_1).to());
        let effects = fire(&mut state, armed);
        assert_eq!(effects.len(), 1);
        assert_eq!(
            uris(published(effects, rx_2.reference()).reference()),
            HashSet::from([X_URI])
        );
    }

    #[test]
    fn a_client_without_the_publish_diagnostics_capability_receives_nothing() {
        let without_text_document = lsp_types::ClientCapabilities::default();
        let without_publish_diagnostics = lsp_types::ClientCapabilities {
            text_document: lsp_types::TextDocumentClientCapabilities::default().wrap_some(),
            ..Default::default()
        };
        for capabilities in [without_text_document, without_publish_diagnostics] {
            let mut state = with_config();
            let (client_1, rx) = start_with_capabilities(&mut state, capabilities);
            let armed = handle(&mut state, did_open(client_1, X_URI, BROKEN));
            assert!(fire(&mut state, armed).is_empty());
            assert!(matches!(
                rx.try_recv(),
                Err(crossbeam::channel::TryRecvError::Empty)
            ));
        }
    }

    #[test]
    fn rejected_document_notifications_do_not_arm_the_debounce() {
        let mut state = with_config();
        let (client_1, _rx) = diagnostics_client(&mut state);
        let ranged = serde_json::json!([{
            "range": {
                "start": { "line": 0, "character": 0 },
                "end": { "line": 0, "character": 1 }
            },
            "text": "ranged"
        }]);
        let effects = [
            handle(
                &mut state,
                did_open(client_1, "https://example.net/a.ts", BROKEN),
            ),
            handle(&mut state, did_change(client_1, X_URI, ranged)),
            handle(&mut state, did_open(ClientId(9), X_URI, BROKEN)),
        ];
        assert!(effects.iter().all(Vec::is_empty));
    }

    const Y_URI: &str = "file:///tmp/proj/src/y.ts";

    fn include_declaration() -> serde_json::Value {
        serde_json::json!({ "includeDeclaration": true })
    }

    fn exclude_declaration() -> serde_json::Value {
        serde_json::json!({ "includeDeclaration": false })
    }

    fn references_result(
        state: &mut IsographState<TestProfile>,
        client: &TestClient,
        uri: &str,
        character: u32,
        context: serde_json::Value,
    ) -> serde_json::Value {
        let mut params = hover_params(uri, 0, character);
        params["context"] = context;
        request_result(
            state,
            client,
            lsp_types::request::References::METHOD,
            params,
        )
    }

    /// A location as
    /// `(uri, start line, start character, end line, end character)`.
    type LocationKey = (String, u32, u32, u32, u32);

    fn sorted_locations(result: serde_json::Value) -> Vec<LocationKey> {
        sorted(
            serde_json::from_value::<Vec<lsp_types::Location>>(result)
                .expect("references returns Location[]")
                .into_iter()
                .map(|location| {
                    (
                        location.uri.as_str().to_owned(),
                        location.range.start.line,
                        location.range.start.character,
                        location.range.end.line,
                        location.range.end.character,
                    )
                })
                .collect(),
        )
    }

    fn sorted(mut locations: Vec<LocationKey>) -> Vec<LocationKey> {
        locations.sort();
        locations
    }

    fn nth_column(text: &str, needle: &str, nth: usize) -> u32 {
        text.match_indices(needle)
            .nth(nth)
            .expect("the fixture contains the needle")
            .0 as u32
    }

    fn reference_at(file: &str, text: &str, needle: &str, nth: usize) -> LocationKey {
        let start = nth_column(text, needle, nth);
        (
            format!("file:///tmp/proj/src/{file}"),
            0,
            start,
            0,
            start + needle.len() as u32,
        )
    }

    #[test]
    fn rename_resolves_a_nested_selection_from_the_buffer_and_ignores_host_strings() {
        let definitions = r#"const text = "iso(`field String.parent to String`)";
            iso(`field String.parent to Number`);
            iso(`field Number.name`);
            iso(`field String.name`);"#;
        let page = "/* 𐐀 */ iso (`field String.page { parent { label: name } }`)";
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/x.ts", definitions);
        disk_changed(
            &mut state,
            "/tmp/proj/src/y.ts",
            "iso(`field String.page { name }`)",
        );
        let client = live_client(&mut state);
        handle(&mut state, did_open(client.client, Y_URI, page));
        let range = |text, after| {
            let (line, start) = position_of(text, after, "name", 0);
            lsp_types::Range::new(
                lsp_types::Position::new(line, start),
                lsp_types::Position::new(line, start + 4),
            )
        };
        let usage = range(page, "label");
        let mut params = hover_params(Y_URI, 0, usage.start.character);
        let prepared = request_result(
            &mut state,
            &client,
            lsp_types::request::PrepareRenameRequest::METHOD,
            params.clone(),
        );
        assert_eq!(prepared, serde_json::json!(usage));
        params["newName"] = serde_json::json!("title");
        let edit = request_result(
            &mut state,
            &client,
            lsp_types::request::Rename::METHOD,
            params,
        );
        assert_eq!(
            edit,
            serde_json::json!({
                "changes": {
                    (X_URI): [{"range": range(definitions, "Number.name"), "newText": "title"}],
                    (Y_URI): [{"range": usage, "newText": "title"}]
                }
            })
        );
    }

    #[test]
    fn references_to_an_entity_come_from_field_parents_and_to_across_files() {
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Pet.ts", PET_FILE);
        disk_changed(&mut state, "/tmp/proj/src/fullName.ts", FULL_NAME_FILE);
        disk_changed(&mut state, "/tmp/proj/src/x.ts", SELECTING_FILE);
        let one = live_client(&mut state);
        let at = column(SELECTING_FILE, "Pet");
        let uses = vec![
            reference_at("Pet.ts", PET_FILE, "Pet", 1),
            reference_at("Pet.ts", PET_FILE, "Pet", 2),
            reference_at("fullName.ts", FULL_NAME_FILE, "Pet", 0),
            reference_at("x.ts", SELECTING_FILE, "Pet", 0),
        ];
        assert_eq!(
            sorted_locations(references_result(
                &mut state,
                &one,
                X_URI,
                at,
                exclude_declaration()
            )),
            sorted(uses.clone())
        );
        assert_eq!(
            sorted_locations(references_result(
                &mut state,
                &one,
                X_URI,
                at,
                include_declaration()
            )),
            sorted([uses, reference_at("Pet.ts", PET_FILE, "Pet", 0).wrap_vec()].concat())
        );
    }

    #[test]
    fn references_to_a_field_come_from_selections_in_every_file_by_field_name() {
        let aliasing = "iso(`field Pet.y { owner { n: fullName }, fullName }`)";
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Pet.ts", PET_FILE);
        disk_changed(&mut state, "/tmp/proj/src/fullName.ts", FULL_NAME_FILE);
        disk_changed(&mut state, "/tmp/proj/src/x.ts", SELECTING_FILE);
        disk_changed(&mut state, "/tmp/proj/src/y.ts", aliasing);
        let one = live_client(&mut state);
        let uses = vec![
            reference_at("x.ts", SELECTING_FILE, "fullName", 0),
            reference_at("y.ts", aliasing, "fullName", 0),
            reference_at("y.ts", aliasing, "fullName", 1),
        ];
        let with_declaration = sorted(
            [
                uses.clone(),
                reference_at("fullName.ts", FULL_NAME_FILE, "fullName", 0).wrap_vec(),
            ]
            .concat(),
        );
        assert_eq!(
            sorted_locations(references_result(
                &mut state,
                &one,
                X_URI,
                column(SELECTING_FILE, "fullName"),
                exclude_declaration()
            )),
            sorted(uses)
        );
        let from = [
            (X_URI, column(SELECTING_FILE, "fullName")),
            (Y_URI, column(aliasing, "n:")),
            (Y_URI, nth_column(aliasing, "fullName", 1)),
            (
                "file:///tmp/proj/src/fullName.ts",
                column(FULL_NAME_FILE, "fullName"),
            ),
        ];
        for (uri, character) in from {
            assert_eq!(
                sorted_locations(references_result(
                    &mut state,
                    &one,
                    uri,
                    character,
                    include_declaration()
                )),
                with_declaration,
                "{uri} at {character}"
            );
        }
    }

    #[test]
    fn references_read_the_clients_buffer_and_another_client_reads_disk() {
        let buffer = "iso(`field Pet.y { fullName }`)";
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Pet.ts", PET_FILE);
        disk_changed(&mut state, "/tmp/proj/src/fullName.ts", FULL_NAME_FILE);
        disk_changed(&mut state, "/tmp/proj/src/x.ts", SELECTING_FILE);
        disk_changed(&mut state, "/tmp/proj/src/y.ts", "const y = 1;");
        let one = live_client(&mut state);
        let two = live_client(&mut state);
        handle(&mut state, did_open(one.client, Y_URI, buffer));
        let at = column(SELECTING_FILE, "fullName");
        let on_disk = reference_at("x.ts", SELECTING_FILE, "fullName", 0);
        assert_eq!(
            sorted_locations(references_result(
                &mut state,
                &one,
                X_URI,
                at,
                exclude_declaration()
            )),
            sorted(vec![
                on_disk.clone(),
                reference_at("y.ts", buffer, "fullName", 0)
            ])
        );
        assert_eq!(
            sorted_locations(references_result(
                &mut state,
                &two,
                X_URI,
                at,
                exclude_declaration()
            )),
            on_disk.wrap_vec()
        );
    }

    #[test]
    fn references_outside_every_literal_are_null_and_without_a_target_are_empty() {
        let undefined = "iso(`field Pet.z { bogus }`)";
        let mut state = with_config();
        disk_changed(&mut state, "/tmp/proj/src/Pet.ts", PET_FILE);
        disk_changed(&mut state, "/tmp/proj/src/x.ts", undefined);
        let one = live_client(&mut state);
        assert_eq!(
            references_result(&mut state, &one, X_URI, 0, include_declaration()),
            serde_json::Value::Null
        );
        for needle in ["field", "{", "bogus"] {
            assert_eq!(
                references_result(
                    &mut state,
                    &one,
                    X_URI,
                    column(undefined, needle),
                    include_declaration()
                ),
                serde_json::json!([]),
                "{needle}"
            );
        }
    }

    mod config_changed {
        use std::collections::BTreeSet;

        use common_lang_types::{AbsolutePath, RelativePathToSourceFile};
        use isograph_compiler::{ConfigFile, ConfigText};

        use super::*;
        use crate::compile::{CompilerErrorReport, ErrorLocation, compile, project_errors};
        use crate::discover::absolute_path_for_test;
        use crate::event::ConfigChangedEvent;
        use crate::test_profile::written;

        const CLEAN: &str = "export const x = iso(`field Root.x`)(() => null)";

        fn state() -> IsographState<TestProfile> {
            IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], "one")
        }

        fn valid(
            source_files: &[&str],
            output_directory: &str,
            scan: DiskScanEvent,
        ) -> IsographEvent {
            let config = crate::discover::config_for_test(source_files, output_directory);
            ConfigChangedEvent { config, scan }.to()
        }

        fn invalid() -> IsographEvent {
            ConfigChangedEvent {
                config: ConfigFile::Readable(ConfigText::Json("{}".to_owned())),
                scan: DiskScanEvent::default(),
            }
            .to()
        }

        #[test]
        fn an_invalid_config_is_an_error_and_writes_nothing() {
            let mut state = state();
            disk_changed(&mut state, "/tmp/proj/src/x.ts", CLEAN);
            handle(&mut state, invalid());
            assert_eq!(
                project_errors(state.compile_input().reference()),
                CompilerErrorReport {
                    path: absolute_path_for_test("/tmp/proj/isograph.config.json"),
                    message:
                        "The config is not valid: missing field `source_files` at line 1 column 2"
                            .to_owned(),
                    location: ErrorLocation {
                        range: lsp_types::Range::new(
                            lsp_types::Position::new(0, 1),
                            lsp_types::Position::new(0, 2),
                        ),
                        excerpt: crate::excerpt::Excerpt {
                            lines_before: Vec::new(),
                            spanned_lines: nonempty::NonEmpty::new(crate::excerpt::SpannedLine {
                                before: "{".to_owned(),
                                highlight: "}".to_owned(),
                                after: String::new(),
                            }),
                            lines_after: Vec::new(),
                        },
                    }
                    .wrap_some(),
                    related_information: Vec::new(),
                }
                .wrap_vec()
                .wrap_ok()
            );
            assert!(compile(&mut state).is_empty());
        }

        #[test]
        fn the_error_of_the_config_is_published_until_the_config_is_corrected() {
            let mut state = state();
            let (_, rx) = diagnostics_client(&mut state);
            let uri = "file:///tmp/proj/isograph.config.json";

            let armed = handle(&mut state, invalid());
            let sent = published(fire(&mut state, armed), rx.reference());
            assert_eq!(uris(sent.reference()), HashSet::from([uri]));
            let [error] = sent[uri].as_slice() else {
                panic!("the config has one error");
            };
            assert!(error.message.contains("missing field `source_files`"));
            assert_eq!(
                error.range,
                lsp_types::Range::new(
                    lsp_types::Position::new(0, 1),
                    lsp_types::Position::new(0, 2)
                )
            );

            let armed = handle(
                &mut state,
                valid(&["src/**"], "one", DiskScanEvent::default()),
            );
            assert_eq!(
                published(fire(&mut state, armed), rx.reference()),
                HashMap::from([(uri.to_owned(), Vec::new())])
            );
        }

        #[test]
        fn hover_answers_while_the_config_is_invalid() {
            let mut state = state();
            disk_changed(&mut state, "/tmp/proj/src/x.ts", FIELD_X);
            let client = live_client(&mut state);
            handle(&mut state, invalid());
            assert_eq!(
                hover_text(
                    &mut state,
                    client.reference(),
                    X_URI,
                    0,
                    column(FIELD_X, "x")
                ),
                some("field **Root.x**")
            );
        }

        fn compared(effects: &[IsographEffect]) -> &BTreeSet<AbsolutePath> {
            effects
                .iter()
                .find_map(|effect| match effect {
                    IsographEffect::CompareArtifacts(compare) => {
                        compare.paths.reference().wrap_some()
                    }
                    _ => None,
                })
                .expect("the effects compare the artifacts")
        }

        fn artifact_path(path: &str) -> AbsolutePath {
            absolute_path_for_test(Path::new("/tmp/proj").join(path).as_path())
        }

        #[test]
        fn an_edit_of_the_config_compares_the_whole_artifact_folder() {
            let mut state = state();
            let effects = handle(
                &mut state,
                valid(&["src/**"], "two", DiskScanEvent::default()),
            );
            assert_eq!(
                compared(effects.as_slice()),
                BTreeSet::from([artifact_path("two/__isograph")]).reference()
            );
        }

        /// The watcher also posts a `ConfigChanged` when it lost events.
        #[test]
        fn a_config_changed_without_a_change_only_compares_the_artifact_folder() {
            let mut state = state();
            let unchanged = valid(&["src/**"], "one", DiskScanEvent::default());
            let effects = handle(&mut state, unchanged);
            assert_eq!(effects.len(), 1);
            assert_eq!(
                compared(effects.as_slice()),
                BTreeSet::from([artifact_path("one/__isograph")]).reference()
            );
        }

        #[test]
        fn a_fixed_config_compiles_with_its_new_globs() {
            let mut state = state();
            disk_changed(&mut state, "/tmp/proj/src/x.ts", "iso(`fn`)");
            handle(&mut state, invalid());
            let scan = DiskScanEvent {
                complete_subtrees: BTreeSet::from([RelativePathToSourceFile::config_directory()]),
                files: (interned("lib/x.ts"), CLEAN.to_owned().wrap_ok()).wrap_vec(),
            };
            handle(&mut state, valid(&["lib/**"], "one", scan));
            assert!(
                written(compile(&mut state))
                    .files
                    .0
                    .keys()
                    .any(|path| path.as_str() == "entities/Root/fields/x/output_type.ts")
            );
        }
    }
}
