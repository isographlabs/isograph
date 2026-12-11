mod argument_errors;
mod protocol_data;
mod schema_files;
mod schema_lookup;
#[cfg(test)]
mod tests;
mod variable_type;

use std::path::Path;

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use isograph_compiler::{
    ClientId, CompilationProfile, IncludeFile, IsographDb, NetworkProtocol, ProtocolEntity,
    ProtocolSelectable, SelectableKey,
};
use isograph_parser::{ArgumentList, VariableDeclarationList};
use span::WithSpan;

pub use argument_errors::{
    ArgumentOf, GraphQLArgumentError, InputFieldOf, LiteralKind, LiteralTypeMismatch,
    VariableTypeMismatch,
};
pub use protocol_data::{
    DuplicateInputField, GraphQLCompositeData, GraphQLEntityData, GraphQLSelectableData,
    GraphQLSelectableLookupError, RefinementCollision, RefinementTargetError, graphql_entity,
    graphql_selectable, graphql_selectables,
};
pub use schema_files::{GraphQLSchemaFileError, graphql_schema_file_errors, parsed_schema_file};
pub use schema_lookup::{
    DuplicateDefinition, DuplicateField, EntityLookupError, EntitySyntaxError,
    ExtensionKindMismatch, ExtensionWithoutDefinition, InSchemaFile, SchemaEntity,
    SelectableLookupError, entity_named, selectable_named,
};
pub use variable_type::{NonNullVariableType, VariableType};

pub struct GraphQLNetworkProtocol;

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum GraphQLLookupError {
    #[error("{0}")]
    Entity(EntityLookupError),
    #[error("{0}")]
    Selectable(GraphQLSelectableLookupError),
}

impl NetworkProtocol for GraphQLNetworkProtocol {
    type EntityData = GraphQLEntityData;
    type SelectableData = GraphQLSelectableData;
    type LookupError = GraphQLLookupError;
    type SchemaFileError = GraphQLSchemaFileError;
    type ArgumentError = GraphQLArgumentError;

    fn should_include_schema_file(relative_path: &Path) -> IncludeFile {
        match relative_path.extension().and_then(|e| e.to_str()) {
            Some("graphql" | "graphqls") => IncludeFile::Include,
            _ => IncludeFile::Skip,
        }
    }

    fn schema_file_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Option<Vec<WithSpan<GraphQLSchemaFileError>>> {
        graphql_schema_file_errors(db, client, path).clone()
    }

    fn selection_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        selectable: SelectableKey,
        selection_name: span::Span,
        arguments: Option<&WithSpan<ArgumentList>>,
        variables: Option<&WithSpan<VariableDeclarationList>>,
    ) -> Vec<WithSpan<GraphQLArgumentError>> {
        argument_errors::selection_argument_errors(
            db,
            client,
            selectable,
            selection_name,
            arguments,
            variables,
        )
    }

    fn field_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field_variables: Option<&WithSpan<VariableDeclarationList>>,
        arguments: Option<&WithSpan<ArgumentList>>,
        variables: Option<&WithSpan<VariableDeclarationList>>,
    ) -> Vec<WithSpan<GraphQLArgumentError>> {
        argument_errors::field_argument_errors(db, client, field_variables, arguments, variables)
    }

    fn entity<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> Result<Option<ProtocolEntity<GraphQLEntityData>>, GraphQLLookupError> {
        graphql_entity(db, client, name)
            .clone()
            .map_err(GraphQLLookupError::from)
    }

    fn selectable<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
        selectable: SelectableName,
    ) -> Result<Option<ProtocolSelectable<GraphQLSelectableData>>, GraphQLLookupError> {
        graphql_selectable(db, client, entity, selectable)
            .clone()
            .map_err(GraphQLLookupError::from)
    }

    fn selectables<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> Vec<(SelectableName, ProtocolSelectable<GraphQLSelectableData>)> {
        graphql_selectables(db, client, entity).clone()
    }
}
