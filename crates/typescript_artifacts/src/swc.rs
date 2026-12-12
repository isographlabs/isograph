//! The one module that names swc: converts `TypeScriptModule`s into swc nodes and prints them.

use prelude::Postfix;
use swc_common::comments::{Comment, CommentKind, Comments, SingleThreadedComments};
use swc_common::sync::Lrc;
use swc_common::{BytePos, DUMMY_SP, SourceMap, Span, SyntaxContext};
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, ArrowFunctionBody, AssignExpr, AssignOp, AssignTarget, BindingIdent, Bool,
    Decl, EsVersion, ExportDecl, ExportDefaultExpr, Expr, ExprOrSpread, FnDecl, Function,
    FunctionBody, Ident, IdentName, ImportDecl, ImportNamedSpecifier, ImportPhase, KeyValueProp,
    Lit, Module, ModuleDecl, ModuleExportName, ModuleItem, NewExpr, Null, Number, ObjectLit, Param,
    ParenExpr, Pat, Prop, PropName, PropOrSpread, SimpleAssignTarget, Stmt, Str, ThrowStmt,
    TsAsExpr, TsEntityName, TsFnOrConstructorType, TsFnParam, TsFnType, TsKeywordType,
    TsKeywordTypeKind, TsType, TsTypeAliasDecl, TsTypeAnn, TsTypeParam, TsTypeParamDecl,
    TsTypeParamInstantiation, TsTypeRef, TsUnionOrIntersectionType, TsUnionType, VarDecl,
    VarDeclKind, VarDeclarator,
};
use swc_ecma_codegen::text_writer::JsWriter;
use swc_ecma_codegen::{Config, Emitter};

use crate::module::{
    BooleanLiteral, Expression, Import, ImportKind, ThrowingFunction, TypeAlias, TypeParam,
    TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};

/// The text of `module`, two-space indented: its imports, then its items.
pub(crate) fn print(module: &TypeScriptModule) -> String {
    let mut line_comments = LineComments(Vec::new());
    let swc_module = Module {
        span: DUMMY_SP,
        body: module
            .imports
            .iter()
            .map(import)
            .chain(
                module
                    .items
                    .iter()
                    .map(|item| module_item(item, &mut line_comments)),
            )
            .collect(),
        shebang: None,
    };
    let comments = SingleThreadedComments::default();
    line_comments
        .0
        .iter()
        .zip(1..)
        .for_each(|(text, position)| {
            comments.add_leading(
                BytePos(position),
                Comment {
                    kind: CommentKind::Line,
                    span: DUMMY_SP,
                    text: format!(" {text}").into(),
                },
            );
        });
    let source_map: Lrc<SourceMap> = Lrc::default();
    let mut buffer = Vec::new();
    {
        let mut writer = JsWriter::new(source_map.clone(), "\n", &mut buffer, None);
        writer.set_indent_str("  ");
        let mut emitter = Emitter {
            cfg: Config::default().with_target(EsVersion::latest()),
            cm: source_map,
            comments: Some(&comments),
            wr: writer,
        };
        emitter
            .emit_module(swc_module.reference())
            .expect("writing to a Vec does not fail");
    }
    String::from_utf8(buffer).expect("swc_ecma_codegen writes UTF-8")
}

/// The line comments of a module, in the order the conversion reaches them. swc prints a
/// comment above the node whose span starts at the comment's position, so the comment at index
/// `i` is at position `i + 1`, and position 0 is the span of every node without a comment.
struct LineComments(Vec<String>);

impl LineComments {
    /// A span that no other node has, above which swc prints `// <comment>`.
    fn span_below(&mut self, comment: &str) -> Span {
        self.0.push(comment.to_owned());
        let position = BytePos(self.0.len() as u32);
        Span::new(position, position)
    }

    /// `span_below`, or the span of a node without a comment.
    fn span_below_opt(&mut self, comment: Option<&str>) -> Span {
        comment.map_or(DUMMY_SP, |comment| self.span_below(comment))
    }
}

fn import(import: &Import) -> ModuleItem {
    let specifiers = import
        .specifiers
        .iter()
        .map(|specifier| {
            let (local, imported) = match specifier.local.as_ref() {
                Some(local) => (
                    local.as_str(),
                    ModuleExportName::Ident(ident(specifier.imported.as_str())).wrap_some(),
                ),
                None => (specifier.imported.as_str(), None),
            };
            swc_ecma_ast::ImportSpecifier::Named(ImportNamedSpecifier {
                span: DUMMY_SP,
                local: ident(local),
                imported,
                is_type_only: false,
            })
        })
        .collect();
    ModuleItem::ModuleDecl(ModuleDecl::Import(ImportDecl {
        span: DUMMY_SP,
        specifiers,
        src: string(import.from.as_str()).boxed(),
        type_only: match import.kind {
            ImportKind::Type => true,
            ImportKind::Value => false,
        },
        with: None,
        phase: ImportPhase::Evaluation,
    }))
}

