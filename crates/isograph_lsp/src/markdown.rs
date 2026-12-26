use std::path::Path;

use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, FileSpan, HostLanguage, IsoLiteralStartIndex,
    IsoSourceKind, IsographDb, LiteralId, LiteralSpan, document_language, file_contents,
    iso_literal_starts_in_file, iso_literals_in_file, parsed_iso_literal,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use isograph_parser::{ParsedIsoLiteral, RecordedToken, standalone_comment_tokens};
use pico_macros::memo;
use prelude::Postfix;
use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag};
use span::Span;

/// An iso literal of an open document: an iso literal of a host file, the
/// whole content of an `iso` fenced code block, or an iso literal in the
/// content of a TypeScript or JavaScript fenced code block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentIsoLiteral {
    pub iso_literal_text: String,
    pub iso_literal_start_index: IsoLiteralStartIndex,
}

impl DocumentIsoLiteral {
    pub fn span(&self) -> FileSpan {
        LiteralSpan(Span::from_usize(0, self.iso_literal_text.len()))
            .in_file(self.iso_literal_start_index)
    }
}

#[memo]
pub fn document_iso_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<DocumentIsoLiteral>> {
    match document_language(db, client, path) {
        DocumentLanguage::Markdown => {
            markdown_iso_literals(file_contents(db, client, path).as_ref()?).collect::<Vec<_>>()
        }
        DocumentLanguage::HostLanguage => iso_literals_in_file(db, client, path)
            .as_ref()?
            .iter()
            .zip(iso_literal_starts_in_file(db, client, path).as_ref()?)
            .map(|(literal, start)| DocumentIsoLiteral {
                iso_literal_text: literal.iso_literal_text.clone(),
                iso_literal_start_index: start.dereference(),
            })
            .collect::<Vec<_>>(),
    }
    .wrap_some()
}

/// The comments of a `.iso` file outside of its declarations, with spans in the
/// file. Another document has none.
#[memo]
pub(crate) fn comment_tokens<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<RecordedToken>> {
    let kind = IsoSourceKind::of_path(Path::new(path.lookup()));
    match (document_language(db, client, path), kind) {
        (DocumentLanguage::HostLanguage, IsoSourceKind::Standalone) => {
            standalone_comment_tokens(file_contents(db, client, path).as_ref()?).collect::<Vec<_>>()
        }
        (DocumentLanguage::Markdown, _) | (_, IsoSourceKind::Embedded) => Vec::new(),
    }
    .wrap_some()
}

pub fn formatting_iso_literals<THost: HostLanguage>(
    language: DocumentLanguage,
    path: &Path,
    contents: &str,
) -> Option<Vec<(FileSpan, IsoSourceKind)>> {
    match language {
        DocumentLanguage::HostLanguage => {
            THost::extract_iso_literals_for_formatting(path, contents)
                .ok()?
                .into_iter()
                .map(|span| (span, IsoSourceKind::Embedded))
                .collect::<Vec<_>>()
                .wrap_some()
        }
        DocumentLanguage::Markdown => {
            let mut ranges = Vec::new();
            fenced_code_blocks(contents).for_each(|block| match block.language {
                FencedCodeBlockLanguage::Iso => ranges.push((
                    LiteralSpan(Span::from_usize(0, block.content.len())).in_file(block.start),
                    IsoSourceKind::Standalone,
                )),
                FencedCodeBlockLanguage::TypeScript(path) => {
                    let spans = TypeScriptHostLanguage::extract_iso_literals_for_formatting(
                        Path::new(path),
                        block.content,
                    )
                    .unwrap_or_default();
                    ranges.extend(spans.into_iter().map(|span| {
                        (
                            LiteralSpan(span.0).in_file(block.start),
                            IsoSourceKind::Embedded,
                        )
                    }));
                }
            });
            ranges.wrap_some()
        }
    }
}

#[memo]
pub(crate) fn document_iso_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
) -> Option<DocumentIsoLiteral> {
    let literals = document_iso_literals(db, literal_id.client, literal_id.path).as_ref()?;
    literals.get(literal_id.index).cloned()
}

pub(crate) fn parsed_iso_literal_by_id<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal_id: LiteralId,
) -> &ParsedIsoLiteral {
    let literal = document_iso_literal(db, literal_id)
        .as_ref()
        .expect("a `LiteralId` is the index of a literal in its document");
    parsed_iso_literal(db, literal.iso_literal_text.clone())
}

fn markdown_iso_literals(contents: &str) -> impl Iterator<Item = DocumentIsoLiteral> {
    fenced_code_blocks(contents).flat_map(iso_literals_in_block)
}

enum FencedCodeBlockLanguage {
    Iso,
    TypeScript(&'static str),
}

struct FencedCodeBlock<'a> {
    language: FencedCodeBlockLanguage,
    content: &'a str,
    start: IsoLiteralStartIndex,
}

/// Returns each `iso`, TypeScript and JavaScript fenced code block whose
/// opening fence starts a line, and that has at least one content line.
/// CommonMark removes nothing from the content lines of such a block except the
/// `\r` of each `\r\n`, so its content is one range of `contents`. A block in a
/// list item or a block quote, or with an indented fence, is left out.
fn fenced_code_blocks(contents: &str) -> impl Iterator<Item = FencedCodeBlock<'_>> {
    let mut events = Parser::new(contents).into_offset_iter();
    std::iter::from_fn(move || {
        let opening = events.by_ref().find_map(|(event, range)| match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) => contents
                .as_bytes()
                .get(..range.start)
                .filter(|before| matches!(before.last(), None | Some(b'\n' | b'\r')))
                .and_then(|_| fenced_code_block_language(info.as_ref()))
                .map(|language| (language, range.start))
                .wrap_some(),
            _ => None,
        })?;
        let end = events
            .by_ref()
            .map_while(|(event, range)| match event {
                Event::Text(_) => range.end.wrap_some(),
                _ => None,
            })
            .last();
        opening
            .zip(end)
            .and_then(|((language, fence), end)| {
                let start = fence + contents.get(fence..)?.find('\n')? + 1;
                FencedCodeBlock {
                    language,
                    content: contents.get(start..end)?,
                    start: IsoLiteralStartIndex(start),
                }
                .wrap_some()
            })
            .wrap_some()
    })
    .flatten()
}

