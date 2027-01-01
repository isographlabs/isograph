use std::collections::BTreeMap;

use common_lang_types::{DescriptionValue, NumberLiteralText};
use isograph_parser::Boolean;

use crate::generated_names::GeneratedModule;
use crate::identifier::{Identifier, PropertyName};
use crate::imports::ResolvedImports;

pub(crate) struct TypeScriptModule {
    pub file: GeneratedModule,
    pub imports: ResolvedImports,
    pub items: Vec<TypeScriptItem>,
}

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
    Default(Identifier),
    /// A key is the local name of a specifier, and its value is the imported
    /// name, an export name of the module.
    Named(BTreeMap<Identifier, String>),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptItem {
    ExportedTypeAlias(TypeAlias),
    RenamedTypeAlias(RenamedTypeAlias),
    DeclaredConst(TypedName),
    ExportedDeclaredFunction(FunctionSignature),
    ExportedFunctionOverload(FunctionSignature),
    ExportedThrowingFunction(ThrowingFunction),
    NullInitializedLet(TypedName),
    Const(Const),
    ExportDefault(Expression),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Const {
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
    Reference(TypeReference),
    StringLiteral(String),
    TemplateLiteral(String),
    Intersection(Vec<TypeScriptType>),
    Union(Vec<TypeScriptType>),
    Object(BTreeMap<MemberKey, Member>),
    TypeofQuery(TypeofQuery),
    IndexedAccess(Box<IndexedAccess>),
    Tuple(Vec<TypedName>),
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
pub(crate) struct Member {
    pub description: Option<DescriptionValue>,
    pub type_: TypeScriptType,
}

impl Member {
    pub(crate) fn undescribed(type_: TypeScriptType) -> Self {
        Self {
            description: None,
            type_,
        }
    }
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
    /// `-` prints as unary minus applied to the digits after it, so `-0` is
    /// negative zero.
    NumberLiteral(NumberLiteralText),
    Boolean(Boolean),
    Null,
    Array(Vec<Expression>),
    Object(Vec<ObjectProperty>),
    As(Box<AsExpression>),
    Call(Box<CallExpression>),
    Member(Box<MemberExpression>),
    Arrow(Box<ArrowFunction>),
    NullishAssign(Box<NullishAssign>),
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
