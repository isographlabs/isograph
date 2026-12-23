use std::collections::{BTreeMap, BTreeSet};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::time::Duration;

use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, FileDiagnostic, HostLanguage, IsographDb,
    compiler_errors_in_file, project_globs, source_file_paths,
};
use isograph_lsp::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use lsp_types::notification::Notification;
use prelude::Postfix;

use crate::adapter::MissingWorkingDirectory;
use crate::effect::{
    ArtifactChanges, IsographEffect, PublishDiagnosticsEffect, ReplaceArtifactsEffect,
    WriteArtifactsEffect, no_effects,
};
use crate::event::{AfterCompute, ArtifactsReplacedEvent};
use crate::excerpt::Excerpt;
use crate::lsp_request_dispatch::{
    ResponseBody, request_params, response_value, runtime_error_body,
};
use crate::state::{ArtifactFiles, ArtifactFolder, IsographState, send_lsp_response};
use crate::timer::TimerPayload;

pub(crate) const COMPILE_DEBOUNCE: Duration = Duration::from_millis(100);

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CompilerErrorReport {
    /// The path of a source file is the config directory joined with it.
    pub path: PathBuf,
    pub message: String,
    /// `None` for an error of the config, which has no position.
    pub location: Option<ErrorLocation>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ErrorLocation {
    /// Lines are 0-based, and columns count UTF-16 code units, as in LSP.
    pub range: lsp_types::Range,
    pub excerpt: Excerpt,
}

pub(crate) enum IsographErrorsRequest {}

impl lsp_types::request::Request for IsographErrorsRequest {
    type Params = ();
    type Result = Vec<CompilerErrorReport>;
    const METHOD: &'static str = "isograph/errors";
}

pub(crate) fn errors_response<TProfile: CompilationProfile>(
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
    pub config_path: &'a Path,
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

/// Assigning the new guard drops the previous guard, which cancels the pending
/// compile timer.
pub(crate) fn arm_compile_debounce<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let (guard, effect) =
        freddie_timer::timer_effect_and_guard(COMPILE_DEBOUNCE, TimerPayload::CompileDebounce);
    state.compile_debounce = guard.wrap_some();
    IsographEffect::Timer(effect).wrap_vec()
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
            let mut effects = if reports.is_empty() {
                generate_artifacts(state)
            } else {
                no_effects()
            };
            effects.extend(notify_subscribers(state, reports.as_slice()));
            effects
        }
    }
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

pub(crate) fn start_compile_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    request: AfterCompute,
    params: serde_json::Value,
) -> Vec<IsographEffect> {
    match request_params::<CompileRequest>(params) {
        Ok(()) => IsographEffect::ReadProject(request).wrap_vec(),
        Err(error) => send_lsp_response(&mut state.live_sessions, request, error.wrap_err()),
    }
}

/// `previous_folder` is the folder that `state.artifact_files` describes.
pub(crate) fn compile_for_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    request: AfterCompute,
    previous_folder: Option<&ArtifactFolder>,
) -> Vec<IsographEffect> {
    // This compile covers every change that armed the timer.
    state.compile_debounce = None;
    let mut effects = Vec::new();
    match artifacts_for_request(state, &mut effects) {
        ControlFlow::Continue((folder, files)) => {
            state.artifact_files = ArtifactFiles(files.iter().cloned().collect());
            effects.push(IsographEffect::ReplaceArtifacts(ReplaceArtifactsEffect {
                write_count: state.artifact_write_count.increment(),
                folder,
                files,
                request,
            }));
        }
        ControlFlow::Break(body) => {
            if state.artifact_folder().as_ref() != previous_folder {
                effects.extend(state.read_artifact_files());
            }
            effects.extend(send_lsp_response(&mut state.live_sessions, request, body));
        }
    }
    effects
}