/// Reads the first word of the info string.
fn fenced_code_block_language(info: &str) -> Option<FencedCodeBlockLanguage> {
    match info.split_whitespace().next()? {
        "iso" => FencedCodeBlockLanguage::Iso.wrap_some(),
        "ts" | "typescript" => FencedCodeBlockLanguage::TypeScript("block.ts").wrap_some(),
        "tsx" => FencedCodeBlockLanguage::TypeScript("block.tsx").wrap_some(),
        "js" | "jsx" | "javascript" => FencedCodeBlockLanguage::TypeScript("block.jsx").wrap_some(),
        _ => None,
    }
}

fn iso_literals_in_block(block: FencedCodeBlock<'_>) -> impl Iterator<Item = DocumentIsoLiteral> {
    let start = block.start;
    let (whole_content, typescript) = match block.language {
        FencedCodeBlockLanguage::Iso => (
            DocumentIsoLiteral {
                iso_literal_text: block.content.to_owned(),
                iso_literal_start_index: start,
            }
            .wrap_some(),
            Vec::new(),
        ),
        FencedCodeBlockLanguage::TypeScript(path) => (
            None,
            TypeScriptHostLanguage::extract_iso_literals_from_text(Path::new(path), block.content)
                .0,
        ),
    };
    whole_content
        .into_iter()
        .chain(
            typescript
                .into_iter()
                .map(move |extraction| DocumentIsoLiteral {
                    iso_literal_text: extraction.literal.iso_literal_text,
                    iso_literal_start_index: IsoLiteralStartIndex(
                        start.0 + extraction.iso_literal_start_index.0,
                    ),
                }),
        )
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use isograph_compiler::{ClientId, IsoLiteralStartIndex, IsographDb};
    use prelude::Postfix;

    use super::{DocumentIsoLiteral, LiteralId, document_iso_literal, markdown_iso_literals};
    use crate::test_profile::{TestProfile, source_path};

    fn literal_id(path: RelativePathToSourceFile, index: usize) -> LiteralId {
        LiteralId {
            client: ClientId(1),
            path,
            index,
        }
    }

    #[test]
    fn missing_disk_file_has_no_document_iso_literal() {
        let db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        assert!(document_iso_literal(&db, literal_id(path, 0)).is_none());
    }

    #[test]
    fn out_of_range_literal_id_is_none() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "iso(`fn() => HomeRoute`)".to_owned());
        assert!(document_iso_literal(&db, literal_id(path, 1)).is_none());
    }

    fn literals_of(contents: &str) -> Vec<DocumentIsoLiteral> {
        markdown_iso_literals(contents).collect::<Vec<_>>()
    }

    fn literal(text: &str, start: usize) -> DocumentIsoLiteral {
        DocumentIsoLiteral {
            iso_literal_text: text.to_owned(),
            iso_literal_start_index: IsoLiteralStartIndex(start),
        }
    }

    #[test]
    fn an_unclosed_fence_is_a_literal_to_the_end_of_the_document() {
        let contents = "# A\n\n```iso\nfield User.Avatar {\n  name\n";
        assert_eq!(
            literals_of(contents),
            literal("field User.Avatar {\n  name\n", "# A\n\n```iso\n".len()).wrap_vec()
        );
    }

    #[test]
    fn a_tilde_fence_whose_info_string_starts_with_iso_is_a_literal() {
        let contents = "~~~iso title\nentity User\n~~~\n";
        assert_eq!(
            literals_of(contents),
            literal("entity User\n", "~~~iso title\n".len()).wrap_vec()
        );
    }

    #[test]
    fn a_crlf_block_is_one_literal_that_keeps_its_carriage_returns() {
        let contents = "```iso\r\nfield User.Avatar {\r\n  name\r\n}\r\n```\r\n";
        assert_eq!(
            literals_of(contents),
            literal("field User.Avatar {\r\n  name\r\n}\r\n", "```iso\r\n".len()).wrap_vec()
        );
    }

    #[test]
    fn a_crlf_block_starts_at_its_empty_first_line() {
        assert_eq!(
            literals_of("```iso\r\n\r\nentity User\r\n```\r\n"),
            literal("\r\nentity User\r\n", "```iso\r\n".len()).wrap_vec()
        );
    }

    #[test]
    fn a_block_without_content_lines_is_no_literal() {
        assert_eq!(literals_of("```iso\n```\n"), Vec::new());
    }

    #[test]
    fn a_block_in_a_list_item_or_a_block_quote_or_with_an_indented_fence_is_no_literal() {
        assert_eq!(
            literals_of(
                "- item\n\n  ```iso\n  entity A\n  ```\n\n> ```iso\n> entity B\n> ```\n\n ```iso\n entity C\n ```\n"
            ),
            Vec::new()
        );
    }

    #[test]
    fn a_fence_inside_another_block_is_content_of_that_block() {
        let contents = "````md\n```iso\nentity A\n```\n````\n";
        assert_eq!(literals_of(contents), Vec::new());
    }
}
