use common_lang_types::{Diagnostic, LiteralSpan, TypeParameterName, VariantName};
use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::{PathLink, PositionResolutionPath};
use resolve_position_macros::ResolvePosition;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::chunk_stream::{GroupKind, ItemCursor};
use crate::{
    BracketKind, ChunkContentItem, DeclarationOrReference, EntityDeclarationPath,
    EntityNameWrapper, Expectation, ExpectedFound, Found, IsographFieldDirectiveList,
    IsographResolutionNode, IsographSemanticToken, SelectableDeclarationPath, Slot,
    UnparsedChunkItems, ValueKeyNameWrapper, VariableDeclarationPath, consume_directives,
    parse_name_colon, require_interned_identifier,
};

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path,
    pins = [
        (<EntityNameWrapper>, TypeAnnotationParent<'a>),
        (<TypeName>, TargetTypeParent<'a>),
    ]
)]
pub struct TypeAnnotation<TName = EntityNameWrapper> {
    #[resolve_field]
    #[parent_from]
    pub name: WithSpan<TName>,
    #[resolve_field(ok)]
    #[parent_variant(TypeAnnotation, recursive)]
    pub arguments: Option<Result<WithSpan<Box<TypeArgumentList<TName>>>, ()>>,
}

/// The type after `to` of a field, the only type that can contain a `_`.
pub type TargetType = TypeAnnotation<TypeName>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display, ResolvePosition)]
#[resolve_position(parent_type = TargetTypePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub enum TypeName {
    #[strum(transparent)]
    Entity(#[parent_from] EntityNameWrapper),
    #[strum(transparent)]
    Opaque(OpaqueTypeName),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::Display, ResolvePosition)]
#[display("_")]
#[resolve_position(parent_type = TargetTypePath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct OpaqueTypeName;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(
    resolved_node = IsographResolutionNode<'a>,
    on_unmatched_span = from_path,
    pins = [
        (<EntityNameWrapper>, TypeArgumentListParent<'a>),
        (<TypeName>, TargetTypeArgumentListParent<'a>),
    ]
)]
pub struct TypeArgumentList<TName = EntityNameWrapper>(
    #[resolve_field] pub NonEmpty<WithSpan<Result<TypeArgumentSlot<TName>, UnparsedChunkItems>>>,
);

type TypeArgumentSlot<TName> = Slot<TypeAnnotation<TName>, UnparsedChunkItems>;

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeParameterListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeParameterList(
    #[resolve_field]
    pub  NonEmpty<
        WithSpan<Result<Slot<TypeParameterNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>,
    >,
);

