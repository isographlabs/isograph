use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use isograph_compiler::{
    FileSpan, HostLanguage, IsoLiteralStartIndex, IsoSourceKind, LiteralSpan,
    standalone_iso_literals,
};
use isograph_lsp::{LineIndex, semantic_token_type};
use isograph_parser::{parse_iso_literal, standalone_comment_tokens};
use lsp_types::SemanticTokenType;
use prelude::Postfix;
use span::Span;

#[derive(clap::Args, Debug)]
pub(crate) struct TokensArgs {
    /// The extension of a file with this text, such as `iso` or `tsx`.
    #[arg(long)]
    pub extension: String,
}

/// `start` and `end` are offsets in UTF-16 code units.
#[derive(serde::Serialize)]
struct Token {
    start: u32,
    end: u32,
    kind: SemanticTokenType,
}

#[expect(clippy::print_stderr)]
pub(crate) fn run<THostLanguage: HostLanguage>(args: &TokensArgs) -> ExitCode {
    match print_tokens::<THostLanguage>(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::from(2)
        }
    }
}

fn print_tokens<THostLanguage: HostLanguage>(
    TokensArgs { extension }: &TokensArgs,
) -> io::Result<()> {
    let text = io::read_to_string(io::stdin())?;
    let path = PathBuf::from(format!("stdin.{extension}"));
    let tokens = tokens::<THostLanguage>(path.as_path(), text.as_str());
    writeln!(io::stdout(), "{}", serde_json::to_string(&tokens)?)
}

/// The tokens of the iso literals, and of the comments of a `.iso` file, in
/// source order.
fn tokens<THostLanguage: HostLanguage>(path: &Path, text: &str) -> Vec<Token> {
    let ((literals, _), comments) = match IsoSourceKind::of_path(path) {
        IsoSourceKind::Embedded => (
            THostLanguage::extract_iso_literals_from_text(path, text),
            Vec::new(),
        ),
        IsoSourceKind::Standalone => (
            standalone_iso_literals::<THostLanguage>(text),
            standalone_comment_tokens(text).collect::<Vec<_>>(),
        ),
    };
    let index = LineIndex::new(text);
    let utf16_offset = |offset| index.utf16_len(FileSpan(Span::new(0, offset)));
    let mut tokens = literals
        .iter()
        .flat_map(|extraction| {
            parse_iso_literal(extraction.literal.iso_literal_text.as_str())
                .tokens
                .into_iter()
                .map(|token| (extraction.iso_literal_start_index, token))
        })
        .chain(
            comments
                .into_iter()
                .map(|comment| (IsoLiteralStartIndex(0), comment)),
        )
        .filter_map(|(start, token)| {
            let FileSpan(span) = LiteralSpan(token.location?).in_file(start);
            Token {
                start: utf16_offset(span.start),
                end: utf16_offset(span.end),
                kind: semantic_token_type(token.item),
            }
            .wrap_some()
        })
        .collect::<Vec<_>>();
    tokens.sort_unstable_by_key(|token| token.start);
    tokens
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use isograph_extract_typescript::TypeScriptHostLanguage;

    use super::tokens;

    #[test]
    fn a_literal_with_a_syntax_error_has_tokens_at_utf16_offsets() {
        let text = "'🐈'; iso(`field Pet.name { … }`)";
        let units = text.encode_utf16().collect::<Vec<_>>();
        let tokens = tokens::<TypeScriptHostLanguage>(Path::new("a.tsx"), text);
        let texts = tokens.iter().map(|token| {
            let range = token.start as usize..token.end as usize;
            (String::from_utf16_lossy(&units[range]), token.kind.as_str())
        });
        let expected = [
            ("field", "keyword"),
            ("Pet", "type"),
            (".", "operator"),
            ("name", "property"),
            ("{", "operator"),
            ("…", "comment"),
            ("}", "operator"),
        ];
        assert!(texts.eq(expected.map(|(text, kind)| (text.to_owned(), kind))));
    }
}