fn module_item(item: &TypeScriptItem, comments: &mut LineComments) -> ModuleItem {
    match item {
        TypeScriptItem::TypeAlias(alias) => {
            ModuleItem::Stmt(Stmt::Decl(Decl::TsTypeAlias(type_alias(alias))))
        }
        TypeScriptItem::ExportedThrowingFunction(function) => throwing_function(function),
        TypeScriptItem::NullInitializedLet(name) => ModuleItem::Stmt(Stmt::Decl(Decl::Var(
            VarDecl {
                span: DUMMY_SP,
                ctxt: SyntaxContext::empty(),
                kind: VarDeclKind::Let,
                declare: false,
                decls: VarDeclarator {
                    span: DUMMY_SP,
                    name: Pat::Ident(binding(name)),
                    init: Expr::Lit(Lit::Null(Null { span: DUMMY_SP }))
                        .boxed()
                        .wrap_some(),
                    definite: false,
                }
                .wrap_vec(),
            }
            .boxed(),
        ))),
        TypeScriptItem::ExportDefault(export) => {
            ModuleItem::ModuleDecl(ModuleDecl::ExportDefaultExpr(ExportDefaultExpr {
                span: comments.span_below_opt(export.comment.as_deref()),
                expr: expr(export.expression.reference(), comments),
            }))
        }
    }
}

fn type_alias(alias: &TypeAlias) -> Box<TsTypeAliasDecl> {
    TsTypeAliasDecl {
        span: DUMMY_SP,
        declare: false,
        id: ident(alias.name.as_str()),
        type_params: type_param_decl(alias.type_params.as_slice()),
        type_ann: ts_type(alias.aliased.reference()),
    }
    .boxed()
}

/// `export function <name>(<params>): <type> { throw new Error("<message>"); }`
fn throwing_function(function: &ThrowingFunction) -> ModuleItem {
    let signature = function.signature.reference();
    let throw = Stmt::Throw(ThrowStmt {
        span: DUMMY_SP,
        arg: Expr::New(NewExpr {
            span: DUMMY_SP,
            ctxt: SyntaxContext::empty(),
            callee: Expr::Ident(ident("Error")).boxed(),
            args: ExprOrSpread {
                spread: None,
                expr: Expr::Lit(Lit::Str(string(function.message.as_str()))).boxed(),
            }
            .wrap_vec()
            .wrap_some(),
            type_args: None,
        })
        .boxed(),
    });
    ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(ExportDecl {
        span: DUMMY_SP,
        decl: Decl::Fn(FnDecl {
            ident: ident(signature.name.as_str()),
            declare: false,
            function: Function {
                params: signature
                    .params
                    .iter()
                    .map(|param| Param {
                        span: DUMMY_SP,
                        decorators: Vec::new(),
                        pat: Pat::Ident(binding(param)),
                    })
                    .collect(),
                decorators: Vec::new(),
                span: DUMMY_SP,
                ctxt: SyntaxContext::empty(),
                body: FunctionBody {
                    span: DUMMY_SP,
                    stmts: throw.wrap_vec(),
                }
                .wrap_some(),
                is_generator: false,
                is_async: false,
                type_params: None,
                return_type: type_annotation(signature.return_type.reference()).wrap_some(),
                this_param: None,
            }
            .boxed(),
        }),
    }))
}

fn ts_type(ty: &TypeScriptType) -> Box<TsType> {
    match ty {
        TypeScriptType::Keyword(keyword) => TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: match keyword {
                TypeScriptKeyword::String => TsKeywordTypeKind::TsStringKeyword,
                TypeScriptKeyword::Any => TsKeywordTypeKind::TsAnyKeyword,
                TypeScriptKeyword::Null => TsKeywordTypeKind::TsNullKeyword,
            },
        }),
        TypeScriptType::Reference(reference) => TsType::TsTypeRef(TsTypeRef {
            span: DUMMY_SP,
            type_name: TsEntityName::Ident(ident(reference.name.as_str())),
            type_params: type_args(reference.args.as_slice()),
        }),
        TypeScriptType::Function(function) => {
            TsType::TsFnOrConstructorType(TsFnOrConstructorType::TsFnType(TsFnType {
                span: DUMMY_SP,
                params: function
                    .params
                    .iter()
                    .map(|param| TsFnParam::Ident(binding(param)))
                    .collect(),
                type_params: type_param_decl(function.type_params.as_slice()),
                type_ann: type_annotation(function.return_type.reference()),
            }))
        }
        TypeScriptType::Union(types) => {
            TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(TsUnionType {
                span: DUMMY_SP,
                types: types.iter().map(ts_type).collect(),
            }))
        }
    }
    .boxed()
}

