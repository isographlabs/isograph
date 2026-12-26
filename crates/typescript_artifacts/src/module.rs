use std::collections::BTreeMap;

use common_lang_types::NumberLiteralText;

use crate::identifier::{Identifier, PropertyName};
use crate::imports::ResolvedImports;
use crate::names::GeneratedModule;

pub(crate) struct TypeScriptModule {
    pub file: GeneratedModule,
    pub imports: ResolvedImports,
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
    Default(Identifier),
    /// `{ <specifier>, ... }`. A key is the local name of a specifier, and
    /// its value is the imported name, an export name of the module. A
    /// specifier prints as `<imported> as <local>`, or as `<local>` when the
    /// two names are equal.
    Named(BTreeMap<Identifier, String>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptItem {
    /// `export type <name> = <type>;`
    ExportedTypeAlias(TypeAlias),
    RenamedTypeAlias(RenamedTypeAlias),
    DeclaredConst(TypedName),
    ExportedDeclaredFunction(FunctionSignature),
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
    /// `export const <name> = <value>;`
    ExportedConst(ExportedConst),
    /// `export default <expression>;`
    ExportDefault(Expression),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExportedConst {
    pub name: Identifier,
    pub value: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeAlias {
    pub type_params: Vec<TypeParam>,
    pub name: Identifier,
    pub aliased: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RenamedTypeAlias {
    pub alias: TypeAlias,
    pub exported: PropertyName,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypedName {
    pub name: Identifier,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeParam {
    pub name: Identifier,
    pub constraint: Option<TypeScriptType>,
}

impl TypeParam {
    pub(crate) fn arguments(params: &[Self]) -> Vec<TypeScriptType> {
        params
            .iter()
            .map(|param| TypeScriptType::reference(param.name))
            .collect()
    }

    pub(crate) fn unconstrained(name: Identifier) -> Self {
        Self {
            name,
            constraint: None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionSignature {
    pub name: Identifier,
    pub type_params: Vec<TypeParam>,
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ThrowingFunction {
    pub error: Identifier,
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
    /// `` `<raw text>` ``
    TemplateLiteral(String),
    /// `A & B`
    Intersection(Vec<TypeScriptType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
    /// `{ readonly <name>: <type>; ... }`. A key is the name of a member.
    Object(BTreeMap<MemberKey, TypeScriptType>),
    /// `typeof <a>.<b><Args>`
    TypeofQuery(TypeofQuery),
    /// `<object>[<index>]`
    IndexedAccess(Box<IndexedAccess>),
    /// `readonly [<label>: <type>, ...]`. The members are in the order of
    /// the argument definitions, which is data.
    Tuple(Vec<TupleMember>),
    /// `readonly [<type>, ...]`
    UnlabelledTuple(Vec<TypeScriptType>),
    Function(Box<FunctionType>),
    Conditional(Box<ConditionalType>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ConditionalType {
    pub check: TypeScriptType,
    pub extends: TypeScriptType,
    pub true_type: TypeScriptType,
    pub false_type: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct FunctionType {
    pub type_params: Vec<TypeParam>,
    pub params: Vec<TypedName>,
    pub return_type: TypeScriptType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum MemberKey {
    Named(PropertyName),
    Computed(Identifier),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TupleMember {
    pub label: Identifier,
    pub type_: TypeScriptType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    Number,
    Boolean,
    String,
    Null,
    Unknown,
    Never,
    Void,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeReference {
    pub name: Identifier,
    pub args: Vec<TypeScriptType>,
}

/// `typeof <first>.<rest...><args>`
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeofQuery {
    pub first: Identifier,
    pub rest: Vec<PropertyName>,
    pub args: Vec<TypeScriptType>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct IndexedAccess {
    pub object: TypeScriptType,
    pub index: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Identifier(Identifier),
    String(String),
    Number(usize),
    /// The text of an integer, with `-` before a negative one. `-` prints as
    /// unary minus applied to the digits after it, so `-0` is negative zero.
    NumberLiteral(NumberLiteralText),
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
    /// `<object>.<property>`
    Member(Box<MemberExpression>),
    /// `(<params>, ...<rest>): <return_type> => <body>`
    Arrow(Box<ArrowFunction>),
    /// `(<target> ??= <value>)`
    NullishAssign(Box<NullishAssign>),
    /// `<left> === <right>`
    StrictEquals(Box<StrictEquals>),
    /// `<operand> && ...`, or `true` without an operand
    And(Vec<Expression>),
    /// `<operand> || ...`, or `false` without an operand
    Or(Vec<Expression>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct StrictEquals {
    pub left: Expression,
    pub right: Expression,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BooleanLiteral {
    True,
    False,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ObjectProperty {
    pub name: PropertyName,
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
pub(crate) struct MemberExpression {
    pub object: Expression,
    pub property: PropertyName,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrowFunction {
    pub type_params: Vec<TypeParam>,
    pub params: Vec<TypedName>,
    /// `...<name>: <type>` after `params`.
    pub rest: Option<TypedName>,
    pub return_type: Option<TypeScriptType>,
    pub body: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NullishAssign {
    pub target: Identifier,
    pub value: Expression,
}

impl TypeScriptType {
    pub(crate) fn reference(name: Identifier) -> Self {
        Self::Reference(TypeReference {
            name,
            args: Vec::new(),
        })
    }

    pub(crate) fn generic(name: Identifier, args: Vec<TypeScriptType>) -> Self {
        Self::Reference(TypeReference { name, args })
    }

    pub(crate) fn typeof_query(
        first: Identifier,
        rest: Vec<PropertyName>,
        args: Vec<TypeScriptType>,
    ) -> Self {
        Self::TypeofQuery(TypeofQuery { first, rest, args })
    }
}
