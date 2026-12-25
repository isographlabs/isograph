use common_lang_types::{Diagnostic, LiteralSpan, StringLiteralValue};
use intern::string_key::Intern;
use logos::Logos;
use prelude::Postfix;
use span::Span;

use crate::chunk_stream::TokenText;
use crate::token_kind::StringToken;

pub(crate) fn intern_quoted_string(
    token: TokenText<'_>,
) -> Result<StringLiteralValue, Diagnostic<LiteralSpan>> {
    let quoted = token.text();
    let text = &quoted[1..quoted.len() - 1];
    if !text.contains('\\') {
        return text.intern().to::<StringLiteralValue>().wrap_ok();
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
                    let start = token.location.start as usize + 1;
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
    value.intern().to::<StringLiteralValue>().wrap_ok()
}
