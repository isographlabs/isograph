use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{AbsolutePath, RelativePathToSourceFile};
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, IsographDb, checked_files, document_language,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::compile::{CompilerErrorReport, config_reports};
use crate::effect::{IsographEffect, PublishDiagnosticsEffect};
use crate::event::LiveSession;
use crate::state::IsographState;
use crate::timer::{TimerPayload, Timers};

/// The files whose diagnostics are computed and sent.
#[derive(Clone, Copy, Debug)]
pub(crate) enum DiagnosticsScope {
    /// The files that the client has open. What was sent for the config and for
    /// other files stays.
    OpenFiles,
    /// The config, every source file, every file in which a plugin found
    /// errors, and the open Markdown documents.
    Project,
}

/// The diagnostics last sent to one client. The map holds only the paths whose
/// last notification had a non-empty list.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PublishedDiagnostics(pub BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>>);

/// Restarts the timers of both scopes.
pub(crate) fn arm_diagnostics(timers: &mut Timers) -> Vec<IsographEffect> {
    let mut effects = timers.arm(TimerPayload::DiagnosticsDebounce);
    effects.extend(timers.arm(TimerPayload::ProjectDiagnosticsDebounce));
    effects
}

/// `None` when the client does not accept diagnostics.
pub(crate) fn diagnostics_capabilities(
    capabilities: &lsp_types::ClientCapabilities,
) -> Option<&lsp_types::PublishDiagnosticsClientCapabilities> {
    capabilities
        .text_document
        .as_ref()?
        .publish_diagnostics
        .as_ref()
}

/// Returns one effect for each live client that accepts diagnostics, with the
/// diagnostics that changed for that client.
pub(crate) fn publish_diagnostics<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    scope: DiagnosticsScope,
) -> Vec<IsographEffect> {
    let db = state.db.reference();
    let config_path = state.config_path.path();
    state
        .live_sessions
        .0
        .iter_mut()
        .filter_map(|(client, session)| {
            let client = client.dereference();
            let capabilities = diagnostics_capabilities(session.capabilities.reference())?;
            let mut current = client_diagnostics(db, client, capabilities, scope);
            match scope {
                DiagnosticsScope::OpenFiles => {
                    let open = open_paths(db, client);
                    let not_computed = session
                        .published_diagnostics
                        .0
                        .iter()
                        .filter(|(path, _)| *path == config_path || !open.contains(*path))
                        .map(|(path, sent)| (path.clone(), sent.clone()));
                    current.extend(not_computed);
                }
                DiagnosticsScope::Project => {
                    for error in config_reports(db, client, state.config_path.reference()) {
                        // A pattern of the config can include the config itself.
                        current
                            .entry(error.path.clone())
                            .or_default()
                            .push(config_diagnostic(error.reference()));
                    }
                }
            }
            publish_to_client(session, current)
        })
        .collect()
}

fn open_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<AbsolutePath> {
    db.all_editor_buffer_paths_of_client(client)
        .into_iter()
        .filter_map(|path| crate::adapter::absolute_path(db, path).ok())
        .collect()
}

/// Sends the lists of `current` that differ from what was sent before.
fn publish_to_client(
    session: &mut LiveSession,
    mut current: BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>>,
) -> Option<IsographEffect> {
    let previous = std::mem::take(&mut session.published_diagnostics);
    let outcomes = changed_diagnostics(previous.reference(), current.reference())
        .map(|(path, diagnostics)| {
            let notification = publish_notification(path.reference(), diagnostics);
            (path, notification)
        })
        .collect::<Vec<_>>();
    let notifications = outcomes
        .into_iter()
        .filter_map(|(path, outcome)| {
            outcome
                .map_err(|error| {
                    tracing::warn!(%error, path = %path.as_path().display(), "publishDiagnostics");
                    match previous.0.get(&path) {
                        Some(sent) => current.insert(path, sent.clone()),
                        None => current.remove(&path),
                    };
                })
                .ok()
        })
        .collect::<Vec<_>>();
    session.published_diagnostics = PublishedDiagnostics(current);
    if notifications.is_empty() {
        return None;
    }
    IsographEffect::PublishDiagnostics(
        PublishDiagnosticsEffect {
            sender: session.sender.clone(),
            notifications,
        }
        .boxed(),
    )
    .wrap_some()
}

/// An error without a location is at the start of the file.
fn config_diagnostic(error: &CompilerErrorReport) -> lsp_types::Diagnostic {
    let range = error
        .location
        .as_ref()
        .map_or_default(|location| location.range);
    isograph_lsp::diagnostic(range, error.message.clone())
}

