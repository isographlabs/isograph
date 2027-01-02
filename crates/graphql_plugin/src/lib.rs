use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;
use std::path::PathBuf;

use common_lang_types::{
    DefinitionLocation, Diagnostic, DiagnosticResult, EntityName, FileSpan,
    RelativePathToSourceFile, SelectableName, VariableName,
};
use graphql_schema_parser::ParsedSchema;
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{ARRAY, BOOLEAN, CELL, EntityType, NUMBER, ROOT, STRING, option_type};
use isograph_compiler::{
    Addition, ArgumentValue, ClientId, CompilationProfile, Entity, EntityBody, Field, FieldOwner,
    FieldParameter, FieldType, IsoType, IsographDb, LoadablePlanKey, Member, ParameterSource,
    PlanIndex, Plugin, PluginExport, PluginFile, PluginStep, SelectableDeclarationDirectiveSet,
    StepIndex, Struct, WithFiles, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use serde::Deserialize;
use typescript_artifacts::TypeScriptArtifact;

mod graphql_input;
mod graphql_schema;
mod request;

use crate::graphql_input::{input_entity, is_supported_input, reached_input_files};
use crate::graphql_schema::{
    GraphQLType, Identity, NonNullType, ObjectField, has_id, input_member_location, list_depth,
    named_type, object_field, object_field_description, object_field_location, object_fields,
    object_identity, parsed_schema, query_type, type_description, type_location, type_names,
};
use crate::request::{Request, requests};

const STORE: &str = "GraphQLStore";

const FETCH: &str = "GraphQLFetch";

/// The files of `GraphQLStore`. The first one exports this type.
const STORE_FILES: [(&str, &str); 12] = [
    ("store", include_str!("store.ts")),
    ("cellOf", include_str!("cellOf.ts")),
    ("graphQLFieldKey", include_str!("graphQLFieldKey.ts")),
    ("inputList", include_str!("inputList.ts")),
    ("inputObject", include_str!("inputObject.ts")),
    ("inputOption", include_str!("inputOption.ts")),
    ("mapAsyncResult", include_str!("mapAsyncResult.ts")),
    ("outputList", include_str!("outputList.ts")),
    ("outputOption", include_str!("outputOption.ts")),
    ("outputRecord", include_str!("outputRecord.ts")),
    ("readField", include_str!("readField.ts")),
    ("writeGraphQLField", include_str!("writeGraphQLField.ts")),
];

/// The files of `GraphQLFetch`. The first one exports this type.
const FETCH_FILES: [(&str, &str); 6] = [
    ("fetch", include_str!("fetch.ts")),
    ("graphqlLinkValues", include_str!("graphqlLinkValues.ts")),
    (
        "validateGraphqlResponse",
        include_str!("validateGraphqlResponse.ts"),
    ),
    (
        "resolveGraphQLSelections",
        include_str!("resolveGraphQLSelections.ts"),
    ),
    (
        "normalizeGraphQLResponse",
        include_str!("normalizeGraphQLResponse.ts"),
    ),
    (
        "retainGraphQLRequest",
        include_str!("retainGraphQLRequest.ts"),
    ),
];

/// Reports the syntax errors of a GraphQL schema, and defines each object type
/// with its fields, and the fields of the query type on `Root`. An object type
/// with a field `id: ID!` is a struct. Another one is an opaque type, whose value
/// is the ID that the store makes from the path to the object. A field reads from
/// the global `graphqlStore`. The plugin defines only fields whose type is a
/// built-in scalar or an object type, or lists of them. The types of their
/// arguments are built-in scalars, enums, input objects or lists of them. An
/// enum of the schema is an enum in iso, and an input object is a struct. A
/// selection of another field of the schema is an error with the type that the
/// plugin does not support. The types, the fields and their parameters have the
/// descriptions of the schema.
///
/// The first step of each plan of a `fn` that constructs a field of the query
/// type sends a request with the global `graphqlFetch` and writes the response
/// into the store. So does the first step of the plan of a nested `fn` on an
/// object that implements `Node`, if it constructs a field of this object.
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
        let files: &[_] = match name.lookup() {
            STORE => &STORE_FILES,
            FETCH => &FETCH_FILES,
            _ => &[],
        };
        let files = files
            .iter()
            .map(|(name, text)| PluginFile::named(name, TypeScriptArtifact((*text).to())))
            .collect::<Vec<_>>();
        if let Some(file) = files.first() {
            return WithFiles {
                value: Entity {
                    description: None,
                    type_parameters: Vec::new(),
                    body: EntityBody::Opaque(file.export(name.lookup())),
                },
                files,
            }
            .wrap_some()
            .wrap_ok();
        }
        if let Some(value) = input_entity(db, client, config, name) {
            return WithFiles {
                value,
                files: Vec::new(),
            }
            .wrap_some()
            .wrap_ok();
        }
        let Some(identity) = object_identity(db, client, config, name).dereference() else {
            return None.wrap_ok();
        };
        let (body, files) = match identity {
            Identity::Id => {
                let id = "id".intern();
                let descriptions =
                    object_field_description(db, client, config, name, id.to()).as_ref();
                let member = Member {
                    type_: string_type(),
                    description: descriptions.and_then(|descriptions| descriptions.field),
                };
                let body = EntityBody::Struct(Struct {
                    id: (id.to(), member).wrap_some(),
                    members: BTreeMap::new(),
                });
                (body, Vec::new())
            }
            Identity::Path | Identity::Query => {
                let (name, text) = STORE_FILES[0];
                let file = PluginFile::named(name, TypeScriptArtifact(text.to()));
                (EntityBody::Opaque(file.export("DataId")), file.wrap_vec())
            }
        };
        WithFiles {
            value: Entity {
                description: type_description(db, client, config, name).dereference(),
                type_parameters: Vec::new(),
                body,
            },
            files,
        }
        .wrap_some()
        .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
    ) -> DiagnosticResult<Vec<EntityName>> {
        type_names(db, client, config)
            .filter(|name| {
                object_identity(db, client, config, *name).is_some()
                    || *is_supported_input(db, client, config, *name)
            })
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
        let (parameters, target) =
            signature(db, client, config, field).map_err(|UnsupportedType { argument, type_ }| {
                let argument = argument.map(|name| format!("an argument `{name}` of "));
                let argument = argument.unwrap_or_default();
                let message = format!(
                    "`{entity}.{name}` has {argument}the type `{type_}`, which the GraphQL plugin does not support yet."
                );
                Diagnostic::new(message, None)
            })?;
        let descriptions = object_field_description(db, client, config, object, name).as_ref();
        let of_arguments = descriptions.map(|descriptions| descriptions.arguments.as_slice());
        let parameters = parameters
            .into_iter()
            .zip(of_arguments.into_iter().flatten())
            .map(|(parameter, description)| FieldParameter {
                description: description.dereference(),
                ..parameter
            });
        let store = FieldParameter {
            name: "graphqlStore".intern().to(),
            type_: entity_type(STORE.intern().to(), Vec::new()),
            source: ParameterSource::Global,
            description: None,
        };
        let type_ = field.type_.reference();
        let link = linked_object(db, client, config, type_);
        let Code {
            text: convert,
            mut functions,
        } = output_conversion(db, client, config, type_);
        functions.insert(ConversionFunction::BuiltIn("readField"));
        let arguments = field.arguments.iter();
        let Code {
            text: args,
            functions: of_arguments,
        } = input_conversions(
            arguments.map(|argument| (argument.name, argument.type_.reference())),
        );
        functions.extend(of_arguments);
        let argument_import = if args.is_empty() {
            ""
        } else {
            "import type { ArgumentName } from '@isograph/runtime';\n"
        };
        let link = link.map_or_else(
            || "null".to_owned(),
            |(target, _)| format!("'{target}' as TypeName"),
        );
        let depth = list_depth(type_);
        let imports = imports(functions.reference(), "../../..");
        let export = format!("{entity}${name}");
        let text = format!(
            "{argument_import}import type {{ ListDepth, TypeName }} from '@isograph/store';
import type {{ GraphQLField }} from '../../../cellOf';
import type {{ FieldName }} from '../../../graphQLFieldKey';
{imports}
export const graphqlField = {{ type: '{object}' as TypeName, field: '{name}' as FieldName, args: [{args}], link: {link}, listDepth: {depth} as ListDepth }} satisfies GraphQLField;
export const {export} = readField(graphqlField, {convert});
"
        );
        let file = PluginFile::named(
            format!("entities/{entity}/fields/{name}").as_str(),
            TypeScriptArtifact(text.to()),
        );
        let input_files = field.arguments.iter().flat_map(|argument| {
            let name = named_type(argument.type_.reference());
            reached_input_files(db, client, config, name)
                .iter()
                .cloned()
        });
        let field = Field {
            description: descriptions.and_then(|descriptions| descriptions.field),
            parent: entity_type(entity, Vec::new()),
            type_parameters: Vec::new(),
            parameters: parameters.chain(std::iter::once(store)).collect(),
            target: FieldType::from(target).wrap_some(),
            directive_set: SelectableDeclarationDirectiveSet::Disposable,
            function: file.export(export.as_str()),
        };
        WithFiles {
            value: field,
            files: std::iter::once(file).chain(input_files).collect(),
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
            None => input_member_location(db, client, config, entity, name.unchecked_conversion()),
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
        let (additions, files) = requests(db, client, config, root)?
            .into_iter()
            .map(|request| {
                let file = request.file(query_type(db, client, config).dereference());
                let addition = addition(request, file.export("request"));
                (addition, file)
            })
            .unzip::<_, _, Vec<_>, Vec<_>>();
        WithFiles {
            value: additions,
            files,
        }
        .wrap_ok()
    }
}

