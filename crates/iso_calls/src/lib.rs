//! Finds the calls of the generated `iso` function in a parsed file, and the
//! mistakes in them.

mod keyword;

use prelude::Postfix;
use swc_common::{Span, SyntaxContext};
use swc_ecma_ast::{
    CallExpr, Callee, Decl, Expr, ExprOrSpread, ExprStmt, Ident, Module, ModuleDecl, ModuleItem,
    Program, Str, TplElement, VarDeclKind,
};
use swc_ecma_visit::{Visit, VisitWith};

pub use keyword::Keyword;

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
    /// The call of `iso`, without the outer call.
    pub span: Span,
    pub text: &'a TplElement,
    pub form: CallForm,
    /// The call of the function that `iso` returns.
    pub outer_call: Option<&'a CallExpr>,
}

/// A call of `iso` that is not correct.
pub struct IsoMistake {
    /// The call of `iso`, without the outer call.
    pub span: Span,
    pub message: &'static str,
}

/// Calls `visit` with each literal and each mistake of a program that SWC's
/// `resolver` marked. A literal comes with the exported constant that holds the
/// value of the call. A call can have both a literal and a mistake.
/// `unresolved` is the context of a name that no scope of the file defines.
pub fn visit_iso_calls(
    program: &Program,
    unresolved: SyntaxContext,
    visit: impl FnMut(Result<(IsoLiteral<'_>, Option<&Ident>), IsoMistake>),
) {
    // A buffer can contain an iso call before its import is written.
    let context = program
        .as_module()
        .and_then(iso_import)
        .map_or(unresolved, |import| import.context);
    program.visit_with(&mut IsoCalls { context, visit });
}

#[derive(Clone, Copy)]
enum Place<'a> {
    /// The expression is a statement of its own.
    Statement,
    ExportedConstant(&'a Ident),
    Other,
}

struct IsoCalls<F> {
    context: SyntaxContext,
    visit: F,
}

impl<F: FnMut(Result<(IsoLiteral<'_>, Option<&Ident>), IsoMistake>)> Visit for IsoCalls<F> {
    fn visit_module(&mut self, module: &Module) {
        module.body.iter().for_each(|item| self.module_item(item));
    }

    fn visit_expr_stmt(&mut self, statement: &ExprStmt) {
        self.expression(statement.expr.reference(), Place::Statement);
    }

    fn visit_expr(&mut self, expr: &Expr) {
        self.expression(expr, Place::Other);
    }
}

impl<F: FnMut(Result<(IsoLiteral<'_>, Option<&Ident>), IsoMistake>)> IsoCalls<F> {
    fn module_item(&mut self, item: &ModuleItem) {
        if let ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(export)) = item
            && let Decl::Var(vars) = export.decl.reference()
            && vars.kind == VarDeclKind::Const
        {
            vars.decls.iter().for_each(|decl| {
                decl.name.visit_with(self);
                if let Some(init) = decl.init.as_deref() {
                    let place = decl
                        .name
                        .as_ident()
                        .map_or(Place::Other, |name| Place::ExportedConstant(name));
                    self.expression(initializer_value(init), place);
                }
            });
        } else {
            item.visit_with(self);
        }
    }

    fn expression(&mut self, expr: &Expr, place: Place<'_>) {
        let Some(literal) = iso_literal(expr, self.context) else {
            expr.visit_children_with(self);
            return;
        };
        if let Expr::Call(call) = expr.unwrap_parens() {
            call.args.visit_with(self);
        }
        match literal {
            Ok(literal) => {
                let mistake = usage_mistake(literal.reference(), place);
                let export = match place {
                    Place::ExportedConstant(name) => name.wrap_some(),
                    Place::Statement | Place::Other => None,
                };
                (self.visit)((literal, export).wrap_ok());
                if let Some(mistake) = mistake {
                    (self.visit)(mistake.wrap_err());
                }
            }
            Err(mistake) => (self.visit)(mistake.wrap_err()),
        }
    }
}

/// A literal needs the right code around it, which depends on its keyword.
fn usage_mistake(literal: &IsoLiteral<'_>, place: Place<'_>) -> Option<IsoMistake> {
    if let CallForm::TaggedTemplate = literal.form {
        return None;
    }
    let arguments = literal.outer_call.map(|call| call.args.as_slice());
    let message = match Keyword::of(literal.text.raw.as_str())? {
        Keyword::Entity => match arguments {
            Some([]) => return None,
            None | Some(_) => {
                "Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>()."
            }
        },
        Keyword::Struct => match (arguments, place) {
            (None, Place::Statement) => return None,
            _ => {
                "Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);"
            }
        },
        Keyword::Enum => match (arguments, place) {
            (None, Place::Statement) => return None,
            _ => {
                "Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name { A, B }`);"
            }
        },
        Keyword::Field => match arguments {
            None | Some([_]) => return None,
            Some(_) => {
                "Invalid iso tag usage. The iso function should be passed exactly one argument."
            }
        },
        Keyword::Fn => return None,
    };
    IsoMistake {
        span: literal.span,
        message,
    }
    .wrap_some()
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

/// Finds the literal of an expression that calls `iso`. `iso` is the context of
/// the name of the function. Returns `None` for any other expression.
pub fn iso_literal(expr: &Expr, iso: SyntaxContext) -> Option<Result<IsoLiteral<'_>, IsoMistake>> {
    if let Expr::Call(outer) = expr.unwrap_parens()
        && let Callee::Expr(callee) = outer.callee.reference()
        && let Some(literal) = uncalled_iso_literal(callee, iso)
    {
        literal
            .map(|literal| IsoLiteral {
                outer_call: outer.wrap_some(),
                ..literal
            })
            .wrap_some()
    } else {
        uncalled_iso_literal(expr, iso)
    }
}

fn uncalled_iso_literal(
    expr: &Expr,
    iso: SyntaxContext,
) -> Option<Result<IsoLiteral<'_>, IsoMistake>> {
    let is_iso = |callee: &Expr| {
        callee
            .unwrap_parens()
            .as_ident()
            .is_some_and(|name| name.sym == "iso" && name.ctxt == iso)
    };
    match expr.unwrap_parens() {
        Expr::Call(call) if call.callee.as_expr().is_some_and(|callee| is_iso(callee)) => {
            let span = call.span;
            argument_text(call.args.as_slice())
                .map(|text| IsoLiteral {
                    span,
                    text,
                    form: CallForm::FunctionCall,
                    outer_call: None,
                })
                .map_err(|message| IsoMistake { span, message })
                .wrap_some()
        }
        Expr::TaggedTpl(tagged) if is_iso(tagged.tag.reference()) => {
            let [text] = tagged.tpl.quasis.as_slice() else {
                return None;
            };
            IsoLiteral {
                span: tagged.span,
                text,
                form: CallForm::TaggedTemplate,
                outer_call: None,
            }
            .wrap_ok()
            .wrap_some()
        }
        _ => None,
    }
}

fn argument_text(arguments: &[ExprOrSpread]) -> Result<&TplElement, &'static str> {
    let [argument] = arguments else {
        return "Iso invocation require one parameter.".wrap_err();
    };
    let Expr::Tpl(template) = argument.expr.unwrap_parens() else {
        return ONLY_TEMPLATES.wrap_err();
    };
    if argument.spread.is_some() {
        return ONLY_TEMPLATES.wrap_err();
    }
    let [text] = template.quasis.as_slice() else {
        return "Substitutions are not allowed in iso fragments.".wrap_err();
    };
    text.wrap_ok()
}

const ONLY_TEMPLATES: &str = "Only template literals are allowed in iso fragments.";
