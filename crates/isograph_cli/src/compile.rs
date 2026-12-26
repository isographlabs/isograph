use std::collections::BTreeSet;
use std::ops::ControlFlow;

use common_lang_types::{AbsolutePath, Diagnostic, DiagnosticResult, RelativePathToSourceFile};
use intern::Lookup;
use isograph_compiler::{
    ArtifactFolder, ClientId, CompilationProfile, ConfigFile, ConfigText, DefinitionLocation,
    FileSpan, HostLanguage, IsographDb, RelatedInformation, artifact_folder, built_ins_file,
    compiler_errors_in_file, name_location, project_globs, provided_declaration_errors,
    source_file_paths,
};
use isograph_lsp::LineIndex;
use isograph_lsp::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use lsp_types::notification::{Notification, ShowMessage};
use pico::{Database, MemoRef};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::adapter::MissingWorkingDirectory;
use crate::discover::ConfigPath;
use crate::effect::{
    CompareArtifactsEffect, IsographEffect, PublishDiagnosticsEffect, WriteArtifactsEffect,
    WriteBuiltInsEffect, no_effects,
};
use crate::event::{
    AfterCompute, ArtifactCycleEvent, ArtifactsReplacedEvent, LiveSessions, ProjectRequest,
};
use crate::excerpt::Excerpt;
use crate::lsp_request_dispatch::{
    ResponseBody, request_params, response_value, runtime_error_body,
};
use crate::state::{ArtifactFiles, IsographState, send_lsp_response};
use crate::timer::TimerPayload;
use crate::write_artifacts::{WriteArtifactsError, changed_after_each_write};

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompilerErrorReport {
    /// The path of a source file is the config directory joined with it.
    pub path: AbsolutePath,
    pub message: String,
    /// `None` for an error of the config without a known position, of a file that
    /// could not be read, of a generated file, and of a file of a plugin that
    /// has no text there.
    pub location: Option<ErrorLocation>,
    pub related_information: Vec<RelatedReport>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ErrorLocation {
    /// Lines are 0-based, and columns count UTF-16 code units, as in LSP.
    pub range: lsp_types::Range,
    pub excerpt: Excerpt,
}

impl CompilerErrorReport {
    fn without_location(path: AbsolutePath, error: &Diagnostic) -> Self {
        Self {
            path,
            message: error.message.to_string(),
            location: None,
            related_information: Vec::new(),
        }
    }
}

impl ErrorLocation {
    fn new(text: &str, line_index: &LineIndex, span: FileSpan) -> Option<Self> {
        Self {
            range: line_index.range(span),
            excerpt: Excerpt::new(text, line_index, span)?,
        }
        .wrap_some()
    }
}

/// Another place that explains the error.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct RelatedReport {
    pub path: AbsolutePath,
    pub message: String,
    pub location: ErrorLocation,
}

/// Returns the errors of the files that are on disk when the request arrives.
/// The text of a file that the client has open is the text of its editor.
pub(crate) enum IsographErrorsRequest {}

impl lsp_types::request::Request for IsographErrorsRequest {
    type Params = ();
    type Result = Vec<CompilerErrorReport>;
    const METHOD: &'static str = "isograph/errors";
}

pub(crate) fn errors<TProfile: CompilationProfile>(
    state: &IsographState<TProfile>,
    client: ClientId,
) -> ResponseBody {
    let input = CompileInput {
        client: client_with_same_files(state, client),
        ..state.compile_input()
    };
    errors_response(input.reference())
        .and_then(|reports| response_value::<IsographErrorsRequest>(reports.reference()))
        .map_or_else(runtime_error_body, serde_json::Value::wrap_ok)
}

/// A client without an editor buffer reads the same files as the compiler.
/// Results are stored for each `ClientId`, so the `ClientId` of the compiler
/// lets such a client use the results that a compile stored.
pub(crate) fn client_with_same_files<TProfile: CompilationProfile>(
    state: &IsographState<TProfile>,
    client: ClientId,
) -> ClientId {
    if state
        .db
        .all_editor_buffer_paths_of_client(client)
        .is_empty()
    {
        state.compile_input().client
    } else {
        client
    }
}

fn errors_response<TProfile: CompilationProfile>(
    input: &CompileInput<'_, TProfile>,
) -> LSPRuntimeResult<Vec<CompilerErrorReport>> {
    project_errors(input).map_err(|error| LSPRuntimeError::UnexpectedError(error.to_string()))
}

/// Compiles the files that are on disk when the request arrives, and responds
/// once the artifacts are written. The artifacts are current only when the
/// response has no reports.
pub(crate) enum CompileRequest {}

impl lsp_types::request::Request for CompileRequest {
    type Params = ();
    type Result = Vec<CompilerErrorReport>;
    const METHOD: &'static str = "isograph/compile";
}

pub(crate) enum WatchErrorsRequest {}

impl lsp_types::request::Request for WatchErrorsRequest {
    type Params = ();
    type Result = Vec<CompilerErrorReport>;
    const METHOD: &'static str = "isograph/watchErrors";
}

pub(crate) enum ErrorsChangedNotification {}

impl Notification for ErrorsChangedNotification {
    type Params = Vec<CompilerErrorReport>;
    const METHOD: &'static str = "isograph/errorsChanged";
}

pub(crate) fn watch_errors<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    client: ClientId,
    params: serde_json::Value,
) -> ResponseBody {
    request_params::<WatchErrorsRequest>(params)?;
    errors_response(state.compile_input().reference())
        .and_then(|reports| {
            let body = response_value::<WatchErrorsRequest>(reports.reference())?;
            if let Some(session) = state.live_sessions.0.get_mut(client.reference()) {
                session.errors_subscription = reports.wrap_some();
            }
            body.wrap_ok()
        })
        .map_or_else(runtime_error_body, serde_json::Value::wrap_ok)
}

fn notify_subscriber(
    session: &mut crate::event::LiveSession,
    reports: &[CompilerErrorReport],
) -> Option<IsographEffect> {
    let sent = session.errors_subscription.as_mut()?;
    if sent == reports {
        return None;
    }
    let params = serde_json::to_value(reports)
        .map_err(|error| tracing::warn!(%error, "errorsChanged"))
        .ok()?;
    reports.clone_into(sent);
    let notification = lsp_server::Notification {
        method: ErrorsChangedNotification::METHOD.to_owned(),
        params,
    };
    IsographEffect::PublishDiagnostics(
        PublishDiagnosticsEffect {
            sender: session.sender.clone(),
            notifications: notification.wrap_vec(),
        }
        .boxed(),
    )
    .wrap_some()
}

pub(crate) struct CompileInput<'a, TProfile: CompilationProfile> {
    pub db: &'a IsographDb<TProfile>,
    pub client: ClientId,
    pub config_path: &'a ConfigPath,
    pub artifact_cycle: Option<&'a AbsolutePath>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum ProjectErrorsError {
    #[error("{0}")]
    MissingWorkingDirectory(MissingWorkingDirectory),
    #[error("{} is a listed source file but has no text", .0.lookup())]
    ListedPathWithoutText(RelativePathToSourceFile),
    #[error("a diagnostic points outside the source text of {}", .0.lookup())]
    SpanOutsideText(RelativePathToSourceFile),
}

