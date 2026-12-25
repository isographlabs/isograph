use std::collections::BTreeMap;
use std::path::Path;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, RelativePathError, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, Definition, DefinitionLocation, DocumentLanguage,
    FileSpan, IsoSourceKind, IsographDb, artifact_folder, built_ins_file,
};
use isograph_lsp::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use pico::Database;
use prelude::Postfix;
use tracing::warn;

use crate::diagnostics::arm_diagnostics;
use crate::effect::{IsographEffect, no_effects};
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
    let locations = isograph_lsp::definition_at_lsp_position(db, client, path, position.position)
        .into_iter()
        .filter_map(|definition| match definition {
            Definition::Source(location) => {
                definition_lsp_location(db, client, location).wrap_some()
            }
            Definition::BuiltIn(span) => built_in_lsp_location(db, span).map(Ok),
        })
        .collect::<LSPRuntimeResult<Vec<_>>>()?;
    let response = if locations.is_empty() {
        None
    } else {
        lsp_types::GotoDefinitionResponse::Array(locations).wrap_some()
    };
    response.wrap_ok()
}

/// `None` when the config is not valid, because there is no artifact folder.
fn built_in_lsp_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    span: FileSpan,
) -> Option<lsp_types::Location> {
    let (path, text) = built_ins_file().ok()?;
    lsp_types::Location {
        uri: artifact_uri(db, path)?,
        range: isograph_lsp::LineIndex::new(text.as_str()).range(span),
    }
    .wrap_some()
}

