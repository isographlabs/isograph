use std::path::PathBuf;

use common_lang_types::{
    Diagnostic, EntityName, FileSpan, RelativePathToSourceFile, SelectableName,
};
use graphql_schema_parser::ParsedSchema;
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{ARRAY, BOOLEAN, EntityType, NUMBER, ROOT, STRING, option_type, root_type};
use isograph_compiler::{
    ClientId, CompilationProfile, EmptyDirectiveSet, Entity, Field, FieldOwner, FieldParameter,
    IsoType, IsographDb, ParameterSource, Plugin, PluginFile, SelectableDeclarationDirectiveSet,
    WithFiles,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico_macros::memo;
use prelude::Postfix;
use serde::Deserialize;
use typescript_artifacts::TypeScriptArtifact;

mod schema;

use crate::schema::{
    GraphQLType, NonNullType, ObjectField, object_field, object_fields, parsed_schema, query_type,
};

/// The type of the global `graphqlStore`.
const STORE: &str = "GraphQLStore";

/// A bundler removes a call with this mark if nothing uses its result.
const PURE: &str = "/* @__PURE__ */";

/// Reports the syntax errors of a GraphQL schema, and defines the fields of the
/// query type on `Root`. A field reads from the global `graphqlStore`. The
/// plugin defines only fields whose type and arguments are made of built-in
/// scalars.
#[derive(Debug)]
pub struct GraphQLPlugin;

#[derive(Clone, Debug, PartialEq, Eq, Hash, Deserialize)]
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

impl Plugin<TypeScriptHostLanguage> for GraphQLPlugin {
    const NAME: &'static str = "graphql";

    type Config = GraphQLConfig;

    fn files(config: &GraphQLConfig) -> Vec<PathBuf> {
        config.files().cloned().collect()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &GraphQLConfig,
        name: EntityName,
    ) -> Option<WithFiles<Entity, TypeScriptHostLanguage>> {
        (name == STORE).to_option().map(|()| {
            let file = store_file();
            WithFiles {
                value: Entity::Opaque(file.export(STORE)),
                files: file.wrap_vec(),
            }
        })
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &GraphQLConfig,
    ) -> Vec<EntityName> {
        STORE.intern().to::<EntityName>().wrap_vec()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<WithFiles<Field, TypeScriptHostLanguage>> {
        let FieldOwner::Entity(entity) = owner else {
            return None;
        };
        let (object, field) = defined_field(db, client, config, entity, name)?;
        let mut parameters = signature(field)?;
        parameters.push(FieldParameter {
            name: "graphqlStore".intern().to(),
            type_: entity_type(STORE.intern().to(), Vec::new()),
            source: ParameterSource::Global,
        });
        let file = PluginFile::named(
            format!("{object}$fields").as_str(),
            TypeScriptArtifact(fields_text(db, client, config, object).clone()),
        );
        let field = Field {
            parent: root_type(),
            parameters,
            target: None,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: file.export(format!("{object}${name}").as_str()),
        };
        WithFiles {
            value: field,
            files: vec![file, store_file()],
        }
        .wrap_some()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        owner: FieldOwner,
    ) -> Vec<SelectableName> {
        let FieldOwner::Entity(entity) = owner else {
            return Vec::new();
        };
        let object = query_type(db, client, config).dereference();
        object_fields(db, client, config, object)
            .keys()
            .copied()
            .filter(|name| defined_field(db, client, config, entity, name.dereference()).is_some())
            .collect()
    }

    fn errors<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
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

fn store_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("store.ts").to_owned();
    PluginFile::named("store", TypeScriptArtifact(text))
}

/// The text of the file with the functions of all fields that the plugin
/// defines from `object`.
#[memo]
fn fields_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
) -> String {
    let exports = object_fields(db, client, config, object)
        .iter()
        .filter_map(|(name, field)| {
            signature(field)?;
            let convert = conversion(field.type_.reference())?;
            format!(
                "export const {object}${name} = {PURE} store.readScalar('{name}', {convert});\n"
            )
            .wrap_some()
        })
        .collect::<Vec<_>>()
        .concat();
    format!("import * as store from './store';\n\n{exports}")
}

/// The field `name` that the plugin defines on `entity`, and the object type
/// that has it in the schema.
fn defined_field<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    entity: EntityName,
    name: SelectableName,
) -> Option<(EntityName, &'a ObjectField)> {
    if entity != *ROOT {
        return None;
    }
    let object = query_type(db, client, config).dereference();
    let field = object_field(db, client, config, object, name).as_ref()?;
    signature(field)?;
    (object, field).wrap_some()
}

