use std::collections::BTreeMap;
use std::path::PathBuf;

use common_lang_types::{
    DefinitionLocation, Diagnostic, DiagnosticResult, EntityName, FileSpan,
    RelativePathToSourceFile, SelectableName, VariableName,
};
use graphql_schema_parser::ParsedSchema;
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{ARRAY, BOOLEAN, EntityType, NUMBER, ROOT, STRING, option_type};
use isograph_compiler::{
    Addition, ArgumentValue, ClientId, CompilationProfile, DisposableDirectiveSet,
    EmptyDirectiveSet, Entity, Field, FieldOwner, FieldParameter, IsoType, IsographDb,
    LoadablePlanKey, ParameterSource, PlanIndex, Plugin, PluginExport, PluginFile, PluginStep,
    SelectableDeclarationDirectiveSet, StepIndex, Struct, WithFiles, reached_plans, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use typescript_artifacts::TypeScriptArtifact;

mod request;
mod schema;

use crate::request::{Request, RequestRoot, request};
use crate::schema::{
    GraphQLType, NonNullType, ObjectField, has_id, is_object_type, name_in_store, object_field,
    object_field_description, object_field_location, object_fields, object_location, object_names,
    parsed_schema, query_type,
};

/// The type of the global `graphqlStore`.
const STORE: &str = "GraphQLStore";

/// The type of the global `graphqlFetch`.
const FETCH: &str = "GraphQLFetch";

/// The type of an object that is not a struct. Its value is the ID that the
/// store has for the object.
const DATA_ID: &str = "DataId";

/// A bundler removes a call with this mark if nothing uses its result.
const PURE: &str = "/* @__PURE__ */";

/// Reports the syntax errors of a GraphQL schema, and defines each object type
/// with its fields, and the fields of the query type on `Root`. An object type
/// with a field `id: ID!` is a struct. Every other one is an opaque type, and
/// so is the query type. A field reads from the global `graphqlStore`. The
/// plugin defines only fields whose type is made of built-in scalars or is `T`,
/// `T!` or `[T!]!`, where `T` is an object type. The types of their arguments
/// are made of built-in scalars. A selection of another field of the schema is
/// an error with the type that the plugin does not support.
///
/// The first step of each plan of a `fn` that constructs a field of the query
/// type sends a request with the global `graphqlFetch` and writes the response
/// into the store. So does the first step of the plan of a nested `fn` on an
/// object that implements `Node`, if it constructs a field of this object. A
/// field without a value in the store waits until a response has it, and fails
/// if the request of its plan fails.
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

    fn files(config: &GraphQLConfig) -> DiagnosticResult<Vec<PathBuf>> {
        config.files().cloned().collect::<Vec<_>>().wrap_ok()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TypeScriptHostLanguage>>> {
        if name == STORE {
            opaque(store_file(), STORE).wrap_some()
        } else if name == FETCH {
            opaque(fetch_file(), FETCH).wrap_some()
        } else if *has_id(db, client, config, name) {
            WithFiles {
                value: Entity::Struct(Struct {
                    id: ("id".intern().to(), string_type()).wrap_some(),
                    members: BTreeMap::new(),
                }),
                files: Vec::new(),
            }
            .wrap_some()
        } else if *is_object_type(db, client, config, name) {
            opaque(store_file(), DATA_ID).wrap_some()
        } else {
            None
        }
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
    ) -> DiagnosticResult<Vec<EntityName>> {
        object_names(db, client, config)
            .chain([STORE, FETCH].map(|name| name.intern().to()))
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TypeScriptHostLanguage>>> {
        let FieldOwner::Entity(entity) = owner else {
            return None.wrap_ok();
        };
        let Some((object, field)) = schema_field(db, client, config, entity, name) else {
            return None.wrap_ok();
        };
        let (mut parameters, target) =
            signature(db, client, config, field).map_err(|UnsupportedType { argument, type_ }| {
                let argument = argument.map(|name| format!("an argument `{name}` of "));
                let argument = argument.unwrap_or_default();
                let message = format!(
                    "`{entity}.{name}` has {argument}the type `{type_}`, which the GraphQL plugin does not support yet."
                );
                Diagnostic::new(message, None)
            })?;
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
            description: object_field_description(db, client, config, object, name).dereference(),
            parent: entity_type(entity, Vec::new()),
            type_parameters: Vec::new(),
            parameters,
            target,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: file.export(format!("{object}${name}").as_str()),
        };
        WithFiles {
            value: field,
            files: vec![file, store_file()],
        }
        .wrap_some()
        .wrap_ok()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        let FieldOwner::Entity(entity) = owner else {
            return Vec::new().wrap_ok();
        };
        object_of_entity(db, client, config, entity)
            .into_iter()
            .flat_map(|object| object_fields(db, client, config, object).keys())
            .copied()
            .filter(|name| defined_field(db, client, config, entity, name.dereference()).is_some())
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn entity_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        entity: EntityName,
    ) -> Option<DefinitionLocation> {
        object_location(db, client, config, entity)
    }

    fn field_location<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<DefinitionLocation> {
        let FieldOwner::Entity(entity) = owner else {
            return None;
        };
        let object = object_of_entity(db, client, config, entity)?;
        object_field_location(db, client, config, object, name)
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

    fn additions<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, TypeScriptHostLanguage>> {
        let requests = [RequestRoot::Query, RequestRoot::Node]
            .into_iter()
            .filter_map(|request_root| request(db, client, config, root, request_root).transpose())
            .collect::<DiagnosticResult<Vec<_>>>()?;
        let plans = reached_plans(db, client, root.clone()).clone_err()?;
        let end = StepIndex(plans[0].nested.len());
        let (additions, files) = requests
            .into_iter()
            .map(|request| {
                let file = request.file();
                let steps = [
                    (StepIndex(0), request_step(request, file.export("request"))),
                    (end, end_request_step()),
                ];
                let additions = steps.map(|(index, step)| Addition {
                    plan: PlanIndex(0),
                    index,
                    step,
                });
                (additions, [file, fetch_file()])
            })
            .unzip::<_, _, Vec<_>, Vec<_>>();
        WithFiles {
            value: additions.into_iter().flatten().collect(),
            files: files.into_iter().flatten().collect(),
        }
        .wrap_ok()
    }
}

/// The step that sends `request` with `function`.
fn request_step(request: Request, function: PluginExport) -> PluginStep {
    let variables = request.variables.into_iter();
    let variables = variables.map(|variable| variable.value).collect();
    PluginStep {
        function,
        directive_set: SelectableDeclarationDirectiveSet::Disposable(
            DisposableDirectiveSet::default(),
        ),
        arguments: BTreeMap::from([("variables".intern().to(), ArgumentValue::List(variables))]),
        globals: BTreeMap::from([global("graphqlStore", STORE), global("graphqlFetch", FETCH)]),
    }
}

/// The step after which no field fails with the request of its plan.
fn end_request_step() -> PluginStep {
    PluginStep {
        function: fetch_file().export("endRequest"),
        directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
        arguments: BTreeMap::new(),
        globals: BTreeMap::from([global("graphqlStore", STORE)]),
    }
}

fn global(name: &str, type_: &str) -> (VariableName, IsoType) {
    let type_ = entity_type(type_.intern().to(), Vec::new());
    (name.intern().to(), type_)
}

/// The opaque type that `file` exports as `name`.
fn opaque(
    file: PluginFile<TypeScriptHostLanguage>,
    name: &str,
) -> WithFiles<Entity, TypeScriptHostLanguage> {
    WithFiles {
        value: Entity::Opaque(file.export(name)),
        files: file.wrap_vec(),
    }
}

fn store_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("store.ts").to_owned();
    PluginFile::named("store", TypeScriptArtifact(text))
}

fn fetch_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("fetch.ts").to_owned();
    PluginFile::named("fetch", TypeScriptArtifact(text))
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
    let typename = name_in_store(db, client, config, object);
    let exports = object_fields(db, client, config, object)
        .iter()
        .filter(|(name, _)| !is_id_member(db, client, config, object, **name))
        .filter_map(|(name, field)| {
            let (_, target) = signature(db, client, config, field).ok()?;
            let type_ = field.type_.reference();
            let (function, value) = match (target, type_) {
                (None, _) => ("readScalar", type_),
                (Some(_), GraphQLType::NonNull(NonNullType::List(item))) => {
                    ("readLinks", item.as_ref())
                }
                (Some(_), GraphQLType::NonNull(_) | GraphQLType::Nullable(_)) => {
                    ("readLink", type_)
                }
            };
            let arguments = field.arguments.iter();
            let arguments = arguments.map(|argument| format!("'{}'", argument.name));
            let arguments = arguments.collect::<Vec<_>>().join(", ");
            let convert = conversion(db, client, config, value);
            format!(
                "export const {object}${name} = {PURE} store.{function}('{typename}', '{name}', [{arguments}], {convert});\n"
            )
            .wrap_some()
        })
        .collect::<Vec<_>>()
        .concat();
    format!("import * as store from './store';\n\n{exports}")
}

