use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Display;

use common_lang_types::{
    DefinitionLocation, Diagnostic, DiagnosticResult, EntityName, Location, SelectableName,
    TextSource, ValueKeyName, VariableName, VariantName,
};
use intern::{Lookup, string_key::Intern};
use iso_types::ROOT;
use isograph_compiler::{
    ArgumentValue, ClientId, CompilationProfile, ExecutionPlanStep, FieldOwner, IsographDb,
    LoadablePlanKey, LocalOrGlobal, PlanIndex, PlanStep, PluginFile, ReachedPlan, reached_plans,
    selectable_definition_locations, written_field_name,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::{ErrClone, Postfix};
use typescript_artifacts::TypeScriptArtifact;

use crate::graphql_schema::{
    GraphQLType, Identity, NonNullType, input_members, is_node, list_depth, nullability,
    object_field, object_identity, query_type,
};
use crate::{GraphQLConfig, defined_field, imports, input_conversion, linked_object};

#[derive(Debug)]
pub(crate) struct Request {
    pub(crate) variables: Vec<RequestVariable>,
    selections: Selections,
}

#[derive(Clone, Copy, Debug, strum::Display)]
enum RequestRoot {
    Query,
    Node,
}

#[derive(Debug)]
pub(crate) struct RequestVariable {
    pub(crate) value: ArgumentValue<LocalOrGlobal>,
    type_: GraphQLType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, strum::Display)]
enum VariableIndex {
    #[strum(to_string = "id")]
    Id,
    #[strum(to_string = "v{0}")]
    Argument(usize),
}

#[derive(Debug, Default)]
struct Selections(BTreeMap<SelectedField, ResponseField>);

#[derive(Debug)]
struct ResponseField {
    nullable: Vec<bool>,
    link: Option<LinkedSelections>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SelectedField {
    name: SelectableName,
    arguments: Vec<(VariableName, RequestArgument)>,
}

#[derive(Debug)]
struct LinkedSelections {
    object: EntityName,
    identity: Identity,
    list_depth: usize,
    selections: Selections,
}

impl Request {
    fn text(&self, record: Option<EntityName>, selections: &str) -> String {
        let id = record.map(|_| "$id: ID!".to_owned());
        let variables = self.variables.iter().enumerate();
        let variables = variables.map(|(index, variable)| {
            format!("${}: {}", VariableIndex::Argument(index), variable.type_)
        });
        let variables = id
            .into_iter()
            .chain(variables)
            .collect::<Vec<_>>()
            .join(", ");
        let variables = if variables.is_empty() {
            variables
        } else {
            format!("({variables}) ")
        };
        format!("query {variables}{{ {selections} }}")
    }

