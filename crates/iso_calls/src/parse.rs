use std::borrow::Cow;
use std::path::Path;

use prelude::Postfix;
use swc_common::{BytePos, GLOBALS, Globals, Mark, Span, Spanned, SyntaxContext};
use swc_ecma_ast::{Ident, Program};
use swc_ecma_parser::{Parser, StringInput, Syntax, TsSyntax, error::Error};
use swc_ecma_transforms_base::resolver;

use crate::{IsoLiteral, IsoMistake, visit_iso_calls};

/// `Ok(None)` if the text does not contain `iso`, or if it has a syntax error
/// and no literal. SWC panics on some texts that do not parse.
pub fn parse_file(path: &Path, contents: &str) -> Result<Option<Program>, IsoMistake> {
    if !contents.contains("iso") {
        return None.wrap_ok();
    }
    match (parse(path, contents), iso_before_backtick(contents)) {
        (Ok(program), _) => program.wrap_some().wrap_ok(),
        (Err(error), Some(iso)) => IsoMistake {
            span: error.span.unwrap_or(iso),
            message: error.message,
        }
        .wrap_err(),
        (Err(_), None) => None.wrap_ok(),
    }
}

/// The mistake of a text on which SWC panics. `None` if it has no literal.
pub fn parser_panicked(contents: &str) -> Option<IsoMistake> {
    IsoMistake {
        span: iso_before_backtick(contents)?,
        message: Cow::Borrowed(
            "The TypeScript parser panicked. The file probably has a syntax error.",
        ),
    }
    .wrap_some()
}

struct SyntaxError {
    message: Cow<'static, str>,
    /// `None` if SWC gives no position.
    span: Option<Span>,
}

fn parse(path: &Path, contents: &str) -> Result<Program, SyntaxError> {
    let syntax_error = |error: Error| {
        // SWC can report a position after the end of the text.
        let position =
            |position: BytePos| BytePos(contents.floor_char_boundary(position.0 as usize) as u32);
        let span = error.span();
        SyntaxError {
            message: error.kind().msg().into_owned().to(),
            span: Span::new(position(span.lo), position(span.hi)).wrap_some(),
        }
    };
    let input = input(contents).ok_or(SyntaxError {
        message: Cow::Borrowed("File exceeds the TypeScript parser's size limit"),
        span: None,
    })?;
    let mut parser = Parser::new(syntax(path), input, None);
    let program = parser.parse_program().map_err(syntax_error)?;
    // SWC can omit whole declarations when it recovers a partial tree.
    match parser.take_errors().into_iter().next() {
        Some(error) => syntax_error(error).wrap_err(),
        None => program.wrap_ok(),
    }
}

/// The first word `iso` that has a backtick somewhere after it. A text without
/// this word has no iso literal.
fn iso_before_backtick(contents: &str) -> Option<Span> {
    let before = &contents[..contents.rfind('`')?];
    let in_name = |character: char| character.is_alphanumeric() || matches!(character, '_' | '$');
    before
        .match_indices("iso")
        .map(|(start, iso)| start..start + iso.len())
        .find(|iso| {
            !before[..iso.start].ends_with(in_name) && !before[iso.end..].starts_with(in_name)
        })
        .map(|iso| Span::new(BytePos(iso.start as u32), BytePos(iso.end as u32)))
}

/// The syntax that a file with this name can contain.
pub fn syntax(path: &Path) -> Syntax {
    Syntax::Typescript(TsSyntax {
        tsx: matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("tsx" | "jsx" | "js" | "mjs" | "cjs")
        ),
        decorators: true,
        dts: path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| {
                [".d.ts", ".d.mts", ".d.cts"]
                    .iter()
                    .any(|ending| name.ends_with(ending))
            }),
        ..Default::default()
    })
}

/// The input of a parser whose positions are byte offsets in the text. Returns
/// `None` if the text is too long for a position of SWC.
pub fn input(contents: &str) -> Option<StringInput<'_>> {
    let end = u32::try_from(contents.len()).ok()?;
    StringInput::new(contents, BytePos(0), BytePos(end)).wrap_some()
}

/// Like `visit_iso_calls`, for a program that no `resolver` has marked.
pub fn visit_unmarked_iso_calls(
    program: Program,
    visit: impl FnMut(Result<(IsoLiteral<'_>, Option<&Ident>), IsoMistake>),
) {
    GLOBALS.set(&Globals::new(), || {
        let unresolved = Mark::new();
        let program = program.apply(resolver(unresolved, Mark::new(), true));
        let unresolved = SyntaxContext::empty().apply_mark(unresolved);
        visit_iso_calls(program.reference(), unresolved, visit);
    });
}