/// Whether `name` is the member `id` of the struct for `object`, and not a
/// field.
fn is_id_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
    name: SelectableName,
) -> bool {
    name == "id" && *has_id(db, client, config, object)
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
    schema_field(db, client, config, entity, name)
        .filter(|(_, field)| signature(db, client, config, field).is_ok())
}

/// As `defined_field`, but also a field whose types the plugin does not
/// support.
fn schema_field<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    entity: EntityName,
    name: SelectableName,
) -> Option<(EntityName, &'a ObjectField)> {
    let object = object_of_entity(db, client, config, entity)?;
    if is_id_member(db, client, config, object, name) {
        return None;
    }
    let field = object_field(db, client, config, object, name).as_ref()?;
    (object, field).wrap_some()
}

/// A type in a field of the schema for which the plugin has no iso type.
struct UnsupportedType<'a> {
    /// `None` if it is the type of the field itself.
    argument: Option<VariableName>,
    type_: &'a GraphQLType,
}

/// The parameters that a selection passes, and the target.
fn signature<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    field: &'a ObjectField,
) -> Result<(Vec<FieldParameter>, Option<IsoType>), UnsupportedType<'a>> {
    let target = match linked_object(db, client, config, field.type_.reference()) {
        Some(linked) => {
            let record = entity_type(linked, Vec::new());
            match field.type_ {
                GraphQLType::NonNull(_) => record,
                GraphQLType::Nullable(_) => option_type(record),
            }
            .wrap_some()
        }
        None => {
            let type_ = field.type_.reference();
            scalar_type(type_).ok_or(UnsupportedType {
                argument: None,
                type_,
            })?;
            None
        }
    };
    let parameters = field
        .arguments
        .iter()
        .map(|argument| {
            let (name, type_) = (argument.name, argument.type_.reference());
            FieldParameter {
                name,
                type_: scalar_type(type_).ok_or(UnsupportedType {
                    argument: name.wrap_some(),
                    type_,
                })?,
                source: ParameterSource::Caller,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()?;
    (parameters, target).wrap_ok()
}

fn entity_type(name: EntityName, arguments: Vec<IsoType>) -> IsoType {
    IsoType::Entity(EntityType::new(name, arguments))
}

/// The object type whose fields the plugin defines on `entity`.
fn object_of_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    entity: EntityName,
) -> Option<EntityName> {
    if entity == *ROOT {
        return query_type(db, client, config).dereference().wrap_some();
    }
    is_object_type(db, client, config, entity)
        .dereference()
        .to_option()
        .map(|()| entity)
}

/// The object type `T` if `type_` is `T`, `T!` or `[T!]!`.
fn linked_object<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Option<EntityName> {
    let object = match type_ {
        GraphQLType::NonNull(NonNullType::List(item)) => match item.as_ref() {
            GraphQLType::NonNull(object) => object,
            GraphQLType::Nullable(_) => return None,
        },
        GraphQLType::NonNull(object) | GraphQLType::Nullable(object) => object,
    };
    let NonNullType::Named(name) = object else {
        return None;
    };
    is_object_type(db, client, config, name.dereference())
        .dereference()
        .to_option()
        .map(|()| name.dereference())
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
/// of `type_` in the store.
fn conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> String {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    let convert = match non_null {
        NonNullType::Named(name) => match scalar(name.dereference()) {
            Some(scalar) => format!("store.value<{}>", scalar.to_lowercase()),
            None if *has_id(db, client, config, name.dereference()) => {
                format!("store.record<import('../../types').{name}>")
            }
            None => "store.dataId".to_owned(),
        },
        NonNullType::List(item) => {
            format!(
                "{PURE} store.list({})",
                conversion(db, client, config, item)
            )
        }
    };
    match type_ {
        GraphQLType::NonNull(_) => convert,
        GraphQLType::Nullable(_) => format!("{PURE} store.option({convert})"),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::sync::Once;

    use common_lang_types::{
        AbsolutePath, CurrentWorkingDirectory, DefinitionLocation, Diagnostic, FileSpan,
        RelativePathToSourceFile, SelectableName,
    };
    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::ROOT;
    use isograph_compiler::{
        ClientId, CompilationProfile, ConfigFile, ConfigText, Entity, FieldOwner, IsographDb,
        Plugin, SelectableKey, compiler_errors_in_file, config_errors, entity_definition_locations,
        plugin_file, selectable_definition_locations,
    };
    use isograph_extract_typescript::TypeScriptHostLanguage;
    use pico::Database;
    use prelude::Postfix;
    use span::Span;

    use super::{GraphQLConfig, GraphQLPlugin};

    pub(crate) struct TestProfile;

    impl CompilationProfile for TestProfile {
        type HostLanguage = TypeScriptHostLanguage;
    }

    pub(crate) const CLIENT: ClientId = ClientId(1);

    fn path(db: &IsographDb<TestProfile>, file: &str) -> RelativePathToSourceFile {
        plugin_file(db, Path::new(file))
    }

    pub(crate) fn write(db: &mut IsographDb<TestProfile>, file: &str, text: &str) {
        db.insert_disk_file(path(db, file), text.to_owned());
    }

    pub(crate) fn project() -> IsographDb<TestProfile> {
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
            .expect("the plugin always returns the names")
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
    fn root_has_the_id_of_the_query_type() {
        let mut db = project();
        write(&mut db, "schema.graphql", "type Query { id: ID! }");
        assert_eq!(root_field_names(db.reference()), ["id"]);
    }

    #[test]
    fn an_object_type_has_fields_and_links() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "type Pet { id: ID! name: String! friend: Pet friends: [Pet!]! food: Food! } type Food { name: String! }",
        );
        let db = db.reference();
        let pet = FieldOwner::Entity("Pet".intern().to());
        let names = GraphQLPlugin::field_names(db, CLIENT, config().reference(), pet)
            .expect("the plugin always returns the names");
        assert_eq!(
            names
                .into_iter()
                .map(|name| {
                    let field = GraphQLPlugin::field(db, CLIENT, config().reference(), pet, name)
                        .expect("the plugin supports the types")
                        .expect("the plugin returned the name");
                    let target = field.value.target.map(|target| target.to_string());
                    (name.lookup(), target)
                })
                .collect::<Vec<_>>(),
            [
                ("food", "Food".to_owned().wrap_some()),
                ("friend", "Option<Pet>".to_owned().wrap_some()),
                ("friends", "Pet".to_owned().wrap_some()),
                ("name", None),
            ]
        );
    }

    #[test]
    fn a_type_and_a_field_are_defined_at_their_names_in_the_schema() {
        let schema = "type Query { pet: Pet } type Pet { id: ID! }";
        let extension = "extend type Pet { name: String }";
        let mut db = project();
        write(&mut db, "schema.graphql", schema);
        write(&mut db, "extension.graphql", extension);
        let db = db.reference();
        let at = |file: &str, text: &str, name: &str, after: &str| {
            let start = text
                .find(format!("{name}{after}").as_str())
                .expect("the text contains the name");
            DefinitionLocation {
                path: path(db, file),
                span: FileSpan(Span::from_usize(start, start + name.len())),
            }
        };
        assert_eq!(
            entity_definition_locations(db, CLIENT, "Pet".intern().to()).collect::<Vec<_>>(),
            [at("schema.graphql", schema, "Pet", " {").wrap_some()]
        );
        for (entity, name, file, text) in [
            ("Root", "pet", "schema.graphql", schema),
            ("Pet", "id", "schema.graphql", schema),
            ("Pet", "name", "extension.graphql", extension),
        ] {
            let field = SelectableKey::bare(entity.intern().to(), name.intern().to());
            assert_eq!(
                selectable_definition_locations(db, CLIENT, field).collect::<Vec<_>>(),
                [at(file, text, name, ":")]
            );
        }
    }

    #[test]
    fn a_selection_of_a_field_with_an_unsupported_type_is_an_error() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "scalar Time type Query { now: Time! pets(after: Time): Int unused: Time }",
        );
        write(&mut db, "extension.graphql", "");
        write(&mut db, "src/a.iso", "field Root.Page { now, pets }");
        let page = path(db.reference(), "src/a.iso");
        let errors = compiler_errors_in_file(db.reference(), CLIENT, page);
        let errors = errors.iter().flatten().flatten();
        let messages = errors.map(|error| error.message.lookup());
        assert_eq!(
            messages.collect::<Vec<_>>(),
            [
                "A field needs a resolver. Declare it in an embedded iso call.",
                "`Root.now` has the type `Time!`, which the GraphQL plugin does not support yet.",
                "`Root.pets` has an argument `after` of the type `Time`, which the GraphQL plugin does not support yet.",
            ]
        );
        assert_eq!(config_errors(db.reference(), CLIENT), &[]);
    }

    #[test]
    fn a_field_has_the_description_from_its_own_definition() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            r#"type Query { "The version." version: Int }"#,
        );
        write(
            &mut db,
            "extension.graphql",
            r#"extend type Query { "The count." count: Int  size: Int }"#,
        );
        let root = FieldOwner::Entity(*ROOT);
        assert_eq!(
            ["version", "count", "size"].map(|name| {
                let name = name.intern().to();
                GraphQLPlugin::field(db.reference(), CLIENT, config().reference(), root, name)
                    .expect("the plugin supports the types")
                    .expect("the schema has the field")
                    .value
                    .description
                    .map(Lookup::lookup)
            }),
            ["The version.".wrap_some(), "The count.".wrap_some(), None]
        );
    }

    #[test]
    fn only_a_type_with_an_id_that_is_not_the_query_type_is_a_struct() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "type Query { id: ID! } type Pet { id: ID! } type Food { id: ID }",
        );
        let is_struct = |name: &str| {
            let name = name.intern().to();
            let entity = GraphQLPlugin::entity(db.reference(), CLIENT, config().reference(), name)
                .expect("the plugin defines each object type")
                .expect("the schema has the type");
            matches!(entity.value, Entity::Struct(_))
        };
        assert_eq!(
            ["Query", "Pet", "Food"].map(is_struct),
            [false, true, false]
        );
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
            .expect("the plugin supports the types")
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

