use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::iter;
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
    input_object_member_location, input_object_members, object_field, object_field_description,
    object_field_location, object_fields, parsed_schema, possible_types, query_type,
    type_definitions, type_kind, type_location,
};

const STORE: &str = "GraphQLStore";

const FETCH: &str = "GraphQLFetch";

const DATA_ID: &str = "DataId";

const PURE: &str = "/* @__PURE__ */";

/// Defines the types and the fields of a GraphQL schema.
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
        let entity = if name == STORE {
            opaque(store_file(), STORE)
        } else if name == FETCH {
            WithFiles {
                value: Entity::Opaque(fetch_file().export(FETCH)),
                files: fetch_files(),
            }
        } else {
            match type_kind(db, client, config, name).dereference() {
                Some(TypeKind::Enum) => {
                    let values = enum_values(db, client, config, name);
                    without_files(Entity::Enum(values.map(|value| (value, None)).collect()))
                }
                Some(TypeKind::Object) if *has_id(db, client, config, name) => {
                    without_files(Entity::Struct(Struct {
                        id: ("id".intern().to(), string_type()).wrap_some(),
                        members: BTreeMap::new(),
                    }))
                }
                Some(TypeKind::Object) => opaque(store_file(), DATA_ID),
                Some(TypeKind::Union | TypeKind::Interface) => {
                    let types = possible_types(db, client, config, name).iter().flatten();
                    let variants = types.map(|type_| {
                        let payload = entity_type(type_.dereference(), Vec::new());
                        (type_.unchecked_conversion(), payload.wrap_some())
                    });
                    without_files(Entity::Enum(variants.collect()))
                }
                Some(TypeKind::InputObject) => without_files(Entity::Struct(Struct {
                    id: None,
                    members: input_object(db, client, config, name)?,
                })),
                Some(TypeKind::CustomScalar)
                    if is_built_in_entity(db, client, name).dereference() =>
                {
                    let location = type_location(db, client, config, name).map(location_in_file);
                    let message = format!("The scalar `{name}` has the name of a built-in type.");
                    return Diagnostic::new(message, location).wrap_err();
                }
                Some(TypeKind::BuiltInScalar(_) | TypeKind::CustomScalar) | None => {
                    return None.wrap_ok();
                }
            }
        };
        entity.wrap_some().wrap_ok()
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
                    Some(
                        TypeKind::Enum | TypeKind::Object | TypeKind::Union | TypeKind::Interface,
                    ) => true,
                    Some(TypeKind::CustomScalar) => {
                        is_built_in_entity(db, client, name.dereference()).dereference()
                    }
                    Some(TypeKind::InputObject) => {
                        input_object(db, client, config, name.dereference()).is_ok()
                    }
                    Some(TypeKind::BuiltInScalar(_)) | None => false,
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
        let (mut parameters, target) =
            signature(db, client, config, field).map_err(|unsupported| {
                let UnsupportedType {
                    argument,
                    type_,
                    reason,
                } = unsupported;
                let argument = argument.map(|name| format!("an argument `{name}` of "));
                let argument = argument.unwrap_or_default();
                let message =
                    format!("`{entity}.{name}` has {argument}the type `{type_}`, {reason}");
                Diagnostic::new(message, None)
            })?;
        parameters.push(FieldParameter {
            name: "graphqlStore".intern().to(),
            type_: entity_type(STORE.intern().to(), Vec::new()),
            source: ParameterSource::Global,
        });
        let file = PluginFile::named(
            format!("{entity}$fields").as_str(),
            TypeScriptArtifact(fields_text(db, client, config, entity, object).clone()),
        );
        let field = Field {
            description: object_field_description(db, client, config, object, name).dereference(),
            parent: entity_type(entity, Vec::new()),
            type_parameters: Vec::new(),
            parameters,
            target,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: file.export(format!("{entity}${name}").as_str()),
        };
        WithFiles {
            value: field,
            files: vec![file, read_file(), input_file()],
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
        match object_of_entity(db, client, config, entity) {
            Some(object) => object_field_location(db, client, config, object, name),
            None => input_object_member_location(db, client, config, entity, name),
        }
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
                let addition = Addition {
                    plan,
                    index: StepIndex(0),
                    step: request_step(request, file.export("request")),
                };
                let mut files = fetch_files();
                files.push(file);
                (addition, files)
            })
            .unzip::<_, _, Vec<_>, Vec<_>>();
        WithFiles {
            value: additions,
            files: files.into_iter().flatten().collect(),
        }
        .wrap_ok()
    }
}

