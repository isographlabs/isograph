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

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use isograph_compiler::ClientId;
    use lsp_types::FoldingRangeClientCapabilities;
    use prelude::Postfix;

    use super::folding_ranges;
    use crate::test_profile::db_with;

    #[test]
    fn line_only_folding_keeps_the_outer_range_and_leaves_its_closing_line_visible() {
        let path = "src/page.ts";
        let db = db_with(&[(path, "iso(`field Root.Page { pet {\n  name\n}\n}`)")]);
        let capabilities = FoldingRangeClientCapabilities {
            line_folding_only: true.wrap_some(),
            ..Default::default()
        };
        let ranges = folding_ranges(
            db.reference(),
            ClientId(1),
            path.intern().to(),
            capabilities.reference().wrap_some(),
        )
        .expect("the fixture provides the source file");
        assert_eq!(ranges.len(), 1);
        let fold = ranges[0].reference();
        assert_eq!((fold.start_line, fold.end_line), (0, 2));
        assert_eq!((fold.start_character, fold.end_character), (None, None));
    }

    #[test]
    fn a_range_limit_of_one_keeps_the_first_unrestricted_fold() {
        let path = "src/page.ts";
        let db = db_with(&[(path, "iso(`field Root.Page { pet {\n  name\n}\n}`)")]);
        let ranges = |capabilities| {
            folding_ranges(
                db.reference(),
                ClientId(1),
                path.intern().to(),
                capabilities,
            )
            .expect("the fixture provides the source file")
        };
        let unrestricted = ranges(None);
        assert_eq!(unrestricted.len(), 2);

        let capabilities = FoldingRangeClientCapabilities {
            range_limit: 1.wrap_some(),
            ..Default::default()
        };
        let limited = ranges(capabilities.reference().wrap_some());
        assert_eq!(limited, unrestricted[..1]);
    }
}
