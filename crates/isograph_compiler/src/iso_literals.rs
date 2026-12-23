use std::path::Path;

use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use isograph_parser::{
    DeclarationKeyword, IsoLiteralItem, ParseError, ParsedIsoLiteral, declaration_keyword,
    parse_iso_literal, standalone_declarations,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::host_language::{CompilationProfile, HostLanguage, IsoLiteralExtraction, IsoSourceKind};
use crate::{
    ClientId, DocumentLanguage, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralSpan,
    WithFileSpan, document_language, file_contents,
};

#[memo]
pub fn parsed_iso_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    iso_literal_text: String,
) -> ParsedIsoLiteral {
    parse_iso_literal(iso_literal_text.as_str())
}

#[memo]
pub fn extract_iso_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<IsoLiteralExtraction<TProfile::HostLanguage>>> {
    let contents = file_contents(db, client, path).as_ref()?;
    let path = Path::new(path.lookup());
    match IsoSourceKind::of_path(path) {
        IsoSourceKind::Embedded => {
            TProfile::HostLanguage::extract_iso_literals_from_text(path, contents)
        }
        IsoSourceKind::Standalone => standalone_declarations(contents)
            .map(|range| IsoLiteralExtraction {
                iso_literal_start_index: IsoLiteralStartIndex(range.start),
                iso_literal_text: contents[range].to_owned(),
                context: None,
            })
            .collect(),
    }
    .wrap_some()
}

#[memo]
pub fn editable_calls<TProfile: CompilationProfile>(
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
            .map(IsoLiteralExtraction::span)
            .collect::<Vec<_>>()
            .wrap_some(),
        IsoSourceKind::Embedded => TProfile::HostLanguage::extract_iso_literals_for_formatting(
            file,
            file_contents(db, client, path).as_deref()?,
        )
        .ok(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum StandaloneDeclarationError {
    #[error("An opaque entity needs a host type. Declare it in an embedded iso call.")]
    Entity,
    #[error("A field needs a resolver. Declare it in an embedded iso call.")]
    Field,
    #[error(
        "A loadable needs a host expression to expose its plan. Declare it in an embedded iso call."
    )]
    Loadable,
}

pub fn standalone_declaration_error(text: &str) -> Option<WithSpan<StandaloneDeclarationError>> {
    let keyword = declaration_keyword(text)?;
    let error = match keyword.item {
        DeclarationKeyword::Struct | DeclarationKeyword::Enum => return None,
        DeclarationKeyword::Entity => StandaloneDeclarationError::Entity,
        DeclarationKeyword::Field => StandaloneDeclarationError::Field,
        DeclarationKeyword::Loadable => StandaloneDeclarationError::Loadable,
    };
    error.with_span(keyword.location).wrap_some()
}

impl<THost: HostLanguage> IsoLiteralExtraction<THost> {
    pub(crate) fn declaration<'a>(
        &self,
        parsed: &'a ParsedIsoLiteral,
    ) -> Result<Option<&'a IsoLiteralItem>, WithSpan<StandaloneDeclarationError>> {
        if self.context.is_none()
            && let Some(error) = standalone_declaration_error(self.iso_literal_text.as_str())
        {
            return error.wrap_err();
        }
        parsed
            .item
            .as_ref()
            .ok()
            .map(|slot| slot.item.item.item.reference())
            .wrap_ok()
    }
}

#[memo]
pub fn parsed_iso_literals_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<
    Vec<(
        IsoLiteralExtraction<TProfile::HostLanguage>,
        ParsedIsoLiteral,
    )>,
> {
    let extractions = extract_iso_literals(db, client, path).as_ref()?;
    extractions
        .iter()
        .map(|extraction| {
            (
                extraction.clone(),
                parsed_iso_literal(db, extraction.iso_literal_text.clone()).clone(),
            )
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

pub(crate) fn iso_literal_start<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<IsoLiteralStartIndex> {
    parsed_iso_literals_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)
        .map(|(extraction, _)| extraction.iso_literal_start_index)
}

/// A literal of a file. The index counts the literals of the file from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LiteralId {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
    pub index: usize,
}

#[memo]
pub fn iso_literal_parse_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ParseError>>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .flat_map(|(extraction, parsed)| {
            let start = extraction.iso_literal_start_index;
            parsed.errors.iter().map(move |error| {
                error
                    .clone()
                    .map_location(|location| LiteralSpan(location).in_file(start))
            })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[memo]
pub fn iso_literal_host_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<<TProfile::HostLanguage as HostLanguage>::Error>>> {
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .flat_map(|(extraction, parsed)| TProfile::HostLanguage::literal_errors(extraction, parsed))
        .collect::<Vec<_>>()
        .wrap_some()
}
