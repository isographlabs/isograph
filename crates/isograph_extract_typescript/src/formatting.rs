use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use common_lang_types::Diagnostic;
use intern::string_key::Intern;
use iso_calls::CallForm;
use isograph_compiler::FileSpan;
use prelude::Postfix;
use span::Span;
use swc_common::{BytePos, GLOBALS, Globals, Mark, Spanned, SyntaxContext};
use swc_ecma_ast::{Module, Program};
use swc_ecma_parser::{Lexer, Parser, StringInput, Syntax, TsSyntax, error::Error, input::Tokens};
use swc_ecma_transforms_base::resolver;

use crate::{AssociatedJsFunction, IsoCall, TypeScriptLiteralContext};

pub(super) fn visit_iso_calls(
    path: &Path,
    contents: &str,
    visit: impl FnMut(FileSpan, TypeScriptLiteralContext),
) -> Result<(), Diagnostic<FileSpan>> {
    if !contents.contains("iso") {
        return ().wrap_ok();
    }
    match (parse(path, contents), iso_before_backtick(contents)) {
        (Ok(program), _) => {
            visit_program(program, visit);
            ().wrap_ok()
        }
        (Err(error), Some(iso)) => error.map_location(|span| span.unwrap_or(iso)).wrap_err(),
        (Err(_), None) => ().wrap_ok(),
    }
}

/// The error has no location if SWC gives none.
fn parse(path: &Path, contents: &str) -> Result<Program, Diagnostic<Option<FileSpan>>> {
    let diagnostic = |error: Error| {
        // SWC can report a position after the end of the text.
        let position = |position: BytePos| contents.floor_char_boundary(position.0 as usize);
        let span = error.span();
        let span = FileSpan(Span::from_usize(position(span.lo), position(span.hi)));
        Diagnostic::new(error.kind().msg().into_owned(), span.wrap_some())
    };
    let input = input(contents)
        .ok_or_else(|| Diagnostic::new("File exceeds the TypeScript parser's size limit", None))?;
    let mut parser = Parser::new(syntax(path), input, None);
    let program = catch_swc_panic(path, || parser.parse_program())
        .ok_or_else(|| {
            Diagnostic::new(
                "The TypeScript parser panicked. The file probably has a syntax error.",
                None,
            )
        })?
        .map_err(diagnostic)?;
    // SWC can omit whole declarations when it recovers a partial tree.
    match parser.take_errors().into_iter().next() {
        Some(error) => diagnostic(error).wrap_err(),
        None => program.wrap_ok(),
    }
}

/// The first word `iso` that has a backtick somewhere after it. A text without
/// this word has no iso literal.
fn iso_before_backtick(contents: &str) -> Option<FileSpan> {
    let before = &contents[..contents.rfind('`')?];
    let in_name = |character: char| character.is_alphanumeric() || matches!(character, '_' | '$');
    before
        .match_indices("iso")
        .map(|(start, iso)| start..start + iso.len())
        .find(|iso| {
            !before[..iso.start].ends_with(in_name) && !before[iso.end..].starts_with(in_name)
        })
        .map(|iso| FileSpan(Span::from_usize(iso.start, iso.end)))
}

/// SWC panics on some text that does not parse. A parser that `parse` borrows
/// cannot be used after a panic, because its state is not consistent.
fn catch_swc_panic<T>(path: &Path, parse: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(parse))
        .inspect_err(|_| tracing::warn!(path = %path.display(), "SWC panicked while parsing"))
        .ok()
}

fn visit_program(program: Program, mut visit: impl FnMut(FileSpan, TypeScriptLiteralContext)) {
    GLOBALS.set(&Globals::new(), || {
        let unresolved = Mark::new();
        let program = program.apply(resolver(unresolved, Mark::new(), true));
        let unresolved = SyntaxContext::empty().apply_mark(unresolved);
        iso_calls::visit_iso_calls(program.reference(), unresolved, |literal, export| {
            let span = literal.text.span;
            visit(
                FileSpan(Span::new(span.lo.0, span.hi.0)),
                TypeScriptLiteralContext {
                    const_export_name: export.map(|name| name.sym.as_ref().intern().to()),
                    call: match literal.form {
                        CallForm::FunctionCall => IsoCall::FunctionCall,
                        CallForm::TaggedTemplate => IsoCall::TaggedTemplate,
                    },
                    associated_js_function: match literal.outer_call {
                        Some(_) => AssociatedJsFunction::Present,
                        None => AssociatedJsFunction::Absent,
                    },
                },
            );
        });
    });
}

