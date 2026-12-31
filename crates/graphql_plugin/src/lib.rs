use std::collections::BTreeMap;
use std::fmt::Display;
use std::path::PathBuf;

use common_lang_types::{
    DefinitionLocation, Diagnostic, DiagnosticResult, EntityName, FileSpan, Location,
    RelativePathToSourceFile, SelectableName, TextSource, ValueKeyName, VariableName,
};
use graphql_schema_parser::ParsedSchema;
use indexmap::IndexSet;
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{ARRAY, EntityType, ROOT, TypeParameterName, option_type};
use isograph_compiler::{
    Addition, ArgumentValue, ClientId, CompilationProfile, ConstructorShape,
    DisposableDirectiveSet, EmptyDirectiveSet, Entity, Field, FieldOwner, FieldParameter, IsoType,
    IsographDb, LoadablePlanKey, ParameterSource, Plugin, PluginExport, PluginFile, PluginStep,
    SelectableDeclarationDirectiveSet, StepIndex, Struct, WithFiles, declared_key_type,
    entity_body, entity_is_defined, is_built_in_entity, named_type_parameters, reached_plans,
    string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use serde::Deserialize;
use typescript_artifacts::TypeScriptArtifact;

mod request;
mod schema;

use crate::request::{Request, requests};
use crate::schema::{
    GraphQLType, NonNullType, ObjectField, ObjectFieldArgument, TypeKind, enum_values, has_id,
    name_in_store, object_field, object_field_description, object_field_location, object_fields,
    parsed_schema, query_type, type_definitions, type_kind, type_location,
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

/// Reports the syntax errors of a GraphQL schema, and defines its enums, each
/// object type with its fields, and the fields of the query type on `Root`. An
/// object type with a field `id: ID!` is a struct. Every other one is an opaque
/// type, and so is the query type. A field reads from the global
/// `graphqlStore`. The plugin defines only fields whose type is made of scalars
/// and enums or is `T`, `T!` or `[T!]!`, where `T` is an object type. The types
/// of their arguments are made of scalars and enums. The project has to define
/// the type of a custom scalar. A selection of another field of the schema is
/// an error with the type that the plugin does not support.
///
/// The plan of each `fn` and the plan of the records of each field that is not
/// from the plugin start with a step that sends a request, if they construct
/// GraphQL fields. The step calls the global `graphqlFetch` and writes the
/// response into the store. A field without a value in the store waits until a
/// response has it, and fails if the request of its plan fails.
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
            return opaque(store_file(), STORE).wrap_some().wrap_ok();
        }
        if name == FETCH {
            return opaque(fetch_file(), FETCH).wrap_some().wrap_ok();
        }
        let entity = match type_kind(db, client, config, name).dereference() {
            Some(TypeKind::Enum) => {
                let values = enum_values(db, client, config, name);
                Entity::Enum(values.map(|value| (value, None)).collect())
            }
            Some(TypeKind::Object) if *has_id(db, client, config, name) => Entity::Struct(Struct {
                id: ("id".intern().to(), string_type()).wrap_some(),
                members: BTreeMap::new(),
            }),
            Some(TypeKind::Object) => {
                return opaque(store_file(), DATA_ID).wrap_some().wrap_ok();
            }
            Some(TypeKind::CustomScalar) if is_built_in_entity(db, client, name).dereference() => {
                let location = type_location(db, client, config, name).map(location_in_file);
                let message = format!("The scalar `{name}` has the name of a built-in type.");
                return Diagnostic::new(message, location).wrap_err();
            }
            Some(
                TypeKind::BuiltInScalar(_)
                | TypeKind::CustomScalar
                | TypeKind::Interface
                | TypeKind::Union
                | TypeKind::InputObject,
            )
            | None => return None.wrap_ok(),
        };
        WithFiles {
            value: entity,
            files: Vec::new(),
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
    ) -> DiagnosticResult<Vec<EntityName>> {
        type_definitions(db, client, config)
            .map(|(name, _, _)| name)
            .filter(
                |name| match type_kind(db, client, config, name.dereference()) {
                    Some(TypeKind::Enum | TypeKind::Object) => true,
                    Some(TypeKind::CustomScalar) => {
                        is_built_in_entity(db, client, name.dereference()).dereference()
                    }
                    Some(
                        TypeKind::BuiltInScalar(_)
                        | TypeKind::Interface
                        | TypeKind::Union
                        | TypeKind::InputObject,
                    )
                    | None => false,
                },
            )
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
        let Signature {
            arguments, target, ..
        } = signature(db, client, config, field).map_err(|error| {
            let UnsupportedType {
                argument,
                type_,
                reason,
            } = error;
            let argument = argument.map(|name| format!("an argument `{name}` of "));
            let argument = argument.unwrap_or_default();
            let message = format!("`{entity}.{name}` has {argument}the type `{type_}`, {reason}");
            Diagnostic::new(message, None)
        })?;
        let arguments = arguments.into_iter().map(|(name, type_)| FieldParameter {
            name,
            type_,
            source: ParameterSource::Caller,
        });
        let store = FieldParameter {
            name: "graphqlStore".intern().to(),
            type_: entity_type(STORE.intern().to(), Vec::new()),
            source: ParameterSource::Global,
        };
        let parameters = arguments.chain([store]).collect();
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
            files: vec![file, store_file(), input_file()],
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
        type_location(db, client, config, entity)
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
        let plans = reached_plans(db, client, root.clone()).clone_err()?;
        let (additions, files) = requests(db, client, config, plans)?
            .into_iter()
            .map(|(plan, request)| {
                let file = request.file(db, client, config);
                let end = StepIndex(plans[plan.0].nested.len());
                let steps = [
                    (StepIndex(0), request_step(request, file.export("request"))),
                    (end, end_request_step()),
                ];
                let additions = steps.map(|(index, step)| Addition { plan, index, step });
                (additions, [file, fetch_file(), input_file()])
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

pub(crate) fn location_in_file(definition: DefinitionLocation) -> Location {
    let text_source = TextSource {
        relative_path_to_source_file: definition.path,
        span: None,
    };
    Location::new(text_source, definition.span.0)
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

fn input_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("input.ts").to_owned();
    PluginFile::named("input", TypeScriptArtifact(text))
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
    let fields = object_fields(db, client, config, object)
        .iter()
        .filter(|(name, _)| !is_id_member(db, client, config, object, **name))
        .filter_map(|(name, field)| {
            let signature = signature(db, client, config, field).ok()?;
            (name, field, signature).wrap_some()
        })
        .collect::<Vec<_>>();
    let arguments = fields.iter().flat_map(|(_, field, _)| &field.arguments);
    let types = arguments.map(|argument| argument.type_.reference());
    let import = import_of_input("./input", types.clone().next().is_some());
    let constants = conversions_text(db, client, config, types);
    let exports = fields
        .into_iter()
        .map(|(name, field, Signature { read, convert, .. })| {
            let arguments = field.arguments.iter();
            let arguments = arguments
                .map(|ObjectFieldArgument { name, type_ }| {
                    format!("['{name}', {}]", input_conversion(db, client, config, type_))
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "export const {object}${name} = {PURE} store.{read}('{typename}', '{name}', [{arguments}], {convert});\n"
            )
        })
        .collect::<Vec<_>>()
        .concat();
    format!("{import}import * as store from './store';\n\n{constants}{exports}")
}

/// The import of `input.ts` for a file that converts arguments. TypeScript can
/// report an import that nothing uses.
fn import_of_input(path: &str, has_arguments: bool) -> String {
    if has_arguments {
        format!("import * as input from '{path}';\n")
    } else {
        String::new()
    }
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

/// A field of the schema in iso and in the files of the plugin.
struct Signature {
    /// In the order of the schema.
    arguments: Vec<(VariableName, IsoType)>,
    /// The type after `to` in a `field` literal.
    target: Option<IsoType>,
    /// The function of `store.ts` that reads the field.
    read: &'static str,
    /// The function that makes the value of a reader from the one in the store.
    convert: String,
}

/// A type in a field of the schema for which the plugin has no iso type.
struct UnsupportedType<'a> {
    /// `None` if it is the type of the field itself.
    argument: Option<VariableName>,
    type_: &'a GraphQLType,
    reason: UnsupportedReason,
}

/// Why the plugin has no iso type for a type of the schema.
#[derive(strum::Display)]
enum UnsupportedReason {
    #[strum(
        to_string = "but the project does not define the scalar `{0}`. Define it, for example with ``export const {0} = iso(`entity {0}`)<string>();``."
    )]
    UndefinedScalar(EntityName),
    #[strum(to_string = "but the scalar `{0}` has the name of a built-in type.")]
    BuiltInName(EntityName),
    #[strum(to_string = "which the GraphQL plugin does not support yet.")]
    NotSupported,
}

fn signature<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    field: &'a ObjectField,
) -> Result<Signature, UnsupportedType<'a>> {
    let type_ = field.type_.reference();
    let unsupported = |reason| UnsupportedType {
        argument: None,
        type_,
        reason,
    };
    let name = type_.named_type();
    let (target, read, convert) =
        match output_type(db, client, config, name).map_err(unsupported)? {
            OutputType::Value(convert) => (None, "readScalar", conversion("store", type_, convert)),
            OutputType::Record(convert) => {
                let (record, read) = match type_ {
                    GraphQLType::NonNull(NonNullType::List(item)) => match item.as_ref() {
                        GraphQLType::NonNull(_) => (item.as_ref(), "readLinks"),
                        GraphQLType::Nullable(_) => {
                            return unsupported(UnsupportedReason::NotSupported).wrap_err();
                        }
                    },
                    GraphQLType::Nullable(NonNullType::List(_)) => {
                        return unsupported(UnsupportedReason::NotSupported).wrap_err();
                    }
                    GraphQLType::NonNull(NonNullType::Named(_))
                    | GraphQLType::Nullable(NonNullType::Named(_)) => (type_, "readLink"),
                };
                if let GraphQLType::NonNull(NonNullType::List(_))
                | GraphQLType::Nullable(NonNullType::List(_)) = record
                {
                    return unsupported(UnsupportedReason::NotSupported).wrap_err();
                }
                let target = iso_type(record, name).wrap_some();
                (target, read, conversion("store", record, convert))
            }
        };
    let arguments = field
        .arguments
        .iter()
        .map(|ObjectFieldArgument { name, type_ }| {
            let input =
                input_type(db, client, config, type_).map_err(|reason| UnsupportedType {
                    argument: name.dereference().wrap_some(),
                    type_,
                    reason,
                })?;
            (name.dereference(), input).wrap_ok()
        })
        .collect::<Result<_, _>>()?;
    Signature {
        arguments,
        target,
        read,
        convert,
    }
    .wrap_ok()
}

/// What a field with a type of the schema leads to. The text is the function of
/// `store.ts` that makes the value of a reader from the one in the store.
enum OutputType {
    /// A selection has no selection set.
    Value(String),
    Record(String),
}

/// Fails if the type `name` is not in the schema, or if the plugin does not
/// support it as the type of a field.
fn output_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Result<OutputType, UnsupportedReason> {
    match type_kind(db, client, config, name).dereference() {
        Some(TypeKind::BuiltInScalar(entity)) => {
            let type_ = entity.lookup().to_lowercase();
            OutputType::Value(format!("store.value<{type_}>"))
        }
        Some(TypeKind::Enum) => OutputType::Value(format!(
            "{PURE} store.enumValue<import('../../types').{name}>('{name}')"
        )),
        Some(TypeKind::Object) => OutputType::Record(if *has_id(db, client, config, name) {
            format!("store.record<import('../../types').{name}>")
        } else {
            "store.dataId".to_owned()
        }),
        Some(TypeKind::CustomScalar) => {
            check_custom_scalar(db, client, name)?;
            OutputType::Value(format!("store.value<import('../../types').{name}>"))
        }
        Some(TypeKind::Interface | TypeKind::Union | TypeKind::InputObject) | None => {
            return UnsupportedReason::NotSupported.wrap_err();
        }
    }
    .wrap_ok()
}

/// Fails if the custom scalar `name` has no type in iso.
fn check_custom_scalar<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), UnsupportedReason> {
    if is_built_in_entity(db, client, name).dereference() {
        UnsupportedReason::BuiltInName(name).wrap_err()
    } else if entity_is_defined(db, client, name).dereference() {
        ().wrap_ok()
    } else {
        UnsupportedReason::UndefinedScalar(name).wrap_err()
    }
}

