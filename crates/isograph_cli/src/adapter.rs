use std::collections::BTreeMap;
use std::path::Path;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, NotAbsoluteError, RelativePathError,
    RelativePathToSourceFile, relative_path_from_absolute_and_working_directory,
};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, DefinitionLocation, DocumentLanguage,
    IsoSourceKind, IsographDb, SourceDirective, SourcePosition, artifact_folder,
};
use isograph_lsp::DefinitionTarget;
use isograph_lsp::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use percent_encoding::{AsciiSet, CONTROLS, utf8_percent_encode};
use pico::Database;
use prelude::Postfix;
use tracing::warn;

use crate::diagnostics::arm_diagnostics;
use crate::effect::{IsographEffect, RefreshSemanticTokensEffect, no_effects};
use crate::event::LiveSessions;
use crate::state::IsographState;

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum UriPathError {
    #[error("{0}")]
    InvalidUrl(#[from] url::ParseError),
    #[error("the URI is not a file URI")]
    NotAFileUri,
    #[error("CurrentWorkingDirectory is not interned")]
    MissingWorkingDirectory,
    #[error("{0}")]
    Relative(RelativePathError),
}

pub(crate) fn semantic_tokens_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::SemanticTokensParams,
) -> LSPRuntimeResult<
    <lsp_types::request::SemanticTokensFullRequest as lsp_types::request::Request>::Result,
> {
    let path = relative_from_uri(db, params.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::lsp_semantic_tokens_for_file::<TProfile>(db, client, path)
        .clone()
        .map(|data| {
            lsp_types::SemanticTokensResult::Tokens(lsp_types::SemanticTokens {
                result_id: None,
                data,
            })
        })
        .wrap_ok()
}

/// Asks each editor that supports it to request the semantic tokens of its open
/// documents again. A schema change can change the tokens of a document that
/// was not edited.
pub(crate) fn refresh_semantic_tokens(
    sessions: &mut LiveSessions,
) -> impl Iterator<Item = IsographEffect> {
    sessions.0.values_mut().filter_map(|session| {
        let workspace = session.capabilities.workspace.as_ref()?;
        workspace
            .semantic_tokens
            .as_ref()?
            .refresh_support?
            .to_option()?;
        let id = format!("isograph/refresh/{}", session.next_daemon_request);
        session.next_daemon_request += 1;
        IsographEffect::RefreshSemanticTokens(
            RefreshSemanticTokensEffect {
                sender: session.sender.clone(),
                request: lsp_server::Request {
                    id: id.to(),
                    method: <lsp_types::request::SemanticTokensRefresh as lsp_types::request::Request>::METHOD
                        .to_owned(),
                    params: serde_json::Value::Null,
                },
            }
            .boxed(),
        )
        .wrap_some()
    })
}

pub(crate) fn folding_range_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::FoldingRangeParams,
    capabilities: Option<&lsp_types::FoldingRangeClientCapabilities>,
) -> LSPRuntimeResult<Option<Vec<lsp_types::FoldingRange>>> {
    let path = relative_from_uri(db, params.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::folding_ranges(db, client, path, capabilities).wrap_ok()
}

pub(crate) fn hover_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::HoverParams,
) -> LSPRuntimeResult<<lsp_types::request::HoverRequest as lsp_types::request::Request>::Result> {
    let position = params.text_document_position_params;
    let path = relative_from_uri(db, position.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::hover_for_position(db, client, path, position.position, |file| {
        artifact_uri(db, file)
    })
    .wrap_ok()
}

pub(crate) fn definition_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::GotoDefinitionParams,
) -> LSPRuntimeResult<<lsp_types::request::GotoDefinition as lsp_types::request::Request>::Result> {
    let position = params.text_document_position_params;
    let path = relative_from_uri(db, position.text_document.uri.reference()).map_err(lsp_error)?;
    let target = isograph_lsp::definition_at_lsp_position(db, client, path, position.position);
    let locations = match target {
        DefinitionTarget::Source(source) => source_lsp_location(db, source)?.wrap_vec(),
        DefinitionTarget::Definitions(definitions) => definitions
            .into_iter()
            .map(|definition| definition_lsp_location(db, client, definition))
            .collect::<LSPRuntimeResult<Vec<_>>>()?,
    };
    let response = if locations.is_empty() {
        None
    } else {
        lsp_types::GotoDefinitionResponse::Array(locations).wrap_some()
    };
    response.wrap_ok()
}

