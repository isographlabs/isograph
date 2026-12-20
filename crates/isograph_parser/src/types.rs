use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::WithSpan;

use crate::chunk_stream::ItemCursor;
use crate::{
    AstError, BracketKind, ChunkedLevel, DeclarationOrReference, EntityDeclarationPath,
    EntityNameWrapper, Expectation, IsographResolutionNode, IsographSemanticToken, Slot,
    UnparsedChunkItems, ValueKeyNameWrapper, parse_entity_name, parse_name_colon,
    require_interned_identifier,
};

/// `Cursor`: the name of a type.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeAnnotation {
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
}

/// `(String)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = WrappedTypeParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct WrappedType(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<WrappedTypeItem, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// The type in a `WrappedType`. It is a slot item of its own, as `Argument`
/// and `ListLiteralValue` are, because the `ResolvePosition` derive of `Slot`
/// takes one parent per item type.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = WrappedTypeItemSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct WrappedTypeItem(
    #[resolve_field]
    #[parent_variant(WrappedTypeItem)]
    pub WithSpan<TypeAnnotation>,
);

/// `{ from: Number, to: Number }`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct RecordDeclaration(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<RecordKeyDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `from: Number`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = RecordKeyDeclarationSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct RecordKeyDeclaration {
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub key: WithSpan<ValueKeyNameWrapper>,
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub type_: WithSpan<TypeAnnotation>,
}

#[derive(Debug)]
pub enum TypeAnnotationParent<'a> {
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    WrappedTypeItem(WrappedTypeItemPath<'a>),
}

#[derive(Debug)]
pub enum WrappedTypeParent<'a> {
    Struct(EntityDeclarationPath<'a>),
}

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

fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, WithSpan<AstError>> {
    cursor.spanning(type_annotation)
}

fn type_annotation(cursor: &mut ItemCursor<'_>) -> Result<TypeAnnotation, WithSpan<AstError>> {
    let name = parse_entity_name(cursor)?;
    TypeAnnotation { name }.wrap_ok()
}

pub(crate) fn consume_wrapped_type(cursor: &mut ItemCursor<'_>) -> Option<WithSpan<WrappedType>> {
    cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| {
            WrappedType(children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Parenthesis),
                |cursor| parse_type_annotation(cursor).map(WrappedTypeItem),
            ))
        },
    )
}

pub(crate) fn parse_record_declaration(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
) -> RecordDeclaration {
    RecordDeclaration(children.item.parse_each_chunk(
        cursor,
        Expectation::Separator(BracketKind::Brace),
        parse_record_key_declaration,
    ))
}

fn parse_record_key_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<RecordKeyDeclaration, WithSpan<AstError>> {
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
    RecordKeyDeclaration {
        key: key.map(ValueKeyNameWrapper),
        type_,
    }
    .wrap_ok()
}