/// The parameters that a selection passes. `None` if the plugin does not define
/// the field, because one of its types is not made of built-in scalars.
fn signature(field: &ObjectField) -> Option<Vec<FieldParameter>> {
    scalar_type(field.type_.reference())?;
    field
        .arguments
        .iter()
        .map(|argument| {
            FieldParameter {
                name: argument.name,
                type_: scalar_type(argument.type_.reference())?,
                source: ParameterSource::Caller,
            }
            .wrap_some()
        })
        .collect()
}

fn entity_type(name: EntityName, arguments: Vec<IsoType>) -> IsoType {
    IsoType::Entity(EntityType::new(name, arguments))
}

/// `None` if `type_` contains a type that is not a built-in scalar.
fn scalar_type(type_: &GraphQLType) -> Option<IsoType> {
    match type_ {
        GraphQLType::NonNull(type_) => non_null_scalar_type(type_),
        GraphQLType::Nullable(type_) => non_null_scalar_type(type_).map(option_type),
    }
}

fn non_null_scalar_type(type_: &NonNullType) -> Option<IsoType> {
    match type_ {
        NonNullType::Named(name) => {
            let scalar = scalar(name.dereference())?;
            entity_type(scalar.intern().to(), Vec::new())
        }
        NonNullType::List(item) => entity_type(*ARRAY, scalar_type(item)?.wrap_vec()),
    }
    .wrap_some()
}

/// The built-in entity for a built-in scalar of GraphQL.
fn scalar(name: EntityName) -> Option<&'static str> {
    match name.lookup() {
        "String" | "ID" => STRING.wrap_some(),
        "Int" | "Float" => NUMBER.wrap_some(),
        "Boolean" => BOOLEAN.wrap_some(),
        _ => None,
    }
}

/// The function of `store.ts` that makes the value of a reader from the value
/// of `type_` in the store. `None` if `type_` contains a type that is not a
/// built-in scalar.
fn conversion(type_: &GraphQLType) -> Option<String> {
    match type_ {
        GraphQLType::NonNull(type_) => non_null_conversion(type_),
        GraphQLType::Nullable(type_) => {
            let convert = non_null_conversion(type_)?;
            format!("{PURE} store.option({convert})").wrap_some()
        }
    }
}

