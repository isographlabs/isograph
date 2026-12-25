use std::collections::VecDeque;

use common_lang_types::{DescriptionValue, Diagnostic, LiteralSpan};
use intern::string_key::{Intern, StringKey};
use logos::Logos;
use prelude::Postfix;
use span::Span;

use crate::chunk_stream::TokenText;
use crate::token_kind::StringToken;

pub(crate) fn intern_quoted_string<T: From<StringKey>>(
    token: TokenText<'_>,
) -> Result<T, Diagnostic<LiteralSpan>> {
    let interior = token.exclude_ends(1);
    let text = interior.text();
    if !text.contains('\\') {
        return text.intern().to::<T>().wrap_ok();
    }
    let mut value = String::with_capacity(text.len());
    let mut pieces = StringToken::lexer(text).spanned();
    while let Some((piece, range)) = pieces.next() {
        match piece {
            StringToken::EscapedCharacter(c) => value.push(c),
            StringToken::EscapedUnicode(first) => {
                if let Some(c) = char::from_u32(u32::from(first)) {
                    value.push(c);
                    continue;
                }
                let invalid = || {
                    let start = interior.location.start as usize;
                    let span = Span::from_usize(start + range.start, start + range.end);
                    Diagnostic::new(
                        "This escape sequence does not encode a Unicode scalar value.",
                        LiteralSpan(span),
                    )
                };
                let Some((StringToken::EscapedUnicode(second), _)) = pieces.next() else {
                    return invalid().wrap_err();
                };
                let scalar = char::decode_utf16([first, second])
                    .next()
                    .and_then(Result::ok)
                    .ok_or_else(invalid)?;
                value.push(scalar);
            }
            StringToken::StringCharacters
            | StringToken::Quote
            | StringToken::LineTerminator
            | StringToken::Error => value.push_str(&text[range]),
        }
    }
    value.intern().to::<T>().wrap_ok()
}

pub(crate) fn intern_block_string_value(interior: &str) -> DescriptionValue {
    clean_block_string(&interior.replace("\\\"\"\"", "\"\"\""))
        .intern()
        .to()
}

fn clean_block_string(source: &str) -> String {
    let lines = source.lines().flat_map(|line| line.split('\r'));
    let common_indent = lines
        .clone()
        .skip(1)
        .filter_map(|line| line.find(is_not_whitespace))
        .min()
        .unwrap_or(0);

    let mut formatted_lines = lines
        .enumerate()
        .map(|(i, line)| {
            if i == 0 {
                line
            } else {
                line.get(common_indent..).unwrap_or_default()
            }
        })
        .collect::<VecDeque<_>>();

    while formatted_lines
        .front()
        .is_some_and(|line| line_is_whitespace(line))
    {
        formatted_lines.pop_front();
    }
    while formatted_lines
        .back()
        .is_some_and(|line| line_is_whitespace(line))
    {
        formatted_lines.pop_back();
    }

    formatted_lines.make_contiguous().join("\n")
}

fn line_is_whitespace(line: &str) -> bool {
    !line.contains(is_not_whitespace)
}

fn is_not_whitespace(c: char) -> bool {
    c != ' ' && c != '\t'
}

#[cfg(test)]
mod tests {
    use super::{clean_block_string, intern_block_string_value};
    use intern::Lookup;

    #[test]
    fn a_block_string_dedents() {
        assert_eq!(clean_block_string("hi"), "hi");
        assert_eq!(clean_block_string("\n  hello\n  world\n"), "hello\nworld");
        assert_eq!(clean_block_string("   hi"), "   hi");
        assert_eq!(clean_block_string(r#"foo\"\"\"bar"#), r#"foo\"\"\"bar"#);
    }

    #[test]
    fn an_escaped_triple_quote_in_a_block_string_is_a_triple_quote() {
        assert_eq!(
            intern_block_string_value(r#"one \""" two"#).lookup(),
            r#"one """ two"#
        );
    }
}