pub(crate) fn compile<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    match project_errors(state.compile_input().reference()) {
        Err(error) => {
            tracing::error!(%error, "compile");
            no_effects()
        }
        Ok(reports) => {
            tracing::info!(errors = reports.len(), "compiled");
            let write = if reports.is_empty() {
                generate_artifacts(state)
            } else {
                None
            };
            write
                .or_else(|| write_built_ins(state))
                .into_iter()
                .chain(notify_subscribers(state, reports.as_slice()))
                .collect()
        }
    }
}

/// The scheduled compile finds the new error, so it writes nothing and reports
/// the error to the subscribers.
pub(crate) fn stop_writing<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    cycle: ArtifactCycleEvent,
) -> Vec<IsographEffect> {
    if cycle.version != state.version {
        return no_effects();
    }
    let message = WriteArtifactsError::ChangedAfterEachWrite(cycle.path.clone()).to_string();
    state.artifact_cycle = cycle.wrap_some();
    let mut effects = show_error(state.live_sessions.reference(), message);
    effects.extend(state.timers.arm(TimerPayload::CompileDebounce));
    effects
}

/// Shows `message` in each connected editor.
fn show_error(sessions: &LiveSessions, message: String) -> Vec<IsographEffect> {
    let params = lsp_types::ShowMessageParams {
        typ: lsp_types::MessageType::ERROR,
        message,
    };
    serde_json::to_value(params)
        .map_err(|error| tracing::warn!(%error, "showMessage"))
        .into_iter()
        .flat_map(|params| {
            sessions.0.values().map(move |session| {
                IsographEffect::PublishDiagnostics(
                    PublishDiagnosticsEffect {
                        sender: session.sender.clone(),
                        notifications: lsp_server::Notification {
                            method: ShowMessage::METHOD.to_owned(),
                            params: params.clone(),
                        }
                        .wrap_vec(),
                    }
                    .boxed(),
                )
            })
        })
        .collect()
}

pub(crate) fn compare_whole_artifact_folder(folder: ArtifactFolder) -> IsographEffect {
    IsographEffect::CompareArtifacts(CompareArtifactsEffect {
        paths: BTreeSet::from([folder.as_absolute_path().clone()]),
        folder,
    })
}

fn notify_subscribers<'a, TProfile: CompilationProfile>(
    state: &'a mut IsographState<TProfile>,
    reports: &'a [CompilerErrorReport],
) -> impl Iterator<Item = IsographEffect> + 'a {
    state
        .live_sessions
        .0
        .values_mut()
        .filter_map(move |session| notify_subscriber(session, reports))
}

pub(crate) fn read_project_for_request<TRequest, TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    request: AfterCompute,
    params: serde_json::Value,
    project_request: fn(AfterCompute) -> ProjectRequest,
) -> Vec<IsographEffect>
where
    TRequest: lsp_types::request::Request<Params = ()>,
{
    match request_params::<TRequest>(params) {
        Ok(()) => IsographEffect::ReadProject(project_request(request)).wrap_vec(),
        Err(error) => send_lsp_response(&mut state.live_sessions, request, error.wrap_err()),
    }
}

pub(crate) fn compile_for_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    request: AfterCompute,
) -> Vec<IsographEffect> {
    // This compile covers every change that armed the timer.
    state.timers.cancel(TimerPayload::CompileDebounce);
    let mut effects = Vec::new();
    match artifacts_for_request(state, &mut effects) {
        ControlFlow::Continue((folder, files)) => {
            effects.push(IsographEffect::WriteArtifacts(WriteArtifactsEffect {
                folder,
                files,
                version: state.version,
                request: request.wrap_some(),
            }));
        }
        ControlFlow::Break(body) => {
            effects.extend(write_built_ins(state));
            effects.extend(send_lsp_response(&mut state.live_sessions, request, body));
        }
    }
    effects
}

/// Returns the response as `Break` if the artifacts are not to be written.
fn artifacts_for_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    effects: &mut Vec<IsographEffect>,
) -> ControlFlow<ResponseBody, (ArtifactFolder, ArtifactFiles)> {
    let reports = match project_errors(state.compile_input().reference()) {
        Ok(reports) => reports,
        Err(error) => return ControlFlow::Break(failed_body(error)),
    };
    tracing::info!(errors = reports.len(), "compiled for a request");
    effects.extend(notify_subscribers(state, reports.as_slice()));
    if !reports.is_empty() {
        return ControlFlow::Break(reports_body(reports));
    }
    match generated_files(state.compile_input().reference()) {
        Ok(generated) => ControlFlow::Continue(generated),
        Err(error) => ControlFlow::Break(failed_body(error.message)),
    }
}

pub(crate) fn finish_compile_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    replaced: ArtifactsReplacedEvent,
) -> Vec<IsographEffect> {
    let body = match replaced.result {
        Ok(()) => reports_body(Vec::new()),
        Err(error) => failed_body(error),
    };
    send_lsp_response(&mut state.live_sessions, replaced.request, body)
}

pub(crate) fn fail_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    request: AfterCompute,
    error: impl std::fmt::Display,
) -> Vec<IsographEffect> {
    send_lsp_response(&mut state.live_sessions, request, failed_body(error))
}

fn reports_body(reports: Vec<CompilerErrorReport>) -> ResponseBody {
    response_value::<CompileRequest>(reports.reference())
        .map_or_else(runtime_error_body, serde_json::Value::wrap_ok)
}

fn failed_body(error: impl std::fmt::Display) -> ResponseBody {
    runtime_error_body(LSPRuntimeError::RequestFailed(error.to_string()))
}

fn generate_artifacts<TProfile: CompilationProfile>(
    state: &IsographState<TProfile>,
) -> Option<IsographEffect> {
    let (folder, files) = generated_files(state.compile_input().reference())
        .map_err(|error| tracing::error!(error = %error.message, "artifacts not written"))
        .ok()?;
    IsographEffect::WriteArtifacts(WriteArtifactsEffect {
        folder,
        files,
        version: state.version,
        request: None,
    })
    .wrap_some()
}

/// The file of the built-in entities does not depend on the errors of the
/// project. Returns `None` if the config is not valid or if the writer stopped.
fn write_built_ins<TProfile: CompilationProfile>(
    state: &IsographState<TProfile>,
) -> Option<IsographEffect> {
    let input = state.compile_input();
    if input.artifact_cycle.is_some() {
        return None;
    }
    IsographEffect::WriteBuiltIns(WriteBuiltInsEffect {
        folder: artifact_folder(input.db).as_ref().ok()?.clone(),
        file: built_ins_file()
            .map_err(|error| tracing::error!(error = %error.message, "built-ins not written"))
            .ok()?,
        version: state.version,
    })
    .wrap_some()
}

/// The artifact folder and all of its files.
fn generated_files<TProfile: CompilationProfile>(
    input: &CompileInput<'_, TProfile>,
) -> DiagnosticResult<(ArtifactFolder, ArtifactFiles)> {
    let folder = artifact_folder(input.db).clone_err()?.clone();
    let files = TProfile::HostLanguage::generate_artifacts(input.db, input.client)?
        .into_iter()
        .cloned()
        .chain(std::iter::once(built_ins_file()?));
    (folder, ArtifactFiles(files.collect())).wrap_ok()
}