fn non_null_conversion(type_: &NonNullType) -> Option<String> {
    match type_ {
        NonNullType::Named(name) => {
            let scalar = scalar(name.dereference())?;
            format!("store.value<{}>", scalar.to_lowercase())
        }
        NonNullType::List(item) => format!("{PURE} store.list({})", conversion(item)?),
    }
    .wrap_some()
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::sync::Once;

    use common_lang_types::{
        AbsolutePath, CurrentWorkingDirectory, Diagnostic, FileSpan, RelativePathToSourceFile,
        SelectableName,
    };
    use intern::string_key::Intern;
    use iso_types::ROOT;
    use isograph_compiler::{
        ClientId, CompilationProfile, ConfigFile, ConfigText, FieldOwner, IsographDb, Plugin,
        compiler_errors_in_file, plugin_file,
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

    fn config() -> GraphQLConfig {
        GraphQLConfig {
            schema: "schema.graphql".to(),
            schema_extensions: PathBuf::from("extension.graphql").wrap_vec(),
        }
    }

    fn root_field_names(db: &IsographDb<TestProfile>) -> Vec<SelectableName> {
        let root = FieldOwner::Entity(*ROOT);
        GraphQLPlugin::field_names(db, CLIENT, config().reference(), root)
    }

    #[test]
    fn root_has_the_fields_of_the_extensions_of_the_query_type() {
        let mut db = project();
        write(&mut db, "schema.graphql", "type Query { version: String! }");
        write(
            &mut db,
            "extension.graphql",
            "extend type Query { count: Int! }",
        );
        assert_eq!(root_field_names(db.reference()), ["count", "version"]);
    }

    #[test]
    fn the_schema_can_have_a_query_type_with_another_name() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "schema { query: query_root } type query_root { version: String! }",
        );
        assert_eq!(root_field_names(db.reference()), ["version"]);
    }

    #[test]
    fn an_argument_is_a_parameter_and_a_nullable_type_is_an_option() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "type Query { tags(id: ID!, first: Int): [String!] }",
        );
        let db = db.reference();
        let root = FieldOwner::Entity(*ROOT);
        let tags = "tags".intern().to();
        let field = GraphQLPlugin::field(db, CLIENT, config().reference(), root, tags)
            .expect("the schema has the field");
        assert_eq!(
            field
                .value
                .parameters
                .iter()
                .map(|parameter| format!("{}: {}", parameter.name, parameter.type_))
                .collect::<Vec<_>>(),
            [
                "id: String",
                "first: Option<Number>",
                "graphqlStore: GraphQLStore"
            ]
        );
        assert_eq!(
            field.files[0].content().0,
            "import * as store from './store';

export const Query$tags = /* @__PURE__ */ store.readScalar('tags', /* @__PURE__ */ store.option(/* @__PURE__ */ store.list(store.value<string>)));
"
        );
    }

    thread_local! {
        static CALLS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    /// Records the name of each memo that is called.
    struct RecordCalls;

    impl tracing::Subscriber for RecordCalls {
        fn enabled(&self, _: &tracing::Metadata<'_>) -> bool {
            true
        }

        fn new_span(&self, attributes: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            CALLS.with_borrow_mut(|calls| calls.push(attributes.metadata().name()));
            tracing::span::Id::from_u64(1)
        }

        fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
        fn event(&self, _: &tracing::Event<'_>) {}
        fn enter(&self, _: &tracing::span::Id) {}
        fn exit(&self, _: &tracing::span::Id) {}
    }

    /// How often this thread calls `memo` during `read`.
    fn calls_of(memo: &str, read: impl FnOnce()) -> usize {
        // A subscriber of one thread misses the spans that another thread
        // reached first.
        static SET_SUBSCRIBER: Once = Once::new();
        SET_SUBSCRIBER.call_once(|| {
            tracing::subscriber::set_global_default(RecordCalls)
                .expect("no other code sets the subscriber of the process");
            tracing::callsite::rebuild_interest_cache();
        });
        CALLS.take();
        read();
        CALLS
            .take()
            .into_iter()
            .filter(|name| *name == memo)
            .count()
    }

    #[test]
    fn an_edit_of_another_type_does_not_look_up_a_field_again() {
        let mut db = project();
        let look_up = |db: &IsographDb<TestProfile>| {
            let root = FieldOwner::Entity(*ROOT);
            let version = "version".intern().to();
            GraphQLPlugin::field(db, CLIENT, config().reference(), root, version);
        };
        write(&mut db, "schema.graphql", "type Query { version: Int }");
        look_up(db.reference());
        write(
            &mut db,
            "schema.graphql",
            "type Pet { name: Int }  type Query { version: Int }",
        );
        // Each lookup that runs calls this memo.
        let calls = calls_of("object_fields", || look_up(db.reference()));
        assert_eq!(calls, 0);
    }

    #[test]
    fn a_mistake_in_a_schema_does_not_check_a_source_file_again() {
        let mut db = project();
        write(&mut db, "src/a.ts", "");
        write(&mut db, "schema.graphql", "scalar Date");
        let source = path(db.reference(), "src/a.ts");
        compiler_errors_in_file(db.reference(), CLIENT, source);
        write(&mut db, "schema.graphql", "scalar");
        // Each check of a source file calls this memo once.
        let calls = calls_of("iso_literal_host_errors_in_file", || {
            compiler_errors_in_file(db.reference(), CLIENT, source);
        });
        assert_eq!(calls, 0);
    }
}