/// The start of the file when `source` has no position.
fn source_lsp_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    source: SourceDirective<'_>,
) -> LSPRuntimeResult<lsp_types::Location> {
    let uri = uri_for_source(db, source.file)
        .map_err(|error| LSPRuntimeError::UnexpectedError(error.to_string()))?;
    let position = source
        .position
        .map_or_else(lsp_types::Position::default, lsp_position);
    lsp_types::Location {
        uri,
        range: lsp_types::Range::new(position, position),
    }
    .wrap_ok()
}

/// A cast to `u32` drops the fraction, and a negative number becomes 0. So the
/// line 1.5 is the first one, and so is the line 0.
fn lsp_position(position: SourcePosition) -> lsp_types::Position {
    lsp_types::Position::new((position.line - 1.0) as u32, (position.column - 1.0) as u32)
}

pub(crate) fn definition_lsp_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: DefinitionLocation,
) -> LSPRuntimeResult<lsp_types::Location> {
    let uri = uri_for_path(db, definition.path)
        .map_err(|error| LSPRuntimeError::UnexpectedError(error.to_string()))?;
    let index = isograph_lsp::file_line_index(db, client, definition.path)
        .as_ref()
        .ok_or_else(|| {
            LSPRuntimeError::UnexpectedError(format!(
                "the defining file `{}` has no text",
                definition.path
            ))
        })?;
    lsp_types::Location {
        uri,
        range: index.range(definition.span),
    }
    .wrap_ok()
}

pub(crate) fn references_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::ReferenceParams,
) -> LSPRuntimeResult<<lsp_types::request::References as lsp_types::request::Request>::Result> {
    let position = params.text_document_position;
    let path = relative_from_uri(db, position.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::references_at_lsp_position(db, client, path, position.position)
        .map(|under_cursor| match under_cursor {
            isograph_lsp::ReferencesUnderCursor::Target(references) => {
                let declarations = if params.context.include_declaration {
                    references.declarations
                } else {
                    Vec::new()
                };
                reference_lsp_locations(db, client, declarations, references.references)
            }
            isograph_lsp::ReferencesUnderCursor::NoTarget => Vec::new().wrap_ok(),
        })
        .transpose()
}

pub(crate) fn prepare_rename_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::TextDocumentPositionParams,
) -> LSPRuntimeResult<Option<lsp_types::PrepareRenameResponse>> {
    let path = relative_from_uri(db, params.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::prepare_rename(db, client, path, params.position)
        .map(lsp_types::PrepareRenameResponse::Range)
        .map(Some)
}

pub(crate) fn rename_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::RenameParams,
) -> LSPRuntimeResult<Option<lsp_types::WorkspaceEdit>> {
    let position = params.text_document_position;
    let path = relative_from_uri(db, position.text_document.uri.reference()).map_err(lsp_error)?;
    let ranges = isograph_lsp::rename(
        db,
        client,
        path,
        position.position,
        params.new_name.as_str(),
    )?;
    let changes = ranges
        .into_iter()
        .map(|(path, ranges)| {
            let uri = uri_for_path(db, path)
                .map_err(|error| LSPRuntimeError::UnexpectedError(error.to_string()))?;
            let edits = ranges
                .into_iter()
                .map(|range| lsp_types::TextEdit {
                    range,
                    new_text: params.new_name.clone(),
                })
                .collect();
            (uri, edits).wrap_ok()
        })
        .collect::<LSPRuntimeResult<std::collections::HashMap<_, _>>>()?
        .wrap_some();
    lsp_types::WorkspaceEdit {
        changes,
        ..Default::default()
    }
    .wrap_some()
    .wrap_ok()
}

/// Returns the locations of `declarations` first, then the location of every
/// reference.
fn reference_lsp_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declarations: Vec<DefinitionLocation>,
    references: BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Range>>,
) -> LSPRuntimeResult<Vec<lsp_types::Location>> {
    let declarations = declarations
        .into_iter()
        .map(|declaration| definition_lsp_location(db, client, declaration))
        .collect::<LSPRuntimeResult<Vec<_>>>()?;
    let references = references
        .into_iter()
        .map(|(path, ranges)| file_lsp_locations(db, path, ranges))
        .collect::<LSPRuntimeResult<Vec<_>>>()?;
    declarations
        .into_iter()
        .chain(references.into_iter().flatten())
        .collect::<Vec<_>>()
        .wrap_ok()
}

