use std::path::Path;

use common_lang_types::{Diagnostic, RelativePathToSourceFile};
use intern::Lookup;
use isograph_parser::{
    Comment, DeclarationKeyword, IsoLiteralItem, ParsedIsoLiteral, StandaloneItem,
    UNCLOSED_COMMENT, parse_iso_literal, standalone_items,
};
use pico_macros::memo;
use prelude::Postfix;
use span::WithSpan;

use crate::directive_set::readonly_directive_of;
use crate::host_language::{
    CompilationProfile, ExtractedIsoLiterals, HostLanguage, IsoLiteral, IsoLiteralExtraction,
    IsoSourceKind,
};
use crate::{
    ClientId, DocumentLanguage, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralContextOf,
    LiteralId, LiteralSpan, document_language, file_contents,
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
) -> Option<ExtractedIsoLiterals<TProfile::HostLanguage>> {
    let contents = file_contents(db, client, path).as_ref()?;
    let path = Path::new(path.lookup());
    match IsoSourceKind::of_path(path) {
        IsoSourceKind::Embedded => {
            TProfile::HostLanguage::extract_iso_literals_from_text(path, contents)
        }
        IsoSourceKind::Standalone => {
            let mut literals = Vec::new();
            let mut errors = Vec::new();
            standalone_items(contents).for_each(|item| match item {
                StandaloneItem::Declaration(range) => literals.push(IsoLiteralExtraction {
                    iso_literal_start_index: IsoLiteralStartIndex(range.start),
                    literal: IsoLiteral {
                        iso_literal_text: contents[range].to_owned(),
                        context: None,
                    },
                }),
                StandaloneItem::Comment(comment) => {
                    errors.extend(standalone_comment_error(comment));
                }
            });
            (literals, errors)
        }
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
            .0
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

/// The error of a comment outside of the declarations of a `.iso` file.
fn standalone_comment_error(comment: WithSpan<Comment>) -> Option<Diagnostic<FileSpan>> {
    match comment.item {
        Comment::Closed => None,
        Comment::Unclosed => {
            Diagnostic::new(UNCLOSED_COMMENT, FileSpan(comment.location)).wrap_some()
        }
    }
}

pub fn standalone_declaration_error(parsed: &ParsedIsoLiteral) -> Option<Diagnostic<LiteralSpan>> {
    let keyword = parsed.keyword.as_ref()?;
    let message = match keyword.item {
        DeclarationKeyword::Struct | DeclarationKeyword::Enum => return None,
        DeclarationKeyword::Entity => {
            // The compiler knows the host type of a built-in entity.
            if let Ok(slot) = parsed.item.as_ref()
                && let IsoLiteralItem::Entity(declaration) = slot.item.item.item.reference()
                && readonly_directive_of(declaration).is_some()
            {
                return None;
            }
            "An opaque entity needs a host type. Declare it in an embedded iso call."
        }
        DeclarationKeyword::Field => {
            "A field needs a resolver. Declare it in an embedded iso call."
        }
        DeclarationKeyword::Fn => {
            "A function needs a host expression to expose its plan. Declare it in an embedded iso call."
        }
    };
    Diagnostic::new(message, LiteralSpan(keyword.location)).wrap_some()
}

impl<TLiteralContext> IsoLiteral<TLiteralContext> {
    pub(crate) fn declaration<'a>(
        &self,
        parsed: &'a ParsedIsoLiteral,
    ) -> Result<Option<&'a IsoLiteralItem>, Diagnostic<LiteralSpan>> {
        if self.context.is_none()
            && let Some(error) = standalone_declaration_error(parsed)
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
        .0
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
        .0
        .iter()
        .map(|extraction| extraction.iso_literal_start_index)
        .collect::<Vec<_>>()
        .wrap_some()
}

/// The errors of the text around the literals, such as a syntax error.
#[memo]
pub(crate) fn errors_around_iso_literals_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<Diagnostic<FileSpan>>> {
    let (_, errors) = extract_iso_literals(db, client, path).as_ref()?;
    errors.clone().wrap_some()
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
) -> Option<Vec<Diagnostic<FileSpan>>> {
    let (extractions, _) = extract_iso_literals(db, client, path).as_ref()?;
    extractions
        .iter()
        .flat_map(|extraction| {
            let start = extraction.iso_literal_start_index;
            parsed_iso_literal(db, extraction.literal.iso_literal_text.clone())
                .errors
                .iter()
                .map(move |error| error.clone().map_location(|span| span.in_file(start)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[memo]
pub fn iso_literal_host_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<Diagnostic<FileSpan>>> {
    let (extractions, _) = extract_iso_literals(db, client, path).as_ref()?;
    extractions
        .iter()
        .flat_map(|extraction| {
            let start = extraction.iso_literal_start_index;
            let literal = extraction.literal.reference();
            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
            TProfile::HostLanguage::literal_errors(literal, parsed)
                .into_iter()
                .map(move |error| error.map_location(|span| span.in_file(start)))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::RelativePathToSourceFile;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::iso_literals_in_file;
    use crate::test_profile::{CLIENT, TestProfile, db_with, source_path};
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
        let errors = compiler_errors_in_file(db, CLIENT, source_path("src/a.ts"))
            .as_ref()
            .expect("the test writes the file")
            .as_deref()
            .expect("the file has a text");
        let [error] = errors else {
            panic!("the parent of the field is the only error");
        };
        &text[error.location.0.as_usize_range()]
    }

    #[test]
    fn a_blank_line_moves_the_errors_and_does_not_run_a_reader_of_the_literals() {
        let path = source_path("src/a.ts");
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
        let path = source_path("src/a.ts");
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