#[derive(Clone, Copy, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeParameterSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeParameterNameWrapper(pub TypeParameterName);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = WrappedTypeParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct WrappedType(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<WrappedTypeItem, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// The `ResolvePosition` derive of `Slot` takes one parent per item type.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = WrappedTypeItemSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct WrappedTypeItem(
    #[resolve_field]
    #[parent_variant(WrappedTypeItem)]
    pub WithSpan<TypeAnnotation>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct RecordDeclaration(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<RecordKeyDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = RecordKeyDeclarationSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct RecordKeyDeclaration {
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub key: WithSpan<ValueKeyNameWrapper>,
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantList(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<VariantDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariantDeclarationSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantDeclaration {
    #[resolve_field]
    #[parent_variant(Declaration)]
    pub name: WithSpan<VariantNameWrapper>,
    #[resolve_field]
    #[parent_variant(Variant)]
    pub payload: Option<WithSpan<WrappedType>>,
    #[resolve_field]
    #[parent_variant(VariantDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariantNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantNameWrapper(pub VariantName);

#[derive(Debug, derive_more::From)]
pub enum TypeAnnotationParent<'a> {
    FieldParent(SelectableDeclarationPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    #[from]
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    WrappedTypeItem(WrappedTypeItemPath<'a>),
    Entity(crate::EntityValuePath<'a>),
    Variant(crate::VariantValuePath<'a>),
}

#[derive(Debug)]
pub enum TypeArgumentListParent<'a> {
    TypeAnnotation(PathLink<'a, TypeAnnotationPath<'a>>),
    Selection(crate::SelectionPath<'a>),
}

#[derive(Debug, derive_more::From)]
pub enum TargetTypeParent<'a> {
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    TypeArgumentSlot(TargetTypeArgumentSlotPath<'a>),
}

#[derive(Debug)]
pub enum TargetTypeArgumentListParent<'a> {
    TypeAnnotation(PathLink<'a, TargetTypePath<'a>>),
}

#[derive(Debug)]
pub enum TypeParameterListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Loadable(crate::LoadableDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum WrappedTypeParent<'a> {
    Struct(EntityDeclarationPath<'a>),
    Variant(VariantDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum VariantNameWrapperParent<'a> {
    Declaration(VariantDeclarationPath<'a>),
    Value(crate::VariantValuePath<'a>),
    Selection(crate::VariantSelectionPath<'a>),
    MatchArm(crate::MatchArmPath<'a>),
}

pub type TypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList, TypeArgumentListParent<'a>>;
pub type TypeArgumentSlotPath<'a> =
    PositionResolutionPath<&'a Slot<TypeAnnotation, UnparsedChunkItems>, TypeArgumentListPath<'a>>;
pub type TargetTypePath<'a> = PositionResolutionPath<&'a TargetType, TargetTypeParent<'a>>;
pub type OpaqueTypeNamePath<'a> = PositionResolutionPath<&'a OpaqueTypeName, TargetTypePath<'a>>;
pub type TargetTypeArgumentListPath<'a> =
    PositionResolutionPath<&'a TypeArgumentList<TypeName>, TargetTypeArgumentListParent<'a>>;
pub type TargetTypeArgumentSlotPath<'a> = PositionResolutionPath<
    &'a Slot<TargetType, UnparsedChunkItems>,
    TargetTypeArgumentListPath<'a>,
>;
pub type TypeParameterListPath<'a> =
    PositionResolutionPath<&'a TypeParameterList, TypeParameterListParent<'a>>;
pub type TypeParameterSlotPath<'a> = PositionResolutionPath<
    &'a Slot<TypeParameterNameWrapper, UnparsedChunkItems>,
    TypeParameterListPath<'a>,
>;
pub type TypeParameterNameWrapperPath<'a> =
    PositionResolutionPath<&'a TypeParameterNameWrapper, TypeParameterSlotPath<'a>>;
pub type TypeAnnotationPath<'a> =
    PositionResolutionPath<&'a TypeAnnotation, TypeAnnotationParent<'a>>;
pub type WrappedTypePath<'a> = PositionResolutionPath<&'a WrappedType, WrappedTypeParent<'a>>;
pub type WrappedTypeItemSlotPath<'a> =
    PositionResolutionPath<&'a Slot<WrappedTypeItem, UnparsedChunkItems>, WrappedTypePath<'a>>;
pub type WrappedTypeItemPath<'a> =
    PositionResolutionPath<&'a WrappedTypeItem, WrappedTypeItemSlotPath<'a>>;
pub type RecordDeclarationPath<'a> =
    PositionResolutionPath<&'a RecordDeclaration, EntityDeclarationPath<'a>>;
pub type RecordKeyDeclarationSlotPath<'a> = PositionResolutionPath<
    &'a Slot<RecordKeyDeclaration, UnparsedChunkItems>,
    RecordDeclarationPath<'a>,
>;
pub type RecordKeyDeclarationPath<'a> =
    PositionResolutionPath<&'a RecordKeyDeclaration, RecordKeyDeclarationSlotPath<'a>>;
pub type VariantListPath<'a> = PositionResolutionPath<&'a VariantList, EntityDeclarationPath<'a>>;
pub type VariantDeclarationSlotPath<'a> =
    PositionResolutionPath<&'a Slot<VariantDeclaration, UnparsedChunkItems>, VariantListPath<'a>>;
pub type VariantDeclarationPath<'a> =
    PositionResolutionPath<&'a VariantDeclaration, VariantDeclarationSlotPath<'a>>;
pub type VariantNameWrapperPath<'a> =
    PositionResolutionPath<&'a VariantNameWrapper, VariantNameWrapperParent<'a>>;

const TYPE_TOKEN: IsographSemanticToken =
    IsographSemanticToken::Type(DeclarationOrReference::Reference);

fn consume_opaque_type_name(cursor: &mut ItemCursor<'_>) -> Option<Span> {
    cursor.consume_keyword("_", TYPE_TOKEN)
}

fn parse_type_name(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeName>, Diagnostic<LiteralSpan>> {
    if let Some(location) = consume_opaque_type_name(cursor) {
        return TypeName::Opaque(OpaqueTypeName)
            .with_span(location)
            .wrap_ok();
    }
    require_interned_identifier(cursor, TYPE_TOKEN, Expectation::TypeAnnotation)
        .map(|name| name.map(|name| TypeName::Entity(EntityNameWrapper(name))))
}

fn parse_entity_name(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<EntityNameWrapper>, Diagnostic<LiteralSpan>> {
    let WithSpan { item, location } = parse_type_name(cursor)?;
    match item {
        TypeName::Entity(name) => name.with_span(location).wrap_ok(),
        TypeName::Opaque(_) => Diagnostic::new(
            "`_` can only stand in the type after `to` of a field.",
            LiteralSpan(location),
        )
        .wrap_err(),
    }
}

type ParseName<TName> = fn(&mut ItemCursor<'_>) -> Result<WithSpan<TName>, Diagnostic<LiteralSpan>>;

pub(crate) fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, Diagnostic<LiteralSpan>> {
    cursor.spanning(|cursor| type_annotation(cursor, parse_entity_name))
}

pub(crate) fn parse_target_type(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TargetType>, Diagnostic<LiteralSpan>> {
    cursor.spanning(|cursor| type_annotation(cursor, parse_type_name))
}

fn type_annotation<TName>(
    cursor: &mut ItemCursor<'_>,
    parse_name: ParseName<TName>,
) -> Result<TypeAnnotation<TName>, Diagnostic<LiteralSpan>> {
    let name = parse_name(cursor)?;
    let arguments = type_argument_list(cursor, parse_name);
    TypeAnnotation { name, arguments }.wrap_ok()
}

pub(crate) fn consume_type_argument_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<Box<TypeArgumentList>>, ()>> {
    type_argument_list(cursor, parse_entity_name)
}

fn type_argument_list<TName>(
    cursor: &mut ItemCursor<'_>,
    parse_name: ParseName<TName>,
) -> Option<Result<WithSpan<Box<TypeArgumentList<TName>>>, ()>> {
    consume_type_list(
        cursor,
        Expectation::TypeAnnotation,
        |cursor| type_annotation(cursor, parse_name),
        |slots| TypeArgumentList(slots).boxed(),
    )
}

pub(crate) fn consume_type_parameter_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<TypeParameterList>, ()>> {
    consume_type_list(
        cursor,
        Expectation::TypeParameter,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::TypeParameter,
                Expectation::TypeParameter,
            )
            .map(|name| TypeParameterNameWrapper(name.item))
        },
        TypeParameterList,
    )
}

fn consume_type_list<T, L>(
    cursor: &mut ItemCursor<'_>,
    expected: Expectation,
    parse: impl Fn(&mut ItemCursor<'_>) -> Result<T, Diagnostic<LiteralSpan>>,
    list: impl FnOnce(NonEmpty<WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>>) -> L,
) -> Option<Result<WithSpan<L>, ()>> {
    if let Some(peek) = cursor.peek()
        && matches!(peek.view().item, ChunkContentItem::UnclosedAngle(_))
    {
        peek.commit(IsographSemanticToken::AngleBracket);
        return ().wrap_err().wrap_some();
    }
    let group = cursor.consume_group_if(GroupKind::Angle, |cursor, children| {
        let slots = children.item.parse_each_chunk(
            cursor,
            Expectation::Separator(BracketKind::Angle),
            parse,
        );
        NonEmpty::from_vec(slots).map(list).ok_or_else(|| {
            cursor.report_error(Diagnostic::new(
                ExpectedFound::new(expected, Found::EndOfChunk).to_string(),
                LiteralSpan(children.location),
            ));
        })
    })?;
    group
        .item
        .map(|list| list.with_span(group.location))
        .wrap_some()
}

pub(crate) fn consume_wrapped_type(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<WrappedType>> {
    cursor.consume_list_if(
        GroupKind::Parenthesis,
        |cursor| parse_type_annotation(cursor).map(WrappedTypeItem),
        WrappedType,
    )
}

pub(crate) fn consume_record_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Option<WithSpan<RecordDeclaration>> {
    cursor.consume_list_if(
        GroupKind::Brace,
        parse_record_key_declaration,
        RecordDeclaration,
    )
}

fn parse_record_key_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<RecordKeyDeclaration, Diagnostic<LiteralSpan>> {
    let (key, type_) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::ObjectKey(DeclarationOrReference::Declaration),
                Expectation::RecordKeyDeclaration,
            )
        },
        parse_type_annotation,
    )?;
    let directive_set = consume_directives(cursor);
    RecordKeyDeclaration {
        key: key.map(ValueKeyNameWrapper),
        type_,
        directive_set,
    }
    .wrap_ok()
}

pub(crate) fn consume_variant_list(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<VariantList>> {
    cursor.consume_list_if(GroupKind::Brace, parse_variant_declaration, VariantList)
}

fn parse_variant_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<VariantDeclaration, Diagnostic<LiteralSpan>> {
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::EnumMember(DeclarationOrReference::Declaration),
        Expectation::VariantDeclaration,
    )?
    .map(VariantNameWrapper);
    let payload = consume_wrapped_type(cursor);
    let directive_set = consume_directives(cursor);
    VariantDeclaration {
        name,
        payload,
        directive_set,
    }
    .wrap_ok()
}
