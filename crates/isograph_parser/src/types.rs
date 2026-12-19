use nonempty::NonEmpty;
use prelude::Postfix;
use resolve_position::PositionResolutionPath;
use resolve_position_macros::ResolvePosition;
use span::{WithSpan, WithSpanPostfix};

use crate::chunk_stream::ItemCursor;
use crate::{
    AstError, BracketKind, ChunkedLevel, CommaWithoutItem, DeclarationOrReference,
    EntityDeclarationPath, EntityNameWrapper, EntrypointDeclarationPath, Expectation, FirstChunk,
    Found, IsographResolutionNode, IsographSemanticToken, SelectableDeclarationPath, SelectionPath,
    Slot, UnparsedChunkItems, ValueKeyNameWrapper, ValueTypePath, VariableDeclarationPath,
    VariantValuePath, parse_name_colon, require_interned_identifier,
};

/// `Page<Number>`: a name and, when written, its type arguments. The name of
/// a type parameter is an `EntityNameWrapper` too, because the parser does
/// not resolve names.
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeAnnotationParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeAnnotation {
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub name: WithSpan<EntityNameWrapper>,
    #[resolve_field]
    #[parent_variant(TypeAnnotation)]
    pub arguments: Option<WithSpan<Box<TypeArgumentList>>>,
}

/// `<Number, String>`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeArgumentListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeArgumentList {
    #[resolve_field]
    pub slots:
        NonEmpty<WithSpan<Result<Slot<TypeAnnotation, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

/// `<T, E>`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeParameterListParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeParameterList {
    #[resolve_field]
    pub slots: NonEmpty<
        WithSpan<Result<Slot<TypeParameterNameWrapper, UnparsedChunkItems>, UnparsedChunkItems>>,
    >,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = TypeParameterSlotPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct TypeParameterNameWrapper(pub common_lang_types::TypeParameterName);

/// `(String)`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = WrappedTypeParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct WrappedType {
    #[resolve_field]
    pub item: WithSpan<Result<Slot<WrappedTypeItem, UnparsedChunkItems>, UnparsedChunkItems>>,
    /// The chunks after the first, `Number` in `(String, Number)`. Each is an
    /// error.
    #[resolve_field]
    #[parent_variant(WrappedTypeExtra)]
    pub extra: Vec<WithSpan<UnparsedChunkItems>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

/// The type in a `WrappedType`. A slot item of its own, as `Argument` and
/// `ListLiteralValue` are, because the `ResolvePosition` derive of `Slot`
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
pub struct RecordDeclaration {
    #[resolve_field]
    pub slots:
        Vec<WithSpan<Result<Slot<RecordKeyDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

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

/// `{ Compact, Between(Range) }`
#[derive(Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = EntityDeclarationPath<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantList {
    #[resolve_field]
    pub slots:
        Vec<WithSpan<Result<Slot<VariantDeclaration, UnparsedChunkItems>, UnparsedChunkItems>>>,
    pub commas_without_item: Vec<CommaWithoutItem>,
}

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
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, ResolvePosition)]
#[resolve_position(parent_type = VariantNameWrapperParent<'a>, resolved_node = IsographResolutionNode<'a>)]
pub struct VariantNameWrapper(pub common_lang_types::VariantName);