/// The error of the config is first, then the error of a generated file. The
/// errors of the source files and of the files of the plugins are sorted by
/// path, then by start position.
pub(crate) fn project_errors<TProfile: CompilationProfile>(
    input: &CompileInput<'_, TProfile>,
) -> Result<Vec<CompilerErrorReport>, ProjectErrorsError> {
    let mut reports = Vec::new();
    source_files_with_errors(input.db, input.client)
        .iter()
        .try_for_each(|file| {
            reports.extend_from_slice(file.try_lookup_tracked(input.db)?);
            ().wrap_ok()
        })?;
    reports.extend_from_slice(plugin_reports(input.db, input.client).clone_err()?);
    let start = |report: &CompilerErrorReport| {
        report
            .location
            .as_ref()
            .map(|location| location.range.start)
    };
    reports.sort_by(|a, b| {
        a.path
            .cmp(b.path.reference())
            .then_with(|| start(a).cmp(start(b).reference()))
    });
    let artifact_cycle = input.artifact_cycle.map(|path| CompilerErrorReport {
        path: path.clone(),
        message: changed_after_each_write(),
        location: None,
        related_information: Vec::new(),
    });
    config_report(input.db, input.config_path)
        .into_iter()
        .chain(artifact_cycle)
        .chain(reports)
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// The error of the config. `None` when the config is valid.
pub(crate) fn config_report<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    config_path: &ConfigPath,
) -> Option<CompilerErrorReport> {
    let error = project_globs(db).as_ref().err()?;
    CompilerErrorReport {
        path: config_path.path().clone(),
        message: error.message.to_string(),
        location: error.location.and_then(|span| config_location(db, span)),
        related_information: Vec::new(),
    }
    .wrap_some()
}

fn config_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    span: FileSpan,
) -> Option<ErrorLocation> {
    let ConfigFile::Readable(ConfigText::Json(text)) = db.get_singleton::<ConfigFile>()? else {
        return None;
    };
    ErrorLocation::new(text, LineIndex::new(text).reference(), span)
}

/// The reports of each source file that has errors. This function is a memo
/// because Pico keeps only a limited number of the results that no memo reads.
#[memo]
fn source_files_with_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<MemoRef<Result<Vec<CompilerErrorReport>, ProjectErrorsError>>> {
    source_file_paths(db, client)
        .iter()
        .copied()
        .filter(|path| {
            !matches!(
                compiler_errors_in_file(db, client, path.dereference()),
                Some(Ok(errors)) if errors.is_empty()
            )
        })
        .map(|path| file_reports(db, client, path))
        .collect()
}

#[memo(raw)]
fn file_reports<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Result<Vec<CompilerErrorReport>, ProjectErrorsError> {
    let absolute = crate::adapter::absolute_path(db, path)
        .map_err(ProjectErrorsError::MissingWorkingDirectory)?;
    let errors = match compiler_errors_in_file(db, client, path)
        .as_ref()
        .ok_or(ProjectErrorsError::ListedPathWithoutText(path))?
    {
        Ok(errors) => errors,
        Err(error) => {
            return CompilerErrorReport::without_location(absolute, error)
                .wrap_vec()
                .wrap_ok();
        }
    };
    let text = isograph_compiler::file_contents(db, client, path)
        .as_deref()
        .ok_or(ProjectErrorsError::ListedPathWithoutText(path))?;
    let line_index = LineIndex::new(text);
    errors
        .iter()
        .map(|error| {
            CompilerErrorReport {
                path: absolute.clone(),
                message: error.message.to_string(),
                location: ErrorLocation::new(text, line_index.reference(), error.location)
                    .ok_or(ProjectErrorsError::SpanOutsideText(path))?
                    .wrap_some(),
                related_information: error
                    .related_information
                    .iter()
                    .filter_map(|related| related_report(db, related))
                    .collect(),
            }
            .wrap_ok()
        })
        .collect()
}

/// The errors of what the plugins provide. An error has no location when the
/// file of the plugin has no text there.
#[memo]
fn plugin_reports<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<Vec<CompilerErrorReport>, ProjectErrorsError> {
    provided_declaration_errors(db, client)
        .iter()
        .map(|error| {
            CompilerErrorReport {
                path: crate::adapter::absolute_path(db, error.location.path)
                    .map_err(ProjectErrorsError::MissingWorkingDirectory)?,
                message: error.message.to_string(),
                location: error_location(db, client, error.location),
                related_information: error
                    .related_information
                    .iter()
                    .filter_map(|related| related_report(db, related))
                    .collect(),
            }
            .wrap_ok()
        })
        .collect()
}

fn error_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    DefinitionLocation { path, span }: DefinitionLocation,
) -> Option<ErrorLocation> {
    let text = isograph_compiler::file_contents(db, client, path).as_deref()?;
    let line_index = isograph_lsp::file_line_index(db, client, path).as_ref()?;
    ErrorLocation::new(text, line_index, span)
}

