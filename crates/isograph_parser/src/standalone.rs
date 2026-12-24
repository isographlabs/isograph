use std::ops::Range;

use prelude::Postfix;
use span::WithSpan;

use crate::{IsographLangTokenKind as Token, tokenize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString)]
#[strum(serialize_all = "lowercase")]
pub enum DeclarationKeyword {
    Entity,
    Struct,
    Enum,
    Loadable,
    Fn,
    Field,
}

pub fn declaration_keyword(text: &str) -> Option<WithSpan<DeclarationKeyword>> {
    let token = tokenize(text).next()?;
    let keyword = text[token.location.as_usize_range()].parse().ok()?;
    token.map(|_| keyword).wrap_some()
}

/// The byte ranges of standalone declarations, excluding surrounding whitespace.
pub fn standalone_declarations(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut tokens = tokenize(text).peekable();
    let mut previous = Token::LineBreak;
    let mut current = None;
    let mut depth = 0usize;
    std::iter::from_fn(move || {
        while let Some(token) = tokens.next() {
            let before = std::mem::replace(&mut previous, token.item);
            if token.item == Token::LineBreak {
                continue;
            }
            let range = token.location.as_usize_range();
            // A key can be named struct and a variant can be named enum. A
            // second identifier on that line distinguishes a new declaration
            // even when the preceding body has no closing brace.
            if before == Token::LineBreak
                && token.item == Token::Identifier
                && let Ok(keyword) = text[range.clone()].parse::<DeclarationKeyword>()
                && (depth == 0
                    || matches!(
                        keyword,
                        DeclarationKeyword::Struct | DeclarationKeyword::Enum
                    ) && tokens
                        .peek()
                        .is_some_and(|next| next.item == Token::Identifier))
            {
                depth = 0;
                if let Some(finished) = current.replace(range.clone()) {
                    return finished.wrap_some();
                }
            }
            match token.item {
                Token::OpenBrace
                | Token::OpenBracket
                | Token::OpenParenthesis
                | Token::LessThan => depth += 1,
                Token::CloseBrace
                | Token::CloseBracket
                | Token::CloseParenthesis
                | Token::GreaterThan => depth = depth.saturating_sub(1),
                _ => {}
            }
            current.get_or_insert_with(|| range.clone()).end = range.end;
        }
        current.take()
    })
}

#[cfg(test)]
mod tests {
    use super::standalone_declarations;

    #[test]
    fn declaration_keywords_can_name_record_keys_and_variants() {
        let record = "struct Data {\n  struct: String\n}";
        let variants = "enum Kind {\n  enum\n}";
        let text = format!("{record}\n{variants}");
        let declarations = standalone_declarations(text.as_str()).map(|range| &text[range]);
        assert!(declarations.eq([record, variants]));
    }
}
