use std::collections::BTreeSet;
use std::path::PathBuf;

use common_lang_types::{
    DefinitionLocation, Diagnostic, FileSpan, RelativePathToSourceFile, SelectableName,
};
use graphql_schema_parser::{ParsedSchema, parse_schema};
use isograph_compiler::{
    ClientId, CompilationProfile, Field, FieldOwner, HostLanguage, IsographDb, Plugin, PluginError,
    file_contents, plugin_file,
};
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;

/// Reports the syntax errors of a GraphQL schema. It defines no fields yet.
#[derive(Debug)]
pub struct GraphQLPlugin;

#[derive(Deserialize)]
pub struct GraphQLConfig {
    /// Relative to the folder of the config file.
    schema: PathBuf,
    #[serde(default)]
    schema_extensions: Vec<PathBuf>,
}

impl GraphQLConfig {
    fn files(&self) -> impl Iterator<Item = &PathBuf> {
        std::iter::once(self.schema.reference()).chain(self.schema_extensions.reference())
    }
}

impl<THostLanguage: HostLanguage> Plugin<THostLanguage> for GraphQLPlugin {
    const NAME: &'static str = "graphql";

    type Config = GraphQLConfig;

    fn files(config: &GraphQLConfig) -> Vec<PathBuf> {
        config.files().cloned().collect()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &GraphQLConfig,
        _: FieldOwner,
        _: SelectableName,
    ) -> Option<Field<THostLanguage>> {
        None
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &GraphQLConfig,
        _: FieldOwner,
    ) -> Vec<SelectableName> {
        Vec::new()
    }

    fn errors<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
    ) -> Vec<PluginError> {
        let paths = config
            .files()
            .map(|file| plugin_file(db, file))
            .collect::<BTreeSet<_>>();
        paths
            .into_iter()
            .flat_map(|path| syntax_errors(db, client, path))
            .collect()
    }
}

/// `None` if the file has no text.
#[memo]
fn parsed_schema<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<ParsedSchema> {
    file_contents(db, client, path).as_deref().map(parse_schema)
}

fn syntax_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> impl Iterator<Item = PluginError> {
    parsed_schema(db, client, path)
        .iter()
        .flat_map(|ParsedSchema(definitions)| definitions)
        .filter_map(|definition| definition.as_ref().err())
        .map(move |definition| {
            let error = definition.item.error.reference();
            Diagnostic::new(
                error.item.to_string(),
                DefinitionLocation {
                    path,
                    span: FileSpan(error.location),
                },
            )
        })
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::{Path, PathBuf};

    use common_lang_types::{
        AbsolutePath, CurrentWorkingDirectory, DefinitionLocation, Diagnostic, FileSpan,
        RelativePathToSourceFile,
    };
    use isograph_compiler::{
        ClientId, CompilationProfile, IsographDb, Plugin, PluginError, plugin_file,
    };
    use isograph_extract_typescript::TypeScriptHostLanguage;
    use pico::Database;
    use prelude::Postfix;
    use span::Span;

    use super::{GraphQLConfig, GraphQLPlugin};

    struct TestProfile;

    impl CompilationProfile for TestProfile {
        type HostLanguage = TypeScriptHostLanguage;
    }

    fn path(db: &IsographDb<TestProfile>, file: &str) -> RelativePathToSourceFile {
        plugin_file(db, Path::new(file))
    }

    fn project(schema: &str, extension: &str) -> IsographDb<TestProfile> {
        let mut db = IsographDb::default();
        let directory =
            AbsolutePath::try_from(PathBuf::from("/project")).expect("the path is absolute");
        db.set(
            CurrentWorkingDirectory::try_from(directory.reference()).expect("the path is UTF-8"),
        );
        db.insert_disk_file(path(db.reference(), "schema.graphql"), schema.to_owned());
        db.insert_disk_file(
            path(db.reference(), "extension.graphql"),
            extension.to_owned(),
        );
        db
    }

    fn errors(db: &IsographDb<TestProfile>) -> Vec<PluginError> {
        let config = GraphQLConfig {
            schema: "schema.graphql".to(),
            schema_extensions: PathBuf::from("extension.graphql").wrap_vec(),
        };
        GraphQLPlugin::errors(db, ClientId(1), config.reference())
    }

    #[test]
    fn a_mistake_is_an_error_at_its_place() {
        let db = project("scalar Date", "scalar Time type Pet { id }");
        assert_eq!(
            errors(db.reference()),
            [Diagnostic::new(
                "Expected colon (':'), found closing brace ('}').",
                DefinitionLocation {
                    path: path(db.reference(), "extension.graphql"),
                    span: FileSpan(Span::new(26, 27)),
                },
            )]
        );
    }

    thread_local! {
        static PARSES: Cell<usize> = const { Cell::new(0) };
    }

    /// Counts the calls of `file_contents`, because each parse calls it once.
    struct CountParses;

    impl tracing::Subscriber for CountParses {
        fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
            metadata.name() == "file_contents"
        }

        fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            PARSES.set(PARSES.get() + 1);
            tracing::span::Id::from_u64(1)
        }

        fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
        fn event(&self, _: &tracing::Event<'_>) {}
        fn enter(&self, _: &tracing::span::Id) {}
        fn exit(&self, _: &tracing::span::Id) {}
    }

    #[test]
    fn an_edit_of_one_file_parses_only_that_file() {
        // A subscriber of one thread misses the spans that another thread
        // reached first.
        tracing::subscriber::set_global_default(CountParses)
            .expect("no other test sets the subscriber of the process");
        tracing::callsite::rebuild_interest_cache();
        let mut db = project("scalar Date", "scalar Time");
        errors(db.reference());
        assert_eq!(PARSES.get(), 2);
        db.insert_disk_file(
            path(db.reference(), "schema.graphql"),
            "scalar Day".to_owned(),
        );
        errors(db.reference());
        assert_eq!(PARSES.get(), 3);
    }
}
