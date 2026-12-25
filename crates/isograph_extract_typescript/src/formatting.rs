use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult};
use intern::string_key::Intern;
use iso_calls::{CallForm, iso_import};
use isograph_compiler::FileSpan;
use prelude::Postfix;
use span::Span;
use swc_common::{BytePos, GLOBALS, Globals, Mark, SyntaxContext};
use swc_ecma_ast::{Module, Program, Str};
use swc_ecma_parser::{Lexer, Parser, StringInput, Syntax, TsSyntax, error::Error, input::Tokens};
use swc_ecma_transforms_base::resolver;

use crate::{AssociatedJsFunction, IsoCall, TypeScriptLiteralContext};

pub(super) enum IsoImports {
    AnySource,
    GeneratedOnly,
}

pub(super) fn visit_iso_calls(
    path: &Path,
    contents: &str,
    imports: IsoImports,
    visit: impl FnMut(Result<(FileSpan, TypeScriptLiteralContext), Diagnostic<FileSpan>>),
) -> DiagnosticResult<()> {
    if !contents.contains("iso") {
        return ().wrap_ok();
    }
    let diagnostic = |error: Error| Diagnostic::new(error.kind().msg().into_owned(), None);
    let mut parser = Parser::new(syntax(path), input(contents)?, None);
    let program = catch_swc_panic(path, || parser.parse_program())?.map_err(diagnostic)?;
    // SWC can omit whole declarations when it recovers a partial tree.
    if let Some(error) = parser.take_errors().into_iter().next() {
        return diagnostic(error).wrap_err();
    }
    visit_program(program, imports, visit);
    ().wrap_ok()
}

/// SWC panics on some text that does not parse. A parser that `parse` borrows
/// cannot be used after a panic, because its state is not consistent.
fn catch_swc_panic<T>(path: &Path, parse: impl FnOnce() -> T) -> DiagnosticResult<T> {
    catch_unwind(AssertUnwindSafe(parse)).map_err(|_| {
        tracing::warn!(path = %path.display(), "SWC panicked while parsing");
        Diagnostic::new(
            "The TypeScript parser panicked. The file probably has a syntax error.",
            None,
        )
    })
}

fn visit_program(
    program: Program,
    imports: IsoImports,
    mut visit: impl FnMut(Result<(FileSpan, TypeScriptLiteralContext), Diagnostic<FileSpan>>),
) {
    // A re-export may refer to an unrelated function named iso.
    if let IsoImports::GeneratedOnly = imports
        && let Some(import) = program.as_module().and_then(iso_import)
        && let ImportSource::Other = ImportSource::of(import.source)
    {
        return;
    }
    GLOBALS.set(&Globals::new(), || {
        let unresolved = Mark::new();
        let program = program.apply(resolver(unresolved, Mark::new(), true));
        let unresolved = SyntaxContext::empty().apply_mark(unresolved);
        iso_calls::visit_iso_calls(program.reference(), unresolved, |call| {
            let file_span = |span: swc_common::Span| FileSpan(Span::new(span.lo.0, span.hi.0));
            visit(
                call.map(|(literal, export)| {
                    (
                        file_span(literal.text.span),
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
                    )
                })
                .map_err(|mistake| Diagnostic::new(mistake.message, file_span(mistake.span))),
            );
        });
    });
}

enum ImportSource {
    Generated,
    Other,
}

impl ImportSource {
    fn of(source: &Str) -> Self {
        let source = source.value.as_str().unwrap_or_default();
        let mut path = source.rsplit('/');
        if source == "@iso"
            || matches!(path.next(), Some("iso" | "iso.ts" | "iso.js"))
                && path.next() == Some("__isograph")
        {
            Self::Generated
        } else {
            Self::Other
        }
    }
}

fn syntax(path: &Path) -> Syntax {
    Syntax::Typescript(TsSyntax {
        tsx: matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("tsx" | "jsx" | "js")
        ),
        decorators: true,
        ..Default::default()
    })
}

fn input(contents: &str) -> DiagnosticResult<StringInput<'_>> {
    let end = u32::try_from(contents.len())
        .map_err(|_| Diagnostic::new("File exceeds the TypeScript parser's size limit", None))?;
    StringInput::new(contents, BytePos(0), BytePos(end)).wrap_ok()
}

// An unfinished statement can prevent SWC from building the whole tree.
// Complete statements still carry type arguments and export annotations.
pub(super) fn recover_iso_calls(
    path: &Path,
    contents: &str,
    mut visit: impl FnMut(Result<(FileSpan, TypeScriptLiteralContext), Diagnostic<FileSpan>>),
) {
    let Ok(input) = input(contents) else {
        return;
    };
    let syntax = syntax(path);
    let mut parser = Parser::new(syntax, input, None);
    let mut body = Vec::new();
    while !parser.input().cur_string().is_empty() {
        let start = parser.cur_pos();
        let Ok(item) = catch_swc_panic(path, || parser.parse_module_item()) else {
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
    visit_program(program, IsoImports::AnySource, visit);
}

fn recover_tokens(
    syntax: Syntax,
    contents: &str,
    range: Range<BytePos>,
    visit: &mut impl FnMut(Result<(FileSpan, TypeScriptLiteralContext), Diagnostic<FileSpan>>),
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
                (
                    FileSpan(Span::new(span.lo.0 + 1, span.hi.0 - 1)),
                    TypeScriptLiteralContext {
                        const_export_name: export.map(|name| name.intern().to()),
                        call,
                        associated_js_function,
                    },
                )
                    .wrap_ok(),
            );
        });
}
