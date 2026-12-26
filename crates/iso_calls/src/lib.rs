//! Finds the calls of the generated `iso` function in a file, and the mistakes
//! in them.

mod keyword;
mod loadable;
mod parse;

use std::borrow::Cow;
use std::collections::BTreeMap;

use isograph_config::ISOGRAPH_FOLDER;
use prelude::Postfix;
use swc_common::{Span, SyntaxContext};
use swc_ecma_ast::{
    CallExpr, Callee, Decl, Expr, ExprOrSpread, ExprStmt, Module, ModuleDecl, ModuleExportName,
    ModuleItem, Program, TplElement, VarDeclKind,
};
use swc_ecma_visit::{Visit, VisitWith};

use keyword::Keyword;
pub use loadable::{ArtifactPathUnavailable, LoadableHash};
pub use parse::{input, parse_file, parser_panicked, syntax, visit_unmarked_iso_calls};

/// The name of the generated function.
pub const ISO: &str = "iso";

/// The name of the generated file that exports `iso`, without its extension.
pub const ISO_FILE: &str = "iso";

/// A literal in a call of `iso`, such as ``iso(`field Root.x`)(f)``.
pub struct IsoLiteral<'a> {
    /// The call of `iso`, without the outer call.
    pub span: Span,
    pub text: &'a TplElement,
    /// The call of the function that `iso` returns.
    pub outer_call: Option<&'a CallExpr>,
}

/// A call of `iso` that has a literal.
pub enum IsoCall<'a> {
    /// A statement that declares a `struct` or an `enum`.
    Declaration(IsoLiteral<'a>),
    Expression(IsoExpression<'a>),
}

pub struct IsoExpression<'a> {
    pub literal: IsoLiteral<'a>,
    /// The name with which the file exports the value of the call.
    pub export: Option<&'a str>,
}

