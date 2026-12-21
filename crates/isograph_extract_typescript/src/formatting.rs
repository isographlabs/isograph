use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult};
use isograph_compiler::FileSpan;
use prelude::Postfix;
use span::Span;
use swc_common::{BytePos, GLOBALS, Globals, Mark, SyntaxContext};
use swc_ecma_ast::{CallExpr, Callee, Expr, Program};
use swc_ecma_parser::{Parser, StringInput, Syntax, TsSyntax};
use swc_ecma_transforms_base::resolver;
use swc_ecma_visit::{Visit, VisitWith};

pub(super) fn iso_call_ranges(path: &Path, contents: &str) -> DiagnosticResult<Vec<FileSpan>> {
    if !contents.contains('`') {
        return Vec::new().wrap_ok();
    }
    let syntax = Syntax::Typescript(TsSyntax {
        tsx: matches!(
            path.extension().and_then(|ext| ext.to_str()),
            Some("tsx" | "jsx" | "js")
        ),
        decorators: true,
        ..Default::default()
    });
    let end = u32::try_from(contents.len()).map_err(|_| {
        Diagnostic::new(
            "File exceeds the TypeScript parser's size limit".to_owned(),
            None,
        )
    })?;
    let input = StringInput::new(contents, BytePos(0), BytePos(end));
    let program = Parser::new(syntax, input, None)
        .parse_program()
        .map_err(|error| Diagnostic::new(error.kind().msg().into_owned(), None))?;
    GLOBALS.set(&Globals::new(), || {
        let unresolved = Mark::new();
        let program = program.apply(resolver(unresolved, Mark::new(), true));
        // A buffer can contain an iso call before its import is written.
        let context = iso_import_context(program.reference())
            .unwrap_or_else(|| SyntaxContext::empty().apply_mark(unresolved));
        let mut calls = IsoCalls {
            context,
            spans: Vec::new(),
        };
        program.visit_with(&mut calls);
        calls.spans.sort_unstable_by_key(|span| span.0.start);
        calls.spans.wrap_ok()
    })
}

fn iso_import_context(program: &Program) -> Option<SyntaxContext> {
    program.as_module()?.body.iter().find_map(|item| {
        let import = item.as_module_decl()?.as_import()?;
        let source = import.src.value.as_str()?;
        let mut path = source.rsplit('/');
        let generated = matches!(path.next(), Some("iso" | "iso.ts" | "iso.js"))
            && path.next() == Some("__isograph");
        if import.type_only || !(source == "@iso" || generated) {
            return None;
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

struct IsoCalls {
    context: SyntaxContext,
    spans: Vec<FileSpan>,
}

impl Visit for IsoCalls {
    fn visit_call_expr(&mut self, call: &CallExpr) {
        if let Callee::Expr(callee) = call.callee.reference()
            && let Expr::Ident(name) = callee.as_ref()
            && name.sym == "iso"
            && name.ctxt == self.context
            && let [argument] = call.args.as_slice()
            && argument.spread.is_none()
            && let Expr::Tpl(template) = argument.expr.as_ref()
            && let [part] = template.quasis.as_slice()
        {
            self.spans
                .push(FileSpan(Span::new(part.span.lo.0, part.span.hi.0)));
        }
        call.visit_children_with(self);
    }
}