fn addition(request: Request, function: PluginExport) -> Addition {
    let variables = request.variables.into_iter();
    let variables = variables.map(|variable| variable.value).collect();
    let step = PluginStep {
        function,
        directive_set: SelectableDeclarationDirectiveSet::Disposable,
        arguments: BTreeMap::from([("variables".intern().to(), ArgumentValue::List(variables))]),
        globals: [("graphqlStore", STORE), ("graphqlFetch", FETCH)]
            .into_iter()
            .map(|(name, type_)| {
                let type_ = entity_type(type_.intern().to(), Vec::new());
                (name.intern().to(), type_)
            })
            .collect(),
    };
    Addition {
        plan: PlanIndex(0),
        index: StepIndex(0),
        step,
    }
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
    if entity != *ROOT && name == "id" && *has_id(db, client, config, entity) {
        return None;
    }
    let object = object_of_entity(db, client, config, entity)?;
    let field = object_field(db, client, config, object, name).as_ref()?;
    (object, field).wrap_some()
}

struct UnsupportedType<'a> {
    argument: Option<VariableName>,
    type_: &'a GraphQLType,
}

fn signature<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    field: &'a ObjectField,
) -> Result<(Vec<FieldParameter>, IsoType), UnsupportedType<'a>> {
    let type_ = field.type_.reference();
    let value = iso_type(type_, &|name| {
        scalar_type(name).or_else(|| {
            object_identity(db, client, config, name).map(|_| entity_type(name, Vec::new()))
        })
    })
    .ok_or(UnsupportedType {
        argument: None,
        type_,
    })?;
    let parameters = field
        .arguments
        .iter()
        .map(|argument| {
            let (name, type_) = (argument.name, argument.type_.reference());
            FieldParameter {
                name,
                type_: iso_type(type_, &|name| input_type(db, client, config, name)).ok_or(
                    UnsupportedType {
                        argument: name.wrap_some(),
                        type_,
                    },
                )?,
                source: ParameterSource::Caller,
                description: None,
            }
            .wrap_ok()
        })
        .collect::<Result<_, _>>()?;
    (parameters, async_result_type(value)).wrap_ok()
}

