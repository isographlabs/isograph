use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{ClientId, CompilationProfile, IsographDb, LiteralSpan};
use isograph_parser::{IsographSemanticToken, RecordedToken};
use prelude::Postfix;

use crate::hover::{ast_at_lsp_position, file_span_of_literal_span};
use crate::line_index::iso_literal_line_index;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TokenUnderCursor<TLocation> {
    Token(TLocation),
    BetweenTokens,
}

/// Returns `None` when `position` is not inside an iso literal.
pub fn token_range_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<TokenUnderCursor<lsp_types::Range>> {
    let (literal_id, parsed, cursor) = ast_at_lsp_position(db, client, path, position)?;
    let Some(token) = semantic_token_span_at(parsed.tokens.as_slice(), cursor) else {
        return TokenUnderCursor::BetweenTokens.wrap_some();
    };
    let span = file_span_of_literal_span(db, literal_id, token)?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    TokenUnderCursor::Token(index.range(span)).wrap_some()
}

fn semantic_token_span_at(tokens: &[RecordedToken], cursor: LiteralSpan) -> Option<LiteralSpan> {
    tokens
        .iter()
        .filter(|token| token.item != IsographSemanticToken::Comment)
        .filter_map(|token| token.location)
        .find(|span| span.contains(cursor.0))
        .map(LiteralSpan)
}

#[cfg(test)]
mod tests {
    use isograph_compiler::LiteralSpan;
    use isograph_parser::parse_iso_literal;
    use prelude::Postfix;
    use span::Span;

    use super::semantic_token_span_at;

    fn token_at(text: &str, offset: usize) -> Option<Span> {
        let character = text[offset..]
            .chars()
            .next()
            .expect("the test passes an offset inside the text");
        let cursor = Span::from_usize(offset, offset + character.len_utf8());
        semantic_token_span_at(
            parse_iso_literal(text).tokens.as_slice(),
            LiteralSpan(cursor),
        )
        .map(|span| span.0)
    }

    fn span_of(text: &str, needle: &str) -> Span {
        let start = text.find(needle).expect("the fixture contains the needle");
        Span::from_usize(start, start + needle.len())
    }

    #[test]
    fn every_char_of_a_name_is_that_names_token() {
        let text = "fn() => HomeRoute";
        let name = span_of(text, "HomeRoute");
        (name.start..name.end).for_each(|offset| {
            assert_eq!(
                token_at(text, offset as usize),
                name.wrap_some(),
                "offset {offset}"
            );
        });
    }

    #[test]
    fn a_period_is_its_own_token() {
        let text = "field Root.x";
        let period = span_of(text, ".");
        assert_eq!(token_at(text, period.start as usize), period.wrap_some());
    }

    #[test]
    fn whitespace_has_no_token() {
        let text = "fn() => HomeRoute";
        assert_eq!(token_at(text, span_of(text, " ").start as usize), None);
    }

    #[test]
    fn a_comma_has_no_token() {
        let text = "field Root.x { a, b }";
        assert_eq!(token_at(text, span_of(text, ",").start as usize), None);
    }

    #[test]
    fn a_cursor_past_the_last_token_has_no_token() {
        let text = "fn() => A  ";
        assert_eq!(token_at(text, text.len() - 1), None);
    }
}