export const Query$tags = /* @__PURE__ */ store.readScalar('Query', 'tags', ['id', 'first'], /* @__PURE__ */ store.option(/* @__PURE__ */ store.list(store.value<string>)));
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

    fn look_up_version(db: &IsographDb<TestProfile>) {
        let root = FieldOwner::Entity(*ROOT);
        let version = "version".intern().to();
        GraphQLPlugin::field(db, CLIENT, config().reference(), root, version)
            .expect("the plugin supports the types");
    }

    #[test]
    fn an_edit_of_another_type_does_not_look_up_a_field_again() {
        let mut db = project();
        write(&mut db, "schema.graphql", "type Query { version: Int }");
        look_up_version(db.reference());
        write(
            &mut db,
            "schema.graphql",
            "type Pet { name: Int }  type Query { version: Int }",
        );
        // Each lookup that runs calls this memo.
        let calls = calls_of("object_fields", || look_up_version(db.reference()));
        assert_eq!(calls, 0);
    }

    #[test]
    fn an_edit_of_a_description_does_not_create_the_file_of_the_fields_again() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            r#"type Query { "a" version: Int }"#,
        );
        look_up_version(db.reference());
        write(
            &mut db,
            "schema.graphql",
            r#"type Query { "b" version: Int }"#,
        );
        // `fields_text` calls this memo.
        let calls = calls_of("object_fields", || look_up_version(db.reference()));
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