fn request_step(request: Request, function: PluginExport) -> PluginStep {
    let variables = request.variables.into_iter();
    let variables = variables.map(|variable| variable.value).collect();
    PluginStep {
        function,
        directive_set: SelectableDeclarationDirectiveSet::Disposable(
            DisposableDirectiveSet::default(),
        ),
        arguments: BTreeMap::from([("variables".intern().to(), ArgumentValue::List(variables))]),
        globals: [("graphqlStore", STORE), ("graphqlFetch", FETCH)]
            .into_iter()
            .map(|(name, type_)| {
                let type_ = entity_type(type_.intern().to(), Vec::new());
                (name.intern().to(), type_)
            })
            .collect(),
    }
}

fn without_files(value: Entity) -> WithFiles<Entity, TypeScriptHostLanguage> {
    let files = Vec::new();
    WithFiles { value, files }
}

pub(crate) fn location_in_file(definition: DefinitionLocation) -> Location {
    let text_source = TextSource {
        relative_path_to_source_file: definition.path,
        span: None,
    };
    Location::new(text_source, definition.span.0)
}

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

fn read_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("read.ts").to_owned();
    PluginFile::named("read", TypeScriptArtifact(text))
}

fn fetch_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("fetch.ts").to_owned();
    PluginFile::named("fetch", TypeScriptArtifact(text))
}

fn normalize_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("normalize.ts").to_owned();
    PluginFile::named("normalize", TypeScriptArtifact(text))
}

fn input_file() -> PluginFile<TypeScriptHostLanguage> {
    let text = include_str!("input.ts").to_owned();
    PluginFile::named("input", TypeScriptArtifact(text))
}

fn fetch_files() -> Vec<PluginFile<TypeScriptHostLanguage>> {
    vec![fetch_file(), normalize_file(), read_file(), input_file()]
}

#[memo]
fn fields_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    entity: EntityName,
    object: EntityName,
) -> String {
    let fields = object_fields(db, client, config, object)
        .iter()
        .filter(|(name, _)| !is_id_member(db, client, config, object, **name))
        .filter_map(|(name, field)| {
            let (_, target) = signature(db, client, config, field).ok()?;
            (name, field, target).wrap_some()
        })
        .collect::<Vec<_>>();
    let arguments = fields.iter().flat_map(|(_, field, _)| &field.arguments);
    let argument_types = arguments.map(|argument| argument.type_.reference());
    // TypeScript can report an import that nothing uses.
    let (input, argument_name) = if argument_types.clone().next().is_none() {
        ("", "")
    } else {
        ("import * as input from './input';\n", "ArgumentName, ")
    };
    let constants = conversions_text(db, client, config, argument_types);
    let to_link = if *has_id(db, client, config, object) {
        format!("read.object({})", branded(object, "TypeName"))
    } else {
        record_to_link(db, client, config, entity, object)
    };
    let exports = fields
        .into_iter()
        .filter_map(|(name, field, target)| {
            let type_ = field.type_.reference();
            let (function, convert) = match target {
                None => ("readScalar", output_conversion(db, client, config, type_)?),
                Some(_) => {
                    let (record, structure) = record_and_structure(type_);
                    let convert = output_conversion(db, client, config, record)?;
                    ("readLinks", format!("{convert}, {structure}"))
                }
            };
            let arguments = field
                .arguments
                .iter()
                .map(|ObjectFieldArgument { name, type_ }| {
                    let convert = input_conversion(db, client, config, type_);
                    format!("[{}, {convert}]", branded(name, "ArgumentName"))
                })
                .collect::<Vec<_>>()
                .join(", ");
            format!(
                "export const {entity}${name} = {PURE} read.{function}({PURE} {to_link}, {}, [{arguments}], {convert});\n",
                branded(name, "FieldName"),
            )
            .wrap_some()
        })
        .collect::<Vec<_>>()
        .concat();
    format!(
        "{input}import * as read from './read';\nimport type {{ {argument_name}FieldName, TypeName }} from './store';\n\n{constants}{exports}"
    )
}

fn branded(value: impl Display, type_: &str) -> String {
    format!("'{value}' as {type_}")
}

