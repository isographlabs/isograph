//! Finds the calls of the generated `iso` function in a parsed file.

use prelude::Postfix;
use swc_common::SyntaxContext;
use swc_ecma_ast::{
    CallExpr, Callee, Decl, Expr, Ident, Module, ModuleDecl, ModuleItem, Program, Str, TplElement,
    VarDeclKind,
};
use swc_ecma_visit::{Visit, VisitWith};

pub struct IsoImport<'a> {
    pub source: &'a Str,
    pub context: SyntaxContext,
}

/// The import of a value named `iso`.
pub fn iso_import(module: &Module) -> Option<IsoImport<'_>> {
    module.body.iter().find_map(|item| {
        let import = item.as_module_decl()?.as_import()?;
        if import.type_only {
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
                IsoImport {
                    source: import.src.as_ref(),
                    context: named.local.ctxt,
                }
                .wrap_some()
            } else {
                None
            }
        })
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CallForm {
    /// ``iso(`...`)``
    FunctionCall,
    /// ``iso`...` ``
    TaggedTemplate,
}

/// A literal in a call of `iso`, such as ``iso(`field Root.x`)(f)``.
pub struct IsoLiteral<'a> {
    pub text: &'a TplElement,
    pub form: CallForm,
    /// The call of the function that `iso` returns.
    pub outer_call: Option<&'a CallExpr>,
}

/// Calls `visit` with each literal of a program that SWC's `resolver` marked,
/// and with the exported constant that holds the value of the call.
/// `unresolved` is the context of a name that no scope of the file defines.
pub fn visit_iso_calls(
    program: &Program,
    unresolved: SyntaxContext,
    visit: impl FnMut(IsoLiteral<'_>, Option<&Ident>),
) {
    // A buffer can contain an iso call before its import is written.
    let context = program
        .as_module()
        .and_then(iso_import)
        .map_or(unresolved, |import| import.context);
    program.visit_with(&mut IsoCalls { context, visit });
}

struct IsoCalls<F> {
    context: SyntaxContext,
    visit: F,
}

impl<F: FnMut(IsoLiteral<'_>, Option<&Ident>)> Visit for IsoCalls<F> {
    fn visit_module(&mut self, module: &Module) {
        module.body.iter().for_each(|item| self.module_item(item));
    }

    fn visit_expr(&mut self, expr: &Expr) {
        self.expression(expr, None);
    }
}

impl<F: FnMut(IsoLiteral<'_>, Option<&Ident>)> IsoCalls<F> {
    fn module_item(&mut self, item: &ModuleItem) {
        if let ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(export)) = item
            && let Decl::Var(vars) = export.decl.reference()
            && vars.kind == VarDeclKind::Const
        {
            vars.decls.iter().for_each(|decl| {
                decl.name.visit_with(self);
                if let Some(init) = decl.init.as_deref() {
                    let name = decl.name.as_ident().map(|binding| binding.id.reference());
                    self.expression(initializer_value(init), name);
                }
            });
        } else {
            item.visit_with(self);
        }
    }

    fn expression(&mut self, expr: &Expr, export: Option<&Ident>) {
        if let Some(literal) = iso_literal(expr, self.context) {
            if let Some(outer) = literal.outer_call {
                outer.args.visit_with(self);
            }
            (self.visit)(literal, export);
        } else {
            expr.visit_children_with(self);
        }
    }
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

fn iso_literal(expr: &Expr, iso: SyntaxContext) -> Option<IsoLiteral<'_>> {
    if let Expr::Call(outer) = expr.unwrap_parens()
        && let Callee::Expr(callee) = outer.callee.reference()
        && let Some(literal) = uncalled_iso_literal(callee, iso)
    {
        IsoLiteral {
            outer_call: outer.wrap_some(),
            ..literal
        }
        .wrap_some()
    } else {
        uncalled_iso_literal(expr, iso)
    }
}

fn uncalled_iso_literal(expr: &Expr, iso: SyntaxContext) -> Option<IsoLiteral<'_>> {
    let (callee, template, form) = match expr.unwrap_parens() {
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
                CallForm::FunctionCall,
            )
        }
        Expr::TaggedTpl(tagged) => (
            tagged.tag.as_ref(),
            tagged.tpl.as_ref(),
            CallForm::TaggedTemplate,
        ),
        _ => return None,
    };
    let name = callee.as_ident()?;
    let [text] = template.quasis.as_slice() else {
        return None;
    };
    if name.sym != "iso" || name.ctxt != iso {
        return None;
    }
    IsoLiteral {
        text,
        form,
        outer_call: None,
    }
    .wrap_some()
}