fn entity_type(name: EntityName, arguments: Vec<IsoType>) -> IsoType {
    IsoType::Entity(EntityType::new(name, arguments))
}

fn async_result_type(type_: IsoType) -> IsoType {
    let result = entity_type("Result".intern().to(), type_.wrap_vec());
    let async_result = entity_type("Async".intern().to(), result.wrap_vec());
    entity_type(*CELL, async_result.wrap_vec())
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
    object_identity(db, client, config, entity).map(|_| entity)
}

fn linked_object<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Option<(EntityName, Identity)> {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    match non_null {
        NonNullType::Named(name) => object_identity(db, client, config, name.dereference())
            .map(|identity| (name.dereference(), identity)),
        NonNullType::List(item) => linked_object(db, client, config, item),
    }
}

fn iso_type(
    type_: &GraphQLType,
    of_named_type: &dyn Fn(EntityName) -> Option<IsoType>,
) -> Option<IsoType> {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    let value = match non_null {
        NonNullType::Named(name) => of_named_type(name.dereference())?,
        NonNullType::List(item) => entity_type(*ARRAY, iso_type(item, of_named_type)?.wrap_vec()),
    };
    match type_ {
        GraphQLType::NonNull(_) => value,
        GraphQLType::Nullable(_) => option_type(value),
    }
    .wrap_some()
}

