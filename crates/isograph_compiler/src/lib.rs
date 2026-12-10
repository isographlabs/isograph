mod artifacts;
mod compiler_errors;
mod database;
mod directive_set;
mod entrypoint;
mod field_declaration;
mod generation_errors;
mod host_language;
mod iso_literals;
mod merged_selection;
mod normalization_ast;
mod protocol_shape;
mod query;
mod references;
mod schema;
mod selectable_for_path;
#[cfg(test)]
mod test_profile;
mod validation;
mod wrapper;

pub use artifacts::ArtifactPath;
pub use compiler_errors::{
    CompilerError, ProfileCompilerError, ProfileSchemaFileError, compiler_errors_in_file,
    schema_errors_in_file,
};
pub use database::{
    ClientId, DiskFile, DiskFileMap, EditorBufferKey, FileMembership, IsographDb,
    ProfileProtocolOptions, ProtocolOptions, SchemaPathMap, SourcePathMap, file_contents,
    protocol_options, schema_file_paths, source_file_paths,
};
pub use directive_set::{
    DisposableDirectiveParameters, DisposableDirectiveSet, EmptyDirectiveSet,
    LoadableDirectiveParameters, LoadableDirectiveSet, SelectableDeclarationDirectiveSet,
    SelectionDirectiveSet, directive_set,
};
pub use entrypoint::{
    EntrypointFetch, EntrypointWrapper, ProfileEntityNotFetchableError, ProfileEntrypointFetch,
    ProfileEntrypointNotFetchableError, ProfileFetchPlan, RootEntities, entity_fetch_plan,
    entrypoint_fetch_plan,
};
pub use field_declaration::{FieldDeclaration, field_declaration};
pub use generation_errors::{QueryGenerationError, iso_literal_generation_errors_in_file};
pub use host_language::*;
pub use iso_literals::{
    LiteralId, extract_iso_literals, iso_literal_extraction, iso_literal_host_errors_in_file,
    iso_literal_parse_errors_in_file, parsed_iso_literal, parsed_iso_literal_by_id,
    parsed_iso_literals_in_file, text_through_last_iso_literal,
};
pub use merged_selection::{
    AddedSelectionCollision, AliasCollision, CompletedCompositeTarget, CompletedConditional,
    CompletedIdentity, CompletedKey, CompletedSelectableSelection, CompletedSelection,
    CompletedSelectionMap, CompletedSelectionTarget, Condition, FieldSelectionMap,
    FieldSelectionMapError, FieldVariable, FixedRecordId, InlineCycle, MergeError, MergeKey,
    MergedArgument, MergedArguments, MergedCompositeTarget, MergedConditional, MergedObject,
    MergedObjectEntry, MergedSelectableSelection, MergedSelection, MergedSelectionMap,
    MergedSelectionTarget, MergedValue, NonNullVariableType, NormalizationAlias, RecordEntity,
    ResponseKey, SelectionKey, SelectionMapError, SelectionMapErrorKind, SourceFieldDeclaration,
    TopLevelError, UnknownFieldArgument, VariableType, complete, field_selection_map,
    field_variables, inlined_fields, source_field_declaration, variable_type,
};
pub use normalization_ast::{
    IntegerOutOfRange, NormalizationAst, NormalizationCompositeTarget, NormalizationNode,
    NormalizationObjectEntry, NormalizationRootRecord, NormalizationSelection,
    NormalizationSelectionSet, NormalizationTarget, NormalizationValue, normalization_ast,
};
pub use protocol_shape::{
    CompositeShape, Concreteness, EntityShape, IdentitySelection, SelectableShape,
};
pub use query::{
    EntrypointOperation, EntrypointQueryError, ProfileEntrypointQueryError, ProtocolQueryText,
    QueryArtifact, query_for_entrypoint,
};
pub use references::{ReferenceTarget, references_in_file};
pub use schema::{
    ClientPointerTarget, DefinitionLocation, Entity, EntityOrigin, LiteralContextOf, ProfileEntity,
    ProfileLookupError, ProfileSelectable, ProtocolEntity, ProtocolSelectable, Selectable,
    SelectableKind, ServerSelectable, SourceSelectableDefinition, SourceSelectableKind,
    entity_named, selectable_named, selectables_for_entity,
};
pub use selectable_for_path::{
    entity_for_selection_set_path, selectable_for_selectable_name_path,
    selectable_for_selection_parent, selectable_for_selection_path, selectable_target,
};
pub use validation::{
    DuplicateDefinitionError, DuplicateResponseName, EntityNotFetchableError,
    EntrypointNotFetchableError, InvalidEntityError, LoadableParentNotFetchable,
    MissingFieldArgument, ProfileLoadableParentNotFetchable, ProfileValidationError, SelectableKey,
    SelectionSetOnFieldWithoutTargetError, UnknownEntityError, UnknownSelectableError,
    ValidationError, iso_literal_validation_errors_in_file,
};
pub use wrapper::{Nullability, UnionWrapper, Wrapper, WrapperVariant};
