use std::collections::BTreeMap;

use isograph_compiler::ArtifactPath;
use prelude::Postfix;

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeScriptModule {
    pub path: ArtifactPath,
    pub imports: Vec<Import>,
    pub items: Vec<TypeScriptItem>,
}

/// An import prints as `import <clause> from '<from>';`, or as
/// `import type <clause> from '<from>';` when `kind` is `ImportKind::Type`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Import {
    pub kind: ImportKind,
    pub clause: ImportClause,
    pub from: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ImportKind {
    Type,
    Value,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ImportClause {
    /// `<local>`
    Default(String),
    /// `{ <specifier>, ... }`. A key is the local name of a specifier, and
    /// its value is the imported name. A specifier prints as
    /// `<imported> as <local>`, or as `<local>` when the two names are equal.
    Named(BTreeMap<String, String>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptItem {
    /// `export type <name> = <type>;`
    ExportedTypeAlias(TypeAlias),
    /// `declare const <name>: <type>;`
    DeclaredConst(DeclaredConst),
    /// `export declare const <name>: <type>;`
    ExportedDeclaredConst(DeclaredConst),
    /// `export function <name><type_params>(<params>): <type>;`
    ExportedFunctionOverload(FunctionSignature),
    /// ```ts
    /// export function <name>(<params>): <type> {
    ///   throw new Error("<message>");
    /// }
    /// ```
    ExportedThrowingFunction(ThrowingFunction),
    /// `let <name>: <type> = null;`
    NullInitializedLet(TypedName),
    /// `export default <expression>;`
    ExportDefault(Expression),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeAlias {
    pub name: String,
    pub aliased: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DeclaredConst {
    pub name: String,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypedName {
    pub name: String,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeParam(pub String);

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionSignature {
    pub name: String,
    pub type_params: Vec<TypeParam>,
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThrowingFunction {
    pub signature: FunctionSignature,
    pub message: String,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// A reference prints as `Name<Args>`, or as `Name` when `args` is empty.
    Reference(TypeReference),
    /// `'<text>'`
    StringLiteral(String),
    /// A decimal integer, with `-` before a negative one.
    IntegerLiteral(i64),
    /// `true` or `false`
    BooleanLiteral(BooleanLiteral),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `{ readonly <name>: <type>; ... }`. A key is the name of a member.
    Object(BTreeMap<String, TypeScriptType>),
    /// `typeof <a>.<b><Args>`
    TypeofQuery(TypeofQuery),
    /// `<object>[<index>]`
    IndexedAccess(Box<IndexedAccess>),
    /// `readonly [<label>: <type>, ...]`. The members are in the order of
    /// the argument definitions, which is data.
    Tuple(Vec<TupleMember>),
    /// `readonly [<type>, ...]`
    UnlabelledTuple(Vec<TypeScriptType>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TupleMember {
    pub label: String,
    pub type_: TypeScriptType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    String,
    Null,
    Unknown,
    Never,
    Object,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeReference {
    pub name: String,
    pub args: Vec<TypeScriptType>,
}

/// `typeof <first>.<rest...><args>`
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeofQuery {
    pub first: String,
    pub rest: Vec<String>,
    pub args: Vec<TypeScriptType>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IndexedAccess {
    pub object: TypeScriptType,
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Identifier(String),
    String(String),
    Number(usize),
    /// A decimal integer, with `-` before a negative one.
    Integer(i64),
    Boolean(BooleanLiteral),
    Null,
    Array(Vec<Expression>),
    /// `{ <name>: <value>, ... }`. The properties print in the order of the
    /// list, and a property named `kind` is the first of the list.
    Object(Vec<ObjectProperty>),
    /// `<expression> as <type>`
    As(Box<AsExpression>),
    /// `<callee>(<args>)`
    Call(Box<CallExpression>),
    /// `(<params>, ...<rest>): <return_type> => <body>`
    Arrow(Box<ArrowFunction>),
    /// `(<target> ??= <value>)`
    NullishAssign(Box<NullishAssign>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BooleanLiteral {
    True,
    False,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ObjectProperty {
    pub name: String,
    pub value: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AsExpression {
    pub expression: Expression,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct CallExpression {
    pub callee: Expression,
    pub args: Vec<Expression>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrowFunction {
    pub params: Vec<TypedName>,
    /// `...<name>: <type>` after `params`.
    pub rest: Option<TypedName>,
    pub return_type: Option<TypeScriptType>,
    pub body: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NullishAssign {
    pub target: String,
    pub value: Expression,
}

impl TypeScriptType {
    pub(crate) fn reference(name: &str) -> Self {
        Self::Reference(TypeReference {
            name: name.to_owned(),
            args: Vec::new(),
        })
    }

    pub(crate) fn generic(name: &str, args: Vec<TypeScriptType>) -> Self {
        Self::Reference(TypeReference {
            name: name.to_owned(),
            args,
        })
    }

    pub(crate) fn typeof_query(first: &str, rest: &[&str], args: Vec<TypeScriptType>) -> Self {
        Self::TypeofQuery(TypeofQuery {
            first: first.to_owned(),
            rest: rest
                .iter()
                .map(|name| name.dereference().to_owned())
                .collect(),
            args,
        })
    }
}
