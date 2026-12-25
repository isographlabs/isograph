use crate::{
    AliasedSelectionPath, ArgumentListPath, ArgumentPath, ArgumentSlotPath, BooleanValuePath,
    ChunkPath, ChunkSeparatorPath, ChunkedGroupPath, ChunkedLevelPath, ChunkedRootPath,
    CloseBracketPath, DescriptionPath, EntityDeclarationPath, EntityNameWrapperPath,
    EntityValuePath, IsoLiteralParsePath, IsographDirectiveNameWrapperPath,
    IsographFieldDirectiveListPath, IsographFieldDirectivePath, ListLiteralPath,
    ListLiteralValuePath, ListLiteralValueSlotPath, LoadableDeclarationPath, LoadableKeywordPath,
    MatchArmPath, MatchArmSlotPath, MatchArmsPath, NonBracketTokenPath, NumberValuePath,
    ObjectEntryPath, ObjectEntrySlotPath, ObjectLiteralPath, OpenBracketPath, PayloadValuePath,
    PayloadValueSlotPath, RecordDeclarationPath, RecordKeyDeclarationPath,
    RecordKeyDeclarationSlotPath, SelectableDeclarationPath, SelectableNameWrapperPath,
    SelectionNameWrapperPath, SelectionPath, SelectionSetPath, SelectionSlotPath,
    StringLiteralValueWrapperPath, TypeAnnotationPath, TypeArgumentListPath, TypeArgumentSlotPath,
    TypeParameterListPath, TypeParameterNameWrapperPath, TypeParameterSlotPath, UnclosedAnglePath,
    UnparsedChunkItemsPath, ValueKeyNameWrapperPath, VariableDeclarationListPath,
    VariableDeclarationPath, VariableDeclarationSlotPath, VariableNameWrapperPath,
    VariantDeclarationPath, VariantDeclarationSlotPath, VariantListPath, VariantNameWrapperPath,
    VariantSelectionPath, VariantValuePath, WildcardPath, WrappedTypeItemPath,
    WrappedTypeItemSlotPath, WrappedTypePath, WrappedValuePath,
};

/// The node that a position resolves to. A position inside an unparsed region
/// resolves to a node of the chunk tree.
#[derive(Debug, derive_more::From, strum::Display)]
pub enum IsographResolutionNode<'a> {
    #[from]
    IsoLiteralSlot(IsoLiteralParsePath<'a>),
    #[from]
    ChunkedRoot(ChunkedRootPath<'a>),
    EntityDeclaration(EntityDeclarationPath<'a>),
    LoadableDeclaration(LoadableDeclarationPath<'a>),
    LoadableKeyword(LoadableKeywordPath<'a>),
    SelectableDeclaration(SelectableDeclarationPath<'a>),
    Description(DescriptionPath<'a>),
    EntityNameWrapper(EntityNameWrapperPath<'a>),
    SelectableNameWrapper(SelectableNameWrapperPath<'a>),
    UnparsedChunkItems(UnparsedChunkItemsPath<'a>),
    ChunkedLevel(ChunkedLevelPath<'a>),
    /// A span resolves to the group when it contains a bracket of the group and
    /// part of the interior, such as `{ ba` in `foo { bar }`. A one-character
    /// span never resolves to the group.
    ChunkedGroup(ChunkedGroupPath<'a>),
    Chunk(ChunkPath<'a>),
    ChunkSeparator(ChunkSeparatorPath<'a>),
    NonBracketToken(NonBracketTokenPath<'a>),
    OpenBracket(OpenBracketPath<'a>),
    CloseBracket(CloseBracketPath<'a>),
    #[from]
    ArgumentSlot(ArgumentSlotPath<'a>),
    #[from]
    ObjectEntrySlot(ObjectEntrySlotPath<'a>),
    #[from]
    ArgumentList(ArgumentListPath<'a>),
    #[from]
    ObjectLiteral(ObjectLiteralPath<'a>),
    Argument(ArgumentPath<'a>),
    ObjectEntry(ObjectEntryPath<'a>),
    ValueKeyNameWrapper(ValueKeyNameWrapperPath<'a>),
    VariableNameWrapper(VariableNameWrapperPath<'a>),
    #[from]
    VariableDeclarationSlot(VariableDeclarationSlotPath<'a>),
    #[from]
    VariableDeclarationList(VariableDeclarationListPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    StringLiteralValueWrapper(StringLiteralValueWrapperPath<'a>),
    NumberValue(NumberValuePath<'a>),
    BooleanValue(BooleanValuePath<'a>),
    #[from]
    SelectionSlot(SelectionSlotPath<'a>),
    #[from]
    SelectionSet(SelectionSetPath<'a>),
    #[from]
    MatchArms(MatchArmsPath<'a>),
    #[from]
    MatchArmSlot(MatchArmSlotPath<'a>),
    MatchArm(MatchArmPath<'a>),
    Wildcard(WildcardPath<'a>),
    AliasedSelection(AliasedSelectionPath<'a>),
    Selection(SelectionPath<'a>),
    VariantSelection(VariantSelectionPath<'a>),
    SelectionNameWrapper(SelectionNameWrapperPath<'a>),
    IsographFieldDirectiveList(IsographFieldDirectiveListPath<'a>),
    IsographFieldDirective(IsographFieldDirectivePath<'a>),
    IsographDirectiveNameWrapper(IsographDirectiveNameWrapperPath<'a>),
    EntityValue(EntityValuePath<'a>),
    VariantValue(VariantValuePath<'a>),
    #[from]
    WrappedValue(WrappedValuePath<'a>),
    PayloadValue(PayloadValuePath<'a>),
    #[from]
    PayloadValueSlot(PayloadValueSlotPath<'a>),
    #[from]
    ListLiteral(ListLiteralPath<'a>),
    ListLiteralValue(ListLiteralValuePath<'a>),
    #[from]
    ListLiteralValueSlot(ListLiteralValueSlotPath<'a>),
    UnclosedAngle(UnclosedAnglePath<'a>),
    #[from]
    TypeParameterList(TypeParameterListPath<'a>),
    #[from]
    TypeParameterSlot(TypeParameterSlotPath<'a>),
    TypeParameterNameWrapper(TypeParameterNameWrapperPath<'a>),
    #[from]
    TypeArgumentList(TypeArgumentListPath<'a>),
    #[from]
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
    TypeAnnotation(TypeAnnotationPath<'a>),
    #[from]
    WrappedType(WrappedTypePath<'a>),
    #[from]
    WrappedTypeItemSlot(WrappedTypeItemSlotPath<'a>),
    WrappedTypeItem(WrappedTypeItemPath<'a>),
    #[from]
    RecordDeclaration(RecordDeclarationPath<'a>),
    #[from]
    RecordKeyDeclarationSlot(RecordKeyDeclarationSlotPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    #[from]
    VariantList(VariantListPath<'a>),
    #[from]
    VariantDeclarationSlot(VariantDeclarationSlotPath<'a>),
    VariantDeclaration(VariantDeclarationPath<'a>),
    VariantNameWrapper(VariantNameWrapperPath<'a>),
}