fn expr(expression: &Expression, comments: &mut LineComments) -> Box<Expr> {
    expr_at(expression, DUMMY_SP, comments)
}

/// `expression`, whose outermost node has `span`.
fn expr_at(expression: &Expression, span: Span, comments: &mut LineComments) -> Box<Expr> {
    match expression {
        Expression::Identifier(name) => Expr::Ident(Ident::new_no_ctxt(name.as_str().into(), span)),
        Expression::String(value) => Expr::Lit(Lit::Str(Str {
            span,
            value: value.as_str().into(),
            raw: None,
        })),
        Expression::Number(value) => Expr::Lit(Lit::Num(Number {
            span,
            ..number(*value)
        })),
        Expression::Boolean(value) => Expr::Lit(Lit::Bool(Bool {
            span,
            value: match value {
                BooleanLiteral::True => true,
                BooleanLiteral::False => false,
            },
        })),
        Expression::Null => Expr::Lit(Lit::Null(Null { span })),
        Expression::Array(elements) => Expr::Array(ArrayLit {
            span,
            elems: elements
                .iter()
                .map(|element| {
                    ExprOrSpread {
                        spread: None,
                        expr: expr_at(
                            element.value.reference(),
                            comments.span_below_opt(element.comment.as_deref()),
                            comments,
                        ),
                    }
                    .wrap_some()
                })
                .collect(),
        }),
        Expression::Object(properties) => Expr::Object(ObjectLit {
            span,
            props: properties
                .iter()
                .map(|property| {
                    PropOrSpread::Prop(
                        Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(IdentName::new(
                                property.name.as_str().into(),
                                comments.span_below_opt(property.comment.as_deref()),
                            )),
                            value: expr(property.value.reference(), comments),
                        })
                        .boxed(),
                    )
                })
                .collect(),
        }),
        Expression::As(as_expression) => Expr::TsAs(TsAsExpr {
            span,
            expr: expr(as_expression.expression.reference(), comments),
            type_ann: ts_type(as_expression.type_.reference()),
        }),
        Expression::Arrow(arrow) => Expr::Arrow(ArrowExpr {
            span,
            ctxt: SyntaxContext::empty(),
            params: arrow
                .params
                .iter()
                .map(|param| Pat::Ident(binding(param)))
                .collect(),
            body: ArrowFunctionBody::Expr(expr(arrow.body.reference(), comments)).boxed(),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: arrow.return_type.as_ref().map(type_annotation),
        }),
        Expression::NullishAssign(assign) => Expr::Paren(ParenExpr {
            span,
            expr: Expr::Assign(AssignExpr {
                span: DUMMY_SP,
                op: AssignOp::NullishAssign,
                left: AssignTarget::Simple(SimpleAssignTarget::Ident(BindingIdent {
                    id: ident(assign.target.as_str()),
                    type_ann: None,
                })),
                right: expr(assign.value.reference(), comments),
            })
            .boxed(),
        }),
    }
    .boxed()
}

fn type_args(args: &[TypeScriptType]) -> Option<Box<TsTypeParamInstantiation>> {
    if args.is_empty() {
        return None;
    }
    TsTypeParamInstantiation {
        span: DUMMY_SP,
        params: args.iter().map(ts_type).collect(),
    }
    .boxed()
    .wrap_some()
}

fn type_param_decl(params: &[TypeParam]) -> Option<Box<TsTypeParamDecl>> {
    if params.is_empty() {
        return None;
    }
    TsTypeParamDecl {
        span: DUMMY_SP,
        params: params
            .iter()
            .map(|param| TsTypeParam {
                span: DUMMY_SP,
                name: ident(param.0.as_str()),
                is_in: false,
                is_out: false,
                is_const: false,
                constraint: None,
                default: None,
            })
            .collect(),
    }
    .boxed()
    .wrap_some()
}

fn binding(param: &TypedName) -> BindingIdent {
    BindingIdent {
        id: ident(param.name.as_str()),
        type_ann: type_annotation(param.type_.reference()).wrap_some(),
    }
}

fn type_annotation(ty: &TypeScriptType) -> Box<TsTypeAnn> {
    TsTypeAnn {
        span: DUMMY_SP,
        type_ann: ts_type(ty),
    }
    .boxed()
}

fn ident(name: &str) -> Ident {
    Ident::new_no_ctxt(name.into(), DUMMY_SP)
}

fn string(value: &str) -> Str {
    Str {
        span: DUMMY_SP,
        value: value.into(),
        raw: None,
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "a value index is far below 2^52"
)]
fn number(value: usize) -> Number {
    Number {
        span: DUMMY_SP,
        value: value as f64,
        raw: None,
    }
}