fn syntax(path: &Path) -> Syntax {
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

/// Returns `None` if the text is too long for a position of SWC.
fn input(contents: &str) -> Option<StringInput<'_>> {
    let end = u32::try_from(contents.len()).ok()?;
    StringInput::new(contents, BytePos(0), BytePos(end)).wrap_some()
}

// An unfinished statement can prevent SWC from building the whole tree.
// Complete statements still carry type arguments and export annotations.
pub(super) fn recover_iso_calls(
    path: &Path,
    contents: &str,
    mut visit: impl FnMut(FileSpan, TypeScriptLiteralContext),
) {
    let Some(input) = input(contents) else {
        return;
    };
    let syntax = syntax(path);
    let mut parser = Parser::new(syntax, input, None);
    let mut body = Vec::new();
    while !parser.input().cur_string().is_empty() {
        let start = parser.cur_pos();
        let Some(item) = catch_swc_panic(path, || parser.parse_module_item()) else {
            // The parser cannot be used after a panic, and the end of the
            // statement is not known.
            let end = BytePos(contents.len() as u32);
            recover_tokens(syntax, contents, start..end, &mut visit);
            break;
        };
        // SWC takes the value of a template with an invalid escape but stays on
        // the token. Parsing a template without its value panics.
        let parsed = if parser.input().cur_string().starts_with('`')
            && parser.input().iter.get_token_value().is_none()
        {
            parser.cur_pos().max(start)
        } else {
            start
        };
        // SWC leaves an unmatched closing brace for the enclosing block.
        if parser.cur_pos() <= parsed {
            // SWC rereads an unfinished regular expression on every bump until
            // its start is cleared.
            parser.input_mut().set_next_regexp(None);
            // The first bump can return a token that SWC already peeked at.
            // Every later token takes at least one byte of the file.
            for _ in 0..=contents.len() {
                if parser.cur_pos() > parsed {
                    break;
                }
                parser.bump();
            }
            if parser.cur_pos() <= parsed {
                break;
            }
        }
        if parser.take_errors().is_empty()
            && let Ok(item) = item
        {
            body.push(item);
        } else {
            recover_tokens(syntax, contents, start..parser.cur_pos(), &mut visit);
        }
    }
    let program = Program::Module(Module {
        body,
        ..Default::default()
    });
    visit_program(program, visit);
}

fn recover_tokens(
    syntax: Syntax,
    contents: &str,
    range: Range<BytePos>,
    visit: &mut impl FnMut(FileSpan, TypeScriptLiteralContext),
) {
    let text = &contents[range.start.0 as usize..range.end.0 as usize];
    let input = StringInput::new(text, range.start, range.end);
    let tokens = Lexer::new(syntax, Default::default(), input, None)
        .map(|token| {
            let span = token.span;
            (span, &contents[span.lo.0 as usize..span.hi.0 as usize])
        })
        .collect::<Vec<_>>();
    tokens
        .iter()
        .enumerate()
        .for_each(|(index, (span, token))| {
            if !token.starts_with('`') || !token.ends_with('`') || token.len() < 2 {
                return;
            }
            let (before, call) = match &tokens[..index] {
                [before @ .., (_, "iso"), (_, "(")] => (before, IsoCall::FunctionCall),
                [before @ .., (_, "iso")] => (before, IsoCall::TaggedTemplate),
                _ => return,
            };
            let export = match before {
                [.., (_, "." | "?." | "#")] => return,
                [.., (_, "export"), (_, "const"), (_, name), (_, "=")] => name.wrap_some(),
                _ => None,
            };
            let associated_js_function = match &tokens[index + 1..] {
                [(_, ")"), (_, "("), ..] | [(_, ","), (_, ")"), (_, "("), ..] => {
                    AssociatedJsFunction::Present
                }
                _ => AssociatedJsFunction::Absent,
            };
            visit(
                FileSpan(Span::new(span.lo.0 + 1, span.hi.0 - 1)),
                TypeScriptLiteralContext {
                    const_export_name: export.map(|name| name.intern().to()),
                    call,
                    associated_js_function,
                },
            );
        });
}
