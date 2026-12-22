use std::collections::BTreeMap;
use std::path::Path;

use common_lang_types::RelativePathToSourceFile;
use intern::{Lookup, string_key::StringKey};
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, FileSpan, HostLanguage, IsoSourceKind,
    IsographDb, LiteralSpan, document_language, entity_definitions, extract_iso_literals,
    file_contents, source_file_paths, variable_name_error,
};
use isograph_parser::{
    DeclarationOrReference, IsographResolutionNode as Node, IsographSemanticToken as Token,
    ParsedIsoLiteral, identifier, resolve_offset,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
use crate::entity_or_selectable::{NavigationTarget, entity_or_selectable_of_node};
use crate::hover::resolved_position_at_lsp_position;
use crate::line_index::iso_literal_line_index;
use crate::lsp_runtime_error::{LSPRuntimeError, LSPRuntimeResult};
use crate::markdown::{LiteralId, document_iso_literal, parsed_iso_literal_by_id};
use crate::references::type_parameter_references;

pub fn prepare_rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<lsp_types::Range> {
    rename_target(db, client, path, position)?;
    match token_range_at_lsp_position(db, client, path, position)? {
        TokenUnderCursor::Token(range) => range.wrap_some(),
        TokenUnderCursor::BetweenTokens => None,
    }
}

pub fn rename<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
    new_name: &str,
) -> LSPRuntimeResult<BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Range>>> {
    let (literal, parameter) =
        rename_target(db, client, path, position).ok_or(LSPRuntimeError::ExpectedError)?;
    let name = identifier(new_name).ok_or_else(|| {
        LSPRuntimeError::RequestFailed(format!("`{new_name}` is not an Isograph identifier."))
    })?;
    let conflict = || {
        LSPRuntimeError::RequestFailed(format!(
            "Renaming to `{new_name}` would conflict with another name in this scope."
        ))
    };
    let parsed = parsed_iso_literal_by_id(db, literal).ok_or(LSPRuntimeError::ExpectedError)?;
    check_parameter(db, client, parsed, parameter, name).ok_or_else(conflict)?;
    let mut references =
        type_parameter_references(db, literal, parameter).ok_or(LSPRuntimeError::ExpectedError)?;
    let definition = references
        .declaration
        .ok_or(LSPRuntimeError::ExpectedError)?;
    let index = iso_literal_line_index(db, client, definition.path)
        .as_ref()
        .ok_or(LSPRuntimeError::ExpectedError)?;
    references
        .references
        .entry(definition.path)
        .or_default()
        .push(index.range(definition.span));
    references.references.wrap_ok()
}

#[memo]
fn editable_calls<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileSpan>> {
    if matches!(
        document_language(db, client, path),
        DocumentLanguage::Markdown
    ) {
        return Vec::new().wrap_some();
    }
    let file = Path::new(path.lookup());
    match IsoSourceKind::of_path(file) {
        IsoSourceKind::Standalone => extract_iso_literals(db, client, path)
            .as_ref()?
            .iter()
            .map(|literal| literal.span())
            .collect::<Vec<_>>()
            .wrap_some(),
        IsoSourceKind::Embedded => TProfile::HostLanguage::extract_iso_literals_for_formatting(
            file,
            file_contents(db, client, path).as_deref()?,
        )
        .ok(),
    }
}

fn editable<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    span: FileSpan,
) -> Option<()> {
    let calls = editable_calls(db, client, path).as_ref()?;
    let next = calls.partition_point(|call| call.0.end <= span.0.start);
    calls.get(next)?.0.contains(span.0).to_option()
}

fn rename_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<(LiteralId, LiteralSpan)> {
    if !source_file_paths(db, client).contains(path.reference()) {
        return None;
    }
    let (literal, node, _) = resolved_position_at_lsp_position(db, client, path, position)?;
    let document = document_iso_literal(db, literal).as_ref()?;
    editable(db, client, path, document.span())?;
    let NavigationTarget::Parameter(parameter) =
        entity_or_selectable_of_node(db, client, node.reference())?
    else {
        return None;
    };
    let parsed = parsed_iso_literal_by_id(db, literal)?;
    let declaration = resolve_offset(parsed, parameter.0)?;
    let (role, name) = match declaration {
        Node::TypeParameterNameWrapper(path) => (
            Token::TypeParameter,
            path.inner.0.unchecked_conversion::<StringKey>(),
        ),
        Node::VariableNameWrapper(path) => (
            Token::Variable(DeclarationOrReference::Declaration),
            path.inner.0.unchecked_conversion::<StringKey>(),
        ),
        _ => return None,
    };
    unique(names(parsed, role).filter(|candidate| candidate.dereference() == name))?;
    (literal, parameter).wrap_some()
}

fn unique<T>(mut items: impl Iterator<Item = T>) -> Option<T> {
    let first = items.next()?;
    items.next().is_none().to_option().map(|()| first)
}

fn names(parsed: &ParsedIsoLiteral, role: Token) -> impl Iterator<Item = StringKey> {
    parsed
        .tokens
        .iter()
        .filter(move |token| token.item == role)
        .filter_map(|token| match resolve_offset(parsed, token.location?)? {
            Node::TypeParameterNameWrapper(path) => {
                path.inner.0.unchecked_conversion::<StringKey>().wrap_some()
            }
            Node::VariableNameWrapper(path) => {
                path.inner.0.unchecked_conversion::<StringKey>().wrap_some()
            }
            Node::EntityNameWrapper(path) => {
                path.inner.0.unchecked_conversion::<StringKey>().wrap_some()
            }
            _ => None,
        })
}

fn check_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parsed: &ParsedIsoLiteral,
    parameter: LiteralSpan,
    name: StringKey,
) -> Option<()> {
    let used = |role| names(parsed, role).any(|candidate| candidate == name);
    match resolve_offset(parsed, parameter.0)? {
        Node::TypeParameterNameWrapper(_) => {
            (entity_definitions(db, client, name.to()).next().is_none()
                && !used(Token::TypeParameter)
                && !used(Token::Type(DeclarationOrReference::Reference)))
            .to_option()
        }
        Node::VariableNameWrapper(_) => (variable_name_error(name.to()).is_none()
            && !used(Token::Variable(DeclarationOrReference::Declaration))
            && !used(Token::Variable(DeclarationOrReference::Reference)))
        .to_option(),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
