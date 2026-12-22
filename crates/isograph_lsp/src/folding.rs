use std::cmp::Reverse;

use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, IsographDb, LiteralSpan, parsed_iso_literal,
};
use isograph_parser::delimited_spans;
use lsp_types::{FoldingRange, FoldingRangeClientCapabilities, Range};
use prelude::Postfix;

use crate::{document_iso_literals, iso_literal_line_index};

pub fn folding_ranges<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    capabilities: Option<&FoldingRangeClientCapabilities>,
) -> Option<Vec<FoldingRange>> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    let mut ranges = literals
        .iter()
        .flat_map(|literal| {
            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
            delimited_spans(literal.iso_literal_text.as_str(), parsed.tokens.as_slice())
                .map(|span| index.range(LiteralSpan(span).in_file(literal.iso_literal_start_index)))
        })
        .filter_map(|range| folding_range(range, capabilities))
        .collect::<Vec<_>>();

    // A line-only client can display just the outermost fold on each line.
    ranges.sort_unstable_by_key(|range| {
        (
            range.start_line,
            range.start_character,
            Reverse(range.end_line),
        )
    });
    ranges.dedup_by_key(|range| (range.start_line, range.start_character));
    if let Some(limit) = capabilities.and_then(|c| c.range_limit) {
        ranges.truncate(limit as usize);
    }
    ranges.wrap_some()
}

fn folding_range(
    range: Range,
    capabilities: Option<&FoldingRangeClientCapabilities>,
) -> Option<FoldingRange> {
    let (start_character, end_line, end_character) =
        if matches!(capabilities.and_then(|c| c.line_folding_only), Some(true)) {
            (None, range.end.line.checked_sub(1)?, None)
        } else {
            (
                range.start.character.wrap_some(),
                range.end.line,
                range.end.character.wrap_some(),
            )
        };
    if end_line <= range.start.line {
        return None;
    }
    FoldingRange {
        start_line: range.start.line,
        start_character,
        end_line,
        end_character,
        kind: None,
        collapsed_text: None,
    }
    .wrap_some()
}
