//! The one module that names swc: converts `TypeScriptModule`s into swc nodes and prints them.

use prelude::Postfix;
use swc_common::sync::Lrc;
use swc_common::{DUMMY_SP, SourceMap, SyntaxContext};
use swc_ecma_ast::{
    BindingIdent, Decl, EsVersion, ExportDecl, Expr, ExprOrSpread, FnDecl, Function, FunctionBody,
    Ident, Lit, Module, ModuleDecl, ModuleItem, NewExpr, Param, Pat, Stmt, Str, ThrowStmt,
    TsEntityName, TsFnOrConstructorType, TsFnParam, TsFnType, TsKeywordType, TsKeywordTypeKind,
    TsType, TsTypeAliasDecl, TsTypeAnn, TsTypeParam, TsTypeParamDecl, TsTypeParamInstantiation,
    TsTypeRef,
};
use swc_ecma_codegen::text_writer::JsWriter;
use swc_ecma_codegen::{Config, Emitter};

use crate::module::{
    FunctionParam, ThrowingFunction, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword,
    TypeScriptModule, TypeScriptType,
};

/// The text of `module`, two-space indented.
pub(crate) fn print(module: &TypeScriptModule) -> String {
    let swc_module = Module {
        span: DUMMY_SP,
        body: module.items.iter().map(module_item).collect(),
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

fn module_item(item: &TypeScriptItem) -> ModuleItem {
    match item {
        TypeScriptItem::TypeAlias(alias) => {
            ModuleItem::Stmt(Stmt::Decl(Decl::TsTypeAlias(type_alias(alias))))
        }
        TypeScriptItem::ExportedThrowingFunction(function) => throwing_function(function),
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

fn binding(param: &FunctionParam) -> BindingIdent {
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
