use crate::{
    ArgumentListPath, ArgumentNameWrapperPath, ArgumentPath, ArgumentSlotPath, BooleanValuePath,
    ChunkPath, ChunkSeparatorPath, ChunkedGroupPath, ChunkedLevelPath, ChunkedRootPath,
    CloseBracketPath, DescriptionPath, EntityDeclarationPath, EntityNameWrapperPath,
    EntrypointDeclarationPath, IntegerValuePath, IsoLiteralParsePath,
    IsographDirectiveNameWrapperPath, IsographFieldDirectiveListPath, IsographFieldDirectivePath,
    ListLiteralPath, ListLiteralValuePath, ListLiteralValueSlotPath, ListTypeAnnotationPath,
    NamedTypeAnnotationPath, NonBracketTokenPath, NullValuePath, ObjectEntryPath,
    ObjectEntrySlotPath, ObjectLiteralPath, OpenBracketPath, SelectableDeclarationPath,
    SelectableNameWrapperPath, SelectionNameWrapperPath, SelectionPath, SelectionSetPath,
    SelectionSlotPath, StringLiteralValueWrapperPath, UnionTypeAnnotationPath,
    UnparsedChunkItemsPath, ValueKeyNameWrapperPath, VariableDeclarationListPath,
    VariableDeclarationOrUsagePath, VariableDeclarationPath, VariableDeclarationSlotPath,
    VariableNameWrapperPath, VariableUsePath,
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
    EntrypointDeclaration(EntrypointDeclarationPath<'a>),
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
    ArgumentList(ArgumentListPath<'a>),
    ObjectLiteral(ObjectLiteralPath<'a>),
    Argument(ArgumentPath<'a>),
    ObjectEntry(ObjectEntryPath<'a>),
    ArgumentNameWrapper(ArgumentNameWrapperPath<'a>),
    ValueKeyNameWrapper(ValueKeyNameWrapperPath<'a>),
    VariableUse(VariableUsePath<'a>),
    VariableNameWrapper(VariableNameWrapperPath<'a>),
    VariableDeclarationOrUsage(VariableDeclarationOrUsagePath<'a>),
    #[from]
    VariableDeclarationSlot(VariableDeclarationSlotPath<'a>),
    VariableDeclarationList(VariableDeclarationListPath<'a>),
    VariableDeclaration(VariableDeclarationPath<'a>),
    StringLiteralValueWrapper(StringLiteralValueWrapperPath<'a>),
    IntegerValue(IntegerValuePath<'a>),
    BooleanValue(BooleanValuePath<'a>),
    NullValue(NullValuePath<'a>),
    #[from]
    SelectionSlot(SelectionSlotPath<'a>),
    SelectionSet(SelectionSetPath<'a>),
    Selection(SelectionPath<'a>),
    SelectionNameWrapper(SelectionNameWrapperPath<'a>),
    NamedTypeAnnotation(NamedTypeAnnotationPath<'a>),
    ListTypeAnnotation(ListTypeAnnotationPath<'a>),
    UnionTypeAnnotation(UnionTypeAnnotationPath<'a>),
    IsographFieldDirectiveList(IsographFieldDirectiveListPath<'a>),
    IsographFieldDirective(IsographFieldDirectivePath<'a>),
    IsographDirectiveNameWrapper(IsographDirectiveNameWrapperPath<'a>),
    ListLiteral(ListLiteralPath<'a>),
    ListLiteralValue(ListLiteralValuePath<'a>),
    #[from]
    ListLiteralValueSlot(ListLiteralValueSlotPath<'a>),
}
