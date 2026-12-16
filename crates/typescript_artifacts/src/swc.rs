//! The one module that names swc: converts `TypeScriptModule`s into swc nodes and prints them.

use prelude::Postfix;
use swc_common::sync::Lrc;
use swc_common::{DUMMY_SP, SourceMap, SyntaxContext};
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, ArrowFunctionBody, AssignExpr, AssignOp, AssignTarget, BindingIdent, Bool,
    CallExpr, Callee, Decl, EsVersion, ExportDecl, ExportDefaultExpr, Expr, ExprOrSpread, FnDecl,
    Function, FunctionBody, Ident, IdentName, ImportDecl, ImportDefaultSpecifier,
    ImportNamedSpecifier, ImportPhase, KeyValueProp, Lit, Module, ModuleDecl, ModuleExportName,
    ModuleItem, NewExpr, Null, Number, ObjectLit, Param, ParenExpr, Pat, Prop, PropName,
    PropOrSpread, SimpleAssignTarget, Stmt, Str, ThrowStmt, TsAsExpr, TsEntityName,
    TsFnOrConstructorType, TsFnParam, TsFnType, TsIndexedAccessType, TsKeywordType,
    TsKeywordTypeKind, TsLit, TsLitType, TsPropertySignature, TsQualifiedName, TsType,
    TsTypeAliasDecl, TsTypeAnn, TsTypeElement, TsTypeLit, TsTypeParam, TsTypeParamDecl,
    TsTypeParamInstantiation, TsTypeQuery, TsTypeQueryExpr, TsTypeRef, TsUnionOrIntersectionType,
    TsUnionType, VarDecl, VarDeclKind, VarDeclarator,
};
use swc_ecma_codegen::text_writer::JsWriter;
use swc_ecma_codegen::{Config, Emitter};

use crate::module::{
    BooleanLiteral, DeclaredConst, Expression, Import, ImportClause, ImportKind, ThrowingFunction,
    TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType,
    TypedName,
};

/// The text of `module`, two-space indented.
pub(crate) fn print(module: &TypeScriptModule) -> String {
    let swc_module = Module {
        span: DUMMY_SP,
        body: module
            .imports
            .iter()
            .map(import)
            .chain(module.items.iter().map(module_item))
            .collect(),
        shebang: None,
    };
    let source_map: Lrc<SourceMap> = Lrc::default();
    let mut buffer = Vec::new();
    {
        let mut writer = JsWriter::new(source_map.clone(), "\n", &mut buffer, None);
        writer.set_indent_str("  ");
        let mut emitter = Emitter {
            cfg: Config::default().with_target(EsVersion::latest()),
            cm: source_map,
            comments: None,
            wr: writer,
        };
        emitter
            .emit_module(swc_module.reference())
            .expect("writing to a Vec does not fail");
    }
    String::from_utf8(buffer).expect("swc_ecma_codegen writes UTF-8")
}

fn import(import: &Import) -> ModuleItem {
    let specifiers = match import.clause.reference() {
        ImportClause::Default(local) => {
            swc_ecma_ast::ImportSpecifier::Default(ImportDefaultSpecifier {
                span: DUMMY_SP,
                local: ident(local.as_str()),
            })
            .wrap_vec()
        }
        ImportClause::Named(specifiers) => specifiers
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
            .collect(),
    };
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

fn module_item(item: &TypeScriptItem) -> ModuleItem {
    match item {
        TypeScriptItem::TypeAlias(alias) => {
            ModuleItem::Stmt(Stmt::Decl(Decl::TsTypeAlias(type_alias(alias))))
        }
        TypeScriptItem::ExportedTypeAlias(alias) => exported(Decl::TsTypeAlias(type_alias(alias))),
        TypeScriptItem::DeclaredConst(declared) => {
            ModuleItem::Stmt(Stmt::Decl(declared_const(declared)))
        }
        TypeScriptItem::ExportedDeclaredConst(declared) => exported(declared_const(declared)),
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
        TypeScriptItem::ExportDefault(expression) => {
            ModuleItem::ModuleDecl(ModuleDecl::ExportDefaultExpr(ExportDefaultExpr {
                span: DUMMY_SP,
                expr: expr(expression),
            }))
        }
    }
}

fn exported(decl: Decl) -> ModuleItem {
    ModuleItem::ModuleDecl(ModuleDecl::ExportDecl(ExportDecl {
        span: DUMMY_SP,
        decl,
    }))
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

/// `declare const <name>: <type>;`
fn declared_const(declared: &DeclaredConst) -> Decl {
    Decl::Var(
        VarDecl {
            span: DUMMY_SP,
            ctxt: SyntaxContext::empty(),
            kind: VarDeclKind::Const,
            declare: true,
            decls: VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(BindingIdent {
                    id: ident(declared.name.as_str()),
                    type_ann: type_annotation(declared.type_.reference()).wrap_some(),
                }),
                init: None,
                definite: false,
            }
            .wrap_vec(),
        }
        .boxed(),
    )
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
                TypeScriptKeyword::Unknown => TsKeywordTypeKind::TsUnknownKeyword,
                TypeScriptKeyword::Never => TsKeywordTypeKind::TsNeverKeyword,
                TypeScriptKeyword::Object => TsKeywordTypeKind::TsObjectKeyword,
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
        TypeScriptType::Object(properties) => TsType::TsTypeLit(TsTypeLit {
            span: DUMMY_SP,
            members: properties
                .iter()
                .map(|property| {
                    TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: true,
                        key: Expr::Ident(ident(property.name.as_str())).boxed(),
                        computed: false,
                        optional: false,
                        type_ann: type_annotation(property.type_.reference()).wrap_some(),
                    })
                })
                .collect(),
        }),
        TypeScriptType::TypeofQuery(query) => TsType::TsTypeQuery(TsTypeQuery {
            span: DUMMY_SP,
            expr_name: TsTypeQueryExpr::TsEntityName(query.rest.iter().fold(
                TsEntityName::Ident(ident(query.first.as_str())),
                |left, right| {
                    TsEntityName::TsQualifiedName(
                        TsQualifiedName {
                            span: DUMMY_SP,
                            left,
                            right: IdentName::new(right.as_str().into(), DUMMY_SP),
                        }
                        .boxed(),
                    )
                },
            )),
            type_args: type_args(query.args.as_slice()),
        }),
        TypeScriptType::IndexedAccess(access) => TsType::TsIndexedAccessType(TsIndexedAccessType {
            span: DUMMY_SP,
            readonly: false,
            obj_type: ts_type(access.object.reference()),
            index_type: TsType::TsLitType(TsLitType {
                span: DUMMY_SP,
                lit: TsLit::Number(number(access.index)),
            })
            .boxed(),
        }),
    }
    .boxed()
}

