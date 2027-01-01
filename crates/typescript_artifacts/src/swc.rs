#[cfg(test)]
mod swc_tests;
mod type_aliases;

use common_lang_types::{DescriptionValue, Diagnostic, DiagnosticResult};
use intern::Lookup;
use isograph_parser::Boolean;
use prelude::Postfix;
use swc_common::sync::Lrc;
use swc_common::{DUMMY_SP, SourceMap, SyntaxContext};
use swc_ecma_ast::{
    ArrayLit, ArrowExpr, ArrowFunctionBody, AssignExpr, AssignOp, AssignTarget, BindingIdent, Bool,
    CallExpr, Callee, Decl, EsVersion, ExportDecl, ExportDefaultExpr, ExportNamedSpecifier,
    ExportSpecifier, Expr, ExprOrSpread, FnDecl, Function, FunctionBody, Ident, IdentName,
    ImportDecl, ImportDefaultSpecifier, ImportNamedSpecifier, ImportPhase, KeyValueProp, Lit,
    Module, ModuleDecl, ModuleExportName, ModuleItem, NamedExport, NewExpr, Null, Number,
    ObjectLit, Param, ParenExpr, Pat, Prop, PropName, PropOrSpread, RestPat, SimpleAssignTarget,
    Stmt, Str, ThrowStmt, TplElement, TsAsExpr, TsConditionalType, TsEntityName,
    TsFnOrConstructorType, TsFnParam, TsFnType, TsIndexedAccessType, TsInferType,
    TsIntersectionType, TsKeywordType, TsKeywordTypeKind, TsLit, TsLitType, TsParenthesizedType,
    TsPropertySignature, TsQualifiedName, TsSatisfiesExpr, TsTplLitType, TsTupleElement,
    TsTupleType, TsType, TsTypeAliasDecl, TsTypeAnn, TsTypeElement, TsTypeLit, TsTypeOperator,
    TsTypeOperatorOp, TsTypeParam, TsTypeParamDecl, TsTypeParamInstantiation, TsTypeQuery,
    TsTypeQueryExpr, TsTypeRef, TsUnionOrIntersectionType, TsUnionType, UnaryExpr, UnaryOp,
    VarDecl, VarDeclKind, VarDeclarator,
};
use swc_ecma_codegen::text_writer::JsWriter;
use swc_ecma_codegen::{Config, Emitter, Node};
use swc_ecma_visit::{VisitMut, VisitMutWith};

use crate::generated_names::GeneratedFile;
use crate::identifier::{Identifier, PropertyName};
use crate::module::{
    Const, Expression, FunctionSignature, Import, ImportClause, ImportKind, MemberKey,
    ThrowingFunction, TypeAlias, TypeParam, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType, TypedName,
};

pub(crate) fn print(module: &mut TypeScriptModule) -> DiagnosticResult<String> {
    let path = GeneratedFile::Module(module.file).path()?;
    let mut body = module
        .items
        .iter()
        .flat_map(module_item)
        .collect::<Vec<_>>();
    let aliases =
        type_aliases::extract_shared_types(body.as_mut_slice(), &mut module.imports.names)?;
    let swc_module = Module {
        span: DUMMY_SP,
        body: module
            .imports
            .statements
            .iter()
            .map(import)
            .chain(aliases)
            .chain(body)
            .collect(),
        shebang: None,
    };
    emitted(swc_module.reference()).map_err(|error| {
        Diagnostic::new(
            format!(
                "The generated artifact `{}` could not be printed: {error}",
                path.as_str()
            ),
            None,
        )
    })
}

pub(crate) fn type_text(type_: &TypeScriptType) -> DiagnosticResult<String> {
    let mut type_ = ts_type(type_);
    type_.visit_mut_with(&mut RemoveDescriptions);
    emitted(type_.reference())
        .map_err(|error| Diagnostic::new(format!("A type could not be printed: {error}"), None))
}

/// Removes the comments of `member_head`, which end with a line break.
struct RemoveDescriptions;

impl VisitMut for RemoveDescriptions {
    fn visit_mut_ident(&mut self, name: &mut Ident) {
        if let Some((_, head)) = name.sym.rsplit_once('\n') {
            name.sym = head.to();
        }
    }
}

fn emitted(node: &impl Node) -> std::io::Result<String> {
    let source_map = Lrc::<SourceMap>::default();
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
        node.emit_with(&mut emitter)?;
    }
    String::from_utf8(buffer).map_err(std::io::Error::other)
}

