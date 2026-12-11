use std::convert::Infallible;
use std::path::Path;

use common_lang_types::{EntityName, SelectableName};
use isograph_compiler::{ClientId, CompilationProfile, IncludeFile, IsographDb, NetworkProtocol};
use isograph_extract_typescript::TypeScriptHostLanguage;

pub(crate) struct TestNetworkProtocol;

impl NetworkProtocol for TestNetworkProtocol {
    type SchemaFileError = Infallible;
    type ArgumentError = Infallible;

    fn should_include_schema_file(relative_path: &Path) -> IncludeFile {
        match relative_path.extension().and_then(|e| e.to_str()) {
            Some("graphql") => IncludeFile::Include,
            _ => IncludeFile::Skip,
        }
    }

    fn schema_file_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: common_lang_types::RelativePathToSourceFile,
    ) -> Option<Vec<span::WithSpan<Infallible>>> {
        isograph_compiler::file_contents(db, client, path)
            .as_ref()
            .map(|_| Vec::new())
    }

    fn selection_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
        _selectable: isograph_compiler::SelectableKey,
        _selection_name: span::Span,
        _arguments: Option<&span::WithSpan<isograph_parser::ArgumentList>>,
        _variables: Option<&span::WithSpan<isograph_parser::VariableDeclarationList>>,
    ) -> Vec<span::WithSpan<Infallible>> {
        Vec::new()
    }

    fn field_argument_errors<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
        _field_variables: Option<&span::WithSpan<isograph_parser::VariableDeclarationList>>,
        _arguments: Option<&span::WithSpan<isograph_parser::ArgumentList>>,
        _variables: Option<&span::WithSpan<isograph_parser::VariableDeclarationList>>,
    ) -> Vec<span::WithSpan<Infallible>> {
        Vec::new()
    }

    fn entities<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
        _name: EntityName,
    ) -> Vec<isograph_compiler::Entity> {
        Vec::new()
    }

    fn selectables_named<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
        _entity: EntityName,
        _selectable: SelectableName,
    ) -> Vec<isograph_compiler::Selectable> {
        Vec::new()
    }

    fn selectables<TProfile: CompilationProfile<NetworkProtocol = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
        _entity: EntityName,
    ) -> Vec<isograph_compiler::Selectable> {
        Vec::new()
    }
}

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
    type NetworkProtocol = graphql_network_protocol::GraphQLNetworkProtocol;
}
