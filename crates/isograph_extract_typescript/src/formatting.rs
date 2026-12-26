use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use common_lang_types::Diagnostic;
use intern::string_key::Intern;
use iso_calls::{
    ISO, IsoCall, IsoLiteral, IsoMistake, input, parse_file, parser_panicked, syntax,
    visit_unmarked_iso_calls,
};
use isograph_compiler::FileSpan;
use prelude::Postfix;
use span::Span;
use swc_common::BytePos;
use swc_ecma_ast::{Module, Program};
use swc_ecma_parser::{Lexer, Parser, StringInput, Syntax, input::Tokens};

use crate::{LiteralArgument, LiteralExport, TypeScriptLiteralContext};

pub(super) fn visit_iso_calls(
    path: &Path,
    contents: &str,
    visit: impl FnMut(Result<(FileSpan, TypeScriptLiteralContext), Diagnostic<FileSpan>>),
) -> Result<(), Diagnostic<FileSpan>> {
    let program = catch_swc_panic(path, || parse_file(path, contents))
        .unwrap_or_else(|| parser_panicked(contents).map_or(None.wrap_ok(), Err))
        .map_err(diagnostic)?;
    if let Some(program) = program {
        visit_program(program, visit);
    }
    ().wrap_ok()
}

fn diagnostic(mistake: IsoMistake) -> Diagnostic<FileSpan> {
    Diagnostic::new(mistake.message, file_span(mistake.span))
}

fn file_span(span: swc_common::Span) -> FileSpan {
    FileSpan(Span::new(span.lo.0, span.hi.0))
}

/// SWC panics on some text that does not parse. A parser that `parse` borrows
/// cannot be used after a panic, because its state is not consistent.
fn catch_swc_panic<T>(path: &Path, parse: impl FnOnce() -> T) -> Option<T> {
    catch_unwind(AssertUnwindSafe(parse))
        .inspect_err(|_| tracing::warn!(path = %path.display(), "SWC panicked while parsing"))
        .ok()
}

fn visit_program(
    program: Program,
    mut visit: impl FnMut(Result<(FileSpan, TypeScriptLiteralContext), Diagnostic<FileSpan>>),
) {
    visit_unmarked_iso_calls(program, |call| {
        visit(
            call.map(|call| match call {
                IsoCall::Declaration(literal) => (
                    file_span(literal.text.span),
                    TypeScriptLiteralContext::NotExported,
                ),
                IsoCall::Expression(call) => (
                    file_span(call.literal.text.span),
                    call.export
                        .map_or(TypeScriptLiteralContext::NotExported, |name| {
                            TypeScriptLiteralContext::Exported(LiteralExport {
                                name: name.intern().to(),
                                argument: literal_argument(call.literal.reference()),
                            })
                        }),
                ),
            })
            .map_err(diagnostic),
        );
    });
}

fn literal_argument(literal: &IsoLiteral<'_>) -> LiteralArgument {
    match literal.outer_call.map(|call| call.args.as_slice()) {
        None | Some([]) => LiteralArgument::NotPassed,
        Some([_, ..]) => LiteralArgument::Passed,
    }
}

/// Finds the literals of a text that does not parse. A statement can start in
/// the middle of another one here, so nobody knows how a literal is used.
pub(super) fn recover_iso_calls(path: &Path, contents: &str, mut visit: impl FnMut(FileSpan)) {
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
    visit_program(program, |call| {
        if let Ok((span, _)) = call {
            visit(span);
        }
    });
}

fn recover_tokens(
    syntax: Syntax,
    contents: &str,
    range: Range<BytePos>,
    visit: &mut impl FnMut(FileSpan),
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
            let Some(name) = tokens[..index].iter().rposition(|(_, token)| *token == ISO) else {
                return;
            };
            if let [.., (_, "." | "?." | "#")] = &tokens[..name] {
                return;
            }
            let between = &tokens[name + 1..index];
            if let [(_, "(")] | [(_, "<"), .., (_, ">" | ">>" | ">>>"), (_, "(")] = between
                && !between.iter().any(|(_, token)| token.starts_with('`'))
            {
                visit(FileSpan(Span::new(span.lo.0 + 1, span.hi.0 - 1)));
            }
        });
}