fn import(import: &Import) -> ModuleItem {
    let specifiers = match import.clause.reference() {
        ImportClause::Default(local) => {
            swc_ecma_ast::ImportSpecifier::Default(ImportDefaultSpecifier {
                span: DUMMY_SP,
                local: ident(local.dereference()),
            })
            .wrap_vec()
        }
        ImportClause::Named(specifiers) => specifiers
            .iter()
            .map(|(local, imported)| {
                swc_ecma_ast::ImportSpecifier::Named(ImportNamedSpecifier {
                    span: DUMMY_SP,
                    local: ident(local.dereference()),
                    imported: if imported.as_str() == local.as_str() {
                        None
                    } else {
                        ModuleExportName::Ident(Ident::new_no_ctxt(
                            imported.as_str().to(),
                            DUMMY_SP,
                        ))
                        .wrap_some()
                    },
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

fn ident(name: Identifier) -> Ident {
    Ident::new_no_ctxt(name.as_str().to(), DUMMY_SP)
}

fn ident_name(name: PropertyName) -> IdentName {
    IdentName::new(name.as_str().to(), DUMMY_SP)
}

fn string(value: &str) -> Str {
    Str {
        span: DUMMY_SP,
        value: value.to(),
        raw: None,
    }
}

fn module_item(item: &TypeScriptItem) -> impl Iterator<Item = ModuleItem> {
    let (first, export) = match item {
        TypeScriptItem::ExportedTypeAlias(alias) => {
            (exported(Decl::TsTypeAlias(type_alias(alias))), None)
        }
        TypeScriptItem::RenamedTypeAlias(renamed) => {
            let export = ModuleItem::ModuleDecl(ModuleDecl::ExportNamed(NamedExport {
                span: DUMMY_SP,
                specifiers: ExportSpecifier::Named(ExportNamedSpecifier {
                    span: DUMMY_SP,
                    orig: ModuleExportName::Ident(ident(renamed.alias.name)),
                    exported: ModuleExportName::Ident(ident_name(renamed.exported).to())
                        .wrap_some(),
                    is_type_only: false,
                })
                .wrap_vec(),
                src: None,
                type_only: true,
                with: None,
            }));
            let declaration = ModuleItem::Stmt(Stmt::Decl(Decl::TsTypeAlias(type_alias(
                renamed.alias.reference(),
            ))));
            (declaration, export.wrap_some())
        }
        TypeScriptItem::ExportedDeclaredFunction(signature) => (
            exported(Decl::Fn(function_decl(signature, FunctionKind::Declared))),
            None,
        ),
        TypeScriptItem::ExportedFunctionOverload(signature) => (
            exported(Decl::Fn(function_decl(signature, FunctionKind::Overload))),
            None,
        ),
        TypeScriptItem::ExportedThrowingFunction(function) => (throwing_function(function), None),
        TypeScriptItem::DeclaredConst(name) => {
            (variable(binding(name), VariableKind::DeclaredConst), None)
        }
        TypeScriptItem::NullInitializedLet(name) => (
            variable(binding(name), VariableKind::NullInitializedLet),
            None,
        ),
        TypeScriptItem::Const(Const { name, value }) => {
            let name = BindingIdent::from(ident(name.dereference()));
            (variable(name, VariableKind::Const(expr(value))), None)
        }
        TypeScriptItem::ExportDefault(expression) => (
            ModuleItem::ModuleDecl(ModuleDecl::ExportDefaultExpr(ExportDefaultExpr {
                span: DUMMY_SP,
                expr: expr(expression),
            })),
            None,
        ),
    };
    std::iter::once(first).chain(export)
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
        id: ident(alias.name),
        type_params: type_param_decl(alias.type_params.as_slice()),
        type_ann: ts_type(alias.aliased.reference()),
    }
    .boxed()
}

/// SWC emits type operands without adding parentheses.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum TypePrecedence {
    Conditional,
    Function,
    Union,
    Intersection,
    TypeOperator,
    Postfix,
}

fn type_operand(ty: &TypeScriptType, minimum: TypePrecedence) -> Box<TsType> {
    let precedence = match ty {
        TypeScriptType::Conditional(_) => TypePrecedence::Conditional,
        TypeScriptType::Function(_) => TypePrecedence::Function,
        TypeScriptType::Union(_) => TypePrecedence::Union,
        TypeScriptType::Intersection(_) => TypePrecedence::Intersection,
        TypeScriptType::Tuple(_)
        | TypeScriptType::UnlabelledTuple(_)
        | TypeScriptType::TypeofQuery(_)
        | TypeScriptType::Infer(_) => TypePrecedence::TypeOperator,
        TypeScriptType::Keyword(_)
        | TypeScriptType::Reference(_)
        | TypeScriptType::StringLiteral(_)
        | TypeScriptType::NumberLiteral(_)
        | TypeScriptType::TemplateLiteral(_)
        | TypeScriptType::Object(_)
        | TypeScriptType::IndexedAccess(_) => TypePrecedence::Postfix,
    };
    let type_ann = ts_type(ty);
    if precedence < minimum {
        TsType::TsParenthesizedType(TsParenthesizedType {
            span: DUMMY_SP,
            type_ann,
        })
        .boxed()
    } else {
        type_ann
    }
}

fn ts_type(ty: &TypeScriptType) -> Box<TsType> {
    match ty {
        TypeScriptType::Keyword(keyword) => TsType::TsKeywordType(TsKeywordType {
            span: DUMMY_SP,
            kind: match keyword {
                TypeScriptKeyword::Any => TsKeywordTypeKind::TsAnyKeyword,
                TypeScriptKeyword::Number => TsKeywordTypeKind::TsNumberKeyword,
                TypeScriptKeyword::Boolean => TsKeywordTypeKind::TsBooleanKeyword,
                TypeScriptKeyword::String => TsKeywordTypeKind::TsStringKeyword,
                TypeScriptKeyword::Null => TsKeywordTypeKind::TsNullKeyword,
                TypeScriptKeyword::Unknown => TsKeywordTypeKind::TsUnknownKeyword,
                TypeScriptKeyword::Void => TsKeywordTypeKind::TsVoidKeyword,
                TypeScriptKeyword::Never => TsKeywordTypeKind::TsNeverKeyword,
            },
        }),
        TypeScriptType::Reference(reference) => TsType::TsTypeRef(TsTypeRef {
            span: DUMMY_SP,
            type_name: TsEntityName::Ident(ident(reference.name)),
            type_params: type_args(reference.args.as_slice()),
        }),
        TypeScriptType::StringLiteral(text) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Str(string(text.as_str())),
        }),
        TypeScriptType::NumberLiteral(value) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Number(number(value.dereference())),
        }),
        TypeScriptType::Infer(name) => TsType::TsInferType(TsInferType {
            span: DUMMY_SP,
            type_param: type_param(name.dereference(), None),
        }),
        TypeScriptType::TemplateLiteral(raw) => TsType::TsLitType(TsLitType {
            span: DUMMY_SP,
            lit: TsLit::Tpl(TsTplLitType {
                span: DUMMY_SP,
                types: Vec::new(),
                quasis: TplElement {
                    span: DUMMY_SP,
                    tail: true,
                    cooked: None,
                    raw: raw.as_str().to(),
                }
                .wrap_vec(),
            }),
        }),
        TypeScriptType::Intersection(types) => TsType::TsUnionOrIntersectionType(
            TsUnionOrIntersectionType::TsIntersectionType(TsIntersectionType {
                span: DUMMY_SP,
                types: types
                    .iter()
                    .map(|operand| type_operand(operand, TypePrecedence::Intersection))
                    .collect(),
            }),
        ),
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
        TypeScriptType::Conditional(conditional) => TsType::TsConditionalType(TsConditionalType {
            span: DUMMY_SP,
            check_type: type_operand(conditional.check.reference(), TypePrecedence::Union),
            extends_type: type_operand(conditional.extends.reference(), TypePrecedence::Union),
            true_type: ts_type(conditional.true_type.reference()),
            false_type: ts_type(conditional.false_type.reference()),
        }),
        TypeScriptType::Union(types) => {
            TsType::TsUnionOrIntersectionType(TsUnionOrIntersectionType::TsUnionType(TsUnionType {
                span: DUMMY_SP,
                types: types
                    .iter()
                    .map(|operand| type_operand(operand, TypePrecedence::Union))
                    .collect(),
            }))
        }
        TypeScriptType::Object(members) => TsType::TsTypeLit(TsTypeLit {
            span: DUMMY_SP,
            members: members
                .iter()
                .map(|(key, member)| {
                    TsTypeElement::TsPropertySignature(TsPropertySignature {
                        span: DUMMY_SP,
                        readonly: false,
                        key: Expr::Ident(member_head(key.dereference(), member.description))
                            .boxed(),
                        computed: false,
                        optional: false,
                        type_ann: type_annotation(member.type_.reference()).wrap_some(),
                    })
                })
                .collect(),
        }),
        TypeScriptType::TypeofQuery(query) => TsType::TsTypeQuery(TsTypeQuery {
            span: DUMMY_SP,
            expr_name: TsTypeQueryExpr::TsEntityName(query.rest.iter().fold(
                TsEntityName::Ident(ident(query.first)),
                |left, right| {
                    TsEntityName::TsQualifiedName(
                        TsQualifiedName {
                            span: DUMMY_SP,
                            left,
                            right: ident_name(right.dereference()),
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
            obj_type: type_operand(access.object.reference(), TypePrecedence::Postfix),
            index_type: ts_type(access.index.reference()),
        }),
        TypeScriptType::Tuple(members) => TsType::TsTypeOperator(TsTypeOperator {
            span: DUMMY_SP,
            op: TsTypeOperatorOp::ReadOnly,
            type_ann: TsType::TsTupleType(TsTupleType {
                span: DUMMY_SP,
                elem_types: members
                    .iter()
                    .map(|member| TsTupleElement {
                        span: DUMMY_SP,
                        label: Pat::Ident(ident(member.name).to()).wrap_some(),
                        ty: ts_type(member.type_.reference()),
                    })
                    .collect(),
            })
            .boxed(),
        }),
        TypeScriptType::UnlabelledTuple(types) => TsType::TsTypeOperator(TsTypeOperator {
            span: DUMMY_SP,
            op: TsTypeOperatorOp::ReadOnly,
            type_ann: TsType::TsTupleType(TsTupleType {
                span: DUMMY_SP,
                elem_types: types
                    .iter()
                    .map(|type_| TsTupleElement {
                        span: DUMMY_SP,
                        label: None,
                        ty: ts_type(type_),
                    })
                    .collect(),
            })
            .boxed(),
        }),
    }
    .boxed()
}

/// The text in front of the `:` of a member, as one identifier. SWC prints an
/// identifier unchanged, but it prints no line break after a block comment.
/// `extract_shared_types` compares the text, so equal members share a type.
fn member_head(key: MemberKey, description: Option<DescriptionValue>) -> Ident {
    let comment = description.map_or_else(String::new, js_doc);
    let head = match key {
        MemberKey::Named(property) => format!("{comment}readonly {}", property.as_str()),
        MemberKey::Computed(key) => format!("{comment}readonly [{}]", key.as_str()),
    };
    Ident::new_no_ctxt(head.to(), DUMMY_SP)
}

fn js_doc(description: DescriptionValue) -> String {
    // `*/` ends a comment, and an `@` after whitespace starts a JSDoc tag.
    // Markdown does not show the `\` in front of `/` or `@`.
    let text = description
        .lookup()
        .replace("*/", "*\\/")
        .split_inclusive(char::is_whitespace)
        .flat_map(|word| [if word.starts_with('@') { "\\" } else { "" }, word])
        .collect::<String>();
    if text.contains('\n') {
        format!("/**\n * {}\n */\n", text.replace('\n', "\n * "))
    } else {
        format!("/** {text} */\n")
    }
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

fn type_annotation(ty: &TypeScriptType) -> Box<TsTypeAnn> {
    TsTypeAnn {
        span: DUMMY_SP,
        type_ann: ts_type(ty),
    }
    .boxed()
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

fn number_text(text: &str) -> Number {
    Number {
        span: DUMMY_SP,
        value: text
            .parse()
            .expect("the lexer reads a number as text that f64::from_str accepts"),
        raw: text.to_owned().wrap_some().map(Postfix::to),
    }
}

fn boolean(value: Boolean) -> Bool {
    Bool {
        span: DUMMY_SP,
        value: match value {
            Boolean::True => true,
            Boolean::False => false,
        },
    }
}

enum VariableKind {
    DeclaredConst,
    NullInitializedLet,
    Const(Box<Expr>),
}

fn variable(name: BindingIdent, variable: VariableKind) -> ModuleItem {
    let (kind, declare, init) = match variable {
        VariableKind::DeclaredConst => (VarDeclKind::Const, true, None),
        VariableKind::NullInitializedLet => (
            VarDeclKind::Let,
            false,
            Expr::Lit(Lit::Null(Null { span: DUMMY_SP }))
                .boxed()
                .wrap_some(),
        ),
        VariableKind::Const(value) => (VarDeclKind::Const, false, value.wrap_some()),
    };
    ModuleItem::Stmt(Stmt::Decl(Decl::Var(
        VarDecl {
            span: DUMMY_SP,
            ctxt: SyntaxContext::empty(),
            kind,
            declare,
            decls: VarDeclarator {
                span: DUMMY_SP,
                name: Pat::Ident(name),
                init,
                definite: false,
            }
            .wrap_vec(),
        }
        .boxed(),
    )))
}

enum FunctionKind {
    Declared,
    Overload,
    Implementation(FunctionBody),
}

fn function_decl(signature: &FunctionSignature, kind: FunctionKind) -> FnDecl {
    let (declare, body) = match kind {
        FunctionKind::Declared => (true, None),
        FunctionKind::Overload => (false, None),
        FunctionKind::Implementation(body) => (false, body.wrap_some()),
    };
    FnDecl {
        ident: ident(signature.name),
        declare,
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
            body,
            is_generator: false,
            is_async: false,
            type_params: type_param_decl(signature.type_params.as_slice()),
            return_type: type_annotation(signature.return_type.reference()).wrap_some(),
            this_param: None,
        }
        .boxed(),
    }
}

fn binding(name: &TypedName) -> BindingIdent {
    BindingIdent {
        id: ident(name.name),
        type_ann: type_annotation(name.type_.reference()).wrap_some(),
    }
}

fn type_param_decl(params: &[TypeParam]) -> Option<Box<TsTypeParamDecl>> {
    if params.is_empty() {
        return None;
    }
    TsTypeParamDecl {
        span: DUMMY_SP,
        params: params
            .iter()
            .map(|param| type_param(param.name, param.constraint.as_ref()))
            .collect(),
    }
    .boxed()
    .wrap_some()
}

fn type_param(name: Identifier, constraint: Option<&TypeScriptType>) -> TsTypeParam {
    TsTypeParam {
        span: DUMMY_SP,
        name: ident(name),
        is_in: false,
        is_out: false,
        is_const: false,
        constraint: constraint.map(ts_type),
        default: None,
    }
}

fn throwing_function(function: &ThrowingFunction) -> ModuleItem {
    let throw = Stmt::Throw(ThrowStmt {
        span: DUMMY_SP,
        arg: Expr::New(NewExpr {
            span: DUMMY_SP,
            ctxt: SyntaxContext::empty(),
            callee: Expr::Ident(ident(function.error)).boxed(),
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
    exported(Decl::Fn(function_decl(
        function.signature.reference(),
        FunctionKind::Implementation(FunctionBody {
            span: DUMMY_SP,
            stmts: throw.wrap_vec(),
        }),
    )))
}

fn expr(expression: &Expression) -> Box<Expr> {
    match expression {
        Expression::Identifier(name) => Expr::Ident(ident(name.dereference())),
        Expression::String(value) => Expr::Lit(Lit::Str(string(value.as_str()))),
        Expression::Number(value) => Expr::Lit(Lit::Num(number(*value))),
        Expression::NumberLiteral(text) => {
            let text = text.lookup();
            return match text.strip_prefix('-') {
                Some(magnitude) => Expr::Unary(UnaryExpr {
                    span: DUMMY_SP,
                    op: UnaryOp::Minus,
                    arg: Expr::Lit(Lit::Num(number_text(magnitude))).boxed(),
                })
                .boxed(),
                None => Expr::Lit(Lit::Num(number_text(text))).boxed(),
            };
        }
        Expression::Boolean(value) => Expr::Lit(Lit::Bool(boolean(value.dereference()))),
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
                            key: PropName::Ident(ident_name(property.name)),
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
        Expression::Satisfies(satisfies) => Expr::TsSatisfies(TsSatisfiesExpr {
            span: DUMMY_SP,
            expr: expr(satisfies.expression.reference()),
            type_ann: ts_type(satisfies.type_.reference()),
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
                .chain(arrow.rest.as_ref().map(|rest| {
                    Pat::Rest(RestPat {
                        span: DUMMY_SP,
                        dot3_token: DUMMY_SP,
                        arg: Pat::Ident(ident(rest.name).to()).boxed(),
                        type_ann: type_annotation(rest.type_.reference()).wrap_some(),
                    })
                }))
                .collect(),
            body: ArrowFunctionBody::Expr(expr(arrow.body.reference())).boxed(),
            is_async: false,
            is_generator: false,
            type_params: type_param_decl(arrow.type_params.as_slice()),
            return_type: arrow.return_type.as_ref().map(type_annotation),
        }),
        Expression::NullishAssign(assign) => Expr::Paren(ParenExpr {
            span: DUMMY_SP,
            expr: Expr::Assign(AssignExpr {
                span: DUMMY_SP,
                op: AssignOp::NullishAssign,
                left: AssignTarget::Simple(SimpleAssignTarget::Ident(ident(assign.target).to())),
                right: expr(assign.value.reference()),
            })
            .boxed(),
        }),
    }
    .boxed()
}
