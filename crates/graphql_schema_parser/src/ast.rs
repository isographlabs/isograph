use common_lang_types::{
    ArgumentName, DescriptionValue, DirectiveName, EntityName, InputValueName, SelectableName,
    ValueKeyName,
};
use nonempty::NonEmpty;
use span::WithSpan;

use crate::{ConstantValue, EnumLiteralValueWrapper, TypeAnnotation};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectTypeDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<EntityNameWrapper>,
    pub interfaces: Vec<WithSpan<EntityNameWrapper>>,
    pub directives: Vec<WithSpan<Directive>>,
    pub fields: Vec<WithSpan<FieldDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceTypeDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<EntityNameWrapper>,
    pub interfaces: Vec<WithSpan<EntityNameWrapper>>,
    pub directives: Vec<WithSpan<Directive>>,
    pub fields: Vec<WithSpan<FieldDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<SelectableNameWrapper>,
    pub arguments: Vec<WithSpan<InputValueDefinition>>,
    pub type_: WithSpan<TypeAnnotation>,
    pub directives: Vec<WithSpan<Directive>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputValueDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<InputValueNameWrapper>,
    pub type_: WithSpan<TypeAnnotation>,
    pub default_value: Option<WithSpan<ConstantValue>>,
    pub directives: Vec<WithSpan<Directive>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScalarTypeDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnionTypeDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
    pub member_types: Vec<WithSpan<EntityNameWrapper>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumTypeDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
    pub values: Vec<WithSpan<EnumValueDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumValueDefinition {
    pub description: Option<WithSpan<Description>>,
    pub value: WithSpan<EnumLiteralValueWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputObjectTypeDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
    pub fields: Vec<WithSpan<InputValueDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaDefinition {
    pub description: Option<WithSpan<Description>>,
    pub directives: Vec<WithSpan<Directive>>,
    pub root_operation_types: Vec<WithSpan<RootOperationTypeDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RootOperationTypeDefinition {
    pub operation_type: WithSpan<OperationTypeWrapper>,
    pub type_name: WithSpan<EntityNameWrapper>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, strum::EnumString, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum OperationType {
    Query,
    Mutation,
    Subscription,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct OperationTypeWrapper(pub OperationType);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectiveDefinition {
    pub description: Option<WithSpan<Description>>,
    pub name: WithSpan<DirectiveNameWrapper>,
    pub arguments: Vec<WithSpan<InputValueDefinition>>,
    pub repeatable: DirectiveRepeatability,
    pub locations: Vec<WithSpan<DirectiveLocationWrapper>>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DirectiveRepeatability {
    Repeatable,
    NotRepeatable,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, strum::EnumString)]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum DirectiveLocation {
    Query,
    Mutation,
    Subscription,
    Field,
    FragmentDefinition,
    FragmentSpread,
    InlineFragment,
    VariableDefinition,
    Schema,
    Scalar,
    Object,
    FieldDefinition,
    ArgumentDefinition,
    Interface,
    Union,
    Enum,
    EnumValue,
    InputObject,
    InputFieldDefinition,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct DirectiveLocationWrapper(pub DirectiveLocation);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeSystemDefinitionOrExtension {
    Definition(TypeSystemDefinition),
    Extension(TypeSystemExtension),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeSystemDefinition {
    Schema(SchemaDefinition),
    Type(TypeDefinition),
    Directive(DirectiveDefinition),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeDefinition {
    Scalar(ScalarTypeDefinition),
    Object(ObjectTypeDefinition),
    Interface(InterfaceTypeDefinition),
    Union(UnionTypeDefinition),
    Enum(EnumTypeDefinition),
    InputObject(InputObjectTypeDefinition),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeSystemExtension {
    Schema(SchemaExtension),
    Type(TypeExtension),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TypeExtension {
    Scalar(ScalarTypeExtension),
    Object(ObjectTypeExtension),
    Interface(InterfaceTypeExtension),
    Union(UnionTypeExtension),
    Enum(EnumTypeExtension),
    InputObject(InputObjectTypeExtension),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ObjectTypeExtension {
    pub name: WithSpan<EntityNameWrapper>,
    pub interfaces: Vec<WithSpan<EntityNameWrapper>>,
    pub directives: Vec<WithSpan<Directive>>,
    pub fields: Vec<WithSpan<FieldDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InterfaceTypeExtension {
    pub name: WithSpan<EntityNameWrapper>,
    pub interfaces: Vec<WithSpan<EntityNameWrapper>>,
    pub directives: Vec<WithSpan<Directive>>,
    pub fields: Vec<WithSpan<FieldDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScalarTypeExtension {
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: NonEmpty<WithSpan<Directive>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnionTypeExtension {
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
    pub member_types: Vec<WithSpan<EntityNameWrapper>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EnumTypeExtension {
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
    pub values: Vec<WithSpan<EnumValueDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputObjectTypeExtension {
    pub name: WithSpan<EntityNameWrapper>,
    pub directives: Vec<WithSpan<Directive>>,
    pub fields: Vec<WithSpan<InputValueDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaExtension {
    pub directives: Vec<WithSpan<Directive>>,
    pub root_operation_types: Vec<WithSpan<RootOperationTypeDefinition>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directive {
    pub name: WithSpan<DirectiveNameWrapper>,
    pub arguments: Vec<WithSpan<Argument>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Argument {
    pub name: WithSpan<ArgumentNameWrapper>,
    pub value: WithSpan<ConstantValue>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct EntityNameWrapper(pub EntityName);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SelectableNameWrapper(pub SelectableName);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct InputValueNameWrapper(pub InputValueName);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ArgumentNameWrapper(pub ArgumentName);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ValueKeyNameWrapper(pub ValueKeyName);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct DirectiveNameWrapper(pub DirectiveName);

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Description(pub DescriptionValue);
