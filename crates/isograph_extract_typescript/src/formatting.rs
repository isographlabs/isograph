use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult};
use intern::string_key::Intern;
use isograph_compiler::FileSpan;
use prelude::Postfix;
use span::Span;
use swc_common::{BytePos, GLOBALS, Globals, Mark, SyntaxContext};
use swc_ecma_ast::{
    BindingIdent, Callee, Decl, Expr, Module, ModuleDecl, ModuleItem, Program, VarDeclKind,
};
use swc_ecma_parser::{Lexer, Parser, StringInput, Syntax, TsSyntax, error::Error, input::Tokens};
use swc_ecma_transforms_base::resolver;
use swc_ecma_visit::{Visit, VisitWith};

use crate::{AssociatedJsFunction, IsoCall, TypeScriptLiteralContext};

pub(super) enum IsoImports {
    AnySource,
    GeneratedOnly,
}

pub(super) fn visit_iso_calls(
    path: &Path,
    contents: &str,
    imports: IsoImports,
    visit: impl FnMut(FileSpan, TypeScriptLiteralContext),
) -> DiagnosticResult<()> {
    if !contents.contains('`') {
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
            "The TypeScript parser panicked. The file probably has a syntax error.".to_owned(),
            None,
        )
    })
}

fn visit_program(
    program: Program,
    imports: IsoImports,
    visit: impl FnMut(FileSpan, TypeScriptLiteralContext),
) {
    GLOBALS.set(&Globals::new(), || {
        let unresolved = Mark::new();
        let program = program.apply(resolver(unresolved, Mark::new(), true));
        // A buffer can contain an iso call before its import is written.
        let context = iso_import_context(program.reference(), imports)
            .unwrap_or_else(|| SyntaxContext::empty().apply_mark(unresolved));
        program.visit_with(&mut IsoCalls { context, visit });
    });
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
    let end = u32::try_from(contents.len()).map_err(|_| {
        Diagnostic::new(
            "File exceeds the TypeScript parser's size limit".to_owned(),
            None,
        )
    })?;
    StringInput::new(contents, BytePos(0), BytePos(end)).wrap_ok()
}

// An unfinished statement can prevent SWC from building the whole tree.
// Complete statements still carry type arguments and export annotations.
pub(super) fn recover_iso_calls(
    path: &Path,
    contents: &str,
    mut visit: impl FnMut(FileSpan, TypeScriptLiteralContext),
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

fn iso_import_context(program: &Program, imports: IsoImports) -> Option<SyntaxContext> {
    program.as_module()?.body.iter().find_map(|item| {
        let import = item.as_module_decl()?.as_import()?;
        if import.type_only {
            return None;
        }
        // A re-export may refer to an unrelated function named iso.
        if let IsoImports::GeneratedOnly = imports {
            let source = import.src.value.as_str()?;
            let mut path = source.rsplit('/');
            let generated = matches!(path.next(), Some("iso" | "iso.ts" | "iso.js"))
                && path.next() == Some("__isograph");
            if source != "@iso" && !generated {
                return None;
            }
        }
        import.specifiers.iter().find_map(|specifier| {
            let named = specifier.as_named()?;
            if !named.is_type_only
                && named.local.sym == "iso"
                && named
                    .imported
                    .as_ref()
                    .is_none_or(|name| name.atom().as_ref() == "iso")
            {
                named.local.ctxt.wrap_some()
            } else {
                None
            }
        })
    })
}

fn initializer_value(expr: &Expr) -> &Expr {
    expr.unwrap_with(|node| match node {
        Expr::Paren(e) => e.expr.as_ref().wrap_some(),
        Expr::TsAs(e) => e.expr.as_ref().wrap_some(),
        Expr::TsSatisfies(e) => e.expr.as_ref().wrap_some(),
        Expr::TsNonNull(e) => e.expr.as_ref().wrap_some(),
        Expr::TsTypeAssertion(e) => e.expr.as_ref().wrap_some(),
        Expr::TsConstAssertion(e) => e.expr.as_ref().wrap_some(),
        Expr::TsInstantiation(e) => e.expr.as_ref().wrap_some(),
        _ => None,
    })
}

struct IsoCalls<F> {
    context: SyntaxContext,
    visit: F,
}

impl<F: FnMut(FileSpan, TypeScriptLiteralContext)> Visit for IsoCalls<F> {
    fn visit_module(&mut self, module: &Module) {
        module.body.iter().for_each(|item| self.module_item(item));
    }

    fn visit_expr(&mut self, expr: &Expr) {
        self.expression(expr, None);
    }
}

impl<F: FnMut(FileSpan, TypeScriptLiteralContext)> IsoCalls<F> {
    fn module_item(&mut self, item: &ModuleItem) {
        if let ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(export)) = item
            && let Decl::Var(vars) = export.decl.reference()
            && vars.kind == VarDeclKind::Const
        {
            vars.decls.iter().for_each(|decl| {
                decl.name.visit_with(self);
                if let Some(init) = decl.init.as_deref() {
                    self.expression(initializer_value(init), decl.name.as_ident());
                }
            });
        } else {
            item.visit_with(self);
        }
    }

    fn expression(&mut self, expr: &Expr, export: Option<&BindingIdent>) {
        let (span, call, associated_js_function) = if let Expr::Call(outer) = expr.unwrap_parens()
            && let Callee::Expr(callee) = outer.callee.reference()
            && let Some((span, call)) = self.literal(callee)
        {
            outer.args.visit_with(self);
            (span, call, AssociatedJsFunction::Present)
        } else if let Some((span, call)) = self.literal(expr) {
            (span, call, AssociatedJsFunction::Absent)
        } else {
            expr.visit_children_with(self);
            return;
        };
        (self.visit)(
            span,
            TypeScriptLiteralContext {
                const_export_name: export.map(|binding| binding.id.sym.as_ref().intern().to()),
                call,
                associated_js_function,
            },
        );
    }

    fn literal(&self, expr: &Expr) -> Option<(FileSpan, IsoCall)> {
        let (callee, template, call) = match expr.unwrap_parens() {
            Expr::Call(call) => {
                let Callee::Expr(callee) = call.callee.reference() else {
                    return None;
                };
                let [argument] = call.args.as_slice() else {
                    return None;
                };
                if argument.spread.is_some() {
                    return None;
                }
                (
                    callee.as_ref(),
                    argument.expr.as_tpl()?,
                    IsoCall::FunctionCall,
                )
            }
            Expr::TaggedTpl(tagged) => (
                tagged.tag.as_ref(),
                tagged.tpl.as_ref(),
                IsoCall::TaggedTemplate,
            ),
            _ => return None,
        };
        let name = callee.as_ident()?;
        let [part] = template.quasis.as_slice() else {
            return None;
        };
        if name.sym != "iso" || name.ctxt != self.context {
            return None;
        }
        (FileSpan(Span::new(part.span.lo.0, part.span.hi.0)), call).wrap_some()
    }
}
