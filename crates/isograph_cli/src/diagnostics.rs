use std::collections::BTreeMap;
use std::time::Duration;

use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, IsographDb, document_language,
};
use prelude::Postfix;

use isograph_lsp::FileDiagnostic;

use crate::adapter::definition_lsp_location;
use crate::effect::{IsographEffect, PublishDiagnosticsEffect};
use crate::event::LiveSession;
use crate::state::IsographState;
use crate::timer::TimerPayload;

pub(crate) const DIAGNOSTICS_DEBOUNCE: Duration = Duration::from_millis(100);

const RELATED_DEFINITION: &str = "The earlier declaration.";

/// The diagnostics last sent to one client. The map holds only the paths whose
/// last notification had a non-empty list.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PublishedDiagnostics(pub BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>);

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
    state
        .live_sessions
        .0
        .iter_mut()
        .filter_map(|(client, session)| publish_to_client(db, client.dereference(), session))
        .collect()
}

fn publish_to_client<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    session: &mut LiveSession,
) -> Option<IsographEffect> {
    session
        .capabilities
        .text_document
        .as_ref()
        .and_then(|text_document| text_document.publish_diagnostics.as_ref())?;
    let previous = std::mem::take(&mut session.published_diagnostics);
    let mut current = client_diagnostics(db, client);
    let outcomes = changed_diagnostics(previous.reference(), current.reference())
        .map(|(path, diagnostics)| (path, publish_notification(db, path, diagnostics)))
        .collect::<Vec<_>>();
    let notifications = outcomes
        .into_iter()
        .filter_map(|(path, outcome)| {
            outcome
                .map_err(|error| {
                    tracing::warn!(%error, path = path.lookup(), "publishDiagnostics");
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

/// Returns the diagnostics of each source file and each Markdown document that
/// `client` has open, leaving out the files that have no diagnostics.
fn client_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>> {
    let markdown_paths = db
        .all_editor_buffer_paths_of_client(client)
        .into_iter()
        .filter(|path| {
            document_language(db, client, path.dereference()).dereference()
                == DocumentLanguage::Markdown
        });
    db.editor_buffer_paths_of_client(client)
        .into_iter()
        .chain(markdown_paths)
        .map(|path| (path, document_diagnostics(db, client, path)))
        .filter_map(|(path, diagnostics)| {
            let diagnostics = diagnostics.as_ref()?;
            (!diagnostics.is_empty()).to_option().map(|()| {
                (
                    path,
                    diagnostics
                        .iter()
                        .map(|file_diagnostic| lsp_diagnostic(db, client, file_diagnostic))
                        .collect(),
                )
            })
        })
        .collect()
}

/// The related information of the diagnostic names the location of its
/// related definition. A definition whose location has no URI or no text is
/// left out.
fn lsp_diagnostic<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    file_diagnostic: &FileDiagnostic,
) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
        related_information: file_diagnostic
            .related_definition
            .and_then(|definition| definition_lsp_location(db, client, definition).ok())
            .map(|location| {
                lsp_types::DiagnosticRelatedInformation {
                    location,
                    message: RELATED_DEFINITION.to_owned(),
                }
                .wrap_vec()
            }),
        ..file_diagnostic.diagnostic.clone()
    }
}

fn document_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> &Option<Vec<FileDiagnostic>> {
    match document_language(db, client, path) {
        DocumentLanguage::Markdown => {
            isograph_lsp::lsp_diagnostics_for_markdown_file(db, client, path)
        }
        DocumentLanguage::HostLanguage => isograph_lsp::lsp_diagnostics_for_file(db, client, path),
    }
}

/// Returns each path whose `current` list differs from `published`, and an
/// empty list for each published path that is absent from `current`.
fn changed_diagnostics<'a>(
    published: &'a PublishedDiagnostics,
    current: &'a BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>,
) -> impl Iterator<Item = (RelativePathToSourceFile, Vec<lsp_types::Diagnostic>)> + 'a {
    let changed = current
        .iter()
        .filter(|(path, diagnostics)| {
            published.0.get(*path) != diagnostics.dereference().wrap_some()
        })
        .map(|(path, diagnostics)| (path.dereference(), diagnostics.clone()));
    let cleared = published
        .0
        .keys()
        .filter(|path| !current.contains_key(*path))
        .map(|path| (path.dereference(), Vec::new()));
    changed.chain(cleared)
}

fn publish_notification<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
    diagnostics: Vec<lsp_types::Diagnostic>,
) -> Result<lsp_server::Notification, PublishDiagnosticsError> {
    let uri = crate::adapter::uri_for_path(db, path)?;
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

    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::{PublishedDiagnostics, changed_diagnostics};

    fn path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
    }

    fn diagnostic(message: &str) -> lsp_types::Diagnostic {
        lsp_types::Diagnostic {
            message: message.to_owned(),
            ..Default::default()
        }
    }

    fn changed(
        published: &PublishedDiagnostics,
        current: &BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>>,
    ) -> BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>> {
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
