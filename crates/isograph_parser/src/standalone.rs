use std::ops::Range;

use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::matched_brackets::group_closed_by;
use crate::{
    BracketToken, Comment, IsographLangTokenKind as Token, IsographSemanticToken, RecordedToken,
    SplitToken, comments, tokenize,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr)]
#[strum(serialize_all = "lowercase", const_into_str)]
pub enum DeclarationKeyword {
    Entity,
    Struct,
    Enum,
    Fn,
    Field,
}

/// The first token that is not a line break.
pub(crate) fn first_token(text: &str) -> Option<WithSpan<Token>> {
    tokenize(text).find(|token| token.item != Token::LineBreak)
}

pub(crate) fn declaration_keyword(text: &str) -> Option<WithSpan<DeclarationKeyword>> {
    let token = first_token(text)?;
    let keyword = text[token.location.as_usize_range()].parse().ok()?;
    token.map(|_| keyword).wrap_some()
}

/// A part of a `.iso` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StandaloneItem {
    Declaration(Range<usize>),
    /// A comment outside of the declarations.
    Comment(WithSpan<Comment>),
}

/// The declarations and the comments of a `.iso` file, in source order. Only
/// whitespace is between them.
pub fn standalone_items(text: &str) -> impl Iterator<Item = StandaloneItem> + '_ {
    let mut end = 0;
    standalone_declarations(text)
        .map(Some)
        .chain(std::iter::once(None))
        .flat_map(move |declaration| {
            let start = end;
            let next = declaration.as_ref().map_or(text.len(), |next| next.start);
            end = declaration.as_ref().map_or(text.len(), |next| next.end);
            comments(&text[start..next])
                .into_iter()
                .map(move |comment| {
                    let range = comment.location.as_usize_range();
                    let location = Span::from_usize(start + range.start, start + range.end);
                    StandaloneItem::Comment(comment.item.with_span(location))
                })
                .chain(declaration.map(StandaloneItem::Declaration))
        })
}

/// The tokens of the comments of a `.iso` file outside of its declarations.
pub fn standalone_comment_tokens(text: &str) -> impl Iterator<Item = RecordedToken> + '_ {
    standalone_items(text).filter_map(|item| match item {
        StandaloneItem::Comment(comment) => {
            RecordedToken::new(IsographSemanticToken::Comment, comment.location).wrap_some()
        }
        StandaloneItem::Declaration(_) => None,
    })
}

/// The byte ranges of standalone declarations, excluding the whitespace and the
/// comments around them.
fn standalone_declarations(text: &str) -> impl Iterator<Item = Range<usize>> + '_ {
    let mut tokens = tokenize(text).peekable();
    let mut previous = Token::LineBreak;
    let mut current = None;
    let mut open = Vec::new();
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
                && (open.is_empty()
                    || matches!(
                        keyword,
                        DeclarationKeyword::Struct | DeclarationKeyword::Enum
                    ) && tokens
                        .peek()
                        .is_some_and(|next| next.item == Token::Identifier))
            {
                open.clear();
                if let Some(finished) = current.replace(range.clone()) {
                    return finished.wrap_some();
                }
            }
            match SplitToken::from(token.item) {
                SplitToken::Bracket(BracketToken::Open(kind)) => open.push(kind),
                SplitToken::Bracket(BracketToken::Close(kind)) => {
                    if let Some(group) = group_closed_by(kind, open.as_slice()) {
                        open.truncate(group);
                    }
                }
                SplitToken::NonBracket(_) => {}
            }
            current.get_or_insert_with(|| range.clone()).end = range.end;
        }
        current.take()
    })
}

#[cfg(test)]
mod tests {
    use super::{StandaloneItem, standalone_declarations, standalone_items};

    #[test]
    fn a_comment_around_a_declaration_belongs_to_no_declaration() {
        let items = [
            "// don't {",
            "/*\nstruct Old {\n*/",
            "struct A {\n  a: String\n}",
            "// é",
            "/* b */",
            "enum B {}",
            "// end",
        ];
        let [quote, block, record, same_line, before, variants, end] = items;
        let text = format!("{quote}\n\n{block}\n{record} {same_line}\n{before} {variants}\n{end}");
        let found = standalone_items(text.as_str()).map(|item| match item {
            StandaloneItem::Declaration(range) => (&text[range], "declaration"),
            StandaloneItem::Comment(comment) => {
                (&text[comment.location.as_usize_range()], "comment")
            }
        });
        assert!(found.eq(items.map(|item| {
            let kind = if [record, variants].contains(&item) {
                "declaration"
            } else {
                "comment"
            };
            (item, kind)
        })));
    }

    #[test]
    fn declaration_keywords_can_name_record_keys_and_variants() {
        let record = "struct Data {\n  struct: String\n}";
        let variants = "enum Kind {\n  enum\n}";
        let text = format!("{record}\n{variants}");
        let declarations = standalone_declarations(text.as_str()).map(|range| &text[range]);
        assert!(declarations.eq([record, variants]));
    }

    #[test]
    fn a_close_bracket_of_another_kind_does_not_end_a_declaration() {
        for bracket in [")", "]", ">"] {
            let text = format!("struct P {{\n  a: String{bracket}\n  field: String\n}}");
            let declarations = standalone_declarations(text.as_str()).map(|range| &text[range]);
            assert!(declarations.eq([text.as_str()]), "{bracket}");
        }
    }

    #[test]
    fn a_close_bracket_also_ends_the_unclosed_groups_inside_its_group() {
        let record = "struct P {\n  a: Array<\n}";
        let field = "field P.b";
        let text = format!("{record}\n{field}");
        let declarations = standalone_declarations(text.as_str()).map(|range| &text[range]);
        assert!(declarations.eq([record, field]));
    }
}
