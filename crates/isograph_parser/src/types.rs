use common_lang_types::{Diagnostic, LiteralSpan, TypeParameterName, VariantName};
use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::{PathLink, PositionResolutionPath};
use resolve_position_macros::ResolvePosition;
use span::{WithSpan, WithSpanPostfix};

use crate::chunk_stream::{GroupKind, ItemCursor};
use crate::parse_iso_literal::consume_description;
use crate::{
    BracketKind, ChunkContentItem, ChunkedLevel, DeclarationOrReference, Description,
    EntityDeclarationPath, EntityNameWrapper, Expectation, ExpectedFound, Found,
    IsographFieldDirectiveList, IsographResolutionNode, IsographSemanticToken,
    SelectableDeclarationPath, Slot, UnparsedChunkItems, ValueKeyNameWrapper,
    VariableDeclarationPath, consume_directives, parse_name_colon, require_interned_identifier,
};

/// `Page<Number>`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeAnnotation {
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field(ok)]
    #[parent_variant(TypeAnnotation, recursive)]
    pub arguments: Option<Result<WithSpan<Box<TypeArgumentList>>, ()>>,
}

#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeArgumentListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeArgumentList(
    #[resolve_field]
    pub  NonEmpty<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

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

/// `from: Number "The first year."`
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
    #[resolve_field]
    #[parent_variant(RecordKeyDeclaration)]
    pub description: Option<WithSpan<Description>>,
}

/// `{ Compact, Between(Range) }`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantList(
    #[resolve_field]
    pub  Vec<WithSpan<Result<Slot<VariantDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
);

/// `Between(Range)` or `All`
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
    #[resolve_field]
    #[parent_variant(VariantDeclaration)]
    pub description: Option<WithSpan<Description>>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariantNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantNameWrapper(pub VariantName);

#[derive(Debug, derive_more::From)]
pub enum TypeAnnotationParent<'a> {
    FieldParent(SelectableDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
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

fn parse_entity_name(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<EntityNameWrapper>, Diagnostic<LiteralSpan>> {
    require_interned_identifier(
        cursor,
        IsographSemanticToken::Type(DeclarationOrReference::Reference),
        Expectation::TypeAnnotation,
    )
    .map(|name| name.map(EntityNameWrapper))
}

pub(crate) fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, Diagnostic<LiteralSpan>> {
    cursor.spanning(type_annotation)
}

fn type_annotation(cursor: &mut ItemCursor<'_>) -> Result<TypeAnnotation, Diagnostic<LiteralSpan>> {
    let name = parse_entity_name(cursor)?;
    let arguments = consume_type_argument_list(cursor);
    TypeAnnotation { name, arguments }.wrap_ok()
}

pub(crate) fn consume_type_argument_list(
    cursor: &mut ItemCursor<'_>,
) -> Option<Result<WithSpan<Box<TypeArgumentList>>, ()>> {
    consume_type_list(
        cursor,
        Expectation::TypeAnnotation,
        type_annotation,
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
    cursor.consume_group_if(GroupKind::Parenthesis, |cursor, children| {
        WrappedType(children.item.parse_each_chunk(
            cursor,
            Expectation::Separator(BracketKind::Parenthesis),
            |cursor| parse_type_annotation(cursor).map(WrappedTypeItem),
        ))
    })
}

pub(crate) fn parse_record_declaration(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
) -> RecordDeclaration {
    RecordDeclaration(children.item.parse_described_chunks(
        cursor,
        BracketKind::Brace,
        parse_record_key_declaration,
    ))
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
    let description = consume_description(cursor);
    RecordKeyDeclaration {
        key: key.map(ValueKeyNameWrapper),
        type_,
        directive_set,
        description,
    }
    .wrap_ok()
}

pub(crate) fn parse_variant_list(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
) -> VariantList {
    VariantList(children.item.parse_described_chunks(
        cursor,
        BracketKind::Brace,
        parse_variant_declaration,
    ))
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
    let description = consume_description(cursor);
    VariantDeclaration {
        name,
        payload,
        directive_set,
        description,
    }
    .wrap_ok()
}