fn file_lsp_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
    ranges: Vec<lsp_types::Range>,
) -> LSPRuntimeResult<impl Iterator<Item = lsp_types::Location>> {
    let uri = uri_for_path(db, path)
        .map_err(|error| LSPRuntimeError::UnexpectedError(error.to_string()))?;
    ranges
        .into_iter()
        .map(move |range| lsp_types::Location {
            uri: uri.clone(),
            range,
        })
        .wrap_ok()
}

pub(crate) fn code_action_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::CodeActionParams,
) -> LSPRuntimeResult<<lsp_types::request::CodeActionRequest as lsp_types::request::Request>::Result>
{
    let path = relative_from_uri(db, params.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::code_actions_for_range(db, client, path, params.reference()).wrap_ok()
}

pub(crate) fn completion_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::CompletionParams,
    capabilities: Option<&lsp_types::CompletionClientCapabilities>,
) -> LSPRuntimeResult<<lsp_types::request::Completion as lsp_types::request::Request>::Result> {
    let position = params.text_document_position;
    let path = relative_from_uri(db, position.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::completion_at_lsp_position(db, client, path, position.position, capabilities)
        .map(lsp_types::CompletionResponse::Array)
        .wrap_ok()
}

pub(crate) fn document_highlight_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::DocumentHighlightParams,
) -> LSPRuntimeResult<
    <lsp_types::request::DocumentHighlightRequest as lsp_types::request::Request>::Result,
> {
    let position = params.text_document_position_params;
    let path = relative_from_uri(db, position.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::token_range_at_lsp_position(db, client, path, position.position)
        .map(|token| match token {
            isograph_lsp::TokenUnderCursor::Token(range) => lsp_types::DocumentHighlight {
                range,
                kind: lsp_types::DocumentHighlightKind::TEXT.wrap_some(),
            }
            .wrap_vec(),
            isograph_lsp::TokenUnderCursor::BetweenTokens => Vec::new(),
        })
        .wrap_ok()
}

pub(crate) fn on_did_open<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    client: ClientId,
    params: lsp_types::DidOpenTextDocumentParams,
) -> Vec<IsographEffect> {
    did_open(&mut state.db, client, params).map_or_else(
        |error| {
            warn!(%error, "didOpen");
            no_effects()
        },
        |()| arm_diagnostics(&mut state.timers),
    )
}

pub(crate) fn on_did_change<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    client: ClientId,
    params: lsp_types::DidChangeTextDocumentParams,
) -> Vec<IsographEffect> {
    did_change(&mut state.db, client, params).map_or_else(
        |error| {
            warn!(%error, "didChange");
            no_effects()
        },
        |()| arm_diagnostics(&mut state.timers),
    )
}

pub(crate) fn on_did_close<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
    client: ClientId,
    params: lsp_types::DidCloseTextDocumentParams,
) -> Vec<IsographEffect> {
    did_close(&mut state.db, client, params).map_or_else(
        |error| {
            warn!(%error, "didClose");
            no_effects()
        },
        |()| arm_diagnostics(&mut state.timers),
    )
}

fn did_open<TProfile: CompilationProfile>(
    db: &mut IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::DidOpenTextDocumentParams,
) -> Result<(), UriPathError> {
    let path = relative_from_uri(db, params.text_document.uri.reference())?;
    let language = match params.text_document.language_id.as_str() {
        "markdown" => DocumentLanguage::Markdown,
        _ => DocumentLanguage::HostLanguage,
    };
    db.open_editor_buffer(client, path, language, params.text_document.text);
    ().wrap_ok()
}

fn did_change<TProfile: CompilationProfile>(
    db: &mut IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::DidChangeTextDocumentParams,
) -> Result<(), UriPathError> {
    let path = relative_from_uri(db, params.text_document.uri.reference())?;
    // Each change has the whole text.
    if let Some(change) = params.content_changes.into_iter().next_back() {
        db.set_editor_buffer(client, path, change.text);
    }
    ().wrap_ok()
}