/// Returns the diagnostics of the source files and the files of plugins in
/// `scope` and of each Markdown document that `client` has open, leaving out
/// the files that have no diagnostics.
fn client_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    capabilities: &lsp_types::PublishDiagnosticsClientCapabilities,
    scope: DiagnosticsScope,
) -> BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>> {
    let errors_of = |path| (path, document_diagnostics(db, client, path)?).wrap_some();
    let mut errors = match scope {
        DiagnosticsScope::OpenFiles => db
            .editor_buffer_paths_of_client(client)
            .into_iter()
            .filter_map(errors_of)
            .collect::<Vec<_>>(),
        DiagnosticsScope::Project => source_file_errors(db, client)
            .iter()
            .map(|(path, errors)| (path.dereference(), errors.as_slice()))
            .collect(),
    };
    let markdown_paths = db
        .all_editor_buffer_paths_of_client(client)
        .into_iter()
        .filter(|path| {
            document_language(db, client, path.dereference()).dereference()
                == DocumentLanguage::Markdown
        });
    errors.extend(markdown_paths.filter_map(errors_of));
    let location = |definition| {
        if !matches!(capabilities.related_information, Some(true)) {
            return None;
        }
        crate::adapter::definition_lsp_location(db, client, definition)
            .inspect_err(|error| tracing::warn!(?error, "related definition"))
            .ok()
    };
    errors
        .into_iter()
        .filter(|(_, errors)| !errors.is_empty())
        .filter_map(|(path, errors)| {
            let diagnostics = errors
                .iter()
                .cloned()
                .map(|error| error.into_lsp(location))
                .collect::<Vec<_>>();
            let path = crate::adapter::absolute_path(db, path)
                .inspect_err(|error| tracing::warn!(%error, "publishDiagnostics"))
                .ok()?;
            (path, diagnostics).wrap_some()
        })
        .collect()
}

/// The errors of each file that has errors. This function is a memo because
/// Pico keeps only a limited number of the results that no memo reads.
#[memo]
fn source_file_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<(RelativePathToSourceFile, Vec<isograph_lsp::FileDiagnostic>)> {
    checked_files(db, client)
        .iter()
        .copied()
        .filter_map(|path| {
            let errors = document_diagnostics(db, client, path)?;
            (path, errors.to_vec()).wrap_some()
        })
        .filter(|(_, errors)| !errors.is_empty())
        .collect()
}

fn document_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<&[isograph_lsp::FileDiagnostic]> {
    match document_language(db, client, path) {
        DocumentLanguage::Markdown => {
            isograph_lsp::lsp_diagnostics_for_markdown_file(db, client, path)
        }
        DocumentLanguage::HostLanguage => isograph_lsp::lsp_diagnostics_for_file(db, client, path),
    }
    .as_deref()
}

/// Returns each path whose `current` list differs from `published`, and an
/// empty list for each published path that is absent from `current`.
fn changed_diagnostics<'a>(
    published: &'a PublishedDiagnostics,
    current: &'a BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>>,
) -> impl Iterator<Item = (AbsolutePath, Vec<lsp_types::Diagnostic>)> + 'a {
    let changed = current
        .iter()
        .filter(|(path, diagnostics)| {
            published.0.get(*path) != diagnostics.dereference().wrap_some()
        })
        .map(|(path, diagnostics)| (path.clone(), diagnostics.clone()));
    let cleared = published
        .0
        .keys()
        .filter(|path| !current.contains_key(*path))
        .map(|path| (path.clone(), Vec::new()));
    changed.chain(cleared)
}

fn publish_notification(
    path: &AbsolutePath,
    diagnostics: Vec<lsp_types::Diagnostic>,
) -> Result<lsp_server::Notification, crate::adapter::PathUriError> {
    let uri = crate::adapter::file_uri(path)?;
    let params = serde_json::to_value(lsp_types::PublishDiagnosticsParams {
        uri,
        diagnostics,
        version: None,
    })
    .expect("a list of diagnostics has a JSON form");
    lsp_server::Notification {
        method: <lsp_types::notification::PublishDiagnostics as lsp_types::notification::Notification>::METHOD.to_owned(),
        params,
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;

    use common_lang_types::AbsolutePath;
    use prelude::Postfix;

    use super::{PublishedDiagnostics, changed_diagnostics};
    use crate::discover::absolute_path_for_test;

    fn path(s: &str) -> AbsolutePath {
        absolute_path_for_test(Path::new("/tmp/proj").join(s))
    }

    fn diagnostic(message: &str) -> lsp_types::Diagnostic {
        lsp_types::Diagnostic {
            message: message.to_owned(),
            ..Default::default()
        }
    }

    fn changed(
        published: &PublishedDiagnostics,
        current: &BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>>,
    ) -> BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>> {
        changed_diagnostics(published, current).collect()
    }

    #[test]
    fn empty_published_and_empty_current_yield_nothing() {
        assert!(changed(&PublishedDiagnostics::default(), &BTreeMap::new()).is_empty());
    }

    #[test]
    fn a_new_path_yields_its_list() {
        let current = BTreeMap::from([(path("src/a.ts"), diagnostic("a").wrap_vec())]);
        assert_eq!(changed(&PublishedDiagnostics::default(), &current), current);
    }

    #[test]
    fn an_equal_list_yields_nothing() {
        let current = BTreeMap::from([(path("src/a.ts"), diagnostic("a").wrap_vec())]);
        let published = PublishedDiagnostics(current.clone());
        assert!(changed(&published, &current).is_empty());
    }

    #[test]
    fn a_different_list_yields_the_new_list() {
        let published = PublishedDiagnostics(BTreeMap::from([(
            path("src/a.ts"),
            diagnostic("a").wrap_vec(),
        )]));
        let current = BTreeMap::from([(path("src/a.ts"), diagnostic("b").wrap_vec())]);
        assert_eq!(changed(&published, &current), current);
    }

    #[test]
    fn a_published_path_absent_from_current_yields_an_empty_list() {
        let published = PublishedDiagnostics(BTreeMap::from([(
            path("src/a.ts"),
            diagnostic("a").wrap_vec(),
        )]));
        assert_eq!(
            changed(&published, &BTreeMap::new()),
            BTreeMap::from([(path("src/a.ts"), Vec::new())])
        );
    }
}