fn related_report<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    related: &RelatedInformation,
) -> Option<RelatedReport> {
    let definition = name_location(db, related.literal, related.span.0)?;
    RelatedReport {
        path: crate::adapter::absolute_path(db, definition.path).ok()?,
        message: related.message.to_owned(),
        location: error_location(db, related.literal.client(), definition)?,
    }
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use common_lang_types::{Diagnostic, RelativePathToSourceFile};
    use isograph_compiler::ClientId;
    use prelude::Postfix;

    use super::{
        CompilerErrorReport, ErrorLocation, ProjectErrorsError, client_with_same_files, compile,
        project_errors, watch_errors,
    };
    use crate::discover::absolute_path_for_test;
    use crate::effect::IsographEffect;
    use crate::event::{
        ClientConnectionEvent, ClientStartedEvent, DiskChanged, DiskFileChanged, InternalEvent,
        LiveSession, Presence,
    };
    use crate::state::{IsographState, handle};
    use crate::test_profile::{
        PluginTestProfile, SHAPES_FILE, TestProfile, assigned_client, source_path,
    };
    use pico::Database;

    const BROKEN: &str = "iso(`fn`)";
    const CLEAN: &str = "export const HomeRoute = iso(`field Root.HomeRoute`)(() => null)";
    const UNDEFINED_FIELD: &str = "export const x = iso(`field Root.x { nope }`)(() => null)";

    fn state_with(source_files: &[&str]) -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), source_files, ".")
    }

    fn state() -> IsographState<TestProfile> {
        state_with(&["src/**"])
    }

    fn present(state: &mut IsographState<TestProfile>, path: &str, contents: &str) {
        handle(
            state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test(path),
                presence: Presence::Present(contents.to_owned()),
            }))
            .to(),
        );
    }

    fn started(state: &mut IsographState<TestProfile>) -> ClientId {
        let (sender, _rx) = crossbeam::channel::unbounded();
        let (assign, _assigned) = crossbeam::channel::bounded(1);
        let effects = handle(
            state,
            ClientConnectionEvent::Started(ClientStartedEvent {
                session: LiveSession {
                    sender,
                    capabilities: lsp_types::ClientCapabilities::default(),
                    errors_subscription: None,
                    published_diagnostics: Default::default(),
                    outstanding: Default::default(),
                },
                assign,
            })
            .to(),
        );
        assigned_client(effects.as_slice())
    }

    fn errors(state: &IsographState<TestProfile>) -> Vec<CompilerErrorReport> {
        project_errors(state.compile_input().reference()).expect("the config directory is set")
    }

    fn range(report: &CompilerErrorReport) -> lsp_types::Range {
        report
            .location
            .as_ref()
            .expect("an error of a source file has a location")
            .range
    }

    fn path(relative: &str) -> RelativePathToSourceFile {
        source_path(relative)
    }

    #[test]
    fn project_errors_of_a_broken_disk_file_has_its_absolute_path_range_and_message() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", BROKEN);
        let reports = errors(state.reference());
        let input = state.compile_input();
        let diagnostics =
            isograph_lsp::lsp_diagnostics_for_file(input.db, input.client, path("src/a.ts"))
                .clone()
                .expect("the file has text");
        assert!(!reports.is_empty());
        assert!(
            reports
                .iter()
                .all(|report| report.path.as_path() == Path::new("/tmp/proj/src/a.ts"))
        );
        assert_eq!(
            reports
                .iter()
                .map(|report| (range(report), report.message.clone()))
                .collect::<Vec<_>>(),
            diagnostics
                .into_iter()
                .map(|error| error.into_lsp(|_| None))
                .map(|diagnostic| (diagnostic.range, diagnostic.message))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn an_unreadable_file_is_one_error_beside_the_errors_of_other_files() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/b.ts", BROKEN);
        let error = Diagnostic::new("The file could not be read.", None);
        state.db.set_disk_file(path("src/a.ts"), error.wrap_err());
        let reports = errors(state.reference());
        assert_eq!(
            reports[0],
            CompilerErrorReport {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                message: "The file could not be read.".to_owned(),
                location: None,
                related_information: Vec::new(),
            }
        );
        assert_eq!(
            reports[1].path,
            absolute_path_for_test("/tmp/proj/src/b.ts")
        );
    }

    #[test]
    fn project_errors_ignore_an_editor_buffer() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", CLEAN);
        let client = started(&mut state);
        state
            .db
            .set_editor_buffer(client, path("src/a.ts"), BROKEN.to_owned());
        assert_eq!(errors(state.reference()), vec![]);
    }

    #[test]
    fn watch_reports_disk_errors_while_a_one_shot_request_reads_the_clean_buffer() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", BROKEN);
        let client = started(&mut state);
        state
            .db
            .set_editor_buffer(client, path("src/a.ts"), CLEAN.to_owned());
        let initial = watch_errors(&mut state, client, serde_json::Value::Null)
            .expect("the watch request has unit parameters and a config directory");
        let disk = errors(state.reference());
        assert!(!disk.is_empty());
        assert_eq!(initial, serde_json::json!(disk));
        assert_eq!(
            super::errors(state.reference(), client).expect("the project has a config directory"),
            serde_json::json!([])
        );
    }

    #[test]
    fn only_a_client_without_an_editor_buffer_shares_the_results_of_the_compiler() {
        let mut state = state();
        let client = started(&mut state);
        let compiler = state.compile_input().client;
        assert_eq!(client_with_same_files(state.reference(), client), compiler);
        state
            .db
            .set_editor_buffer(client, path("src/a.ts"), CLEAN.to_owned());
        assert_eq!(client_with_same_files(state.reference(), client), client);
    }

    #[test]
    fn only_the_subscriber_receives_one_notification_when_disk_errors_clear() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", BROKEN);
        let subscriber = started(&mut state);
        started(&mut state);
        watch_errors(&mut state, subscriber, serde_json::Value::Null)
            .expect("the watch request has unit parameters and a config directory");
        assert!(notifications(&mut state).is_empty());

        present(&mut state, "/tmp/proj/src/a.ts", CLEAN);
        assert_errors_changed(&mut state, &[subscriber], serde_json::json!([]));
        assert!(notifications(&mut state).is_empty());
    }

    /// Compiles and returns the effects that notify a client.
    fn notifications(state: &mut IsographState<TestProfile>) -> Vec<IsographEffect> {
        compile(state)
            .into_iter()
            .filter(|effect| matches!(effect, IsographEffect::PublishDiagnostics(_)))
            .collect()
    }

    fn assert_errors_changed(
        state: &mut IsographState<TestProfile>,
        subscribers: &[ClientId],
        expected: serde_json::Value,
    ) {
        let effects = notifications(state);
        assert_eq!(effects.len(), subscribers.len());
        for client in subscribers {
            let sender = state.live_sessions.0[client].sender.reference();
            let notifications = effects
                .iter()
                .find_map(|effect| match effect {
                    IsographEffect::PublishDiagnostics(publish)
                        if publish.sender.same_channel(sender) =>
                    {
                        publish.notifications.as_slice().wrap_some()
                    }
                    _ => None,
                })
                .expect("the client subscribed before the disk errors changed");
            assert_eq!(notifications.len(), 1);
            assert_eq!(notifications[0].method, "isograph/errorsChanged");
            assert_eq!(notifications[0].params, expected);
        }
    }

    #[test]
    fn both_subscribers_receive_errors_and_only_the_remaining_one_receives_the_correction() {
        let mut state = state();
        let first = started(&mut state);
        let second = started(&mut state);
        for client in [first, second] {
            watch_errors(&mut state, client, serde_json::Value::Null)
                .expect("the watch request has unit parameters and a config directory");
        }

        present(&mut state, "/tmp/proj/src/a.ts", BROKEN);
        let reports = errors(state.reference());
        assert!(!reports.is_empty());
        assert_errors_changed(&mut state, &[first, second], serde_json::json!(reports));

        handle(&mut state, ClientConnectionEvent::Gone(first).to());
        present(&mut state, "/tmp/proj/src/a.ts", CLEAN);
        assert_errors_changed(&mut state, &[second], serde_json::json!([]));
    }

    #[test]
    fn a_change_to_only_the_excerpt_notifies_the_subscriber() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", UNDEFINED_FIELD);
        let client = started(&mut state);
        let mut expected = watch_errors(&mut state, client, serde_json::Value::Null)
            .expect("the watch request has unit parameters and a config directory");

        present(
            &mut state,
            "/tmp/proj/src/a.ts",
            format!("{UNDEFINED_FIELD}\n// context").as_str(),
        );
        expected[0]["location"]["excerpt"]["lines_after"] = serde_json::json!(["// context"]);
        assert_errors_changed(&mut state, &[client], expected);
    }

    #[test]
    fn project_errors_skip_files_outside_the_source_globs() {
        let mut state = state();
        present(&mut state, "/tmp/proj/lib/a.ts", BROKEN);
        assert_eq!(errors(state.reference()), vec![]);
    }

    #[test]
    fn project_errors_are_sorted_by_path_then_start() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/b.ts", BROKEN);
        present(
            &mut state,
            "/tmp/proj/src/a.ts",
            &format!("{BROKEN}\n\n{BROKEN}"),
        );
        let mut positions = errors(state.reference())
            .into_iter()
            .map(|report| (report.path.clone(), range(report.reference()).start.line))
            .collect::<Vec<_>>();
        positions.dedup();
        assert_eq!(
            positions,
            [
                (absolute_path_for_test("/tmp/proj/src/a.ts"), 0),
                (absolute_path_for_test("/tmp/proj/src/a.ts"), 2),
                (absolute_path_for_test("/tmp/proj/src/b.ts"), 0),
            ]
        );
    }

    #[test]
    fn project_errors_include_a_validation_error_with_its_absolute_path_range_and_message() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", UNDEFINED_FIELD);
        let start = UNDEFINED_FIELD
            .find("nope")
            .expect("the fixture selects nope") as u32;
        assert_eq!(
            errors(state.reference()),
            CompilerErrorReport {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                location: ErrorLocation {
                    range: lsp_types::Range::new(
                        lsp_types::Position::new(0, start),
                        lsp_types::Position::new(0, start + 4)
                    ),
                    excerpt: crate::excerpt::Excerpt {
                        lines_before: vec![],
                        spanned_lines: nonempty::NonEmpty::new(crate::excerpt::SpannedLine {
                            before: UNDEFINED_FIELD[..start as usize].to_owned(),
                            highlight: "nope".to_owned(),
                            after: UNDEFINED_FIELD[start as usize + 4..].to_owned(),
                        }),
                        lines_after: vec![],
                    },
                }
                .wrap_some(),
                message: "Field `Root.nope` is not defined.".to_owned(),
                related_information: Vec::new(),
            }
            .wrap_vec()
        );
    }

    #[test]
    fn the_error_of_a_duplicate_field_has_the_location_of_the_earlier_declaration() {
        let mut state = state();
        present(
            &mut state,
            "/tmp/proj/src/a.ts",
            format!("\n{CLEAN}").as_str(),
        );
        present(&mut state, "/tmp/proj/src/b.ts", CLEAN);
        let reports = errors(state.reference());
        let [report] = reports.as_slice() else {
            panic!("only the later declaration has an error");
        };
        let [related] = report.related_information.as_slice() else {
            panic!("the error has one related location");
        };
        assert_eq!(report.path.as_path(), Path::new("/tmp/proj/src/b.ts"));
        assert_eq!(related.path.as_path(), Path::new("/tmp/proj/src/a.ts"));
        assert_eq!(related.location.range.start.line, 1);
        assert_eq!(
            related.location.excerpt.spanned_lines.head.highlight,
            "HomeRoute"
        );
    }

    #[test]
    fn project_errors_include_a_missing_export_on_the_field_name() {
        let mut state = state();
        let text = "iso(`field Root.HomeRoute`)(() => null)";
        present(&mut state, "/tmp/proj/src/a.ts", text);
        let start = text.find("HomeRoute").expect("the fixture names HomeRoute") as u32;
        assert_eq!(
            errors(state.reference()),
            CompilerErrorReport {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                location: ErrorLocation {
                    range: lsp_types::Range::new(
                        lsp_types::Position::new(0, start),
                        lsp_types::Position::new(0, start + 9)
                    ),
                    excerpt: crate::excerpt::Excerpt {
                        lines_before: vec![],
                        spanned_lines: nonempty::NonEmpty::new(crate::excerpt::SpannedLine {
                            before: text[..start as usize].to_owned(),
                            highlight: "HomeRoute".to_owned(),
                            after: text[start as usize + 9..].to_owned(),
                        }),
                        lines_after: vec![],
                    },
                }
                .wrap_some(),
                related_information: Vec::new(),
                message: "This isograph field literal must be exported as a named export, for example as `export const HomeRoute`".to_owned(),
            }
            .wrap_vec()
        );
    }

    #[test]
    fn an_error_of_a_plugin_is_in_the_file_of_the_plugin_and_stops_the_artifacts() {
        let mut state =
            IsographState::<PluginTestProfile>::for_test(Path::new("/tmp/proj"), &["src/**"], ".");
        let report = |state: &IsographState<PluginTestProfile>| {
            let reports = project_errors(state.compile_input().reference())
                .expect("the config directory is set");
            assert_eq!(reports.len(), 1);
            let report = reports[0].reference();
            assert_eq!(
                (report.path.as_path(), report.message.as_str()),
                (
                    Path::new("/tmp/proj/shapes.ts"),
                    "Entity `Missing` is not defined."
                )
            );
            report.location.as_ref().map(|location| location.range)
        };
        assert_eq!(report(state.reference()), None);
        state
            .db
            .insert_disk_file(path("shapes.ts"), SHAPES_FILE.to_owned());
        assert_eq!(
            report(state.reference()),
            lsp_types::Range::new(
                lsp_types::Position::new(1, 0),
                lsp_types::Position::new(1, 7)
            )
            .wrap_some()
        );
        assert!(
            !compile(&mut state)
                .iter()
                .any(|effect| matches!(effect, IsographEffect::WriteArtifacts(_)))
        );
    }

    #[test]
    fn project_errors_of_no_disk_files_is_empty() {
        let state = state();
        assert_eq!(errors(state.reference()), vec![]);
    }

    #[test]
    fn project_errors_after_absent_is_empty() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", BROKEN);
        handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/a.ts"),
                presence: Presence::Absent,
            }))
            .to(),
        );
        assert_eq!(errors(state.reference()), vec![]);
    }

    #[test]
    fn project_errors_of_a_parent_relative_path_is_normalized() {
        let mut state = state_with(&["../other/**"]);
        present(&mut state, "/tmp/other/a.ts", BROKEN);
        let reports = errors(state.reference());
        assert!(!reports.is_empty());
        assert!(
            reports
                .iter()
                .all(|report| report.path.as_path() == Path::new("/tmp/other/a.ts"))
        );
    }

    #[test]
    fn project_errors_without_a_working_directory_is_missing_working_directory() {
        let mut state = state();
        state
            .db
            .remove_singleton::<common_lang_types::CurrentWorkingDirectory>();
        state
            .db
            .insert_disk_file(path("src/a.ts"), BROKEN.to_owned());
        assert_eq!(
            project_errors(state.compile_input().reference()),
            ProjectErrorsError::MissingWorkingDirectory(crate::adapter::MissingWorkingDirectory)
                .wrap_err()
        );
    }

    #[test]
    fn the_compiler_client_is_not_a_started_clients_id() {
        let mut state = state();
        let one = started(&mut state);
        let two = started(&mut state);
        let compiler = state.compile_input().client;
        assert_ne!(one, compiler);
        assert_ne!(two, compiler);
    }
}

