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

use crate::host_language::{
    CompilationProfile, HostLanguage, IsoLiteral, IsoLiteralExtraction, IsoSourceKind,
};
use crate::{
    ClientId, DocumentLanguage, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralContextOf,
    LiteralSpan, WithFileSpan, document_language, file_contents,
};

#[memo]
pub fn parsed_iso_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    iso_literal_text: String,
) -> ParsedIsoLiteral {
    parse_iso_literal(iso_literal_text.as_str())
}

#[memo]
fn extract_iso_literals<TProfile: CompilationProfile>(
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
                literal: IsoLiteral {
                    iso_literal_text: contents[range].to_owned(),
                    context: None,
                },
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
        "A function needs a host expression to expose its plan. Declare it in an embedded iso call."
    )]
    Loadable,
}

pub fn standalone_declaration_error(text: &str) -> Option<WithSpan<StandaloneDeclarationError>> {
    let keyword = declaration_keyword(text)?;
    let error = match keyword.item {
        DeclarationKeyword::Struct | DeclarationKeyword::Enum => return None,
        DeclarationKeyword::Entity => StandaloneDeclarationError::Entity,
        DeclarationKeyword::Field => StandaloneDeclarationError::Field,
        DeclarationKeyword::Loadable | DeclarationKeyword::Fn => {
            StandaloneDeclarationError::Loadable
        }
    };
    error.with_span(keyword.location).wrap_some()
}

impl<TLiteralContext> IsoLiteral<TLiteralContext> {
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

/// The literals of a file, in the order of the file.
#[memo]
pub fn iso_literals_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<IsoLiteral<LiteralContextOf<TProfile>>>> {
    extract_iso_literals(db, client, path)
        .as_ref()?
        .iter()
        .map(|extraction| extraction.literal.clone())
        .collect::<Vec<_>>()
        .wrap_some()
}

/// The start of each literal of `iso_literals_in_file`, in the same order.
#[memo]
pub fn iso_literal_starts_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<IsoLiteralStartIndex>> {
    extract_iso_literals(db, client, path)
        .as_ref()?
        .iter()
        .map(|extraction| extraction.iso_literal_start_index)
        .collect::<Vec<_>>()
        .wrap_some()
}

/// A literal of a file. The index counts the literals of the file from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LiteralId {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
    pub index: usize,
}

#[memo]
pub(crate) fn iso_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<IsoLiteral<LiteralContextOf<TProfile>>> {
    iso_literals_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)
        .cloned()
}

pub(crate) fn iso_literal_start<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<IsoLiteralStartIndex> {
    iso_literal_starts_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)
        .copied()
}

#[memo]
pub fn iso_literal_parse_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ParseError>>> {
    let literals = iso_literals_in_file(db, client, path).as_ref()?;
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .zip(starts)
        .flat_map(|(literal, start)| {
            parsed_iso_literal(db, literal.iso_literal_text.clone())
                .errors
                .iter()
                .map(move |error| {
                    error
                        .clone()
                        .map_location(|location| LiteralSpan(location).in_file(start.dereference()))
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
    let literals = iso_literals_in_file(db, client, path).as_ref()?;
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .zip(starts)
        .flat_map(|(literal, start)| {
            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
            TProfile::HostLanguage::literal_errors(literal, parsed)
                .into_iter()
                .map(|error| error.map_location(|span| span.in_file(start.dereference())))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::iso_literals_in_file;
    use crate::test_profile::{CLIENT, TestProfile, db_with};
    use crate::{ClientId, CompilationProfile, IsographDb, compiler_errors_in_file};

    static LITERAL_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn literal_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> usize {
        LITERAL_READS.fetch_add(1, Ordering::SeqCst);
        iso_literals_in_file(db, client, path)
            .as_ref()
            .map_or(0, Vec::len)
    }

    fn text_at_the_error(db: &IsographDb<TestProfile>, text: &'static str) -> &'static str {
        let errors = compiler_errors_in_file(db, CLIENT, "src/a.ts".intern().to())
            .as_deref()
            .expect("the test writes the file");
        let [error] = errors else {
            panic!("the parent of the field is the only error");
        };
        &text[error.location.0.as_usize_range()]
    }

    #[test]
    fn a_blank_line_moves_the_errors_and_does_not_run_a_reader_of_the_literals() {
        let path = "src/a.ts".intern().to();
        let [before, after] = ["iso(`field Missing.a`)", "\niso(`field Missing.a`)"];
        let mut db = db_with(&[("src/a.ts", before)]);
        literal_count(db.reference(), CLIENT, path);
        assert_eq!(text_at_the_error(db.reference(), before), "Missing");
        db.insert_disk_file(path, after.to_owned());
        literal_count(db.reference(), CLIENT, path);
        assert_eq!(LITERAL_READS.load(Ordering::SeqCst), 1);
        assert_eq!(text_at_the_error(db.reference(), after), "Missing");
    }

    #[test]
    fn after_a_literal_is_inserted_above_the_errors_equal_those_of_a_new_database() {
        let path = "src/a.ts".intern().to();
        let duplicates = "iso(`field Root.a`) iso(`field Root.a { missing }`)";
        let mut db = db_with(&[("src/a.ts", duplicates)]);
        compiler_errors_in_file(db.reference(), CLIENT, path);
        let text = format!("iso(`field Root.b`) {duplicates}");
        db.insert_disk_file(path, text.clone());
        assert_eq!(
            compiler_errors_in_file(db.reference(), CLIENT, path),
            compiler_errors_in_file(
                db_with(&[("src/a.ts", text.as_str())]).reference(),
                CLIENT,
                path
            )
        );
    }
}
