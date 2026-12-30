use std::path::PathBuf;

use common_lang_types::{
    ConstExportName, Diagnostic, FileSpan, RelativePathToSourceFile, SelectableName,
};
use graphql_schema_parser::{ParsedSchema, parse_schema};
use isograph_compiler::{
    ClientId, CompilationProfile, Field, FieldOwner, HostLanguage, IsographDb, Plugin,
    file_contents,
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

impl<THostLanguage: HostLanguage> Plugin<THostLanguage> for GraphQLPlugin {
    const NAME: &'static str = "graphql";

    type Config = GraphQLConfig;

    fn files(config: &GraphQLConfig) -> Vec<PathBuf> {
        std::iter::once(config.schema.reference())
            .chain(config.schema_extensions.reference())
            .cloned()
            .collect()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &GraphQLConfig,
        _: FieldOwner,
        _: SelectableName,
    ) -> Option<Field> {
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

    fn artifact<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &GraphQLConfig,
        _: ConstExportName,
    ) -> Option<THostLanguage::Artifact> {
        None
    }

    fn errors<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        _: &GraphQLConfig,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        parsed_schema(db, client, path)
            .iter()
            .flat_map(|ParsedSchema(definitions)| definitions)
            .filter_map(|definition| definition.as_ref().err())
            .map(|definition| {
                let error = definition.item.error.reference();
                Diagnostic::new(error.item.to_string(), FileSpan(error.location))
            })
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

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::path::{Path, PathBuf};

    use common_lang_types::{
        AbsolutePath, CurrentWorkingDirectory, Diagnostic, FileSpan, RelativePathToSourceFile,
    };
    use isograph_compiler::{
        ClientId, CompilationProfile, ConfigFile, ConfigText, IsographDb, compiler_errors_in_file,
        plugin_file,
    };
    use isograph_extract_typescript::TypeScriptHostLanguage;
    use pico::Database;
    use prelude::Postfix;
    use span::Span;

    use super::GraphQLPlugin;

    struct TestProfile;

    impl CompilationProfile for TestProfile {
        type HostLanguage = TypeScriptHostLanguage;
    }

    const CLIENT: ClientId = ClientId(1);

    fn path(db: &IsographDb<TestProfile>, file: &str) -> RelativePathToSourceFile {
        plugin_file(db, Path::new(file))
    }

    fn write(db: &mut IsographDb<TestProfile>, file: &str, text: &str) {
        db.insert_disk_file(path(db, file), text.to_owned());
    }

    fn project() -> IsographDb<TestProfile> {
        let mut db = IsographDb::new(&[&GraphQLPlugin]);
        let directory =
            AbsolutePath::try_from(PathBuf::from("/project")).expect("the path is absolute");
        db.set(
            CurrentWorkingDirectory::try_from(directory.reference()).expect("the path is UTF-8"),
        );
        let config = r#"{ "source_files": ["src/**"], "plugins": { "graphql": { "schema": "schema.graphql", "schema_extensions": ["extension.graphql"] } } }"#;
        db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
        db
    }

    #[test]
    fn a_mistake_is_an_error_at_its_place() {
        let mut db = project();
        write(&mut db, "extension.graphql", "scalar Time type Pet { id }");
        assert_eq!(
            compiler_errors_in_file(
                db.reference(),
                CLIENT,
                path(db.reference(), "extension.graphql")
            ),
            &Diagnostic::new(
                "Expected colon (':'), found closing brace ('}').",
                FileSpan(Span::new(26, 27)),
            )
            .wrap_vec()
            .wrap_ok()
            .wrap_some()
        );
    }

    thread_local! {
        static CHECKS: Cell<usize> = const { Cell::new(0) };
    }

    /// Counts the calls of `iso_literal_host_errors_in_file`, because each
    /// check of a source file calls it once.
    struct CountChecks;

    impl tracing::Subscriber for CountChecks {
        fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
            metadata.name() == "iso_literal_host_errors_in_file"
        }

        fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            CHECKS.set(CHECKS.get() + 1);
            tracing::span::Id::from_u64(1)
        }

        fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
        fn event(&self, _: &tracing::Event<'_>) {}
        fn enter(&self, _: &tracing::span::Id) {}
        fn exit(&self, _: &tracing::span::Id) {}
    }

    #[test]
    fn a_mistake_in_a_schema_does_not_check_a_source_file_again() {
        // A subscriber of one thread misses the spans that another thread
        // reached first.
        tracing::subscriber::set_global_default(CountChecks)
            .expect("no other test sets the subscriber of the process");
        tracing::callsite::rebuild_interest_cache();
        let mut db = project();
        write(&mut db, "src/a.ts", "");
        write(&mut db, "schema.graphql", "scalar Date");
        let source = path(db.reference(), "src/a.ts");
        compiler_errors_in_file(db.reference(), CLIENT, source);
        write(&mut db, "schema.graphql", "scalar");
        compiler_errors_in_file(db.reference(), CLIENT, source);
        assert_eq!(CHECKS.get(), 1);
    }
}