#[cfg(test)]
mod generation_tests {
    use std::collections::BTreeSet;
    use std::path::Path;

    use common_lang_types::RelativePathToSourceFile;
    use isograph_compiler::{
        ArtifactFolder, ArtifactPath, ClientId, CompilationProfile, ConfigFile, ConfigText,
    };
    use lsp_server::Message;
    use pico::Database;
    use prelude::Postfix;

    use crate::discover::{absolute_path_for_test, artifact_folder_for_test};
    use crate::effect::IsographEffect;
    use crate::event::{
        ArtifactCycleEvent, ArtifactsReplacedEvent, ClientConnectionEvent, ClientStartedEvent,
        ConfigChangedEvent, DiskChanged, DiskFileChanged, DiskScanEvent, InternalEvent,
        IsographEvent, LiveSession, LspEvent, LspRequest, Presence, ProjectReadEvent,
    };
    use crate::state::{ArtifactFiles, IsographState, ProjectVersion, handle};
    use crate::test_profile::{
        TestProfile, armed_timer, assert_diagnostics_timers, assigned_client, fire_timer,
        source_path, written,
    };
    use crate::timer::TimerPayload;
    use crate::write_artifacts::{PathError, WriteArtifactsError};

    const HOME_ROUTE: &str = "export const id = iso(`field Root.id`)(() => null);\nexport const HomeRoute = iso(`field Root.HomeRoute { id }`)(() => null);\niso(`fn() => HomeRoute`)\n";
    const BROKEN: &str = "iso(`fn`)";

    const ARTIFACT_FILES: [&str; 10] = [
        "built_ins.iso",
        "entities/Root/fields/HomeRoute/output_type.ts",
        "entities/Root/fields/HomeRoute/param_type.ts",
        "entities/Root/fields/id/output_type.ts",
        "entities/Root/fields/id/param_type.ts",
        "iso.ts",
        "loadables/ec89c1d503b6a7b9/loadable.ts",
        "record_plans/a2f292911f200508.ts",
        "tsconfig.json",
        "types.ts",
    ];