/// Fails if the plugin does not support `type_` as the type of an argument.
fn input_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Result<IsoType, UnsupportedReason> {
    let entity = named_input_type(db, client, config, type_.named_type())?;
    iso_type(type_, entity).wrap_ok()
}

/// The type in iso for the type `name`. Fails if the type is not in the schema,
/// or if the plugin does not support it as the type of an argument.
fn named_input_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Result<EntityName, UnsupportedReason> {
    match type_kind(db, client, config, name).dereference() {
        Some(TypeKind::BuiltInScalar(entity)) => entity.wrap_ok(),
        Some(TypeKind::CustomScalar) => check_custom_scalar(db, client, name).map(|()| name),
        Some(TypeKind::Enum) => name.wrap_ok(),
        Some(TypeKind::Object | TypeKind::Interface | TypeKind::Union | TypeKind::InputObject)
        | None => UnsupportedReason::NotSupported.wrap_err(),
    }
}

/// The function that makes the value that the server receives for a value of
/// the type `type_`. It can use the constants of `conversions_text`.
fn input_conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> String {
    let name = type_.named_type();
    let convert = match type_kind(db, client, config, name) {
        Some(TypeKind::CustomScalar) => {
            scalar_conversion(db, client, entity_type(name, Vec::new()).reference())
        }
        Some(TypeKind::Enum) => "input.enumValue".to_owned(),
        Some(
            TypeKind::BuiltInScalar(_)
            | TypeKind::Object
            | TypeKind::Interface
            | TypeKind::Union
            | TypeKind::InputObject,
        )
        | None => "input.value".to_owned(),
    };
    conversion("input", type_, convert)
}