/// What a correct call of `iso` gives at run time.
pub enum IsoValue<'a> {
    /// The function that compares two values of the entity.
    Entity(Option<&'a Expr>),
    /// The function of the field.
    Field(&'a ExprOrSpread),
    /// The call of the function that `iso` returns.
    Fn(Option<&'a CallExpr>),
}

/// A wrong call or import of `iso`.
pub struct IsoMistake {
    pub span: Span,
    pub message: Cow<'static, str>,
}

/// The message for a literal whose `value` is `None`.
pub const UNKNOWN_KEYWORD: &str =
    "Invalid iso tag usage. Expected 'entity', 'struct', 'enum', 'fn' or 'field'.";

/// Calls `visit` with each literal and each mistake of a program that SWC's
/// `resolver` marked. An expression can have both a literal and a mistake.
/// `unresolved` is the context of a name that no scope of the file defines.
pub fn visit_iso_calls(
    program: &Program,
    unresolved: SyntaxContext,
    mut visit: impl FnMut(Result<IsoCall<'_>, IsoMistake>),
) {
    if let Some(module) = program.as_module() {
        renamed_iso_imports(module).for_each(|mistake| visit(mistake.wrap_err()));
    }
    program.visit_with(&mut IsoCalls {
        context: iso_context(program, unresolved),
        export_names: program.as_module().map_or_else(BTreeMap::new, export_names),
        visit,
    });
}

const DEFAULT_EXPORT: &str = "default";

/// The name with which a module exports a variable. If there are several, the
/// smallest one is used.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ExportName<'a> {
    /// The name of the variable itself.
    Own,
    Other(&'a str),
    Default,
}

impl<'a> ExportName<'a> {
    fn new(variable: &str, name: &'a str) -> Self {
        match name {
            DEFAULT_EXPORT => ExportName::Default,
            name if name == variable => ExportName::Own,
            name => ExportName::Other(name),
        }
    }

    fn as_str(self, variable: &'a str) -> &'a str {
        match self {
            ExportName::Own => variable,
            ExportName::Other(name) => name,
            ExportName::Default => DEFAULT_EXPORT,
        }
    }
}

/// The exported variables of a module. A name that is not an identifier, as in
/// `export { a as "b c" }`, is left out.
fn export_names(module: &Module) -> BTreeMap<&str, ExportName<'_>> {
    let mut names = BTreeMap::new();
    let mut add = |variable, name| {
        names
            .entry(variable)
            .and_modify(|best: &mut ExportName<'_>| *best = (*best).min(name))
            .or_insert(name);
    };
    let declarations = module.body.iter().filter_map(ModuleItem::as_module_decl);
    declarations.for_each(|declaration| match declaration {
        ModuleDecl::ExportDecl(export) => {
            let variables = export
                .decl
                .as_var()
                .into_iter()
                .flat_map(|vars| &vars.decls);
            variables
                .filter_map(|variable| variable.name.as_ident())
                .for_each(|name| add(name.sym.as_ref(), ExportName::Own));
        }
        ModuleDecl::ExportNamed(export) if export.src.is_none() && !export.type_only => {
            let specifiers = export.specifiers.iter().filter_map(|item| item.as_named());
            specifiers
                .filter(|specifier| !specifier.is_type_only)
                .for_each(|specifier| {
                    let exported = specifier.exported.as_ref();
                    if let ModuleExportName::Ident(variable) = specifier.orig.reference()
                        && let ModuleExportName::Ident(name) =
                            exported.unwrap_or(specifier.orig.reference())
                    {
                        let variable = variable.sym.as_ref();
                        add(variable, ExportName::new(variable, name.sym.as_ref()));
                    }
                });
        }
        ModuleDecl::ExportDefaultExpr(export) => {
            if let Expr::Ident(variable) = export.expr.as_ref() {
                add(variable.sym.as_ref(), ExportName::Default);
            }
        }
        _ => {}
    });
    names
}

/// The context of the name `iso` where it is the generated function. That is an
/// import of a value named `iso` from any module, because the generated file can
/// have an alias or be exported again by another file. `unresolved` is the
/// context of a name that no scope of the file defines.
pub fn iso_context(program: &Program, unresolved: SyntaxContext) -> SyntaxContext {
    // A buffer can contain an iso call before its import is written.
    program
        .as_module()
        .and_then(iso_import)
        .unwrap_or(unresolved)
}

fn iso_import(module: &Module) -> Option<SyntaxContext> {
    module.body.iter().find_map(|item| {
        let import = item.as_module_decl()?.as_import()?;
        if import.type_only {
            return None;
        }
        import.specifiers.iter().find_map(|specifier| {
            let named = specifier.as_named()?;
            if !named.is_type_only
                && named.local.sym == ISO
                && named
                    .imported
                    .as_ref()
                    .is_none_or(|name| name.atom().as_ref() == ISO)
            {
                named.local.ctxt.wrap_some()
            } else {
                None
            }
        })
    })
}

/// Another package can export an unrelated function named `iso`, so only an
/// import from the generated file is a mistake.
fn renamed_iso_imports(module: &Module) -> impl Iterator<Item = IsoMistake> + '_ {
    module
        .body
        .iter()
        .filter_map(|item| item.as_module_decl()?.as_import())
        .filter(|import| {
            let source = import.src.value.as_str().unwrap_or_default();
            let mut path = source.rsplit('/');
            !import.type_only
                && (source == "@iso"
                    || matches!(
                        path.next().and_then(|name| name.strip_prefix(ISO_FILE)),
                        Some("" | ".ts" | ".js")
                    ) && path.next() == ISOGRAPH_FOLDER.wrap_some())
        })
        .flat_map(|import| import.specifiers.iter())
        .filter_map(|specifier| specifier.as_named())
        .filter(|named| {
            !named.is_type_only
                && named.local.sym != ISO
                && named
                    .imported
                    .as_ref()
                    .is_some_and(|name| name.atom().as_ref() == ISO)
        })
        .map(|named| IsoMistake {
            span: named.span,
            message: Cow::Borrowed(
                "The iso function cannot be renamed. Import it with `import { iso }`, because Isograph finds its calls by that name.",
            ),
        })
}

struct IsoCalls<'a, F> {
    context: SyntaxContext,
    export_names: BTreeMap<&'a str, ExportName<'a>>,
    visit: F,
}

impl<F: FnMut(Result<IsoCall<'_>, IsoMistake>)> Visit for IsoCalls<'_, F> {
    fn visit_module(&mut self, module: &Module) {
        module.body.iter().for_each(|item| self.module_item(item));
    }

    fn visit_expr_stmt(&mut self, statement: &ExprStmt) {
        if let Some(literal) = iso_declaration(statement, self.context) {
            (self.visit)(IsoCall::Declaration(literal).wrap_ok());
        } else {
            statement.visit_children_with(self);
        }
    }

    fn visit_expr(&mut self, expr: &Expr) {
        self.expression(expr, None);
    }
}

impl<F: FnMut(Result<IsoCall<'_>, IsoMistake>)> IsoCalls<'_, F> {
    fn module_item(&mut self, item: &ModuleItem) {
        if let ModuleItem::ModuleDecl(ModuleDecl::ExportDefaultExpr(export)) = item {
            return self.expression(export.expr.reference(), DEFAULT_EXPORT.wrap_some());
        }
        let export = item.as_module_decl().and_then(ModuleDecl::as_export_decl);
        let declaration = export
            .map(|export| export.decl.reference())
            .or_else(|| item.as_stmt()?.as_decl());
        if let Some(Decl::Var(vars)) = declaration
            && vars.kind == VarDeclKind::Const
        {
            vars.decls.iter().for_each(|decl| {
                decl.name.visit_with(self);
                if let Some(init) = decl.init.as_deref() {
                    let export = decl.name.as_ident().and_then(|name| {
                        let variable = name.sym.as_ref();
                        let export = self.export_names.get(variable)?;
                        export.as_str(variable).wrap_some()
                    });
                    self.expression(init, export);
                }
            });
        } else {
            item.visit_with(self);
        }
    }

    fn expression(&mut self, expr: &Expr, export: Option<&str>) {
        let Some(literal) = iso_literal(expr, self.context) else {
            expr.visit_children_with(self);
            return;
        };
        if let Expr::Call(call) = expr {
            call.args.visit_with(self);
            if let Callee::Expr(callee) = call.callee.reference()
                && let Expr::Call(inner) = callee.as_ref()
            {
                inner.args.visit_with(self);
            }
        }
        match literal {
            Ok(literal) => {
                let mistake = literal.value().and_then(Result::err);
                (self.visit)(IsoCall::Expression(IsoExpression { literal, export }).wrap_ok());
                if let Some(mistake) = mistake {
                    (self.visit)(mistake.wrap_err());
                }
            }
            Err(mistake) => (self.visit)(mistake.wrap_err()),
        }
    }
}

impl<'a> IsoLiteral<'a> {
    /// The value of the call as a part of an expression. Returns `None` if the
    /// text does not start like a declaration. The parser of iso literals
    /// explains the mistake in such a text.
    pub fn value(&self) -> Option<Result<IsoValue<'a>, IsoMistake>> {
        let arguments = self.outer_call.map(|call| call.args.as_slice());
        match Keyword::of(self.text.raw.as_str())? {
            Keyword::Entity => match arguments {
                Some([]) => IsoValue::Entity(None).wrap_ok(),
                Some([equal]) if equal.spread.is_none() => {
                    IsoValue::Entity(equal.expr.as_ref().wrap_some()).wrap_ok()
                }
                None | Some(_) => "Invalid iso tag usage. An entity literal must be called with no argument or with a function that compares two values: iso(`entity Name`)<BackingType>().".wrap_err(),
            },
            Keyword::Struct => "Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);".wrap_err(),
            Keyword::Enum => "Invalid iso tag usage. An enum literal must be a statement like iso(`enum Name { A, B }`);".wrap_err(),
            Keyword::Field => match arguments {
                Some([function]) => IsoValue::Field(function).wrap_ok(),
                None => "Isograph literals must be immediately called, and passed a function".wrap_err(),
                Some(_) => "Invalid iso tag usage. The iso function should be passed exactly one argument.".wrap_err(),
            },
            Keyword::Fn => IsoValue::Fn(self.outer_call).wrap_ok(),
        }
        .map_err(|message| IsoMistake {
            span: self.span,
            message: Cow::Borrowed(message),
        })
        .wrap_some()
    }
}

/// The literal of a statement that declares a `struct` or an `enum`.
pub fn iso_declaration(statement: &ExprStmt, iso: SyntaxContext) -> Option<IsoLiteral<'_>> {
    let literal = iso_literal(statement.expr.reference(), iso)?.ok()?;
    match (literal.outer_call, Keyword::of(literal.text.raw.as_str())?) {
        (None, Keyword::Struct | Keyword::Enum) => literal.wrap_some(),
        _ => None,
    }
}

/// Finds the literal of an expression that calls `iso`. `iso` is the context of
/// the name of the function. Returns `None` for any other expression.
pub fn iso_literal(expr: &Expr, iso: SyntaxContext) -> Option<Result<IsoLiteral<'_>, IsoMistake>> {
    if let Expr::Call(outer) = expr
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
            .as_ident()
            .is_some_and(|name| name.sym == ISO && name.ctxt == iso)
    };
    match expr {
        Expr::Call(call) if call.callee.as_expr().is_some_and(|callee| is_iso(callee)) => {
            let span = call.span;
            argument_text(call.args.as_slice())
                .map(|text| IsoLiteral {
                    span,
                    text,
                    outer_call: None,
                })
                .map_err(|message| IsoMistake {
                    span,
                    message: Cow::Borrowed(message),
                })
                .wrap_some()
        }
        Expr::TaggedTpl(tagged) if is_iso(tagged.tag.reference()) => IsoMistake {
            span: tagged.span,
            message: Cow::Borrowed(
                "You must call the iso function with parentheses. \"iso`...`\" is not supported",
            ),
        }
        .wrap_err()
        .wrap_some(),
        _ => None,
    }
}

fn argument_text(arguments: &[ExprOrSpread]) -> Result<&TplElement, &'static str> {
    let [argument] = arguments else {
        return "Iso invocation require one parameter.".wrap_err();
    };
    let Expr::Tpl(template) = argument.expr.as_ref() else {
        return ONLY_TEMPLATES.wrap_err();
    };
    if argument.spread.is_some() {
        return ONLY_TEMPLATES.wrap_err();
    }
    let [text] = template.quasis.as_slice() else {
        return "Substitutions are not allowed in iso fragments.".wrap_err();
    };
    if trim(text.raw.as_str()).is_empty() {
        return "Expected a declaration. An isograph literal cannot be empty.".wrap_err();
    }
    text.wrap_ok()
}

/// The iso parser also skips a byte order mark.
fn trim(text: &str) -> &str {
    text.trim_matches(|char: char| char.is_whitespace() || char == '\u{feff}')
}

const ONLY_TEMPLATES: &str = "Only template literals are allowed in iso fragments.";
