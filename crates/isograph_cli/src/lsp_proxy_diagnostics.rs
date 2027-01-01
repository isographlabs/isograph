use std::cmp::Reverse;

use lsp_server::Notification;
use lsp_types::notification::{Notification as _, PublishDiagnostics};
use lsp_types::{PublishDiagnosticsParams, Uri};
use prelude::Postfix;

use super::{Connection, Outgoing, ProxyEffect, ProxyState, ServerConnection, document_config};
use crate::adapter::{file_path, file_uri};
use crate::discover::{CONFIG_FILE_NAMES, ConfigPath};

pub(super) type PreviousDiagnostics = Vec<(Uri, Vec<PublishDiagnosticsParams>)>;

fn source_uri(uri: &Uri) -> Uri {
    file_path(uri)
        .ok()
        .and_then(|path| file_uri(&path).ok())
        .unwrap_or_else(|| uri.clone())
}

fn open_uris<'a>(state: &'a ProxyState, source: &'a Uri) -> impl Iterator<Item = &'a Uri> {
    state
        .documents
        .keys()
        .filter(|uri| source_uri(uri) == *source)
}

pub(super) fn forget_buffer(state: &mut ProxyState, uri: &Uri) {
    let source = source_uri(uri);
    if !open_uris(state, &source).any(|uri| document_config(state, uri).is_none()) {
        state.in_process.diagnosed.remove(&source);
    }
}

pub(super) fn before_document(state: &ProxyState, uri: &Uri) -> PreviousDiagnostics {
    let source = source_uri(uri);
    let previous = visible(state, &source);
    (source, previous).wrap_vec()
}

pub(super) fn before_connection(state: &ProxyState) -> PreviousDiagnostics {
    let mut sources = connected(state)
        .flat_map(|(_, server)| server.diagnosed.keys())
        .chain(state.in_process.diagnosed.keys())
        .collect::<Vec<_>>();
    sources.sort_unstable();
    sources.dedup();
    sources
        .into_iter()
        .map(|source| (source.clone(), visible(state, source)))
        .collect()
}

pub(super) fn after_transition(
    state: &ProxyState,
    before: PreviousDiagnostics,
) -> Vec<ProxyEffect> {
    before
        .into_iter()
        .flat_map(|(source, previous)| changed(previous, visible(state, &source), None))
        .collect()
}

pub(super) fn publish(
    state: &mut ProxyState,
    config: Option<&ConfigPath>,
    mut params: PublishDiagnosticsParams,
) -> Vec<ProxyEffect> {
    let source = source_uri(&params.uri);
    if config.is_none()
        && !open_uris(state, &source).any(|uri| document_config(state, uri).is_none())
    {
        return Vec::new();
    }
    let previous = visible(state, &source);
    let version = params.version;
    let Some(server) = state.server_mut(config) else {
        return Vec::new();
    };
    if params.diagnostics.is_empty() {
        server.diagnosed.remove(&source);
    } else {
        params.uri = source.clone();
        server.diagnosed.insert(source.clone(), params);
    }
    changed(previous, visible(state, &source), version)
}

fn changed(
    previous: Vec<PublishDiagnosticsParams>,
    current: Vec<PublishDiagnosticsParams>,
    clear_version: Option<i32>,
) -> Vec<ProxyEffect> {
    let mut updates = previous
        .iter()
        .filter(|old| !current.iter().any(|new| old.uri == new.uri))
        .map(|old| PublishDiagnosticsParams::new(old.uri.clone(), Vec::new(), clear_version))
        .collect::<Vec<_>>();
    updates.extend(current.into_iter().filter(|new| !previous.contains(new)));
    updates
        .into_iter()
        .map(|params| {
            ProxyEffect::WriteEditor(Outgoing::Composed(
                Notification::new(PublishDiagnostics::METHOD.to_owned(), params).to(),
            ))
        })
        .collect()
}

fn connected(state: &ProxyState) -> impl Iterator<Item = (&ConfigPath, &ServerConnection)> {
    state
        .daemons
        .iter()
        .filter_map(|(config, daemon)| match &daemon.connection {
            Connection::Connected(server) => (config, server).wrap_some(),
            Connection::Connecting(_) | Connection::NotStarted => None,
        })
}

fn visible(state: &ProxyState, source: &Uri) -> Vec<PublishDiagnosticsParams> {
    let mut open = open_uris(state, source).peekable();
    if open.peek().is_none() {
        return closed_diagnostics(state, source).into_iter().collect();
    }
    open.filter_map(|uri| {
        let server = match document_config(state, uri) {
            Some(config) => match &state.daemons.get(config)?.connection {
                Connection::Connected(server) => server,
                Connection::Connecting(_) | Connection::NotStarted => return None,
            },
            None => &state.in_process,
        };
        let mut params = server.diagnosed.get(source)?.clone();
        params.uri = uri.clone();
        params.wrap_some()
    })
    .collect()
}

fn closed_diagnostics(state: &ProxyState, uri: &Uri) -> Option<PublishDiagnosticsParams> {
    if let Ok(path) = file_path(uri)
        && let Some((_, server)) = connected(state)
            .filter(|(config, _)| path.as_path().starts_with(config.directory().as_path()))
            .min_by_key(|(config, _)| {
                let path = config.path().as_path();
                let priority = CONFIG_FILE_NAMES
                    .iter()
                    .position(|name| path.ends_with(name));
                (
                    Reverse(config.directory().as_path().components().count()),
                    priority.unwrap_or(CONFIG_FILE_NAMES.len()),
                )
            })
    {
        return server.diagnosed.get(uri).cloned();
    }
    let mut reporting = connected(state).filter_map(|(_, server)| server.diagnosed.get(uri));
    let first = reporting.next()?.clone();
    reporting
        .fold(first, |mut combined, publication| {
            combined
                .diagnostics
                .extend_from_slice(&publication.diagnostics);
            if publication.version != combined.version {
                combined.version = None;
            }
            combined
        })
        .wrap_some()
}
