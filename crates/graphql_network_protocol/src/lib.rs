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
    ClientId, CompilationProfile, Entity, IncludeFile, IsographDb, NetworkProtocol, Selectable,
    SelectableKey,
};
use isograph_parser::{ArgumentList, VariableDeclarationList};
use span::WithSpan;

pub use argument_errors::{
    ArgumentOf, GraphQLArgumentError, InputFieldOf, LiteralKind, LiteralTypeMismatch,
    VariableTypeMismatch,
};
pub use protocol_data::{graphql_entities, graphql_selectables, graphql_selectables_named};
pub use schema_files::{GraphQLSchemaFileError, graphql_schema_file_errors, parsed_schema_file};
pub use schema_lookup::{InSchemaFile, SchemaEntity, entities_named, entity_named, fields_named};
pub use variable_type::{NonNullVariableType, VariableType};

pub struct GraphQLNetworkProtocol;

impl NetworkProtocol for GraphQLNetworkProtocol {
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

    fn entities<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> Vec<Entity> {
        graphql_entities(db, client, name).clone()
    }

    fn selectables_named<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
        selectable: SelectableName,
    ) -> Vec<Selectable> {
        graphql_selectables_named(db, client, entity, selectable).clone()
    }

    fn selectables<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> Vec<Selectable> {
        graphql_selectables(db, client, entity).clone()
    }
}
