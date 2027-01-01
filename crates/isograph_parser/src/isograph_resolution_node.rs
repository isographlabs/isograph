use crate::{
    AliasedSelectionPath, ArgumentListPath, ArgumentPath, ArgumentSlotPath, BooleanValuePath,
    ChunkPath, ChunkSeparatorPath, ChunkedGroupPath, ChunkedLevelPath, ChunkedRootPath,
    CloseBracketPath, EntityDeclarationPath, EntityNameWrapperPath, EntityValuePath,
    IntroducedNameSlotPath, IntroducedNamesPath, IsoLiteralParsePath,
    IsographDirectiveNameWrapperPath, IsographFieldDirectiveListPath, IsographFieldDirectivePath,
    LayerNameWrapperPath, ListLiteralPath, ListLiteralValuePath, ListLiteralValueSlotPath,
    LoadableDeclarationPath, LoadableKeywordPath, MatchArmPath, MatchArmSlotPath, MatchArmsPath,
    NonBracketTokenPath, NumberValuePath, ObjectEntryPath, ObjectEntrySlotPath, ObjectLiteralPath,
    OpaqueTypeNamePath, OpenBracketPath, PayloadValuePath, PayloadValueSlotPath,
    RecordDeclarationPath, RecordKeyDeclarationPath, RecordKeyDeclarationSlotPath,
    SelectableDeclarationPath, SelectableNameWrapperPath, SelectionNameWrapperPath, SelectionPath,
    SelectionSetPath, SelectionSlotPath, StarredPath, StaysPath, StringLiteralValueWrapperPath,
    TargetTypeArgumentListPath, TargetTypeArgumentSlotPath, TargetTypePath, TypeAnnotationPath,
    TypeArgumentListPath, TypeArgumentSlotPath, TypeParameterListPath,
    TypeParameterNameWrapperPath, TypeParameterSlotPath, UnclosedAnglePath, UnparsedChunkItemsPath,
    UnwrapPath, UnwrappedSelectionSetPath, ValueKeyNameWrapperPath, VariableDeclarationListPath,
    VariableDeclarationPath, VariableDeclarationSlotPath, VariableNameWrapperPath,
    VariantDeclarationPath, VariantDeclarationSlotPath, VariantListPath, VariantNameWrapperPath,
    VariantSelectionPath, VariantValuePath, WildcardPath, WrappedTypeItemPath,
    WrappedTypeItemSlotPath, WrappedTypePath, WrappedValuePath,
};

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
    ArgumentList(ArgumentListPath<'a>),
    ObjectLiteral(ObjectLiteralPath<'a>),
    Argument(ArgumentPath<'a>),
    ObjectEntry(ObjectEntryPath<'a>),
    ValueKeyNameWrapper(ValueKeyNameWrapperPath<'a>),
    VariableNameWrapper(VariableNameWrapperPath<'a>),
    #[from]
    VariableDeclarationSlot(VariableDeclarationSlotPath<'a>),
    VariableDeclarationList(VariableDeclarationListPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    StringLiteralValueWrapper(StringLiteralValueWrapperPath<'a>),
    NumberValue(NumberValuePath<'a>),
    BooleanValue(BooleanValuePath<'a>),
    #[from]
    SelectionSlot(SelectionSlotPath<'a>),
    SelectionSet(SelectionSetPath<'a>),
    MatchArms(MatchArmsPath<'a>),
    #[from]
    MatchArmSlot(MatchArmSlotPath<'a>),
    MatchArm(MatchArmPath<'a>),
    Wildcard(WildcardPath<'a>),
    AliasedSelection(AliasedSelectionPath<'a>),
    Selection(SelectionPath<'a>),
    VariantSelection(VariantSelectionPath<'a>),
    SelectionNameWrapper(SelectionNameWrapperPath<'a>),
    UnwrappedSelectionSet(UnwrappedSelectionSetPath<'a>),
    Unwrap(UnwrapPath<'a>),
    Starred(StarredPath<'a>),
    IntroducedNames(IntroducedNamesPath<'a>),
    #[from]
    IntroducedNameSlot(IntroducedNameSlotPath<'a>),
    LayerNameWrapper(LayerNameWrapperPath<'a>),
    Stays(StaysPath<'a>),
    IsographFieldDirectiveList(IsographFieldDirectiveListPath<'a>),
    IsographFieldDirective(IsographFieldDirectivePath<'a>),
    IsographDirectiveNameWrapper(IsographDirectiveNameWrapperPath<'a>),
    EntityValue(EntityValuePath<'a>),
    VariantValue(VariantValuePath<'a>),
    WrappedValue(WrappedValuePath<'a>),
    PayloadValue(PayloadValuePath<'a>),
    #[from]
    PayloadValueSlot(PayloadValueSlotPath<'a>),
    ListLiteral(ListLiteralPath<'a>),
    ListLiteralValue(ListLiteralValuePath<'a>),
    #[from]
    ListLiteralValueSlot(ListLiteralValueSlotPath<'a>),
    UnclosedAngle(UnclosedAnglePath<'a>),
    TypeParameterList(TypeParameterListPath<'a>),
    #[from]
    TypeParameterSlot(TypeParameterSlotPath<'a>),
    TypeParameterNameWrapper(TypeParameterNameWrapperPath<'a>),
    #[from]
    TypeArgumentList(TypeArgumentListPath<'a>),
    #[from]
    TypeArgumentSlot(TypeArgumentSlotPath<'a>),
    #[from]
    TypeAnnotation(TypeAnnotationPath<'a>),
    #[from]
    TargetTypeArgumentList(TargetTypeArgumentListPath<'a>),
    #[from]
    TargetTypeArgumentSlot(TargetTypeArgumentSlotPath<'a>),
    #[from]
    TargetType(TargetTypePath<'a>),
    OpaqueTypeName(OpaqueTypeNamePath<'a>),
    WrappedType(WrappedTypePath<'a>),
    #[from]
    WrappedTypeItemSlot(WrappedTypeItemSlotPath<'a>),
    WrappedTypeItem(WrappedTypeItemPath<'a>),
    RecordDeclaration(RecordDeclarationPath<'a>),
    #[from]
    RecordKeyDeclarationSlot(RecordKeyDeclarationSlotPath<'a>),
    RecordKeyDeclaration(RecordKeyDeclarationPath<'a>),
    VariantList(VariantListPath<'a>),
    #[from]
    VariantDeclarationSlot(VariantDeclarationSlotPath<'a>),
    VariantDeclaration(VariantDeclarationPath<'a>),
    VariantNameWrapper(VariantNameWrapperPath<'a>),
}