fn is_id_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
    name: SelectableName,
) -> bool {
    name == "id" && *has_id(db, client, config, object)
}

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

struct UnsupportedType<'a> {
    argument: Option<VariableName>,
    type_: &'a GraphQLType,
    reason: UnsupportedReason,
}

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
) -> Result<(Vec<FieldParameter>, Option<IsoType>), UnsupportedType<'a>> {
    let target = match linked_object(db, client, config, field.type_.reference()) {
        Some(linked) => {
            let object = entity_type(linked, Vec::new());
            let (record, _) = record_and_structure(field.type_.reference());
            match record {
                GraphQLType::NonNull(_) => object,
                GraphQLType::Nullable(_) => option_type(object),
            }
            .wrap_some()
        }
        None => {
            let type_ = field.type_.reference();
            scalar_type(db, client, config, type_).map_err(|reason| UnsupportedType {
                argument: None,
                type_,
                reason,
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
                type_: input_type(db, client, config, type_).map_err(|reason| UnsupportedType {
                    argument: name.wrap_some(),
                    type_,
                    reason,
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

fn object_of_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    entity: EntityName,
) -> Option<EntityName> {
    if entity == *ROOT {
        return query_type(db, client, config).dereference().wrap_some();
    }
    object_type(db, client, config, entity)
}

fn object_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<EntityName> {
    match type_kind(db, client, config, name).dereference()? {
        TypeKind::Object | TypeKind::Interface => name.wrap_some(),
        TypeKind::BuiltInScalar(_)
        | TypeKind::CustomScalar
        | TypeKind::Enum
        | TypeKind::Union
        | TypeKind::InputObject => None,
    }
}

fn record_to_link<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    entity: EntityName,
    object: EntityName,
) -> String {
    if let Some(types) = possible_types(db, client, config, object) {
        return one_of(entity, types, |type_| {
            record_to_link(db, client, config, type_, type_)
        });
    }
    let object = branded(object, "TypeName");
    if entity == *ROOT {
        format!("read.root({object})")
    } else if *has_id(db, client, config, entity) {
        format!("{PURE} read.idOf({PURE} read.object({object}))")
    } else {
        format!("{PURE} read.object({object})")
    }
}

fn one_of(
    entity: EntityName,
    types: &BTreeSet<EntityName>,
    to_link: impl Fn(EntityName) -> String,
) -> String {
    let variants = types
        .iter()
        .map(|type_| format!("  ['{entity}.{type_}', {}],\n", to_link(*type_)))
        .collect::<Vec<_>>()
        .concat();
    format!("read.oneOf([\n{variants}])")
}

fn linked_object<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Option<EntityName> {
    let name = type_.named_type();
    match type_kind(db, client, config, name).dereference()? {
        TypeKind::Object | TypeKind::Union | TypeKind::Interface => name.wrap_some(),
        TypeKind::BuiltInScalar(_)
        | TypeKind::CustomScalar
        | TypeKind::Enum
        | TypeKind::InputObject => None,
    }
}

fn record_and_structure(type_: &GraphQLType) -> (&GraphQLType, String) {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    let NonNullType::List(item) = non_null else {
        return (type_, "read.item".to_owned());
    };
    let (record, structure) = record_and_structure(item);
    let list = format!("{PURE} read.listOf({structure})");
    let structure = match type_ {
        GraphQLType::NonNull(_) => list,
        GraphQLType::Nullable(_) => format!("{PURE} read.optionOf({list})"),
    };
    (record, structure)
}

fn scalar_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Result<IsoType, UnsupportedReason> {
    let entity = named_scalar_type(db, client, config, type_.named_type())?;
    iso_type(type_, entity).wrap_ok()
}

fn named_scalar_type<TProfile: CompilationProfile>(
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

fn input_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Result<IsoType, UnsupportedReason> {
    let name = type_.named_type();
    let entity = named_input_type(db, client, config, name)?;
    for contained in contained_types(db, client, config, name) {
        named_input_type(db, client, config, contained)?;
    }
    iso_type(type_, entity).wrap_ok()
}

fn named_input_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Result<EntityName, UnsupportedReason> {
    match type_kind(db, client, config, name).dereference() {
        Some(TypeKind::InputObject) => name.wrap_ok(),
        Some(
            TypeKind::BuiltInScalar(_)
            | TypeKind::CustomScalar
            | TypeKind::Enum
            | TypeKind::Object
            | TypeKind::Interface
            | TypeKind::Union,
        )
        | None => named_scalar_type(db, client, config, name),
    }
}

fn contained_types<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> IndexSet<EntityName> {
    let mut types = IndexSet::new();
    let mut walked = 0;
    let mut next = name.wrap_some();
    while let Some(name) = next {
        match type_kind(db, client, config, name) {
            Some(TypeKind::InputObject) => {
                let members = input_object_members(db, client, config, name);
                types.extend(members.iter().map(|(_, type_)| type_.named_type()));
            }
            Some(
                TypeKind::BuiltInScalar(_)
                | TypeKind::CustomScalar
                | TypeKind::Enum
                | TypeKind::Object
                | TypeKind::Interface
                | TypeKind::Union,
            )
            | None => {}
        }
        next = types.get_index(walked).copied();
        walked += 1;
    }
    types
}

fn input_object<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> DiagnosticResult<BTreeMap<ValueKeyName, IsoType>> {
    let entity_of = |type_| {
        named_input_type(db, client, config, type_).map_err(|reason| {
            let message = format!("`{name}` contains the type `{type_}`, {reason}");
            Diagnostic::new(message, None)
        })
    };
    for contained in contained_types(db, client, config, name) {
        entity_of(contained)?;
    }
    input_object_members(db, client, config, name)
        .iter()
        .map(|(member, type_)| {
            let entity = entity_of(type_.named_type())?;
            (member.dereference(), iso_type(type_, entity)).wrap_ok()
        })
        .collect()
}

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

fn iso_type(type_: &GraphQLType, entity: EntityName) -> IsoType {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    let iso = match non_null {
        NonNullType::Named(_) => entity_type(entity, Vec::new()),
        NonNullType::List(item) => entity_type(*ARRAY, iso_type(item, entity).wrap_vec()),
    };
    match type_ {
        GraphQLType::NonNull(_) => iso,
        GraphQLType::Nullable(_) => option_type(iso),
    }
}

fn output_conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Option<String> {
    let name = type_.named_type();
    let convert = match type_kind(db, client, config, name).dereference()? {
        TypeKind::BuiltInScalar(entity) => {
            format!("read.value<{}>", entity.lookup().to_lowercase())
        }
        TypeKind::Enum => format!(
            "{PURE} read.enumValue<import('../../types').{name}>({})",
            branded(name, "TypeName")
        ),
        TypeKind::Object => object_conversion(db, client, config, name),
        TypeKind::Union | TypeKind::Interface => {
            let variants = possible_types(db, client, config, name)
                .iter()
                .flatten()
                .map(|type_| {
                    format!(
                        "  [{}, '{name}.{type_}', {}],\n",
                        branded(type_, "TypeName"),
                        object_conversion(db, client, config, type_.dereference())
                    )
                })
                .collect::<Vec<_>>()
                .concat();
            format!("{PURE} read.variant<import('../../types').{name}>([\n{variants}])")
        }
        TypeKind::CustomScalar => format!("read.value<import('../../types').{name}>"),
        TypeKind::InputObject => return None,
    };
    conversion("read", type_, convert).wrap_some()
}

fn object_conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
) -> String {
    if *has_id(db, client, config, object) {
        format!("read.record<import('../../types').{object}>")
    } else {
        "read.dataId".to_owned()
    }
}

fn input_conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> String {
    let name = type_.named_type();
    let convert = match type_kind(db, client, config, name) {
        Some(TypeKind::Enum) => conversion_name(name),
        Some(TypeKind::CustomScalar) => {
            scalar_conversion(db, client, entity_type(name, Vec::new()).reference())
        }
        Some(TypeKind::InputObject) => conversion_name(name),
        Some(
            TypeKind::BuiltInScalar(_) | TypeKind::Object | TypeKind::Interface | TypeKind::Union,
        )
        | None => "input.value".to_owned(),
    };
    conversion("input", type_, convert)
}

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

fn conversion_name(name: impl Display) -> String {
    format!("{name}$convert")
}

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
            Some(TypeKind::Enum) => {
                let values = enum_values(db, client, config, name)
                    .map(|value| format!("  '{name}.{value}': '{value}',\n"))
                    .collect::<Vec<_>>()
                    .concat();
                let constant = conversion_name(name);
                constants.push_str(&format!(
                    "const {constant} = {PURE} input.enumValue({{\n{values}}});\n\n"
                ));
            }
            Some(TypeKind::CustomScalar) | None => {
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
            Some(TypeKind::InputObject) => {
                let members = input_object_members(db, client, config, name).iter();
                let conversions = members.clone();
                let conversions = conversions
                    .map(|(member, type_)| (member, input_conversion(db, client, config, type_)));
                constants.push_str(&conversion_constant(name, iter::empty(), conversions));
                names.extend(members.map(|(_, type_)| type_.named_type()));
            }
            Some(
                TypeKind::BuiltInScalar(_)
                | TypeKind::Object
                | TypeKind::Interface
                | TypeKind::Union,
            ) => {}
        }
        walked += 1;
    }
    constants
}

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
        entity_is_defined, plugin_file, selectable_definition_locations,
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
    fn an_extension_of_the_schema_can_have_the_query_type() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "extend schema { query: Base } type Base { version: String! }",
        );
        assert_eq!(root_field_names(db.reference()), ["version"]);
    }

    #[test]
    fn the_last_definition_of_a_field_counts() {
        let mut db = project();
        write(&mut db, "schema.graphql", "type Query { version: Int! }");
        write(
            &mut db,
            "extension.graphql",
            "extend type Query { version: String! }",
        );
        let root = FieldOwner::Entity(*ROOT);
        let version = "version".intern().to();
        let field =
            GraphQLPlugin::field(db.reference(), CLIENT, config().reference(), root, version)
                .expect("the plugin supports the types")
                .expect("the schema has the field");
        assert_eq!(
            field.files[0].content().0,
            "import * as read from './read';
import type { FieldName, TypeName } from './store';

export const Root$version = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.root('Query' as TypeName), 'version' as FieldName, [], read.value<string>);
"
        );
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
        let schema = "type Query { pet: Pet } type Pet { id: ID! } input PetFilter { age: Int }";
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
            ("PetFilter", "age", "schema.graphql", schema),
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
    fn an_input_object_with_a_custom_scalar_needs_a_type_of_the_project() {
        let mut db = project();
        let schema = "scalar Date  input A { b: B }  input B { a: A date: Date }  type Query { count(a: A): Int }";
        write(&mut db, "schema.graphql", schema);
        let is_defined = |db: &IsographDb<TestProfile>| {
            GraphQLPlugin::entity_names(db, CLIENT, config().reference())
                .expect("the plugin has no error")
                .into_iter()
                .any(|name| name == "A")
        };
        assert_eq!(root_field_names(db.reference()), [""; 0]);
        assert!(!is_defined(db.reference()));
        write(&mut db, "src/a.ts", "iso(`entity Date`)<string>();");
        assert_eq!(root_field_names(db.reference()), ["count"]);
        assert!(is_defined(db.reference()));
    }

    #[test]
    fn an_input_object_with_the_name_of_a_scalar_does_not_ask_for_its_own_definition() {
        let mut db = project();
        let schema = "scalar D  input D { d: D x: Missing }";
        write(&mut db, "schema.graphql", schema);
        assert!(!entity_is_defined(&db, CLIENT, "D".intern().to()));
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
                "`Root.now` has the type `Time!`, but the project does not define the scalar `Time`. Define it, for example with ``export const Time = iso(`entity Time`)<string>();``.",
                "`Root.pets` has an argument `after` of the type `Time`, but the project does not define the scalar `Time`. Define it, for example with ``export const Time = iso(`entity Time`)<string>();``.",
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
import * as read from './read';
import type { ArgumentName, FieldName, TypeName } from './store';

export const Root$tags = /* @__PURE__ */ read.readScalar(/* @__PURE__ */ read.root('Query' as TypeName), 'tags' as FieldName, [['id' as ArgumentName, input.value], ['first' as ArgumentName, /* @__PURE__ */ input.option(input.value)]], /* @__PURE__ */ read.option(/* @__PURE__ */ read.list(read.value<string>)));
"
        );
    }

    thread_local! {
        static CALLS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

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
        let calls = calls_of("iso_literal_host_errors_in_file", || {
            compiler_errors_in_file(db.reference(), CLIENT, source);
        });
        assert_eq!(calls, 0);
    }
}