#[derive(Debug, derive_more::From)]
pub enum TypeAnnotationParent<'a> {
    #[from(skip)]
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    #[from(skip)]
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
    #[from(skip)]
    VariableDeclaration(VariableDeclarationPath<'a>),
    #[from(skip)]
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    #[from(skip)]
    WrappedTypeItem(WrappedTypeItemPath<'a>),
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
}

#[derive(Debug)]
pub enum TypeArgumentListParent<'a> {
    TypeAnnotation(Box<TypeAnnotationPath<'a>>),
    ValueType(ValueTypePath<'a>),
    Selection(SelectionPath<'a>),
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum TypeParameterListParent<'a> {
    EntityDeclaration(EntityDeclarationPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum WrappedTypeParent<'a> {
    Struct(EntityDeclarationPath<'a>),
    Variant(VariantDeclarationPath<'a>),
}

#[derive(Debug)]
pub enum VariantNameWrapperParent<'a> {
    Declaration(VariantDeclarationPath<'a>),
    Value(VariantValuePath<'a>),
}

pub type TypeAnnotationPath<'a> =
    PositionResolutionPath<&'a TypeAnnotation, TypeAnnotationParent<'a>>;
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

pub(crate) fn parse_type_annotation(
    cursor: &mut ItemCursor<'_>,
) -> Result<WithSpan<TypeAnnotation>, WithSpan<AstError>> {
    cursor.spanning(type_annotation)
}

fn type_annotation(cursor: &mut ItemCursor<'_>) -> Result<TypeAnnotation, WithSpan<AstError>> {
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::Type(DeclarationOrReference::Reference),
        Expectation::TypeAnnotation,
    )?
    .map(EntityNameWrapper);
    let arguments = consume_type_argument_list(cursor)?.map(|list| list.map(Postfix::boxed));
    TypeAnnotation { name, arguments }.wrap_ok()
}

pub(crate) fn consume_type_argument_list(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<TypeArgumentList>>, WithSpan<AstError>> {
    consume_angle_list(
        cursor,
        Expectation::TypeAnnotation,
        type_annotation,
        |slots, commas_without_item| TypeArgumentList {
            slots,
            commas_without_item,
        },
    )
}

pub(crate) fn consume_type_parameter_list(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<TypeParameterList>>, WithSpan<AstError>> {
    consume_angle_list(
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
        |slots, commas_without_item| TypeParameterList {
            slots,
            commas_without_item,
        },
    )
}

/// An angle group whose chunks `parse_item` reads. An empty group is the
/// error `Expected {missing}, found nothing more` at its interior.
fn consume_angle_list<P, L>(
    cursor: &mut ItemCursor<'_>,
    missing: Expectation,
    parse_item: impl Fn(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
    list: impl FnOnce(
        NonEmpty<WithSpan<Result<Slot<P, UnparsedChunkItems>, UnparsedChunkItems>>>,
        Vec<CommaWithoutItem>,
    ) -> L,
) -> Result<Option<WithSpan<L>>, WithSpan<AstError>> {
    let Some(group) = cursor.consume_group_if(
        BracketKind::Angle,
        IsographSemanticToken::AngleBracket,
        |cursor, children| {
            let slots = children.item.parse_each_chunk(
                cursor,
                Expectation::Separator(BracketKind::Angle),
                parse_item,
            );
            NonEmpty::from_vec(slots)
                .map(|slots| list(slots, children.item.commas_without_item.clone()))
                .ok_or_else(|| {
                    AstError::expected(missing, Found::EndOfChunk).with_span(children.location)
                })
        },
    ) else {
        return None.wrap_ok();
    };
    let location = group.location;
    group.item.map(|list| list.with_span(location).wrap_some())
}

pub(crate) fn consume_wrapped_type(
    cursor: &mut ItemCursor<'_>,
) -> Result<Option<WithSpan<WrappedType>>, WithSpan<AstError>> {
    let Some(group) = cursor.consume_group_if(
        BracketKind::Parenthesis,
        IsographSemanticToken::Parenthesis,
        |cursor, children| {
            first_chunk(cursor, children, Expectation::TypeAnnotation, |cursor| {
                parse_type_annotation(cursor).map(WrappedTypeItem)
            })
            .map(|(item, extra)| WrappedType {
                item,
                extra,
                commas_without_item: children.item.commas_without_item.clone(),
            })
        },
    ) else {
        return None.wrap_ok();
    };
    let location = group.location;
    group
        .item
        .map(|wrapped| wrapped.with_span(location).wrap_some())
}

/// The first chunk of a parenthesis group that holds one item, parsed with
/// `parse_item`, and each later chunk, unparsed. An empty group is the error
/// `Expected {missing}, found nothing more` at its interior.
pub(crate) fn first_chunk<P>(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
    missing: Expectation,
    parse_item: impl FnOnce(&mut ItemCursor<'_>) -> Result<P, WithSpan<AstError>>,
) -> Result<FirstChunk<P>, WithSpan<AstError>> {
    children
        .item
        .parse_first_chunk(
            cursor,
            Expectation::EndOfGroup(BracketKind::Parenthesis),
            parse_item,
        )
        .ok_or_else(|| AstError::expected(missing, Found::EndOfChunk).with_span(children.location))
}

pub(crate) fn parse_record_declaration(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
) -> RecordDeclaration {
    RecordDeclaration {
        slots: children.item.parse_each_chunk(
            cursor,
            Expectation::Separator(BracketKind::Brace),
            parse_record_key_declaration,
        ),
        commas_without_item: children.item.commas_without_item.clone(),
    }
}

fn parse_record_key_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<RecordKeyDeclaration, WithSpan<AstError>> {
    let (key, type_) = parse_name_colon(
        cursor,
        |cursor| {
            require_interned_identifier(
                cursor,
                IsographSemanticToken::ObjectKey,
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

pub(crate) fn parse_variant_list(
    cursor: &mut ItemCursor<'_>,
    children: &WithSpan<ChunkedLevel>,
) -> VariantList {
    VariantList {
        slots: children.item.parse_each_chunk(
            cursor,
            Expectation::Separator(BracketKind::Brace),
            parse_variant_declaration,
        ),
        commas_without_item: children.item.commas_without_item.clone(),
    }
}

fn parse_variant_declaration(
    cursor: &mut ItemCursor<'_>,
) -> Result<VariantDeclaration, WithSpan<AstError>> {
    let name = require_interned_identifier(
        cursor,
        IsographSemanticToken::EnumMember(DeclarationOrReference::Declaration),
        Expectation::VariantDeclaration,
    )?
    .map(VariantNameWrapper);
    let payload = consume_wrapped_type(cursor)?;
    VariantDeclaration { name, payload }.wrap_ok()
}