fn expr(expression: &Expression) -> Box<Expr> {
    match expression {
        Expression::Identifier(name) => Expr::Ident(ident(name.as_str())),
        Expression::String(value) => Expr::Lit(Lit::Str(string(value.as_str()))),
        Expression::Number(value) => Expr::Lit(Lit::Num(number(*value))),
        Expression::Boolean(value) => Expr::Lit(Lit::Bool(Bool {
            span: DUMMY_SP,
            value: match value {
                BooleanLiteral::True => true,
                BooleanLiteral::False => false,
            },
        })),
        Expression::Null => Expr::Lit(Lit::Null(Null { span: DUMMY_SP })),
        Expression::Array(elements) => Expr::Array(ArrayLit {
            span: DUMMY_SP,
            elems: elements
                .iter()
                .map(|element| {
                    ExprOrSpread {
                        spread: None,
                        expr: expr(element),
                    }
                    .wrap_some()
                })
                .collect(),
        }),
        Expression::Object(properties) => Expr::Object(ObjectLit {
            span: DUMMY_SP,
            props: properties
                .iter()
                .map(|property| {
                    PropOrSpread::Prop(
                        Prop::KeyValue(KeyValueProp {
                            key: PropName::Ident(IdentName::new(
                                property.name.as_str().into(),
                                DUMMY_SP,
                            )),
                            value: expr(property.value.reference()),
                        })
                        .boxed(),
                    )
                })
                .collect(),
        }),
        Expression::As(as_expression) => Expr::TsAs(TsAsExpr {
            span: DUMMY_SP,
            expr: expr(as_expression.expression.reference()),
            type_ann: ts_type(as_expression.type_.reference()),
        }),
        Expression::Call(call) => Expr::Call(CallExpr {
            span: DUMMY_SP,
            ctxt: SyntaxContext::empty(),
            callee: Callee::Expr(expr(call.callee.reference())),
            args: call
                .args
                .iter()
                .map(|arg| ExprOrSpread {
                    spread: None,
                    expr: expr(arg),
                })
                .collect(),
            type_args: None,
        }),
        Expression::Arrow(arrow) => Expr::Arrow(ArrowExpr {
            span: DUMMY_SP,
            ctxt: SyntaxContext::empty(),
            params: arrow
                .params
                .iter()
                .map(|param| Pat::Ident(binding(param)))
                .collect(),
            body: ArrowFunctionBody::Expr(expr(arrow.body.reference())).boxed(),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: arrow.return_type.as_ref().map(type_annotation),
        }),
        Expression::NullishAssign(assign) => Expr::Paren(ParenExpr {
            span: DUMMY_SP,
            expr: Expr::Assign(AssignExpr {
                span: DUMMY_SP,
                op: AssignOp::NullishAssign,
                left: AssignTarget::Simple(SimpleAssignTarget::Ident(BindingIdent {
                    id: ident(assign.target.as_str()),
                    type_ann: None,
                })),
                right: expr(assign.value.reference()),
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
    reason = "a value index or a tuple index is far below 2^52"
)]
fn number(value: usize) -> Number {
    Number {
        span: DUMMY_SP,
        value: value as f64,
        raw: None,
    }
}
