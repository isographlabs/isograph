use std::collections::BTreeMap;
use std::time::Duration;

use common_lang_types::{AbsolutePath, RelativePathToSourceFile};
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, IsographDb, document_language,
    unreadable_source_files,
};
use prelude::Postfix;

use crate::compile::{CompilerErrorReport, config_report};
use crate::effect::{IsographEffect, PublishDiagnosticsEffect};
use crate::event::LiveSession;
use crate::state::IsographState;
use crate::timer::TimerPayload;

pub(crate) const DIAGNOSTICS_DEBOUNCE: Duration = Duration::from_millis(100);

/// The diagnostics last sent to one client. The map holds only the paths whose
/// last notification had a non-empty list.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PublishedDiagnostics(pub BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>>);

#[derive(Debug, thiserror::Error)]
enum PublishDiagnosticsError {
    #[error("{0}")]
    Uri(#[from] crate::adapter::PathUriError),
    #[error("{0}")]
    Serialize(#[from] serde_json::Error),
}

/// Replaces the pending diagnostics timer with one that fires after
/// `DIAGNOSTICS_DEBOUNCE`.
pub(crate) fn arm_diagnostics_debounce<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let (guard, effect) = freddie_timer::timer_effect_and_guard(
        DIAGNOSTICS_DEBOUNCE,
        TimerPayload::DiagnosticsDebounce,
    );
    state.diagnostics_debounce = guard.wrap_some();
    IsographEffect::Timer(effect).wrap_vec()
}

/// Returns one effect for each live client that accepts diagnostics, with the
/// diagnostics that changed for that client.
pub(crate) fn publish_diagnostics<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let db = state.db.reference();
    let config_error = config_report(db, state.config_path.reference());
    state
        .live_sessions
        .0
        .iter_mut()
        .filter_map(|(client, session)| {
            publish_to_client(db, client.dereference(), session, config_error.as_ref())
        })
        .collect()
}

fn publish_to_client<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    session: &mut LiveSession,
    config_error: Option<&CompilerErrorReport>,
) -> Option<IsographEffect> {
    let capabilities = session
        .capabilities
        .text_document
        .as_ref()
        .and_then(|text_document| text_document.publish_diagnostics.as_ref())?;
    let previous = std::mem::take(&mut session.published_diagnostics);
    let mut current = client_diagnostics(db, client, capabilities);
    if let Some(error) = config_error {
        // A pattern of the config can include the config itself.
        current
            .entry(error.path.clone())
            .or_default()
            .push(config_diagnostic(error));
    }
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

/// Returns the diagnostics of each source file and each Markdown document that
/// `client` has open, and of each source file that cannot be read, leaving out
/// the files that have no diagnostics.
fn client_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    capabilities: &lsp_types::PublishDiagnosticsClientCapabilities,
) -> BTreeMap<AbsolutePath, Vec<lsp_types::Diagnostic>> {
    let markdown_paths = db
        .all_editor_buffer_paths_of_client(client)
        .into_iter()
        .filter(|path| {
            document_language(db, client, path.dereference()).dereference()
                == DocumentLanguage::Markdown
        });
    let location = |definition| {
        if !matches!(capabilities.related_information, Some(true)) {
            return None;
        }
        crate::adapter::definition_lsp_location(db, client, definition)
            .inspect_err(|error| tracing::warn!(?error, "related definition"))
            .ok()
    };
    db.editor_buffer_paths_of_client(client)
        .into_iter()
        .chain(markdown_paths)
        .chain(unreadable_source_files(db, client).iter().copied())
        .filter_map(|path| {
            let errors = document_diagnostics(db, client, path)?;
            if errors.is_empty() {
                return None;
            }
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
) -> Result<lsp_server::Notification, PublishDiagnosticsError> {
    let uri = crate::adapter::file_uri(path)?;
    let params = serde_json::to_value(lsp_types::PublishDiagnosticsParams {
        uri,
        diagnostics,
        version: None,
    })?;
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