fn did_close<TProfile: CompilationProfile>(
    db: &mut IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::DidCloseTextDocumentParams,
) -> Result<(), UriPathError> {
    let path = relative_from_uri(db, params.text_document.uri.reference())?;
    db.remove_editor_buffer(client, path);
    ().wrap_ok()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum PathUriError {
    #[error("CurrentWorkingDirectory is not interned")]
    MissingWorkingDirectory,
    #[error("the joined path is not absolute")]
    NotAbsolute,
    #[error("{0}")]
    InvalidUri(<lsp_types::Uri as std::str::FromStr>::Err),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("CurrentWorkingDirectory is not interned")]
pub(crate) struct MissingWorkingDirectory;

pub(crate) fn absolute_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
) -> Result<AbsolutePath, MissingWorkingDirectory> {
    db.get_singleton::<CurrentWorkingDirectory>()
        .ok_or(MissingWorkingDirectory)
        .map(|directory| directory.join(path))
}

pub(crate) fn uri_for_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: RelativePathToSourceFile,
) -> Result<lsp_types::Uri, PathUriError> {
    let absolute = absolute_path(db, path)
        .map_err(|MissingWorkingDirectory| PathUriError::MissingWorkingDirectory)?;
    file_uri(absolute.reference())
}

/// `file` is relative to the config directory.
fn uri_for_source<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    file: &str,
) -> Result<lsp_types::Uri, PathUriError> {
    let directory = db
        .get_singleton::<CurrentWorkingDirectory>()
        .ok_or(PathUriError::MissingWorkingDirectory)?;
    let absolute = AbsolutePath::try_from(directory.as_path().join(file))
        .map_err(|NotAbsoluteError(_)| PathUriError::NotAbsolute)?;
    file_uri(absolute.reference())
}

/// `None` when the config is not valid, or when the path of the file is not a
/// valid URI.
fn artifact_uri<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: ArtifactPath,
) -> Option<lsp_types::Uri> {
    let folder = artifact_folder(db).as_ref().ok()?;
    file_uri(folder.join(path).reference()).ok()
}

/// The characters that `url` does not encode in a path, although RFC 3986 does
/// not allow them there. `lsp_types::Uri` rejects them.
const NOT_ENCODED_BY_URL: &AsciiSet = &CONTROLS.add(b'[').add(b']').add(b'^').add(b'|');

pub(crate) fn file_uri(absolute: &AbsolutePath) -> Result<lsp_types::Uri, PathUriError> {
    let mut url =
        url::Url::from_file_path(absolute.as_path()).map_err(|()| PathUriError::NotAbsolute)?;
    let path = utf8_percent_encode(url.path(), NOT_ENCODED_BY_URL).to_string();
    url.set_path(path.as_str());
    url.as_str()
        .parse::<lsp_types::Uri>()
        .map_err(PathUriError::InvalidUri)
}

fn file_path(uri: &lsp_types::Uri) -> Result<AbsolutePath, UriPathError> {
    url::Url::parse(uri.as_str())?
        .to_file_path()
        .and_then(|path| AbsolutePath::try_from(path).map_err(drop))
        .map_err(|()| UriPathError::NotAFileUri)
}

pub(crate) fn relative_from_uri<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    uri: &lsp_types::Uri,
) -> Result<RelativePathToSourceFile, UriPathError> {
    let absolute = file_path(uri)?;
    let cwd = db
        .get_singleton::<CurrentWorkingDirectory>()
        .ok_or(UriPathError::MissingWorkingDirectory)?
        .dereference();
    relative_path_from_absolute_and_working_directory(cwd, absolute.reference())
        .map_err(UriPathError::Relative)
}

fn lsp_error(error: UriPathError) -> LSPRuntimeError {
    match error {
        UriPathError::InvalidUrl(_)
        | UriPathError::NotAFileUri
        | UriPathError::Relative(RelativePathError::NotDiffable) => LSPRuntimeError::ExpectedError,
        UriPathError::MissingWorkingDirectory
        | UriPathError::Relative(RelativePathError::NotUtf8) => {
            LSPRuntimeError::UnexpectedError(error.to_string())
        }
    }
}

pub(crate) fn formatting_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::DocumentFormattingParams,
) -> LSPRuntimeResult<<lsp_types::request::Formatting as lsp_types::request::Request>::Result> {
    let path = relative_from_uri(db, params.text_document.uri.reference()).map_err(lsp_error)?;
    format_iso_literals(db, client, path).wrap_ok()
}