    pub(crate) fn file(&self, query_type: EntityName) -> PluginFile<TypeScriptHostLanguage> {
        let record = self.selections.0.iter().find_map(|(field, response)| {
            let link = response.link.as_ref()?;
            uses_record_id(field).to_option().map(|()| link.object)
        });
        let (fields, selections) = written_selections(self.selections.reference());
        let text = serde_json::Value::from(self.text(record, fields.as_str()));
        let (root, object) = record.map_or((RequestRoot::Query, query_type), |object| {
            (RequestRoot::Node, object)
        });
        let conversions = self
            .variables
            .iter()
            .map(|variable| input_conversion(variable.type_.reference()))
            .collect::<Vec<_>>();
        let functions = conversions
            .iter()
            .flat_map(|conversion| conversion.functions.iter().copied())
            .collect::<BTreeSet<_>>();
        let imports = imports(functions.reference(), "..");
        let convert_variables = conversions
            .iter()
            .map(|conversion| conversion.text.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let argument_import = if has_arguments(&self.selections) {
            "import type { ArgumentName } from '@isograph/runtime';\n"
        } else {
            ""
        };
        let variable_import = if self.variables.is_empty() {
            ""
        } else {
            "import type { GraphQLVariableIndex } from '../validateGraphqlResponse';\n"
        };
        let store_types = if self.selections.0.values().any(|field| field.link.is_some()) {
            "ListDepth, TypeName"
        } else {
            "TypeName"
        };
        let selections = written_selection_list(&selections);
        let content = format!(
            "{argument_import}import type {{ {store_types} }} from '@isograph/store';
import type {{ FieldName }} from '../graphQLFieldKey';
import type {{ ResponseKey }} from '../graphqlLinkValues';
{variable_import}import {{ sendRequest }} from '../fetch';
{imports}
export const request = sendRequest({text}, '{root}', '{query_type}' as TypeName, {selections}, [{convert_variables}]);
"
        );
        PluginFile::hashed(
            format!("requests/{object}").as_str(),
            TypeScriptArtifact(content.to()),
        )
    }
}

fn written_selections(selections: &Selections) -> (String, String) {
    let mut used = selections
        .0
        .keys()
        .filter(|field| field.arguments.is_empty())
        .map(|field| field.name.to_string())
        .collect::<BTreeSet<_>>();
    let (text, fields) = selections
        .0
        .iter()
        .map(|(field, response)| {
            let key = response_key(field, &mut used);
            let mut text = field.text(key.as_str());
            let link = response.link.as_ref().map(|link| {
                let (fields, metadata) = written_object(link);
                let nested = if uses_record_id(field) {
                    format!(" {{ ... on {} {fields} }}", link.object)
                } else {
                    format!(" {fields}")
                };
                text.push_str(nested.as_str());
                written_link(link, metadata.as_str())
            });
            let args = written_bindings(field.arguments.as_slice());
            (
                text,
                written_selection(
                    key.as_str(),
                    field.name.lookup(),
                    args.as_str(),
                    response.nullable.as_slice(),
                    link.as_deref().unwrap_or("null"),
                ),
            )
        })
        .unzip::<_, _, Vec<_>, Vec<_>>();
    (text.join(" "), fields.join(",\n"))
}

fn written_object(link: &LinkedSelections) -> (String, String) {
    let (fields, metadata) = written_selections(link.selections.reference());
    let added = match link.identity {
        Identity::Id => "id",
        Identity::Path | Identity::Query if fields.is_empty() => "__typename",
        Identity::Path | Identity::Query => return (format!("{{ {fields} }}"), metadata),
    };
    let selection = written_selection(added, added, "", &[false], "null");
    if fields.is_empty() {
        return (format!("{{ {added} }}"), selection);
    }
    (
        format!("{{ {added} {fields} }}"),
        format!("{selection},\n{metadata}"),
    )
}

fn written_selection(
    response_key: &str,
    field: &str,
    args: &str,
    nullable: &[bool],
    link: &str,
) -> String {
    let link = link.replace('\n', "\n  ");
    format!(
        "{{\n  responseKey: '{response_key}' as ResponseKey,\n  field: '{field}' as FieldName,\n  args: [{args}],\n  nullable: {nullable:?},\n  link: {link}\n}}"
    )
}

fn written_selection_list(selections: &str) -> String {
    format!("[\n  {}\n]", selections.replace('\n', "\n  "))
}

fn written_link(link: &LinkedSelections, selections: &str) -> String {
    let LinkedSelections {
        object,
        identity,
        list_depth,
        ..
    } = link;
    let selections = written_selection_list(selections).replace('\n', "\n  ");
    format!(
        "{{\n  type: '{object}' as TypeName,\n  identity: '{identity}',\n  listDepth: {list_depth} as ListDepth,\n  selections: {selections}\n}}"
    )
}

fn has_arguments(selections: &Selections) -> bool {
    selections.0.iter().any(|(field, response)| {
        !field.arguments.is_empty()
            || response
                .link
                .as_ref()
                .is_some_and(|link| has_arguments(&link.selections))
    })
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum RequestArgument {
    Variable(VariableIndex),
    String(String),
    Literal(String),
    Enum(VariantName),
    List(Vec<RequestArgument>),
    Object(Vec<(ValueKeyName, RequestArgument)>),
}

fn argument_text(argument: &RequestArgument) -> String {
    match argument {
        RequestArgument::Variable(index) => format!("${index}"),
        RequestArgument::String(value) => serde_json::Value::from(value.as_str()).to_string(),
        RequestArgument::Literal(text) => text.clone(),
        RequestArgument::Enum(value) => value.to_string(),
        RequestArgument::List(items) => format!(
            "[{}]",
            items
                .iter()
                .map(argument_text)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        RequestArgument::Object(members) => format!("{{{}}}", arguments_text(members)),
    }
}

fn arguments_text<TName: Display>(arguments: &[(TName, RequestArgument)]) -> String {
    arguments
        .iter()
        .map(|(name, argument)| format!("{name}: {}", argument_text(argument)))
        .collect::<Vec<_>>()
        .join(", ")
}

fn argument_alias(argument: &RequestArgument) -> String {
    match argument {
        RequestArgument::Variable(index) => format!("v_{index}"),
        RequestArgument::String(value) => format!("s_{}", escaped_alias(value)),
        RequestArgument::Literal(value) => format!("l_{}", escaped_alias(value)),
        RequestArgument::Enum(value) => format!("e_{}", escaped_alias(value.lookup())),
        RequestArgument::List(_) => format!("a_{}", escaped_alias(&argument_text(argument))),
        RequestArgument::Object(_) => format!("o_{}", escaped_alias(&argument_text(argument))),
    }
}

fn argument_metadata(argument: &RequestArgument) -> String {
    let (kind, property, value) = match argument {
        RequestArgument::Variable(VariableIndex::Id) => ("Variable", "value", "'Id'".to_owned()),
        RequestArgument::Variable(VariableIndex::Argument(index)) => (
            "Variable",
            "value",
            format!("{index} as GraphQLVariableIndex"),
        ),
        RequestArgument::String(_) | RequestArgument::Literal(_) => {
            ("Literal", "value", argument_text(argument))
        }
        RequestArgument::Enum(value) => ("Enum", "value", format!("'{value}'")),
        RequestArgument::List(items) => (
            "List",
            "items",
            format!(
                "[{}]",
                items
                    .iter()
                    .map(argument_metadata)
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ),
        RequestArgument::Object(members) => (
            "Object",
            "fields",
            format!("[{}]", written_bindings(members)),
        ),
    };
    format!("{{ kind: 'GraphQLArgumentValue.{kind}', {property}: {value} }}")
}

fn escaped_alias(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() {
                char::from(byte).to_string()
            } else {
                format!("_{byte:02x}")
            }
        })
        .collect()
}

fn written_bindings<TName: Display>(arguments: &[(TName, RequestArgument)]) -> String {
    arguments
        .iter()
        .map(|(name, argument)| {
            let value = argument_metadata(argument);
            format!("{{ name: '{name}' as ArgumentName, value: {value} }}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn uses_record_id(field: &SelectedField) -> bool {
    field
        .arguments
        .iter()
        .any(|(_, index)| *index == RequestArgument::Variable(VariableIndex::Id))
}

fn response_key(field: &SelectedField, used: &mut BTreeSet<String>) -> String {
    if field.arguments.is_empty() {
        return field.name.to_string();
    }
    let mut key = if uses_record_id(field) {
        field.name.to_string()
    } else {
        let variables = field
            .arguments
            .iter()
            .map(|(_, value)| match value {
                RequestArgument::Variable(index) => Some(index.to_string()),
                _ => None,
            })
            .collect::<Option<Vec<_>>>();
        match variables {
            Some(variables) => format!("{}__{}", field.name, variables.join("__")),
            None => std::iter::once(escaped_alias(field.name.lookup()))
                .chain(field.arguments.iter().map(|(name, value)| {
                    format!(
                        "{}___{}",
                        escaped_alias(name.lookup()),
                        argument_alias(value)
                    )
                }))
                .collect::<Vec<_>>()
                .join("____"),
        }
    };
    while !used.insert(key.clone()) {
        key.push('_');
    }
    key
}

impl SelectedField {
    fn text(&self, response_key: &str) -> String {
        if self.arguments.is_empty() {
            return self.name.to_string();
        }
        let arguments = arguments_text(self.arguments.as_slice());
        if response_key == self.name.lookup() {
            format!("{}({arguments})", self.name)
        } else {
            format!("{response_key}: {}({arguments})", self.name)
        }
    }
}

pub(crate) fn requests<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    root: &LoadablePlanKey,
) -> DiagnosticResult<Vec<Request>> {
    let plans = reached_plans(db, client, root.clone()).clone_err()?;
    let mut builder = RequestBuilder {
        db,
        client,
        config,
        plans,
        path: Vec::new(),
        links: Vec::new(),
        variables: Vec::new(),
    };
    request(&mut builder).map(|request| request.into_iter().collect())
}

/// Each field of a record is on its entity or on every type.
fn record_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plan: &ReachedPlan,
) -> DiagnosticResult<Option<EntityName>> {
    plan.steps(db, client)?
        .find_map(|(step, _)| match step {
            PlanStep::Field(step) => match step.field.entity() {
                FieldOwner::Entity(entity) => entity.wrap_some(),
                FieldOwner::EveryType => None,
            },
            PlanStep::Variant(_)
            | PlanStep::Layer(_)
            | PlanStep::SelectionSet(_)
            | PlanStep::Loadable(_) => None,
        })
        .wrap_ok()
}

struct RequestBuilder<'a, TProfile: CompilationProfile> {
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    plans: &'a [ReachedPlan],
    path: Vec<&'a LoadablePlanKey>,
    links: Vec<&'a LoadablePlanKey>,
    variables: Vec<RequestVariable>,
}

fn request<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    mutable_builder: &mut RequestBuilder<'_, TProfile>,
) -> DiagnosticResult<Option<Request>> {
    let RequestBuilder {
        db,
        client,
        config,
        plans,
        ..
    } = *mutable_builder;
    let mut selections = Selections::default();
    (0..plans.len())
        .try_for_each(|index| mutable_builder.select(*ROOT, PlanIndex(index), &mut selections))?;
    let query = query_type(db, client, config).dereference();
    let name = "node".intern().to();
    let entity = record_entity(db, client, plans[0].reference())?;
    if let Some(entity) = entity
        && *object_identity(db, client, config, entity) == Some(Identity::Query)
    {
        mutable_builder.select(entity, PlanIndex(0), &mut selections)?;
    }
    let entity =
        entity.filter(|entity| is_node(db, client, config, entity.dereference()).dereference());
    if let Some(entity) = entity
        && let Some(field) = object_field(db, client, config, query, name).as_ref()
    {
        let mut node = Selections::default();
        mutable_builder.select(entity, PlanIndex(0), &mut node)?;
        if !node.0.is_empty() {
            selections.0.insert(
                SelectedField {
                    name,
                    arguments: (
                        "id".intern().to(),
                        RequestArgument::Variable(VariableIndex::Id),
                    )
                        .wrap_vec(),
                },
                ResponseField {
                    nullable: nullability(field.type_.reference()),
                    link: LinkedSelections {
                        object: entity,
                        identity: Identity::Id,
                        list_depth: list_depth(field.type_.reference()),
                        selections: node,
                    }
                    .wrap_some(),
                },
            );
        }
    }
    if selections.0.is_empty() {
        return None.wrap_ok();
    }
    Request {
        variables: std::mem::take(&mut mutable_builder.variables),
        selections,
    }
    .wrap_some()
    .wrap_ok()
}

impl<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>
    RequestBuilder<'_, TProfile>
{
    fn select(
        &mut self,
        entity: EntityName,
        plan: PlanIndex,
        mutable_selections: &mut Selections,
    ) -> DiagnosticResult<()> {
        let plan = self.plans[plan.0].reference();
        if self.path.contains(&plan.key.reference()) {
            return ().wrap_ok();
        }
        self.path.push(plan.key.reference());
        plan.steps(self.db, self.client)?
            .try_for_each(|(step, nested)| match (step, nested) {
                (PlanStep::Field(step), nested) => {
                    self.select_field(entity, step, nested, mutable_selections)
                }
                (PlanStep::Variant(_) | PlanStep::Layer(_), Some(nested)) => {
                    self.select(entity, nested, mutable_selections)
                }
                (
                    PlanStep::Variant(_)
                    | PlanStep::Layer(_)
                    | PlanStep::SelectionSet(_)
                    | PlanStep::Loadable(_),
                    _,
                ) => ().wrap_ok(),
            })?;
        self.path.pop();
        ().wrap_ok()
    }

    fn select_field(
        &mut self,
        entity: EntityName,
        step: &ExecutionPlanStep,
        nested: Option<PlanIndex>,
        mutable_selections: &mut Selections,
    ) -> DiagnosticResult<()> {
        let Self {
            db, client, config, ..
        } = *self;
        let (owner, name) = (step.field.entity(), step.field.selectable);
        if owner != FieldOwner::Entity(entity) {
            return ().wrap_ok();
        }
        let Some((_, field)) = defined_field(db, client, config, entity, name) else {
            return ().wrap_ok();
        };
        let link = linked_object(db, client, config, field.type_.reference());
        let arguments = field
            .arguments
            .iter()
            .zip(step.arguments.reference())
            .filter_map(|(argument, value)| {
                self.request_argument(value, &argument.type_)
                    .map(|value| (argument.name, value))
            })
            .collect();
        let selected = mutable_selections
            .0
            .entry(SelectedField { name, arguments })
            .or_insert_with(|| ResponseField {
                nullable: nullability(field.type_.reference()),
                link: link.map(|(object, identity)| LinkedSelections {
                    object,
                    identity,
                    list_depth: list_depth(field.type_.reference()),
                    selections: Selections::default(),
                }),
            });
        if let (Some(link), Some(nested)) = (&mut selected.link, nested) {
            let plan = self.plans[nested.0].key.reference();
            if self.links.contains(&plan) {
                let field = written_field_name(self.db, self.client, step.field);
                let message = format!(
                    "A query is infinitely large, because the selection set of `{field}` contains itself."
                );
                let location = selectable_definition_locations(self.db, self.client, step.field)
                    .next()
                    .map(|DefinitionLocation { path, span }| {
                        let source = TextSource {
                            relative_path_to_source_file: path,
                            span: None,
                        };
                        Location::new(source, span.0)
                    });
                return Diagnostic::new(message, location).wrap_err();
            }
            self.links.push(plan);
            let path = std::mem::take(&mut self.path);
            self.select(link.object, nested, &mut link.selections)?;
            self.path = path;
            self.links.pop();
        }
        ().wrap_ok()
    }

    fn request_argument(
        &mut self,
        value: &ArgumentValue<LocalOrGlobal>,
        type_: &GraphQLType,
    ) -> Option<RequestArgument> {
        let argument = match (value, type_) {
            (ArgumentValue::Variant(variant), GraphQLType::Nullable(inner))
                if variant.entity.lookup() == iso_types::OPTION =>
            {
                let payload = variant.payload.as_ref()?;
                return self.request_argument(payload, &GraphQLType::NonNull(inner.clone()));
            }
            (ArgumentValue::Variant(variant), _) => RequestArgument::Enum(variant.variant),
            (ArgumentValue::List(values), GraphQLType::NonNull(NonNullType::List(item))) => {
                RequestArgument::List(
                    values
                        .iter()
                        .map(|value| {
                            self.request_argument(value, item)
                                .unwrap_or_else(|| RequestArgument::Literal("null".to_owned()))
                        })
                        .collect(),
                )
            }
            (ArgumentValue::Object(object), _) => {
                let types = input_members(self.db, self.client, self.config, object.entity);
                RequestArgument::Object(
                    object
                        .entries
                        .iter()
                        .filter_map(|(name, value)| {
                            let value = self.request_argument(value, &types[name])?;
                            (name.dereference(), value).wrap_some()
                        })
                        .collect(),
                )
            }
            (ArgumentValue::String(string), _) => {
                RequestArgument::String(string.lookup().to_owned())
            }
            (ArgumentValue::Number(number), _) => {
                RequestArgument::Literal(number.text().to_string())
            }
            (ArgumentValue::Boolean(boolean), _) => {
                RequestArgument::Literal(<&'static str>::from(*boolean).to_owned())
            }
            _ => RequestArgument::Variable(request_variable(&mut self.variables, value, type_)),
        };
        argument.wrap_some()
    }
}

fn request_variable(
    variables: &mut Vec<RequestVariable>,
    value: &ArgumentValue<LocalOrGlobal>,
    type_: &GraphQLType,
) -> VariableIndex {
    let index = variables
        .iter()
        .position(|variable| variable.value == *value && variable.type_ == *type_);
    VariableIndex::Argument(index.unwrap_or_else(|| {
        variables.push(RequestVariable {
            value: value.clone(),
            type_: type_.clone(),
        });
        variables.len() - 1
    }))
}

#[cfg(test)]
mod tests {
    use isograph_compiler::HostLanguage;
    use isograph_extract_typescript::TypeScriptHostLanguage;
    use prelude::Postfix;

    use crate::tests::{CLIENT, project, write};

    fn request_files(schema: &str, source: &str) -> Vec<String> {
        let mut db = project();
        write(&mut db, "schema.graphql", schema);
        write(&mut db, "src/a.ts", source);
        TypeScriptHostLanguage::generate_artifacts(db.reference(), CLIENT)
            .expect("the literals have no error")
            .into_iter()
            .filter(|(_, file)| file.contains("sendRequest(\""))
            .map(|(_, file)| file.clone())
            .collect()
    }

    fn files(source: &str) -> Vec<String> {
        request_files(
            "interface Node { id: ID! } \
             type Query { pets: [Pet!]! pet(id: ID!): Pet! node(id: ID!): Node node__id: String count(by: Int!, label: String!): Int! } \
             type Pet implements Node { id: ID! name: String! friend: Pet! age(tag: ID!, by: Int!): Int! }",
            source,
        )
    }

    fn texts(files: &[String]) -> Vec<String> {
        let mut texts = files
            .iter()
            .filter_map(|file| {
                let (_, arguments) = file.split_once("sendRequest(")?;
                serde_json::Deserializer::from_str(arguments)
                    .into_iter::<String>()
                    .next()?
                    .ok()
            })
            .collect::<Vec<_>>();
        texts.sort();
        texts
    }

    fn assert_field(metadata: &str, key: &str, field: &str, args: &str) {
        let metadata = metadata
            .lines()
            .map(str::trim)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(metadata.contains(&format!(
            "responseKey: '{key}' as ResponseKey,\nfield: '{field}' as FieldName,\nargs: [{args}],"
        )));
    }

    #[test]
    fn a_request_has_a_field_once_for_each_set_of_arguments() {
        let source = r#"
export const Page = iso(`field Root.Page => Cell* {
  a: match pet("1") { Pending => {}, Ready => match { Err => {}, Ok => { name } } }
  b: match pet("1") {
    Pending => {}
    Ready => match { Err => {}, Ok => { friend } }
  }
  c: match pet("2") { Pending => {}, Ready => match { Err => {}, Ok => { name } } }
}`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(&files(source)),
            ["query { \
              pet____id___s_1: pet(id: \"1\") { id friend { id } name } \
              pet____id___s_2: pet(id: \"2\") { id name } }"]
        );
    }

    #[test]
    fn a_nested_fn_has_a_request_of_its_own() {
        let source = r#"
export const Page = iso(`field Root.Page => Cell* {
  match pet("1") { Pending => {}, Ready => match { Err => {}, Ok => { name } } }
  load: fn(id: String) => Cell* {
    match pet(id) {
      Pending => {}
      Ready => match { Err => {}, Ok => { friend } }
    }
  }
}`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(&files(source)),
            [
                "query ($v0: ID!) { pet__v0: pet(id: $v0) { id friend { id } } }",
                "query { pet____id___s_1: pet(id: \"1\") { id name } }",
            ]
        );
    }

    #[test]
    fn a_nested_fn_shares_variables_of_the_same_type_across_its_root_and_node_fields() {
        let source = r#"
export const root = iso(`field Pet.root to Root`)(() => null);
export const Page = iso(`field Root.Page => Cell* Result* Async* {
  pets {
    load: fn(by: Number, label: String) => {
      age(label, by)
      root { count(by, label), node__id }
    }
  }
}`)(({ data }) => data);
iso(`fn() => Page`);
"#;
        let files = files(source);
        assert_eq!(
            texts(files.as_slice()),
            [
                "query ($id: ID!, $v0: Int!, $v1: String!, $v2: ID!) { \
                 count__v0__v1: count(by: $v0, label: $v1) \
                 node(id: $id) { ... on Pet { id age__v2__v0: age(tag: $v2, by: $v0) } } \
                 node__id }",
                "query { pets { id } }",
            ]
        );
        let combined = files.iter().find(|file| file.contains("$id:")).unwrap();
        for (key, name, args) in [
            ("count__v0__v1", "count", [("by", 0), ("label", 1)]),
            ("age__v2__v0", "age", [("tag", 2), ("by", 0)]),
        ] {
            let bindings = args.map(|(name, index)| {
                format!(
                    "{{ name: '{name}' as ArgumentName, value: {{ kind: 'GraphQLArgumentValue.Variable', value: {index} as GraphQLVariableIndex }} }}"
                )
            });
            assert_field(combined, key, name, &bindings.join(", "));
        }
        assert_field(
            combined,
            "node",
            "node",
            "{ name: 'id' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Variable', value: 'Id' } }",
        );
    }

    #[test]
    fn a_generated_alias_and_a_selected_field_have_distinct_response_keys() {
        let files = request_files(
            "interface Node { id: ID! } \
             type Query { pets: [Pet!]! node(id: ID!): Node count(by: Int!): Int! } \
             type Pet implements Node { id: ID! age(by: Int!): Int! age____by___l_2: String! }",
            r#"
export const root = iso(`field Pet.root to Root`)(() => null);
export const Page = iso(`field Root.Page => Cell* Result* Async* {
  pets { load: fn() => { age(2), age____by___l_2, root { count(1) } } }
}`)(({ data }) => data);
iso(`fn() => Page`);
"#,
        );
        let (query, metadata) = files
            .iter()
            .find_map(|file| file.split_once("\", 'Node', "))
            .expect("the nested fn has a request");
        assert_eq!(
            query.split_once("sendRequest(\"").unwrap().1,
            "query ($id: ID!) { count____by___l_1: count(by: 1) \
             node(id: $id) { ... on Pet { id age____by___l_2_: age(by: 2) age____by___l_2 } } }"
        );
        assert_field(
            metadata,
            "age____by___l_2_",
            "age",
            "{ name: 'by' as ArgumentName, value: { kind: 'GraphQLArgumentValue.Literal', value: 2 } }",
        );
        assert_field(metadata, "age____by___l_2", "age____by___l_2", "");
    }

    #[test]
    fn a_nested_fn_on_an_object_without_an_id_does_not_look_it_up() {
        let files = request_files(
            "interface Node { id: String! } \
             type Query { pet: Pet! node(id: ID!): Node } \
             type Pet implements Node { id: String! name: String! }",
            r#"
export const Page = iso(`field Root.Page => Cell* Result* Async* {
  pet { load: fn() => name }
}`)(() => null);
iso(`fn() => Page`);
"#,
        );
        assert_eq!(texts(&files), ["query { pet { __typename } }"]);
    }

    #[test]
    fn a_nested_fn_that_captures_all_its_fields_has_no_request() {
        let source = r#"
export const Card = iso(`field Pet.Card => { name, load: fn() => name }`)(() => null);
export const Page = iso(`field Root.Page => Cell* {
  match pet("1") { Pending => {}, Ready => match { Err => {}, Ok => { Card } } }
}`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(&files(source)),
            ["query { pet____id___s_1: pet(id: \"1\") { id name } }"]
        );
    }
}