    fn folder() -> ArtifactFolder {
        artifact_folder_for_test(Path::new("/tmp/proj"), "src")
    }

    fn state() -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], "src")
    }

    fn disk_changed<TProfile: CompilationProfile>(
        state: &mut IsographState<TProfile>,
        path: &str,
        presence: Presence,
    ) {
        handle(
            state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test(path),
                presence,
            }))
            .to(),
        );
    }

    fn present<TProfile: CompilationProfile>(
        state: &mut IsographState<TProfile>,
        path: &str,
        contents: &str,
    ) {
        disk_changed(state, path, Presence::Present(contents.to_owned()));
    }

    fn fire<TProfile: CompilationProfile>(
        state: &mut IsographState<TProfile>,
    ) -> Vec<IsographEffect> {
        crate::compile::compile(state)
    }

    fn generated<TProfile: CompilationProfile>(
        state: &mut IsographState<TProfile>,
    ) -> ArtifactFiles {
        let write = written(fire(state));
        assert_eq!(write.folder, folder());
        write.files
    }

    fn paths(files: &ArtifactFiles) -> Vec<&str> {
        files.0.keys().map(ArtifactPath::as_str).collect()
    }

    #[test]
    fn the_first_fire_writes_iso_ts_and_tsconfig() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
    }

    #[test]
    fn a_markdown_file_is_not_part_of_the_compile() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(
            &mut state,
            "/tmp/proj/src/README.md",
            "```iso\nfield User.Avatar { name }\n```\n\n```ts\nexport const Docs = iso(`field Root.Docs { id }`)(() => null);\niso(`fn() => Docs`)\n```\n",
        );
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
    }

    #[test]
    fn handle_of_the_compile_timer_returns_the_write() {
        let mut state = state();
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: absolute_path_for_test("/tmp/proj/src/Home.ts"),
                presence: Presence::Present(HOME_ROUTE.to_owned()),
            }))
            .to(),
        );
        let compile = armed_timer(
            effects.as_slice(),
            state.timers.guard(TimerPayload::CompileDebounce),
        )
        .event;
        assert!(matches!(
            fire_timer(&mut state, compile).as_slice(),
            [IsographEffect::WriteArtifacts(_)]
        ));
    }

    #[test]
    fn without_an_output_directory_the_fire_writes_next_to_the_config() {
        let mut state = state();
        state.db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":["src/**"]}"#.to_owned(),
        )));
        assert_eq!(
            written(fire(&mut state)).folder,
            artifact_folder_for_test(Path::new("/tmp/proj"), ".")
        );
    }

    fn assert_writes_only_the_built_ins(effects: &[IsographEffect]) {
        let [IsographEffect::WriteBuiltIns(write)] = effects else {
            panic!("expected one write of the built-ins, found {effects:?}");
        };
        assert_eq!(write.folder, folder());
        assert_eq!(
            write.file,
            isograph_compiler::built_ins_file().expect("the name of the file is a path")
        );
    }

    #[test]
    fn a_parse_error_writes_only_the_built_ins_until_it_is_fixed() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(&mut state, "/tmp/proj/src/Broken.ts", BROKEN);
        assert_writes_only_the_built_ins(fire(&mut state).as_slice());
        present(&mut state, "/tmp/proj/src/Broken.ts", "");
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
    }

    #[test]
    fn a_syntax_error_that_hides_a_literal_writes_only_the_built_ins() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
        present(
            &mut state,
            "/tmp/proj/src/Home.ts",
            format!("/* {HOME_ROUTE}").as_str(),
        );
        assert_writes_only_the_built_ins(fire(&mut state).as_slice());
    }

    #[test]
    fn a_syntax_error_in_a_file_without_iso_does_not_stop_the_compile() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(&mut state, "/tmp/proj/src/other.ts", "const isolate = ;");
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
    }

    #[test]
    fn a_write_waits_until_nobody_changes_the_artifact_folder() {
        let mut state = state();
        let changed = InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
            path: absolute_path_for_test("/tmp/proj/src/Home.ts"),
            presence: Presence::Present(HOME_ROUTE.to_owned()),
        }));
        let timers = [
            changed.to(),
            IsographEvent::ArtifactsDiffer,
            IsographEvent::ArtifactsDiffer,
        ]
        .map(|event| {
            let effects = handle(&mut state, event);
            let guard = state.timers.guard(TimerPayload::CompileDebounce);
            armed_timer(effects.as_slice(), guard).event
        });
        let writes = timers.map(|timer| fire_timer(&mut state, timer).len());
        assert_eq!(writes, [0, 0, 1]);
    }

    #[test]
    fn a_validation_error_writes_only_the_built_ins_until_it_is_fixed() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(
            &mut state,
            "/tmp/proj/src/Other.ts",
            "export const Other = iso(`field Root.Other { nope }`)(() => null);\n",
        );
        assert_writes_only_the_built_ins(fire(&mut state).as_slice());
        present(&mut state, "/tmp/proj/src/Other.ts", "");
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
    }

    #[test]
    fn a_broken_literal_outside_the_source_globs_does_not_block_the_write() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(&mut state, "/tmp/proj/lib/Broken.ts", BROKEN);
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
    }

    fn connect(
        state: &mut IsographState<TestProfile>,
    ) -> (ClientId, crossbeam::channel::Receiver<Message>) {
        let (sender, messages) = crossbeam::channel::unbounded();
        let (assign, _assigned) = crossbeam::channel::bounded(1);
        let session = LiveSession {
            sender,
            capabilities: lsp_types::ClientCapabilities::default(),
            errors_subscription: None,
            published_diagnostics: Default::default(),
            outstanding: Default::default(),
        };
        let started = handle(
            state,
            ClientConnectionEvent::Started(ClientStartedEvent { session, assign }).to(),
        );
        (assigned_client(started.as_slice()), messages)
    }

    fn request_compile(
        state: &mut IsographState<TestProfile>,
        output_directory: &str,
        text: &str,
    ) -> (Vec<IsographEffect>, crossbeam::channel::Receiver<Message>) {
        request_project(state, "isograph/compile", output_directory, text)
    }

    /// Sends a request, and answers its disk read with one source file.
    fn request_project(
        state: &mut IsographState<TestProfile>,
        method: &str,
        output_directory: &str,
        text: &str,
    ) -> (Vec<IsographEffect>, crossbeam::channel::Receiver<Message>) {
        let (client, messages) = connect(state);
        let request = LspRequest {
            client,
            request: lsp_server::Request {
                id: 1.to(),
                method: method.to_owned(),
                params: serde_json::Value::Null,
            },
        };
        let [IsographEffect::ReadProject(request)] =
            <[IsographEffect; 1]>::try_from(handle(state, LspEvent::Request(request).to()))
                .expect("the request returns one effect")
        else {
            panic!("the request reads the project");
        };
        let read = ConfigChangedEvent {
            config: crate::discover::config_for_test(&["src/**"], output_directory),
            scan: DiskScanEvent {
                complete_subtrees: BTreeSet::from([RelativePathToSourceFile::config_directory()]),
                files: (source_path("src/Home.ts"), text.to_owned().wrap_ok()).wrap_vec(),
            },
        }
        .wrap_ok();
        let effects = handle(state, ProjectReadEvent { request, read }.to());
        (effects, messages)
    }

    fn response(
        effects: Vec<IsographEffect>,
        messages: &crossbeam::channel::Receiver<Message>,
    ) -> lsp_server::Response {
        let respond = effects
            .into_iter()
            .find_map(|effect| match effect {
                IsographEffect::SendLspResponse(respond) => respond.wrap_some(),
                _ => None,
            })
            .expect("the effects answer the request");
        (respond.send)(crate::effect::SideEffectToken::mint().reference());
        let Ok(Message::Response(response)) = messages.try_recv() else {
            panic!("the effect sends one response");
        };
        response
    }

    #[test]
    fn a_compile_request_is_answered_after_its_artifacts_are_written() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Deleted.ts", BROKEN);
        assert!(state.timers.guard(TimerPayload::CompileDebounce).is_some());
        let (effects, messages) = request_compile(&mut state, "src", HOME_ROUTE);
        assert!(state.timers.guard(TimerPayload::CompileDebounce).is_none());
        let request = written(effects)
            .request
            .expect("the write is for the request");
        let replaced = ArtifactsReplacedEvent {
            request,
            result: ().wrap_ok(),
        };
        let response = response(handle(&mut state, replaced.to()), messages.reference());
        assert_eq!(response.result, serde_json::json!([]).wrap_some());
    }

    #[test]
    fn an_errors_request_reports_a_file_that_the_watcher_did_not_report_yet() {
        let mut state = state();
        let (effects, messages) = request_project(&mut state, "isograph/errors", "src", BROKEN);
        assert!(state.timers.guard(TimerPayload::CompileDebounce).is_some());
        assert!(
            state
                .timers
                .guard(TimerPayload::GarbageCollection)
                .is_some()
        );
        let response = response(effects, messages.reference());
        let reports = response.result.expect("source errors are a result");
        assert_eq!(reports[0]["path"], "/tmp/proj/src/Home.ts");
    }

    #[test]
    fn a_graph_request_shows_a_file_that_the_watcher_did_not_report_yet() {
        let mut state = state();
        let text = "iso(`field Root.a`); iso(`fn() => a`);";
        let (effects, messages) = request_project(&mut state, "isograph/graph", "src", text);
        let response = response(effects, messages.reference());
        let diagram = response.result.expect("the request succeeds");
        assert_eq!(diagram["arrows"][0]["to"], "Root.a");
    }

    #[test]
    fn a_compile_request_arms_the_diagnostics_debounces() {
        let mut state = state();
        let (effects, _messages) = request_compile(&mut state, "src", HOME_ROUTE);
        assert_diagnostics_timers(state.reference(), effects.as_slice());
    }

    #[test]
    fn a_failed_write_fails_the_request() {
        let mut state = state();
        let (effects, messages) = request_compile(&mut state, "src", HOME_ROUTE);
        let request = written(effects)
            .request
            .expect("the write is for the request");
        let error = PathError {
            path: "/tmp/proj/src/__isograph/iso.ts".to_owned().to(),
            source: std::io::Error::other("the disk is full"),
        };
        let replaced = ArtifactsReplacedEvent {
            request,
            result: WriteArtifactsError::Write(error).wrap_err(),
        };
        let response = response(handle(&mut state, replaced.to()), messages.reference());
        assert!(response.error.is_some());
    }

    #[test]
    fn a_compile_request_with_source_errors_writes_the_built_ins_before_the_response() {
        let mut state = state();
        let (effects, messages) = request_compile(&mut state, "src", BROKEN);
        let writes_and_response = effects
            .iter()
            .filter(|effect| {
                matches!(
                    effect,
                    IsographEffect::WriteBuiltIns(_)
                        | IsographEffect::WriteArtifacts(_)
                        | IsographEffect::SendLspResponse(_)
                )
            })
            .collect::<Vec<_>>();
        assert!(matches!(
            writes_and_response.as_slice(),
            [
                IsographEffect::WriteBuiltIns(_),
                IsographEffect::SendLspResponse(_)
            ]
        ));
        let response = response(effects, messages.reference());
        let reports = response.result.expect("source errors are a result");
        assert_eq!(reports[0]["path"], "/tmp/proj/src/Home.ts");
    }

    fn scan(text: &str) -> DiskScanEvent {
        DiskScanEvent {
            complete_subtrees: BTreeSet::new(),
            files: (source_path("src/Home.ts"), text.to_owned().wrap_ok()).wrap_vec(),
        }
    }

    fn config_changed(output_directory: &str) -> IsographEvent {
        ConfigChangedEvent {
            config: crate::discover::config_for_test(&["src/**"], output_directory),
            scan: DiskScanEvent::default(),
        }
        .to()
    }

    fn artifact_cycle(version: ProjectVersion) -> IsographEvent {
        ArtifactCycleEvent {
            path: absolute_path_for_test("/tmp/proj/src/__isograph/iso.ts"),
            version,
        }
        .to()
    }

    /// Returns a clean project whose writer stopped.
    fn stopped_state() -> IsographState<TestProfile> {
        let mut state = state();
        handle(&mut state, scan(HOME_ROUTE).to());
        let version = state.version;
        handle(&mut state, artifact_cycle(version));
        state
    }

    #[test]
    fn a_stopped_writer_is_an_error_that_the_scheduled_compile_reports() {
        let mut state = state();
        handle(&mut state, scan(HOME_ROUTE).to());
        let (client, _messages) = connect(&mut state);
        crate::compile::watch_errors(&mut state, client, serde_json::Value::Null)
            .expect("the watch request has unit parameters and a config directory");
        let version = state.version;
        let effects = handle(&mut state, artifact_cycle(version));
        let compile = armed_timer(
            effects.as_slice(),
            state.timers.guard(TimerPayload::CompileDebounce),
        )
        .event;
        let effects = fire_timer(&mut state, compile);
        let [IsographEffect::PublishDiagnostics(publish)] = effects.as_slice() else {
            panic!("the compile writes nothing and notifies the subscriber");
        };
        let report = publish.notifications[0].params[0].reference();
        assert_eq!(report["path"], "/tmp/proj/src/__isograph/iso.ts");
        assert_eq!(
            report["message"],
            "another program changed this file after each of the last 3 writes, so Isograph \
             stopped writing the generated files. Exclude this folder from that program. Isograph \
             writes again after the next change of a source file or of the config, or after \
             `isograph compile`."
        );
    }

    #[test]
    fn a_stopped_writer_is_shown_in_each_session() {
        let mut state = state();
        let _sessions = [connect(&mut state), connect(&mut state)];
        let version = state.version;
        let effects = handle(&mut state, artifact_cycle(version));
        let shown = effects
            .iter()
            .filter_map(|effect| match effect {
                IsographEffect::PublishDiagnostics(publish) => {
                    publish.notifications.as_slice().wrap_some()
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        assert_eq!(shown.len(), 2);
        for notifications in shown {
            assert_eq!(notifications.len(), 1);
            assert_eq!(notifications[0].method, "window/showMessage");
            assert!(
                notifications[0].params["message"]
                    .as_str()
                    .is_some_and(|message| message.starts_with("/tmp/proj/src/__isograph/iso.ts: "))
            );
        }
    }

    #[test]
    fn a_stopped_writer_does_not_write_without_a_changed_source_or_config() {
        for event in [
            IsographEvent::ArtifactsDiffer,
            scan(HOME_ROUTE).to(),
            config_changed("src"),
        ] {
            let mut state = stopped_state();
            handle(&mut state, event);
            assert!(fire(&mut state).is_empty());
        }
    }

    #[test]
    fn a_changed_source_or_config_makes_a_stopped_writer_write_again() {
        for event in [
            scan(format!("{HOME_ROUTE}\n").as_str()).to(),
            config_changed("generated"),
        ] {
            let mut state = stopped_state();
            handle(&mut state, event);
            written(fire(&mut state));
        }
    }

    #[test]
    fn a_compile_request_makes_a_stopped_writer_write_again() {
        let (effects, _messages) = request_compile(&mut stopped_state(), "src", HOME_ROUTE);
        written(effects);
    }

    #[test]
    fn a_refused_write_of_an_earlier_version_does_not_stop_the_writer() {
        let changes: [fn(&mut IsographState<TestProfile>); 3] = [
            |state| {
                handle(state, scan(format!("{HOME_ROUTE}\n").as_str()).to());
            },
            |state| {
                handle(state, config_changed("generated"));
            },
            |state| {
                request_compile(state, "src", HOME_ROUTE);
            },
        ];
        for change in changes {
            let mut state = state();
            handle(&mut state, scan(HOME_ROUTE).to());
            let refused = written(fire(&mut state));
            change(&mut state);
            assert!(handle(&mut state, artifact_cycle(refused.version)).is_empty());
            handle(&mut state, IsographEvent::ArtifactsDiffer);
            written(fire(&mut state));
        }
    }

    const INLINED: &str = "export const id = iso(`field Root.id`)(() => null);\nexport const Inner = iso(`field Root.Inner { id }`)(() => null);\nexport const Outer = iso(`field Root.Outer { Inner }`)(() => null);\niso(`fn() => Outer`)\n";

    #[test]
    fn editing_only_a_resolver_body_changes_no_artifact() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Root.ts", INLINED);
        let before = generated(&mut state);
        present(
            &mut state,
            "/tmp/proj/src/Root.ts",
            INLINED
                .replace(
                    "Root.Inner { id }`)(() => null)",
                    "Root.Inner { id }`)(() => 1)",
                )
                .as_str(),
        );
        assert_eq!(generated(&mut state), before);
    }

    #[test]
    fn a_failing_query_writes_only_the_built_ins_until_it_is_fixed() {
        let mut state = state();
        present(
            &mut state,
            "/tmp/proj/src/Home.ts",
            HOME_ROUTE.replace("{ id }", "{ nope }").as_str(),
        );
        assert_writes_only_the_built_ins(fire(&mut state).as_slice());
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        assert_eq!(paths(generated(&mut state).reference()), ARTIFACT_FILES);
    }

    #[test]
    fn removing_the_loadable_literal_removes_its_two_files() {
        let mut state = state();
        present(
            &mut state,
            "/tmp/proj/src/Home.ts",
            HOME_ROUTE
                .replace("iso(`fn() => HomeRoute`)\n", "")
                .as_str(),
        );
        assert_eq!(
            paths(generated(&mut state).reference()),
            ARTIFACT_FILES
                .into_iter()
                .filter(|path| !path.starts_with("loadables/") && !path.starts_with("record_plans/"))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn the_presidents_demo_has_no_errors_and_generates_its_artifacts() {
        let mut state = state();
        for (path, contents) in [
            (
                "/tmp/proj/src/data-layer/entities.iso",
                include_str!("../../../demos/presidents/src/data-layer/entities.iso"),
            ),
            (
                "/tmp/proj/src/data-layer/connection.iso",
                include_str!("../../../demos/presidents/src/data-layer/connection.iso"),
            ),
            (
                "/tmp/proj/src/data-layer/fields.ts",
                include_str!("../../../demos/presidents/src/data-layer/fields.ts"),
            ),
            (
                "/tmp/proj/src/application/components/Portrait.tsx",
                include_str!("../../../demos/presidents/src/application/components/Portrait.tsx"),
            ),
            (
                "/tmp/proj/src/application/components/ZoomablePortrait.tsx",
                include_str!(
                    "../../../demos/presidents/src/application/components/ZoomablePortrait.tsx"
                ),
            ),
            (
                "/tmp/proj/src/application/components/Card.tsx",
                include_str!("../../../demos/presidents/src/application/components/Card.tsx"),
            ),
            (
                "/tmp/proj/src/application/components/Nameplate.tsx",
                include_str!("../../../demos/presidents/src/application/components/Nameplate.tsx"),
            ),
            (
                "/tmp/proj/src/application/components/NameplateControls.tsx",
                include_str!(
                    "../../../demos/presidents/src/application/components/NameplateControls.tsx"
                ),
            ),
            (
                "/tmp/proj/src/application/components/RevealFunFact.tsx",
                include_str!(
                    "../../../demos/presidents/src/application/components/RevealFunFact.tsx"
                ),
            ),
            (
                "/tmp/proj/src/application/components/Stepper.tsx",
                include_str!("../../../demos/presidents/src/application/components/Stepper.tsx"),
            ),
            (
                "/tmp/proj/src/application/components/TimelineRow.tsx",
                include_str!(
                    "../../../demos/presidents/src/application/components/TimelineRow.tsx"
                ),
            ),
            (
                "/tmp/proj/src/application/components/TabTitle.ts",
                include_str!("../../../demos/presidents/src/application/components/TabTitle.ts"),
            ),
            (
                "/tmp/proj/src/application/components/Lineage.tsx",
                include_str!("../../../demos/presidents/src/application/components/Lineage.tsx"),
            ),
            (
                "/tmp/proj/src/application/pages/GalleryPage.tsx",
                include_str!("../../../demos/presidents/src/application/pages/GalleryPage.tsx"),
            ),
            (
                "/tmp/proj/src/application/pages/FavoritesPage.tsx",
                include_str!("../../../demos/presidents/src/application/pages/FavoritesPage.tsx"),
            ),
            (
                "/tmp/proj/src/application/pages/TimelinePage.tsx",
                include_str!("../../../demos/presidents/src/application/pages/TimelinePage.tsx"),
            ),
            (
                "/tmp/proj/src/application/pages/LineagePage.tsx",
                include_str!("../../../demos/presidents/src/application/pages/LineagePage.tsx"),
            ),
            (
                "/tmp/proj/src/application/pages/MountRushmorePage.tsx",
                include_str!(
                    "../../../demos/presidents/src/application/pages/MountRushmorePage.tsx"
                ),
            ),
            (
                "/tmp/proj/src/application/App.tsx",
                include_str!("../../../demos/presidents/src/application/App.tsx"),
            ),
        ] {
            present(&mut state, path, contents);
        }
        assert_eq!(
            crate::compile::project_errors(state.compile_input().reference())
                .expect("the config directory is set"),
            vec![]
        );
        let files = generated(&mut state);
        let written = paths(files.reference());
        for path in [
            "iso.ts",
            "loadables/8b0f5dd4ebeb4483/loadable.ts",
            "entities/Root/fields/GalleryPage/parameters_type.ts",
            "loadables/8d5045f10563d686/loadable.ts",
            "entities/Root/fields/term/parameters_type.ts",
            "entities/Root/fields/neighbor/parameters_type.ts",
            "entities/Root/fields/Stepper/parameters_type.ts",
            "loadables/69e1e2a1a39aa6e7/loadable.ts",
        ] {
            assert!(written.contains(&path), "{path}");
        }
    }
}