/// Returns the response as `Break` if there is nothing to write.
fn artifacts_for_request<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    effects: &mut Vec<IsographEffect>,
) -> ControlFlow<ResponseBody, (ArtifactFolder, Vec<(ArtifactPath, String)>)> {
    let reports = match project_errors(state.compile_input().reference()) {
        Ok(reports) => reports,
        Err(error) => return ControlFlow::Break(failed_body(error)),
    };
    tracing::info!(errors = reports.len(), "compiled for a request");
    effects.extend(notify_subscribers(state, reports.as_slice()));
    if !reports.is_empty() {
        return ControlFlow::Break(reports_body(reports));
    }
    let Some(folder) = state.artifact_folder() else {
        return ControlFlow::Break(reports_body(reports));
    };
    let client = state.compile_input().client;
    match TProfile::HostLanguage::generate_artifacts(state.db.reference(), client) {
        Ok(files) => ControlFlow::Continue((folder, files.into_iter().cloned().collect())),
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

pub(crate) fn fail_compile_request<TProfile: CompilationProfile>(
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
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let Some(folder) = state.artifact_folder() else {
        return no_effects();
    };
    let client = state.compile_input().client;
    let Some(files) = TProfile::HostLanguage::generate_artifacts(state.db.reference(), client)
        .map_err(|error| tracing::error!(error = %error.message, "artifacts not written"))
        .ok()
    else {
        return no_effects();
    };
    state
        .artifact_files
        .replace(files.as_slice())
        .map(|changes| {
            let write = WriteArtifactsEffect {
                write_count: state.artifact_write_count.increment(),
                folder,
                changes,
            };
            IsographEffect::WriteArtifacts(write.boxed())
        })
        .into_iter()
        .collect()
}

impl ArtifactFiles {
    pub(crate) fn replace(&mut self, next: &[&(ArtifactPath, String)]) -> Option<ArtifactChanges> {
        let writes = next
            .iter()
            .filter(|(path, text)| self.0.get(path) != text.wrap_some())
            .map(|artifact| artifact.dereference().clone())
            .collect::<BTreeMap<ArtifactPath, String>>();
        let next_paths = next
            .iter()
            .map(|(path, _)| path)
            .collect::<BTreeSet<&ArtifactPath>>();
        let deletes = self
            .0
            .keys()
            .filter(|path| !next_paths.contains(path))
            .copied()
            .collect::<BTreeSet<ArtifactPath>>();
        if writes.is_empty() && deletes.is_empty() {
            return None;
        }
        self.0.retain(|path, _| next_paths.contains(path));
        self.0.extend(
            writes
                .iter()
                .map(|(path, text)| (path.dereference(), text.clone())),
        );
        ArtifactChanges { writes, deletes }.wrap_some()
    }
}

/// The error of the config is first. The errors of the source files are sorted
/// by path, then by start position.
pub(crate) fn project_errors<TProfile: CompilationProfile>(
    input: &CompileInput<'_, TProfile>,
) -> Result<Vec<CompilerErrorReport>, ProjectErrorsError> {
    let mut reports = Vec::new();
    source_file_paths(input.db, input.client)
        .iter()
        .copied()
        .try_for_each(|path| {
            let errors = compiler_errors_in_file(input.db, input.client, path)
                .as_ref()
                .ok_or(ProjectErrorsError::ListedPathWithoutText(path))?;
            file_reports(input.db, input.client, path, errors, &mut reports)
        })?;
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
    project_globs(input.db)
        .as_ref()
        .err()
        .map(|error| CompilerErrorReport {
            path: input.config_path.to_owned(),
            message: error.message.clone(),
            location: None,
        })
        .into_iter()
        .chain(reports)
        .collect::<Vec<_>>()
        .wrap_ok()
}

fn file_reports<TProfile: CompilationProfile, TError: std::fmt::Display>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    errors: &[FileDiagnostic<TError>],
    reports: &mut Vec<CompilerErrorReport>,
) -> Result<(), ProjectErrorsError> {
    if errors.is_empty() {
        return ().wrap_ok();
    }
    let text = isograph_compiler::file_contents(db, client, path)
        .as_deref()
        .ok_or(ProjectErrorsError::ListedPathWithoutText(path))?;
    let line_index = isograph_lsp::LineIndex::new(text);
    let absolute = crate::adapter::absolute_path(db, path)
        .map_err(ProjectErrorsError::MissingWorkingDirectory)?;
    errors.iter().try_for_each(|error| {
        let excerpt = Excerpt::new(text, line_index.reference(), error.location)
            .ok_or(ProjectErrorsError::SpanOutsideText(path))?;
        reports.push(CompilerErrorReport {
            path: absolute.clone(),
            message: error.message.to_string(),
            location: ErrorLocation {
                range: line_index.range(error.location),
                excerpt,
            }
            .wrap_some(),
        });
        ().wrap_ok()
    })
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use isograph_compiler::ClientId;
    use prelude::Postfix;

    use super::{
        CompileInput, CompilerErrorReport, ErrorLocation, ProjectErrorsError, compile,
        errors_response, project_errors, watch_errors,
    };
    use crate::effect::IsographEffect;
    use crate::event::{
        ClientConnectionEvent, ClientStartedEvent, DiskChanged, DiskFileChanged, InternalEvent,
        LiveSession, Presence,
    };
    use crate::state::{IsographState, handle};
    use crate::test_profile::TestProfile;
    use pico::Database;

    const BROKEN: &str = "iso(`loadable`)";
    const CLEAN: &str = "export const HomeRoute = iso(`field Root.HomeRoute`)(() => null)";
    const UNDEFINED_FIELD: &str = "export const x = iso(`field Root.x { nope }`)(() => null)";
    const UNDECLARED_VARIABLE: &str = "export const id = iso(`field Root.id(id: String)`)(() => null) export const Page = iso(`field Root.Page { id(missing) }`)(() => null) iso(`loadable Page`)";

    fn state_with(source_files: &[&str]) -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), source_files, None)
    }

    fn state() -> IsographState<TestProfile> {
        state_with(&["src/**"])
    }

    fn present(state: &mut IsographState<TestProfile>, path: &str, contents: &str) {
        handle(
            state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: PathBuf::from(path),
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
        let [IsographEffect::AssignClientId(assign)] =
            <[IsographEffect; 1]>::try_from(effects).expect("Started returns exactly one effect")
        else {
            panic!("Started returns AssignClientId");
        };
        assign.client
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
        relative.intern().to()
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
                .all(|report| report.path == Path::new("/tmp/proj/src/a.ts"))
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
        assert!(
            errors_response(
                CompileInput {
                    client,
                    ..state.compile_input()
                }
                .reference()
            )
            .expect("the config directory is set")
            .is_empty()
        );
    }

    #[test]
    fn only_the_subscriber_receives_one_notification_when_disk_errors_clear() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", BROKEN);
        let subscriber = started(&mut state);
        started(&mut state);
        watch_errors(&mut state, subscriber, serde_json::Value::Null)
            .expect("the watch request has unit parameters and a config directory");
        assert!(compile(&mut state).is_empty());

        present(&mut state, "/tmp/proj/src/a.ts", CLEAN);
        assert_errors_changed(&mut state, &[subscriber], serde_json::json!([]));
        assert!(compile(&mut state).is_empty());
    }

    fn assert_errors_changed(
        state: &mut IsographState<TestProfile>,
        subscribers: &[ClientId],
        expected: serde_json::Value,
    ) {
        let effects = compile(state);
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
            .collect::<Vec<(PathBuf, u32)>>();
        positions.dedup();
        assert_eq!(
            positions,
            [
                (PathBuf::from("/tmp/proj/src/a.ts"), 0),
                (PathBuf::from("/tmp/proj/src/a.ts"), 2),
                (PathBuf::from("/tmp/proj/src/b.ts"), 0),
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
                path: PathBuf::from("/tmp/proj/src/a.ts"),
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
            }
            .wrap_vec()
        );
    }

    #[test]
    fn project_errors_include_a_plan_error_with_its_absolute_path_and_range() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/a.ts", UNDECLARED_VARIABLE);
        let start = UNDECLARED_VARIABLE
            .find("missing")
            .expect("the fixture passes missing") as u32;
        assert_eq!(
            errors(state.reference()),
            CompilerErrorReport {
                path: PathBuf::from("/tmp/proj/src/a.ts"),
                location: ErrorLocation {
                    range: lsp_types::Range::new(
                        lsp_types::Position::new(0, start),
                        lsp_types::Position::new(0, start + 7)
                    ),
                    excerpt: crate::excerpt::Excerpt {
                        lines_before: vec![],
                        spanned_lines: nonempty::NonEmpty::new(crate::excerpt::SpannedLine {
                            before: UNDECLARED_VARIABLE[..start as usize].to_owned(),
                            highlight: "missing".to_owned(),
                            after: UNDECLARED_VARIABLE[start as usize + 7..].to_owned(),
                        }),
                        lines_after: vec![],
                    },
                }
                .wrap_some(),
                message: "Undeclared variable `missing` in `Root.Page`.".to_owned(),
            }
            .wrap_vec()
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
                path: PathBuf::from("/tmp/proj/src/a.ts"),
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
                message: "This isograph field literal must be exported as a named export, for example as `export const HomeRoute`".to_owned(),
            }
            .wrap_vec()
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
                path: PathBuf::from("/tmp/proj/src/a.ts"),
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
                .all(|report| report.path == Path::new("/tmp/other/a.ts"))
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
    use std::collections::{BTreeMap, BTreeSet};
    use std::path::{Path, PathBuf};

    use intern::string_key::Intern;
    use isograph_compiler::{ArtifactPath, CompilationProfile};
    use lsp_server::Message;
    use prelude::Postfix;

    use crate::effect::{ArtifactChanges, IsographEffect};
    use crate::event::{
        ArtifactFilesReadEvent, ArtifactsReplacedEvent, ClientConnectionEvent, ClientStartedEvent,
        ConfigChangedEvent, DiskChanged, DiskFileChanged, DiskScanEvent, InternalEvent,
        LiveSession, LspEvent, LspRequest, Presence, ProjectReadEvent,
    };
    use crate::state::{
        ArtifactFiles, ArtifactFolder, ArtifactFolderRead, ArtifactWriteCount, IsographState,
        handle,
    };
    use crate::test_profile::TestProfile;
    use crate::write_artifacts::{PathError, WriteArtifactsError};

    const HOME_ROUTE: &str = "export const id = iso(`field Root.id`)(() => null);\nexport const HomeRoute = iso(`field Root.HomeRoute { id }`)(() => null);\niso(`loadable HomeRoute`)\n";
    const BROKEN: &str = "iso(`loadable`)";

    const ARTIFACT_FILES: [&str; 9] = [
        "Root/fields/HomeRoute/output_type.ts",
        "Root/fields/HomeRoute/param_type.ts",
        "Root/fields/id/output_type.ts",
        "Root/fields/id/param_type.ts",
        "iso.ts",
        "loadables/44ef28a17b84ad24/execution_plan.ts",
        "loadables/44ef28a17b84ad24/loadable.ts",
        "tsconfig.json",
        "types.ts",
    ];

    fn folder() -> ArtifactFolder {
        ArtifactFolder(PathBuf::from("/tmp/proj/src/__isograph"))
    }

    fn state() -> IsographState<TestProfile> {
        IsographState::for_test(
            Path::new("/tmp/proj"),
            &["src/**"],
            Path::new("src").wrap_some(),
        )
    }

    fn disk_changed<TProfile: CompilationProfile>(
        state: &mut IsographState<TProfile>,
        path: &str,
        presence: Presence,
    ) {
        handle(
            state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: PathBuf::from(path),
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

    fn changes<TProfile: CompilationProfile>(
        state: &mut IsographState<TProfile>,
    ) -> ArtifactChanges {
        let [IsographEffect::WriteArtifacts(write)] =
            <[IsographEffect; 1]>::try_from(fire(state)).expect("the fire returns one effect")
        else {
            panic!("the fire returns WriteArtifacts");
        };
        assert_eq!(write.folder, folder());
        write.changes
    }

    fn written_paths(changes: &ArtifactChanges) -> Vec<&str> {
        changes.writes.keys().map(ArtifactPath::as_str).collect()
    }

    fn deleted_paths(changes: &ArtifactChanges) -> Vec<&str> {
        changes.deletes.iter().map(ArtifactPath::as_str).collect()
    }

    #[test]
    fn the_first_fire_writes_iso_ts_and_tsconfig() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        let changes = changes(&mut state);
        assert_eq!(written_paths(changes.reference()), ARTIFACT_FILES);
        assert!(changes.deletes.is_empty());
    }

    #[test]
    fn a_markdown_file_is_not_part_of_the_compile() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(
            &mut state,
            "/tmp/proj/src/README.md",
            "```iso\nfield User.Avatar { name }\n```\n\n```ts\nexport const Docs = iso(`field Root.Docs { id }`)(() => null);\niso(`loadable Docs`)\n```\n",
        );
        assert_eq!(
            written_paths(changes(&mut state).reference()),
            ARTIFACT_FILES
        );
    }

    #[test]
    fn handle_of_the_compile_timer_returns_the_write() {
        let mut state = state();
        let effects = handle(
            &mut state,
            InternalEvent::DiskChanged(DiskChanged::File(DiskFileChanged {
                path: PathBuf::from("/tmp/proj/src/Home.ts"),
                presence: Presence::Present(HOME_ROUTE.to_owned()),
            }))
            .to(),
        );
        let [
            IsographEffect::Timer(_diagnostics),
            IsographEffect::Timer(compile),
        ] = <[IsographEffect; 2]>::try_from(effects).expect("DiskChanged returns two effects")
        else {
            panic!("DiskChanged returns the diagnostics timer and the compile timer");
        };
        assert!(matches!(
            handle(&mut state, compile.event.to()).as_slice(),
            [IsographEffect::WriteArtifacts(_)]
        ));
    }

    #[test]
    fn without_an_artifact_folder_the_fire_writes_nothing() {
        let mut state =
            IsographState::<TestProfile>::for_test(Path::new("/tmp/proj"), &["src/**"], None);
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        assert!(fire(&mut state).is_empty());
    }

    #[test]
    fn a_second_fire_with_no_change_writes_nothing() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        changes(&mut state);
        assert!(fire(&mut state).is_empty());
    }

    #[test]
    fn a_parse_error_writes_nothing_until_it_is_fixed() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(&mut state, "/tmp/proj/src/Broken.ts", BROKEN);
        assert!(fire(&mut state).is_empty());
        present(&mut state, "/tmp/proj/src/Broken.ts", "");
        assert_eq!(
            written_paths(changes(&mut state).reference()),
            ARTIFACT_FILES
        );
    }

    #[test]
    fn a_validation_error_writes_nothing_until_it_is_fixed() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(
            &mut state,
            "/tmp/proj/src/Other.ts",
            "export const Other = iso(`field Root.Other { nope }`)(() => null);\n",
        );
        assert!(fire(&mut state).is_empty());
        present(&mut state, "/tmp/proj/src/Other.ts", "");
        assert_eq!(
            written_paths(changes(&mut state).reference()),
            ARTIFACT_FILES
        );
    }

    #[test]
    fn a_broken_literal_outside_the_source_globs_does_not_block_the_write() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        present(&mut state, "/tmp/proj/lib/Broken.ts", BROKEN);
        assert_eq!(
            written_paths(changes(&mut state).reference()),
            ARTIFACT_FILES
        );
    }

    /// Sends a compile request, and answers its disk read with one source file.
    fn request_compile(
        state: &mut IsographState<TestProfile>,
        output_directory: &str,
        text: &str,
    ) -> (Vec<IsographEffect>, crossbeam::channel::Receiver<Message>) {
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
        let [IsographEffect::AssignClientId(assigned)] = started.as_slice() else {
            panic!("Started returns AssignClientId");
        };
        let request = LspRequest {
            client: assigned.client,
            request: lsp_server::Request {
                id: 1.to(),
                method: "isograph/compile".to_owned(),
                params: serde_json::Value::Null,
            },
        };
        let [IsographEffect::ReadProject(request)] =
            <[IsographEffect; 1]>::try_from(handle(state, LspEvent::Request(request).to()))
                .expect("a compile request returns one effect")
        else {
            panic!("a compile request reads the project");
        };
        let read = ConfigChangedEvent {
            config: crate::discover::config_for_test(
                &["src/**"],
                Path::new(output_directory).wrap_some(),
            ),
            scan: DiskScanEvent {
                complete_subtrees: BTreeSet::from([PathBuf::new()]),
                files: ("src/Home.ts".intern().to(), text.to_owned().wrap_some()).wrap_vec(),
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
        let Some(IsographEffect::SendLspResponse(respond)) = effects.into_iter().next_back() else {
            panic!("the last effect is the response");
        };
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
        assert!(state.compile_debounce.is_some());
        let (effects, messages) = request_compile(&mut state, "src", HOME_ROUTE);
        assert!(state.compile_debounce.is_none());
        let [
            IsographEffect::Timer(_diagnostics),
            IsographEffect::ReplaceArtifacts(replace),
        ] = <[IsographEffect; 2]>::try_from(effects).expect("the read returns two effects")
        else {
            panic!("the read arms the diagnostics timer and writes the artifacts");
        };
        let replaced = ArtifactsReplacedEvent {
            request: replace.request,
            result: ().wrap_ok(),
        };
        let response = response(handle(&mut state, replaced.to()), messages.reference());
        assert_eq!(response.result, serde_json::json!([]).wrap_some());
    }

    #[test]
    fn a_failed_write_fails_the_request() {
        let mut state = state();
        let (effects, messages) = request_compile(&mut state, "src", HOME_ROUTE);
        let Some(IsographEffect::ReplaceArtifacts(replace)) = effects.into_iter().next_back()
        else {
            panic!("the last effect writes the artifacts");
        };
        let error = PathError {
            path: "/tmp/proj/src/__isograph/iso.ts".to_owned().to(),
            source: std::io::Error::other("the disk is full"),
        };
        let replaced = ArtifactsReplacedEvent {
            request: replace.request,
            result: WriteArtifactsError::Write(error).wrap_err(),
        };
        let response = response(handle(&mut state, replaced.to()), messages.reference());
        assert!(response.error.is_some());
    }

    #[test]
    fn a_compile_request_with_source_errors_writes_nothing() {
        let mut state = state();
        let (effects, messages) = request_compile(&mut state, "src", BROKEN);
        assert_eq!(effects.len(), 2);
        let response = response(effects, messages.reference());
        let reports = response.result.expect("source errors are a result");
        assert_eq!(reports[0]["path"], "/tmp/proj/src/Home.ts");
    }

    #[test]
    fn a_compile_request_with_source_errors_reads_a_new_artifact_folder() {
        let mut state = state();
        let (effects, _messages) = request_compile(&mut state, "generated", BROKEN);
        let [
            IsographEffect::Timer(_diagnostics),
            IsographEffect::ReadArtifactFiles(read),
            IsographEffect::SendLspResponse(_),
        ] = effects.as_slice()
        else {
            panic!("the request reads the folder that the new config names");
        };
        assert_eq!(read.folder.0, Path::new("/tmp/proj/generated/__isograph"));
    }

    #[test]
    fn a_read_of_the_folder_from_before_the_last_write_is_repeated() {
        let read_after = |write_count: ArtifactWriteCount| {
            InternalEvent::ArtifactFilesRead(ArtifactFilesReadEvent {
                folder: ArtifactFolderRead::Files(ArtifactFiles::default()),
                write_count,
            })
        };
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        changes(&mut state);
        let failed_write = state.artifact_write_count;
        disk_changed(&mut state, "/tmp/proj/src/Home.ts", Presence::Absent);
        changes(&mut state);

        let effects = handle(&mut state, read_after(failed_write).to());
        let [
            IsographEffect::ReadArtifactFiles(again),
            IsographEffect::Timer(_compile),
        ] = effects.as_slice()
        else {
            panic!("the folder is read again before the next compile");
        };
        assert_ne!(state.artifact_files, ArtifactFiles::default());
        assert!(handle(&mut state, read_after(again.write_count).to()).is_empty());
        assert_eq!(state.artifact_files, ArtifactFiles::default());
    }

    #[test]
    fn every_artifact_is_written_again_after_the_folder_was_deleted() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        changes(&mut state);
        let read = ArtifactFilesReadEvent {
            folder: ArtifactFolderRead::Deleted,
            write_count: state.artifact_write_count,
        };
        let effects = handle(&mut state, InternalEvent::ArtifactFilesRead(read).to());
        assert!(matches!(effects.as_slice(), [IsographEffect::Timer(_)]));
        assert_eq!(
            written_paths(changes(&mut state).reference()),
            ARTIFACT_FILES
        );
    }

    #[test]
    fn a_read_of_the_folder_from_before_a_compile_request_is_repeated() {
        let mut state = state();
        let read = ArtifactFilesReadEvent {
            folder: ArtifactFolderRead::Files(ArtifactFiles::default()),
            write_count: state.artifact_write_count,
        };
        request_compile(&mut state, "src", HOME_ROUTE);
        let effects = handle(&mut state, InternalEvent::ArtifactFilesRead(read).to());
        assert!(matches!(
            effects.first(),
            Some(IsographEffect::ReadArtifactFiles(_))
        ));
        assert_ne!(state.artifact_files, ArtifactFiles::default());
    }

    #[test]
    fn the_first_fire_diffs_against_the_files_read_from_the_folder() {
        let mut generated = state();
        present(&mut generated, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        let iso = changes(&mut generated)
            .writes
            .into_iter()
            .find(|(path, _)| path.as_str() == "iso.ts")
            .expect("the fire writes iso.ts");

        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        let effects = handle(
            &mut state,
            InternalEvent::ArtifactFilesRead(ArtifactFilesReadEvent {
                folder: ArtifactFolderRead::Files(ArtifactFiles(BTreeMap::from([
                    iso,
                    (
                        ArtifactPath::try_from("Old/x.ts".to_owned())
                            .expect("the test path has no empty, `.` or `..` segment"),
                        "stale".to_owned(),
                    ),
                ]))),
                write_count: ArtifactWriteCount::default(),
            })
            .to(),
        );
        assert!(effects.is_empty());
        let changes = changes(&mut state);
        assert!(!written_paths(changes.reference()).contains(&"iso.ts"));
        assert_eq!(deleted_paths(changes.reference()), ["Old/x.ts"]);
    }

    const INLINED: &str = "export const id = iso(`field Root.id`)(() => null);\nexport const Inner = iso(`field Root.Inner { id }`)(() => null);\nexport const Outer = iso(`field Root.Outer { Inner }`)(() => null);\niso(`loadable Outer`)\n";

    #[test]
    fn editing_only_a_resolver_body_rewrites_no_artifact() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Root.ts", INLINED);
        changes(&mut state);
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
        assert!(fire(&mut state).is_empty());
    }

    #[test]
    fn a_failing_query_writes_nothing_until_it_is_fixed() {
        let mut state = state();
        present(
            &mut state,
            "/tmp/proj/src/Home.ts",
            HOME_ROUTE.replace("{ id }", "{ nope }").as_str(),
        );
        assert!(fire(&mut state).is_empty());
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        assert_eq!(
            written_paths(changes(&mut state).reference()),
            ARTIFACT_FILES
        );
    }

    #[test]
    fn a_plan_error_writes_nothing_until_it_is_fixed() {
        let mut state = state();
        present(
            &mut state,
            "/tmp/proj/src/Home.ts",
            HOME_ROUTE.replace("{ id }", "{ id(missing) }").as_str(),
        );
        assert!(fire(&mut state).is_empty());
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        assert_eq!(
            written_paths(changes(&mut state).reference()),
            ARTIFACT_FILES
        );
    }

    #[test]
    fn removing_the_loadable_literal_deletes_its_two_files() {
        let mut state = state();
        present(&mut state, "/tmp/proj/src/Home.ts", HOME_ROUTE);
        changes(&mut state);
        present(
            &mut state,
            "/tmp/proj/src/Home.ts",
            HOME_ROUTE
                .replace("iso(`loadable HomeRoute`)\n", "")
                .as_str(),
        );
        let changes = changes(&mut state);
        assert_eq!(
            deleted_paths(changes.reference()),
            [
                "loadables/44ef28a17b84ad24/execution_plan.ts",
                "loadables/44ef28a17b84ad24/loadable.ts"
            ]
        );
        assert!(written_paths(changes.reference()).contains(&"iso.ts"));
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
                "/tmp/proj/src/data-layer/connection.ts",
                include_str!("../../../demos/presidents/src/data-layer/connection.ts"),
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
        let changes = changes(&mut state);
        let written = written_paths(changes.reference());
        for path in [
            "iso.ts",
            "loadables/eba049909dfb55be/execution_plan.ts",
            "loadables/eba049909dfb55be/loadable.ts",
            "Root/fields/GalleryPage/parameters_type.ts",
            "loadables/8bb7c5c71eafc064/loadable.ts",
            "Root/fields/term/parameters_type.ts",
            "Root/fields/neighbor/parameters_type.ts",
            "Root/fields/Stepper/parameters_type.ts",
            "loadables/b7a77b7d96dea8f3/loadable.ts",
        ] {
            assert!(written.contains(&path), "{path}");
        }
    }
}