fn scalar_type(name: EntityName) -> Option<IsoType> {
    scalar(name).map(|scalar| entity_type(scalar.intern().to(), Vec::new()))
}

fn input_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<IsoType> {
    scalar_type(name).or_else(|| {
        is_supported_input(db, client, config, name)
            .dereference()
            .to_option()
            .map(|()| entity_type(name, Vec::new()))
    })
}

fn scalar(name: EntityName) -> Option<&'static str> {
    match name.lookup() {
        "String" | "ID" => STRING.wrap_some(),
        "Int" | "Float" => NUMBER.wrap_some(),
        "Boolean" => BOOLEAN.wrap_some(),
        _ => None,
    }
}

/// A part of a generated file, and the functions that the file has to import for
/// it.
struct Code {
    text: String,
    functions: BTreeSet<ConversionFunction>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ConversionFunction {
    BuiltIn(&'static str),
    Input(EntityName),
}

impl Code {
    fn passed_to(mut self, function: &'static str) -> Self {
        self.functions.insert(ConversionFunction::BuiltIn(function));
        Self {
            text: format!("{function}({})", self.text),
            functions: self.functions,
        }
    }
}

/// `folder` is the path from the generated file to the folder of the plugin.
fn imports(functions: &BTreeSet<ConversionFunction>, folder: &str) -> String {
    functions
        .iter()
        .map(|function| match function {
            ConversionFunction::BuiltIn(name) => {
                format!("import {{ {name} }} from '{folder}/{name}';\n")
            }
            ConversionFunction::Input(name) => {
                format!("import {{ {name}$input }} from '{folder}/entities/{name}/input';\n")
            }
        })
        .collect::<Vec<_>>()
        .concat()
}

/// Makes the value of a reader from the value of `type_` in the store.
fn output_conversion<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    type_: &GraphQLType,
) -> Code {
    conversion(
        type_,
        "outputList",
        "outputOption",
        &|name| match scalar(name) {
            Some(scalar) => Code {
                text: format!("(value) => value as {}", scalar.to_lowercase()),
                functions: BTreeSet::new(),
            },
            None if *has_id(db, client, config, name) => Code {
                text: format!("outputRecord<import('../../../../../types').{name}>"),
                functions: BTreeSet::from([ConversionFunction::BuiltIn("outputRecord")]),
            },
            None => Code {
                text: format!("(value) => value as import('../../../../../types').{name}"),
                functions: BTreeSet::new(),
            },
        },
    )
}

/// Makes the value for the server from the value of an argument of `type_`.
fn input_conversion(type_: &GraphQLType) -> Code {
    conversion(
        type_,
        "inputList",
        "inputOption",
        &|name| match scalar(name) {
            Some(_) => Code {
                text: "(value) => value".to_owned(),
                functions: BTreeSet::new(),
            },
            None => Code {
                text: format!("{name}$input"),
                functions: BTreeSet::from([ConversionFunction::Input(name)]),
            },
        },
    )
}

fn input_conversions<'a, TName: Display>(
    inputs: impl Iterator<Item = (TName, &'a GraphQLType)>,
) -> Code {
    let mut functions = BTreeSet::new();
    let text = inputs
        .map(|(name, type_)| {
            let convert = input_conversion(type_);
            functions.extend(convert.functions);
            format!(
                "{{ name: '{name}' as ArgumentName, convert: {} }}",
                convert.text
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    Code { text, functions }
}

fn conversion(
    type_: &GraphQLType,
    list: &'static str,
    option: &'static str,
    of_named_type: &dyn Fn(EntityName) -> Code,
) -> Code {
    let (GraphQLType::NonNull(non_null) | GraphQLType::Nullable(non_null)) = type_;
    let convert = match non_null {
        NonNullType::Named(name) => of_named_type(name.dereference()),
        NonNullType::List(item) => conversion(item, list, option, of_named_type).passed_to(list),
    };
    match type_ {
        GraphQLType::NonNull(_) => convert,
        GraphQLType::Nullable(_) => convert.passed_to(option),
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::path::{Path, PathBuf};
    use std::sync::Once;

    use common_lang_types::{
        AbsolutePath, CurrentWorkingDirectory, DefinitionLocation, DescriptionValue, Diagnostic,
        FileSpan, RelativePathToSourceFile, SelectableName,
    };
    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::ROOT;
    use isograph_compiler::{
        ClientId, CompilationProfile, ConfigFile, ConfigText, EntityBody, FieldOwner, IsographDb,
        Plugin, SelectableKey, Struct, compiler_errors_in_file, config_errors,
        entity_definition_locations, plugin_file, selectable_definition_locations,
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
            "schema { mutation: M } extend schema { query: Base } \
             type M { name: String } type Base { version: String! }",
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
            field.files[0].content().0.as_ref(),
            "import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Query' as TypeName, field: 'version' as FieldName, args: [], link: null, listDepth: 0 as ListDepth } satisfies GraphQLField;
export const Root$version = readField(graphqlField, (value) => value as string);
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
                ("food", "Cell<Async<Result<Food>>>".to_owned().wrap_some()),
                (
                    "friend",
                    "Cell<Async<Result<Option<Pet>>>>".to_owned().wrap_some()
                ),
                (
                    "friends",
                    "Cell<Async<Result<Array<Pet>>>>".to_owned().wrap_some()
                ),
                ("name", "Cell<Async<Result<String>>>".to_owned().wrap_some()),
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
    fn a_selection_of_a_field_with_an_unsupported_type_is_an_error() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "scalar Time type Query { now: Time! pets(after: Time): Int unused: Time }",
        );
        write(&mut db, "extension.graphql", "");
        write(&mut db, "src/a.iso", "field Root.Page => { now, pets }");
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
    fn a_type_its_id_and_an_argument_have_their_descriptions() {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            r#""A pet." type Pet { "Its ID." id: ID! friends("How many." first: Int, after: ID): Int }"#,
        );
        let (db, pet) = (db.reference(), "Pet".intern().to());
        let text = |description: Option<DescriptionValue>| description.map(Lookup::lookup);
        let entity = GraphQLPlugin::entity(db, CLIENT, config().reference(), pet)
            .expect("the plugin returns no error for a type")
            .expect("the schema has the type")
            .value;
        assert_eq!(text(entity.description), "A pet.".wrap_some());
        let EntityBody::Struct(Struct {
            id: Some((_, id)), ..
        }) = entity.body
        else {
            panic!("the type is a struct with an ID");
        };
        assert_eq!(text(id.description), "Its ID.".wrap_some());
        let (owner, name) = (FieldOwner::Entity(pet), "friends".intern().to());
        let field = GraphQLPlugin::field(db, CLIENT, config().reference(), owner, name)
            .expect("the plugin supports the types")
            .expect("the schema has the field")
            .value;
        let parameters = field.parameters.iter();
        assert_eq!(
            parameters
                .map(|parameter| (parameter.name.lookup(), text(parameter.description)))
                .collect::<Vec<_>>(),
            [
                ("first", "How many.".wrap_some()),
                ("after", None),
                ("graphqlStore", None),
            ]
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
            field.files[0].content().0.as_ref(),
            "import type { ArgumentName } from '@isograph/runtime';
import type { ListDepth, TypeName } from '@isograph/store';
import type { GraphQLField } from '../../../cellOf';
import type { FieldName } from '../../../graphQLFieldKey';
import { inputOption } from '../../../inputOption';
import { outputList } from '../../../outputList';
import { outputOption } from '../../../outputOption';
import { readField } from '../../../readField';

export const graphqlField = { type: 'Query' as TypeName, field: 'tags' as FieldName, args: [{ name: 'id' as ArgumentName, convert: (value) => value }, { name: 'first' as ArgumentName, convert: inputOption((value) => value) }], link: null, listDepth: 1 as ListDepth } satisfies GraphQLField;
export const Root$tags = readField(graphqlField, outputOption(outputList((value) => value as string)));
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
        // Each check of a source file calls this memo once.
        let calls = calls_of("iso_literal_host_errors_in_file", || {
            compiler_errors_in_file(db.reference(), CLIENT, source);
        });
        assert_eq!(calls, 0);
    }
}