pub(crate) fn definition_lsp_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: DefinitionLocation,
) -> LSPRuntimeResult<lsp_types::Location> {
    let uri = uri_for_path(db, definition.path)
        .map_err(|error| LSPRuntimeError::UnexpectedError(error.to_string()))?;
    let line_index = isograph_lsp::iso_literal_line_index(db, client, definition.path)
        .as_ref()
        .ok_or_else(|| {
            LSPRuntimeError::UnexpectedError(format!(
                "the defining file `{}` has no text",
                definition.path
            ))
        })?;
    lsp_types::Location {
        uri,
        range: line_index.range(definition.span),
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
        .wrap_ok()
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
) -> LSPRuntimeResult<<lsp_types::request::Completion as lsp_types::request::Request>::Result> {
    let position = params.text_document_position;
    let path = relative_from_uri(db, position.text_document.uri.reference()).map_err(lsp_error)?;
    isograph_lsp::completion_at_lsp_position(db, client, path, position.position)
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

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub(crate) enum DidChangeError {
    #[error("didChange carried {0} content changes; full document sync sends exactly one")]
    NotOneChange(usize),
    #[error("didChange carried a ranged change; full document sync sends the whole text")]
    RangedChange,
    #[error("{0}")]
    Uri(#[from] UriPathError),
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
) -> Result<(), DidChangeError> {
    let [change] =
        <[lsp_types::TextDocumentContentChangeEvent; 1]>::try_from(params.content_changes)
            .map_err(|changes| DidChangeError::NotOneChange(changes.len()))?;
    if change.range.is_some() {
        return DidChangeError::RangedChange.wrap_err();
    }
    let path = relative_from_uri(db, params.text_document.uri.reference())?;
    db.set_editor_buffer(client, path, change.text);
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

/// `None` when the config is not valid, or when the path of the file is not a
/// valid URI.
fn artifact_uri<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    path: ArtifactPath,
) -> Option<lsp_types::Uri> {
    let folder = artifact_folder(db).as_ref().ok()?;
    file_uri(folder.join(path).reference()).ok()
}

pub(crate) fn file_uri(absolute: &AbsolutePath) -> Result<lsp_types::Uri, PathUriError> {
    let url =
        url::Url::from_file_path(absolute.as_path()).map_err(|()| PathUriError::NotAbsolute)?;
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
    let parse = crate::format::parse_for_formatting(
        kind,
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
    let ranges = isograph_lsp::formatting_iso_literals::<TProfile::HostLanguage>(
        isograph_compiler::document_language(db, client, path).dereference(),
        file,
        contents,
    )?;
    let line_index = isograph_lsp::LineIndex::new(contents);
    crate::format::format_literals(contents, ranges, parse)
        .map(|(span, new_text)| lsp_types::TextEdit {
            range: line_index.range(span),
            new_text,
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::path::Path;

    use crate::discover::absolute_path_for_test;
    use crate::test_profile::{TestProfile, source_path};
    use common_lang_types::{AbsolutePath, RelativePathToSourceFile};
    use isograph_compiler::{ClientId, ConfigFile, ConfigText, FileSpan, IsographDb};
    use prelude::Postfix;

    use super::{
        PathUriError, UriPathError, built_in_lsp_location, definition_lsp_location, file_path,
        format_iso_literals, relative_from_uri, uri_for_path,
    };
    use pico::Database;

    const PRETTY: &str = "export const fullName = iso(`\n  field Pet.fullName(bar: Int, baz: String) {\n    id\n  }\n`);\n";

    fn db_with(contents: String) -> IsographDb<TestProfile> {
        let mut db = config_db();
        db.insert_disk_file(source_path("src/Pet.ts"), contents);
        db
    }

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
        let db = db_with(contents.clone());
        let edits =
            format_iso_literals(&db, client(), path()).expect("the test stores text for the file");
        apply_text_edits(&contents, &edits)
    }

    #[test]
    fn formatting_a_pretty_literal_is_idempotent() {
        assert_eq!(formatted_source(PRETTY.to_owned()), PRETTY);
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
        let db = db_with(TWO_LITERALS_PRETTY.to_owned());
        assert_eq!(
            format_iso_literals(&db, client(), path()),
            Vec::new().wrap_some()
        );
    }

    #[test]
    fn edits_for_a_client_with_that_buffer_open_are_pretty_when_applied_to_it() {
        let mut db = db_with(PRETTY.to_owned());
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

    /// Formats `buffer` as client 1's editor buffer, checks the edits, and
    /// returns the edited text.
    fn formatted_buffer(db: &mut IsographDb<TestProfile>, buffer: &str) -> String {
        db.set_editor_buffer(client(), path(), buffer.to_owned());
        let edits =
            format_iso_literals(db, client(), path()).expect("the test stores text for the file");
        assert_edits_replace_disjoint_interiors(buffer, &edits);
        apply_text_edits(buffer, &edits)
    }

    /// Asserts that `buffer` formats to `expected` and that `expected` formats
    /// to itself.
    fn assert_formats_to(buffer: &str, expected: &str) {
        let mut db = db_with(String::new());
        assert_eq!(formatted_buffer(&mut db, buffer), expected);
        assert_eq!(formatted_buffer(&mut db, expected), expected);
    }

    #[test]
    fn two_literals_where_the_first_grows_are_two_edits_that_format_both() {
        let mut db = db_with(String::new());
        db.set_editor_buffer(client(), path(), TWO_LITERALS.to_owned());
        let edits =
            format_iso_literals(&db, client(), path()).expect("the test stores text for the file");
        assert_eq!(edits.len(), 2);
        assert_formats_to(TWO_LITERALS, TWO_LITERALS_PRETTY);
    }

    #[test]
    fn three_literals_format_all_three() {
        assert_formats_to(THREE_LITERALS, THREE_LITERALS_PRETTY);
    }

    #[test]
    fn two_literals_with_the_second_already_pretty_format_to_both_pretty() {
        assert_formats_to(
            "const a = iso(`field Root.x{id,name}`)(() => 1);\nconst b = 1;\nconst c = iso(`\n  field Root.y {\n    id\n  }\n`);\nexport default c;\n",
            TWO_LITERALS_PRETTY,
        );
    }

    #[test]
    fn a_first_literal_that_shrinks_formats_the_second() {
        assert_formats_to(
            "const a = iso(`\n\n  field Root.x {\n\n    id,\n\n\n    name,\n\n  }\n\n`)(() => 1);\nconst b = 1;\nconst c = iso(`field Root.y{id}`);\nexport default c;\n",
            "const a = iso(`\n  field Root.x {\n    id\n\n    name\n  }\n`)(() => 1);\nconst b = 1;\nconst c = iso(`\n  field Root.y {\n    id\n  }\n`);\nexport default c;\n",
        );
    }

    #[test]
    fn a_literal_with_parse_errors_between_two_good_ones_is_left_unchanged() {
        assert_formats_to(
            "const a = iso(`field Root.x{id,name}`);\nconst b = iso(`not a declaration`);\nconst c = iso(`field Root.y{id}`);\n",
            "const a = iso(`\n  field Root.x {\n    id\n    name\n  }\n`);\nconst b = iso(`not a declaration`);\nconst c = iso(`\n  field Root.y {\n    id\n  }\n`);\n",
        );
    }

    #[test]
    fn multi_byte_text_before_a_literal_on_its_line_offsets_it_in_utf16() {
        assert_formats_to(
            "const a = iso(`field Pet.x @description(\"Café ü 日本\") {id,name}`); const s = \"日本😀\"; const c = iso(`field Root.y{id}`);\n",
            "const a = iso(`\n  field Pet.x @description(\"Café ü 日本\") {\n    id\n    name\n  }\n`); const s = \"日本😀\"; const c = iso(`\n  field Root.y {\n    id\n  }\n`);\n",
        );
    }

    #[test]
    fn crlf_line_endings_are_preserved_inside_and_outside_the_literals() {
        assert_formats_to(
            "const a = iso(`field Root.x{id,name}`);\r\nconst b = 1;\r\nconst c = iso(`\r\n  field Root.y {\r\n\r\n    id,\r\n  }\r\n`);\r\nexport default c;\r\n",
            "const a = iso(`\r\n  field Root.x {\r\n    id\r\n    name\r\n  }\r\n`);\r\nconst b = 1;\r\nconst c = iso(`\r\n  field Root.y {\r\n    id\r\n  }\r\n`);\r\nexport default c;\r\n",
        );
        assert_formats_to(
            "const a = iso(`field Root.x { user { id\r\n\r\nname }\r\ncount }`);\r\n",
            "const a = iso(`\r\n  field Root.x {\r\n    user {\r\n      id\r\n\r\n      name\r\n    }\r\n    count\r\n  }\r\n`);\r\n",
        );
    }

    #[test]
    fn formatting_disk_applied_to_a_buffer_with_a_different_blank_width_is_pretty() {
        (0usize..=4).for_each(|disk_spaces| {
            let disk = source_with_blank_spaces(disk_spaces);
            let db = db_with(disk);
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

    fn config_db() -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(crate::discover::config_path_for_test(Path::new("/tmp/proj")).directory());
        db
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
        let db = config_db();
        let uri = uri_of(db.reference(), "src/a.ts");
        assert_eq!(uri, "file:///tmp/proj/src/a.ts");
        assert_eq!(
            relative_of(db.reference(), uri.as_str()),
            source_path("src/a.ts")
        );
    }

    #[test]
    fn uri_for_path_percent_encodes_a_space_and_a_non_ascii_char_and_round_trips() {
        let db = config_db();
        let uri = uri_of(db.reference(), "src/a b/é.ts");
        assert_eq!(uri, "file:///tmp/proj/src/a%20b/%C3%A9.ts");
        assert_eq!(
            relative_of(db.reference(), uri.as_str()),
            source_path("src/a b/é.ts")
        );
    }

    #[test]
    fn uri_for_path_resolves_a_parent_relative_path_and_round_trips() {
        let db = config_db();
        let uri = uri_of(db.reference(), "../other/a.ts");
        assert_eq!(uri, "file:///tmp/other/a.ts");
        assert_eq!(
            relative_of(db.reference(), uri.as_str()),
            source_path("../other/a.ts")
        );
    }

    #[test]
    fn uri_for_path_drops_a_current_directory_component() {
        let db = config_db();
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
        let mut db = config_db();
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
        let mut db = config_db();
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
    fn a_built_in_definition_has_a_location_only_when_the_config_is_valid() {
        let mut db = config_db();
        let mut has_location = |config: &str| {
            db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
            built_in_lsp_location(db.reference(), FileSpan(span::Span::new(0, 1))).is_some()
        };
        assert!(has_location(r#"{"source_files":[]}"#));
        assert!(!has_location("{}"));
    }

    #[test]
    fn a_definition_in_a_file_with_no_text_is_an_unexpected_error() {
        let db = config_db();
        assert!(matches!(
            definition_lsp_location(db.reference(), client(), owner_definition()),
            Err(isograph_lsp::lsp_runtime_error::LSPRuntimeError::UnexpectedError(_))
        ));
    }
}