/// As `input_conversion`, for a type of the project in a custom scalar. The
/// value of a struct gets its members in one order. Every other value except a
/// list stays as it is.
fn scalar_conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &IsoType,
) -> String {
    let type_ = match type_ {
        IsoType::Entity(type_) => type_,
        IsoType::Parameter(name) => return conversion_name(name),
    };
    let arguments = type_.arguments().iter();
    let arguments = arguments
        .map(|argument| scalar_conversion(db, client, argument))
        .collect::<Vec<_>>()
        .join(", ");
    let name = type_.name();
    if name == *ARRAY {
        format!("input.list({arguments})")
    } else if struct_members(db, client, name).is_none() {
        "input.value".to_owned()
    } else if arguments.is_empty() {
        conversion_name(name)
    } else {
        format!("{}({arguments})", conversion_name(name))
    }
}

/// The name of the constant for the type `name`, or of the parameter for the
/// type parameter `name`. A name in iso or GraphQL has no `$`, so no other name
/// in the file is the same.
fn conversion_name(name: impl Display) -> String {
    format!("{name}$convert")
}

/// The members of the struct `name` that have a type, sorted by name. `None` if
/// `name` is not a struct with members.
fn struct_members<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<Vec<(ValueKeyName, &IsoType)>> {
    let members = match entity_body(db, client, name).as_ref()?.as_ref().ok()? {
        ConstructorShape::Record(members) => members.parsed().keys(),
        ConstructorShape::Opaque | ConstructorShape::Wrapper | ConstructorShape::Enum(_) => {
            return None;
        }
    };
    members
        .filter_map(|member| {
            let type_ = declared_key_type(db, client, name, member.dereference());
            (member.dereference(), type_.as_ref().ok()?).wrap_some()
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

/// The constant for each struct in the values of `types`. The constant of a
/// struct with type parameters is a function of their conversions.
fn conversions_text<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    types: impl Iterator<Item = &'a GraphQLType>,
) -> String {
    let mut names = types.map(GraphQLType::named_type).collect::<IndexSet<_>>();
    let mut constants = String::new();
    let mut walked = 0;
    while let Some(&name) = names.get_index(walked) {
        match type_kind(db, client, config, name) {
            Some(
                TypeKind::CustomScalar
                | TypeKind::Enum
                | TypeKind::Object
                | TypeKind::Interface
                | TypeKind::Union
                | TypeKind::InputObject,
            )
            | None => {
                if let Some(members) = struct_members(db, client, name) {
                    let parameters = named_type_parameters(db, client, name)
                        .into_iter()
                        .flatten();
                    let conversions = members
                        .iter()
                        .map(|(member, type_)| (member, scalar_conversion(db, client, type_)));
                    constants.push_str(&conversion_constant(name, parameters, conversions));
                    for (_, type_) in members {
                        add_structs(db, client, type_, &mut names);
                    }
                }
            }
            Some(TypeKind::BuiltInScalar(_)) => {}
        }
        walked += 1;
    }
    constants
}

/// Adds the structs whose constants `scalar_conversion` uses for `type_`.
fn add_structs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_: &IsoType,
    mutable_structs: &mut IndexSet<EntityName>,
) {
    match type_ {
        IsoType::Entity(type_) => {
            let name = type_.name();
            let is_struct = struct_members(db, client, name).is_some();
            if is_struct {
                mutable_structs.insert(name);
            }
            if is_struct || name == *ARRAY {
                for argument in type_.arguments() {
                    add_structs(db, client, argument, mutable_structs);
                }
            }
        }
        IsoType::Parameter(_) => {}
    }
}

/// The constant that converts an object with `members`. Each one has the
/// function for its value.
fn conversion_constant<'a>(
    name: EntityName,
    parameters: impl Iterator<Item = &'a TypeParameterName>,
    members: impl Iterator<Item = (&'a ValueKeyName, String)>,
) -> String {
    let constant = conversion_name(name);
    let parameters = parameters
        .map(|parameter| format!("{}: input.ConvertInput", conversion_name(parameter)))
        .collect::<Vec<_>>()
        .join(", ");
    let members = members
        .map(|(member, convert)| format!("  ['{member}', {convert}],\n"))
        .collect::<Vec<_>>()
        .concat();
    let convert = format!("{PURE} input.inputObject(() => [\n{members}])");
    if parameters.is_empty() {
        format!("const {constant}: input.ConvertInput = {convert};\n\n")
    } else {
        format!("const {constant} = ({parameters}): input.ConvertInput => {convert};\n\n")
    }
}

/// `type_` in iso, where `entity` is the type in iso for its named type.
fn iso_type(type_: &GraphQLType, entity: EntityName) -> IsoType {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    let non_null = match non_null {
        NonNullType::Named(_) => entity_type(entity, Vec::new()),
        NonNullType::List(item) => entity_type(*ARRAY, iso_type(item, entity).wrap_vec()),
    };
    match type_ {
        GraphQLType::NonNull(_) => non_null,
        GraphQLType::Nullable(_) => option_type(non_null),
    }
}

/// The function that converts a value of `type_`. `convert` converts a value of
/// its named type. The functions `option` and `list` are in the file `module`.
fn conversion(module: &str, type_: &GraphQLType, convert: String) -> String {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    let convert = match non_null {
        NonNullType::Named(_) => convert,
        NonNullType::List(item) => {
            let convert = conversion(module, item, convert);
            format!("{PURE} {module}.list({convert})")
        }
    };
    match type_ {
        GraphQLType::NonNull(_) => convert,
        GraphQLType::Nullable(_) => format!("{PURE} {module}.option({convert})"),
    }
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
    match type_kind(db, client, config, entity).dereference()? {
        TypeKind::Object => entity.wrap_some(),
        TypeKind::BuiltInScalar(_)
        | TypeKind::CustomScalar
        | TypeKind::Enum
        | TypeKind::Interface
        | TypeKind::Union
        | TypeKind::InputObject => None,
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
    fn an_enum_has_the_values_of_its_extensions() {
        let mut db = project();
        write(&mut db, "schema.graphql", "enum Species { CAT }");
        write(&mut db, "extension.graphql", "extend enum Species { DOG }");
        let species = "Species".intern().to();
        let entity = GraphQLPlugin::entity(db.reference(), CLIENT, config().reference(), species)
            .expect("the plugin has no error")
            .expect("the schema has the enum");
        let values = ["CAT", "DOG"].map(|value| (value.intern().to(), None));
        assert_eq!(entity.value, Entity::Enum(values.into()));
    }

    #[test]
    fn a_field_with_a_custom_scalar_needs_a_type_of_the_project() {
        let mut db = project();
        let schema = "scalar Date  type Query { today: Date }";
        write(&mut db, "schema.graphql", schema);
        assert_eq!(root_field_names(db.reference()), [""; 0]);
        write(&mut db, "src/a.ts", "iso(`entity Date`)<string>();");
        assert_eq!(root_field_names(db.reference()), ["today"]);
    }

    #[test]
    fn a_custom_scalar_with_the_name_of_a_built_in_type_is_an_error() {
        let mut db = project();
        let schema = "scalar Number  type Query { count: Number }";
        write(&mut db, "schema.graphql", schema);
        assert_eq!(
            compiler_errors_in_file(db.reference(), CLIENT, path(&db, "schema.graphql")),
            &Diagnostic::new(
                "The scalar `Number` has the name of a built-in type.",
                FileSpan(Span::new(7, 13)),
            )
            .wrap_vec()
            .wrap_ok()
            .wrap_some()
        );
    }

    #[test]
    fn a_selection_of_a_field_with_an_unsupported_type_is_an_error() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "scalar Time type Query { now: Time! pets(after: Time): Int grid: [[Query]] unused: Time }",
        );
        write(&mut db, "extension.graphql", "");
        write(&mut db, "src/a.iso", "field Root.Page { now, pets, grid }");
        let page = path(db.reference(), "src/a.iso");
        let errors = compiler_errors_in_file(db.reference(), CLIENT, page);
        let errors = errors.iter().flatten().flatten();
        let messages = errors.map(|error| error.message.lookup());
        assert_eq!(
            messages.collect::<Vec<_>>(),
            [
                "A field needs a resolver. Declare it in an embedded iso call.",
                "`Root.now` has the type `Time!`, but the project does not define the scalar `Time`. Define it, for example with ``export const Time = iso(`entity Time`)<string>();``.",
                "`Root.pets` has an argument `after` of the type `Time`, but the project does not define the scalar `Time`. Define it, for example with ``export const Time = iso(`entity Time`)<string>();``.",
                "`Root.grid` has the type `[[Query]]`, which the GraphQL plugin does not support yet.",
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
            "import * as input from './input';
import * as store from './store';

export const Query$tags = /* @__PURE__ */ store.readScalar('Query', 'tags', [['id', input.value], ['first', /* @__PURE__ */ input.option(input.value)]], /* @__PURE__ */ store.option(/* @__PURE__ */ store.list(store.value<string>)));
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