pub(crate) fn will_save_wait_until_response<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    params: lsp_types::WillSaveTextDocumentParams,
) -> LSPRuntimeResult<<lsp_types::request::WillSaveWaitUntil as lsp_types::request::Request>::Result>
{
    let path = relative_from_uri(db, params.text_document.uri.reference()).map_err(lsp_error)?;
    format_iso_literals(db, client, path).wrap_ok()
}

fn format_iso_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<lsp_types::TextEdit>> {
    let contents = isograph_compiler::file_contents(db, client, path).as_deref()?;
    let file = Path::new(path.lookup());
    let kind = IsoSourceKind::of_path(file);
    let mut parse = crate::format::parse_for_formatting(
        |text| isograph_compiler::parsed_iso_literal(db, text.to_owned()),
        |_, _| {},
    );
    if kind == IsoSourceKind::Standalone {
        let formatted = crate::format::format_standalone(contents, parse);
        return formatted.map(|new_text| {
            let end = isograph_lsp::LineIndex::new(contents)
                .position(isograph_compiler::FileOffset(contents.len() as u32));
            lsp_types::TextEdit {
                range: lsp_types::Range::new(lsp_types::Position::default(), end),
                new_text,
            }
            .wrap_vec()
        });
    }
    let language = isograph_compiler::document_language(db, client, path).dereference();
    let ranges =
        isograph_lsp::formatting_iso_literals::<TProfile::HostLanguage>(language, file, contents)?;
    let mut formatted =
        crate::format::format_literals(contents, ranges, &mut parse).collect::<Vec<_>>();
    if language == DocumentLanguage::Markdown {
        formatted.extend(isograph_lsp::iso_blocks(contents).filter_map(|block| {
            let text = &contents[block.0.as_usize_range()];
            let new_text = crate::format::format_standalone(text, &mut parse)?;
            (block, new_text).wrap_some()
        }));
    }
    let line_index = isograph_lsp::LineIndex::new(contents);
    formatted
        .into_iter()
        .map(|(span, new_text)| lsp_types::TextEdit {
            range: line_index.range(span),
            new_text,
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
pub(crate) mod tests {
    use crate::discover::{absolute_path_for_test, config_path_for_test};
    use crate::test_profile::{PLUGINS, TestProfile, db_with, source_path};
    use common_lang_types::{AbsolutePath, RelativePathToSourceFile};
    use isograph_compiler::{ClientId, ConfigFile, ConfigText, IsographDb};
    use pico::Database;
    use prelude::Postfix;

    use super::{
        PathUriError, UriPathError, definition_lsp_location, definition_response, file_path,
        format_iso_literals, relative_from_uri, uri_for_path,
    };

    const PRETTY: &str = "export const fullName = iso(`\n  field Pet.fullName(bar: Int, baz: String) {\n    id\n  }\n`);\n";

    fn client() -> ClientId {
        ClientId(1)
    }

    fn path() -> RelativePathToSourceFile {
        source_path("src/Pet.ts")
    }

    fn source_with_blank_spaces(spaces: usize) -> String {
        format!(
            "export const fullName = iso(`\n  field Pet.fullName(bar: Int, baz: String) {{\n    id,\n{}\n  }}\n`);\n",
            " ".repeat(spaces)
        )
    }

    fn line_contents(source: &str) -> Vec<std::ops::Range<usize>> {
        let bytes = source.as_bytes();
        let mut lines = Vec::new();
        let mut line_start = 0;
        let mut index = 0;
        while index < bytes.len() {
            match bytes[index] {
                b'\r' if matches!(bytes.get(index + 1), Some(b'\n')) => {
                    lines.push(line_start..index);
                    index += 2;
                    line_start = index;
                }
                b'\r' | b'\n' => {
                    lines.push(line_start..index);
                    index += 1;
                    line_start = index;
                }
                _ => index += 1,
            }
        }
        lines.push(line_start..bytes.len());
        lines
    }

    /// Clamps a column past the end of its line to the end of the line.
    fn byte_offset(source: &str, position: lsp_types::Position) -> usize {
        let lines = line_contents(source);
        let Some(line) = lines.get(position.line as usize) else {
            return source.len();
        };
        let mut utf16 = 0u32;
        source[line.clone()]
            .char_indices()
            .find_map(|(index, ch)| {
                let here = utf16;
                utf16 += ch.len_utf16() as u32;
                (here >= position.character)
                    .to_option()
                    .map(|()| line.start + index)
            })
            .unwrap_or(line.end)
    }

    /// Resolves every range against the original `source`, as LSP specifies,
    /// and applies the edits from the last start to the first.
    pub(crate) fn apply_text_edits(source: &str, edits: &[lsp_types::TextEdit]) -> String {
        let mut resolved = edits
            .iter()
            .map(|edit| {
                (
                    byte_offset(source, edit.range.start),
                    byte_offset(source, edit.range.end),
                    edit.new_text.as_str(),
                )
            })
            .collect::<Vec<(usize, usize, &str)>>();
        resolved.sort_by_key(|(start, _, _)| std::cmp::Reverse(*start));
        resolved
            .into_iter()
            .fold(source.to_owned(), |mut out, (start, end, new_text)| {
                out.replace_range(start..end, new_text);
                out
            })
    }

    pub(crate) fn assert_edits_replace_disjoint_interiors(
        source: &str,
        edits: &[lsp_types::TextEdit],
    ) {
        let mut ranges = edits
            .iter()
            .map(|edit| {
                (
                    byte_offset(source, edit.range.start),
                    byte_offset(source, edit.range.end),
                )
            })
            .collect::<Vec<(usize, usize)>>();
        ranges.sort_unstable();
        ranges.windows(2).for_each(|pair| {
            assert!(pair[0].1 <= pair[1].0, "{pair:?} overlap in {source:?}");
        });
        for &(start, end) in &ranges {
            assert!(start <= end, "{start}..{end} is inverted");
            assert!(
                source[..start].ends_with("iso(`"),
                "{start}..{end} in {source:?}"
            );
            assert!(
                source[end..].starts_with('`'),
                "{start}..{end} in {source:?}"
            );
            assert!(
                !source[start..end].contains('`'),
                "{start}..{end} in {source:?}"
            );
        }
    }

    fn formatted_source(contents: String) -> String {
        let db = db_with(&[("src/Pet.ts", contents.as_str())]);
        let edits =
            format_iso_literals(&db, client(), path()).expect("the test stores text for the file");
        apply_text_edits(&contents, &edits)
    }

    #[test]
    fn formatting_a_blank_line_after_id_is_pretty_for_each_space_count() {
        (0usize..=4).for_each(|spaces| {
            assert_eq!(
                formatted_source(source_with_blank_spaces(spaces)),
                PRETTY,
                "spaces={spaces}"
            );
        });
    }

    #[test]
    fn a_formatted_file_has_no_edits() {
        let db = db_with(&[("src/Pet.ts", TWO_LITERALS_PRETTY)]);
        assert_eq!(
            format_iso_literals(&db, client(), path()),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn edits_for_a_client_with_that_buffer_open_are_pretty_when_applied_to_it() {
        let mut db = db_with(&[("src/Pet.ts", PRETTY)]);
        (0usize..=4).for_each(|spaces| {
            let buffer = source_with_blank_spaces(spaces);
            db.set_editor_buffer(client(), path(), buffer.clone());
            let edits = format_iso_literals(&db, client(), path())
                .expect("the test stores text for the file");
            assert_eq!(apply_text_edits(&buffer, &edits), PRETTY, "spaces={spaces}");
        });
    }

    pub(crate) const TWO_LITERALS: &str = "const a = iso(`field Root.x{id,name}`)(() => 1);\nconst b = 1;\nconst c = iso(`field Root.y{id}`);\nexport default c;\n";
    pub(crate) const TWO_LITERALS_PRETTY: &str = "const a = iso(`\n  field Root.x {\n    id\n    name\n  }\n`)(() => 1);\nconst b = 1;\nconst c = iso(`\n  field Root.y {\n    id\n  }\n`);\nexport default c;\n";
    pub(crate) const THREE_LITERALS: &str = "const a = iso(`field Root.x{id,name}`);\nconst b = 1;\nconst c = iso(`field Root.y{id}`);\nfoo(c);\nconst d = iso(`field Root.z{a,b,c}`);\nexport default d;\n";
    pub(crate) const THREE_LITERALS_PRETTY: &str = "const a = iso(`\n  field Root.x {\n    id\n    name\n  }\n`);\nconst b = 1;\nconst c = iso(`\n  field Root.y {\n    id\n  }\n`);\nfoo(c);\nconst d = iso(`\n  field Root.z {\n    a\n    b\n    c\n  }\n`);\nexport default d;\n";

    #[test]
    fn two_literals_are_two_edits_of_their_interiors() {
        let db = db_with(&[("src/Pet.ts", TWO_LITERALS)]);
        let edits =
            format_iso_literals(&db, client(), path()).expect("the test stores text for the file");
        assert_eq!(edits.len(), 2);
        assert_edits_replace_disjoint_interiors(TWO_LITERALS, &edits);
    }

    #[test]
    fn formatting_disk_applied_to_a_buffer_with_a_different_blank_width_is_pretty() {
        (0usize..=4).for_each(|disk_spaces| {
            let disk = source_with_blank_spaces(disk_spaces);
            let db = db_with(&[("src/Pet.ts", disk.as_str())]);
            let edits = format_iso_literals(&db, client(), path())
                .expect("the test stores text for the file");
            (0usize..=4).for_each(|buffer_spaces| {
                let applied = apply_text_edits(&source_with_blank_spaces(buffer_spaces), &edits);
                assert_eq!(
                    applied, PRETTY,
                    "disk_spaces={disk_spaces} buffer_spaces={buffer_spaces}\n{applied}"
                );
            });
        });
    }

    fn uri_of(db: &IsographDb<TestProfile>, path: &str) -> String {
        uri_for_path(db, source_path(path))
            .expect("the config directory is interned")
            .as_str()
            .to_owned()
    }

    fn relative_of(db: &IsographDb<TestProfile>, uri: &str) -> RelativePathToSourceFile {
        relative_from_uri(
            db,
            uri.parse::<lsp_types::Uri>()
                .expect("uri_for_path returns a URI")
                .reference(),
        )
        .expect("the URI is a file URI")
    }

    #[test]
    fn uri_for_path_joins_the_config_directory_and_round_trips() {
        let db = db_with(&[]);
        let uri = uri_of(db.reference(), "src/a.ts");
        assert_eq!(uri, "file:///tmp/proj/src/a.ts");
        assert_eq!(
            relative_of(db.reference(), uri.as_str()),
            source_path("src/a.ts")
        );
    }

    #[test]
    fn uri_for_path_percent_encodes_a_space_and_a_non_ascii_char_and_round_trips() {
        let db = db_with(&[]);
        let uri = uri_of(db.reference(), "src/a b/é.ts");
        assert_eq!(uri, "file:///tmp/proj/src/a%20b/%C3%A9.ts");
        assert_eq!(
            relative_of(db.reference(), uri.as_str()),
            source_path("src/a b/é.ts")
        );
    }

    #[test]
    fn a_path_with_any_printable_ascii_character_has_a_uri_and_round_trips() {
        let db = db_with(&[]);
        for character in ' '..='~' {
            let path = source_path(format!("src/a{character}b.ts").as_str());
            let uri = uri_for_path(db.reference(), path);
            assert_eq!(
                uri.map(|uri| relative_from_uri(db.reference(), uri.reference())),
                path.wrap_ok().wrap_ok(),
                "{character}"
            );
        }
    }

    #[test]
    fn uri_for_path_resolves_a_parent_relative_path_and_round_trips() {
        let db = db_with(&[]);
        let uri = uri_of(db.reference(), "../other/a.ts");
        assert_eq!(uri, "file:///tmp/other/a.ts");
        assert_eq!(
            relative_of(db.reference(), uri.as_str()),
            source_path("../other/a.ts")
        );
    }

    #[test]
    fn uri_for_path_drops_a_current_directory_component() {
        let db = db_with(&[]);
        assert_eq!(
            uri_of(db.reference(), "src/./a.ts"),
            "file:///tmp/proj/src/a.ts"
        );
    }

    #[test]
    fn uri_for_path_without_a_working_directory_is_missing_working_directory() {
        let db = IsographDb::<TestProfile>::default();
        assert_eq!(
            uri_for_path(db.reference(), source_path("src/a.ts")),
            PathUriError::MissingWorkingDirectory.wrap_err()
        );
    }

    fn file_path_of(uri: &str) -> Result<AbsolutePath, UriPathError> {
        file_path(
            uri.parse::<lsp_types::Uri>()
                .expect("the test passes a URI reference")
                .reference(),
        )
    }

    #[test]
    fn file_path_of_a_file_uri_is_its_path() {
        assert_eq!(
            file_path_of("file:///tmp/proj/src/a.ts"),
            absolute_path_for_test("/tmp/proj/src/a.ts").wrap_ok()
        );
    }

    #[test]
    fn file_path_of_a_relative_reference_is_invalid_url() {
        assert_eq!(
            file_path_of("src/a.ts"),
            UriPathError::InvalidUrl(url::ParseError::RelativeUrlWithoutBase).wrap_err()
        );
    }

    #[test]
    fn file_path_of_an_https_uri_is_not_a_file_uri() {
        assert_eq!(
            file_path_of("https://example.com/src/a.ts"),
            UriPathError::NotAFileUri.wrap_err()
        );
    }

    const PET: &str = "iso(`\n  field Pet.owner { id }\n`)\n";

    /// The definition of `owner` in `src/Pet.ts`, whose text on disk is `PET`.
    fn owner_definition() -> isograph_compiler::DefinitionLocation {
        let start = PET.find("owner").expect("the fixture names owner") as u32;
        isograph_compiler::DefinitionLocation {
            path: source_path("src/Pet.ts"),
            span: isograph_compiler::FileSpan(span::Span::new(start, start + "owner".len() as u32)),
        }
    }

    fn line_range(line: u32, start: u32, end: u32) -> lsp_types::Range {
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
    }

    #[test]
    fn a_definition_maps_to_the_defining_files_uri_and_range() {
        let mut db = db_with(&[]);
        db.insert_disk_file(source_path("src/Pet.ts"), PET.to_owned());
        assert_eq!(
            definition_lsp_location(db.reference(), client(), owner_definition()),
            lsp_types::Location {
                uri: "file:///tmp/proj/src/Pet.ts"
                    .parse::<lsp_types::Uri>()
                    .expect("the fixture URI parses"),
                range: line_range(1, 12, 17),
            }
            .wrap_ok()
        );
    }

    #[test]
    fn a_definition_range_comes_from_the_clients_buffer_of_the_defining_file() {
        let mut db = db_with(&[]);
        let path = source_path("src/Pet.ts");
        db.insert_disk_file(path, PET.to_owned());
        db.set_editor_buffer(client(), path, format!("\n{PET}"));
        let range_for = |client: ClientId| {
            definition_lsp_location(db.reference(), client, owner_definition())
                .map(|location| location.range)
        };
        assert_eq!(range_for(client()), line_range(2, 11, 16).wrap_ok());
        assert_eq!(range_for(ClientId(2)), line_range(1, 12, 17).wrap_ok());
    }

    #[test]
    fn a_field_of_a_plugin_leads_to_the_lines_in_the_file_of_the_plugin() {
        let mut db = IsographDb::<TestProfile>::new(PLUGINS);
        db.set(config_path_for_test(std::path::Path::new("/tmp/proj")).directory());
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":["src/**"],"plugins":{"test":{"file":"a.txt"}}}"#.to_owned(),
        )));
        db.insert_disk_file(source_path("a.txt"), "a\nbc".to_owned());
        db.insert_disk_file(
            source_path("src/x.iso"),
            "field Root.x { silly }".to_owned(),
        );
        let uri = |path: &str| {
            uri_for_path(db.reference(), source_path(path)).expect("the path has a URI")
        };
        let params = lsp_types::GotoDefinitionParams {
            text_document_position_params: lsp_types::TextDocumentPositionParams::new(
                lsp_types::TextDocumentIdentifier::new(uri("src/x.iso")),
                lsp_types::Position::new(0, 15),
            ),
            work_done_progress_params: Default::default(),
            partial_result_params: Default::default(),
        };
        let location = lsp_types::Location {
            uri: uri("a.txt"),
            range: lsp_types::Range::new(
                lsp_types::Position::new(0, 0),
                lsp_types::Position::new(1, 2),
            ),
        };
        assert_eq!(
            definition_response(db.reference(), client(), params),
            lsp_types::GotoDefinitionResponse::Array(location.wrap_vec())
                .wrap_some()
                .wrap_ok()
        );
    }

    #[test]
    fn a_definition_in_a_file_with_no_text_is_an_unexpected_error() {
        let db = db_with(&[]);
        assert!(matches!(
            definition_lsp_location(db.reference(), client(), owner_definition()),
            Err(isograph_lsp::lsp_runtime_error::LSPRuntimeError::UnexpectedError(_))
        ));
    }
}
