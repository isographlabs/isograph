use std::collections::BTreeMap;

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, Location, SelectableName, VariableName,
};
use intern::string_key::Intern;
use iso_types::OPTION;
use isograph_compiler::{
    ArgumentValue, ClientId, CompilationProfile, ExecutionPlanStep, FieldOwner, IsographDb,
    LoadablePlanKey, LocalOrGlobal, PlanIndex, PlanStep, PluginFile, ReachedPlan, SelectableKey,
    selectable_definition_locations, written_field_name,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use serde_json::json;
use typescript_artifacts::TypeScriptArtifact;

use crate::schema::{
    GraphQLType, ObjectField, TypeKind, is_node, name_in_store, object_field, query_type, type_kind,
};
use crate::{
    GraphQLConfig, OutputType, conversions_text, defined_field, import_of_input, input_conversion,
    location_in_file, output_type,
};

/// The GraphQL fields that a plan constructs on its record.
#[derive(Debug)]
pub(crate) struct Request {
    root: RequestRoot,
    /// The name of the type of the object in the store.
    object: EntityName,
    pub(crate) variables: Vec<RequestVariable>,
    selections: Selections,
}

/// The object whose fields a request has.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RequestRoot {
    /// The query type.
    Query,
    /// The record of the plan. The request finds it with `node(id: $id)`.
    Node,
}

#[derive(Debug)]
pub(crate) struct RequestVariable {
    pub(crate) value: ArgumentValue<LocalOrGlobal>,
    type_: GraphQLType,
}

/// The position in `Request::variables`. The text of the request has `$v0` for
/// the first variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, derive_more::Display)]
#[display("v{_0}")]
struct VariableIndex(usize);

#[derive(Debug, Default)]
struct Selections(BTreeMap<SelectedField, Option<LinkedSelections>>);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SelectedField {
    name: SelectableName,
    /// In the order of the schema.
    arguments: Vec<(VariableName, VariableIndex)>,
}

/// What a link selects on the objects that it leads to.
#[derive(Debug)]
struct LinkedSelections {
    /// The name of the type of these objects in the store.
    object: EntityName,
    selections: Selections,
}

impl Request {
    fn text(&self) -> String {
        let (id, selections) = match self.root {
            RequestRoot::Query => (None, self.selections.text()),
            RequestRoot::Node => (
                "$id: ID!".to_owned().wrap_some(),
                format!(
                    "{{ node____id___v_id: node(id: $id) {{ ... on {} {} }} }}",
                    self.object,
                    self.selections.text()
                ),
            ),
        };
        let variables = self.variables.iter().enumerate();
        let variables = variables
            .map(|(index, variable)| format!("${}: {}", VariableIndex(index), variable.type_));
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
        format!("query {variables}{selections}")
    }

    /// The file that exports `request`, the function that sends this request.
    pub(crate) fn file<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
    ) -> PluginFile<TypeScriptHostLanguage> {
        let text = serde_json::Value::from(self.text());
        let object = self.object;
        let normalization_ast = self.normalization_ast();
        let import = import_of_input("../input", !self.variables.is_empty());
        let types = self.variables.iter();
        let types = types.map(|variable| variable.type_.reference());
        let constants = conversions_text(db, client, config, types);
        let conversions = self.variables.iter();
        let conversions = conversions
            .map(|variable| input_conversion(db, client, config, variable.type_.reference()))
            .collect::<Vec<_>>()
            .join(", ");
        let content = format!(
            "import {{ sendRequest }} from '../fetch';
{import}
{constants}export const request = sendRequest({text}, {normalization_ast:#}, [{conversions}]);
"
        );
        PluginFile::hashed(
            format!("requests/{object}").as_str(),
            TypeScriptArtifact(content),
        )
    }

    /// The `NormalizationAstNodes` of `fetch.ts` for the query type.
    fn normalization_ast(&self) -> serde_json::Value {
        let selections = self.selections.normalization_ast();
        match self.root {
            RequestRoot::Query => selections,
            RequestRoot::Node => json!([{
                "kind": "Linked",
                "fieldName": "node",
                "arguments": [["id", "id"]],
                "concreteType": self.object,
                "selections": selections,
            }]),
        }
    }
}

impl Selections {
    /// A selection set, such as `{ id name }`. GraphQL does not allow an empty
    /// one.
    fn text(&self) -> String {
        if self.0.is_empty() {
            return "{ __typename }".to_owned();
        }
        let selections = self
            .0
            .iter()
            .map(|(field, link)| {
                let link = link
                    .as_ref()
                    .map_or_default(|link| format!(" {}", link.selections.text()));
                format!("{}{link}", field.text())
            })
            .collect::<Vec<_>>()
            .join(" ");
        format!("{{ {selections} }}")
    }

    /// The `NormalizationAstNodes` of `fetch.ts`.
    fn normalization_ast(&self) -> serde_json::Value {
        self.0
            .iter()
            .map(|(SelectedField { name, arguments }, link)| {
                let arguments = arguments
                    .iter()
                    .map(|(name, variable)| (name, variable.to_string()))
                    .collect::<Vec<_>>();
                match link {
                    None => json!({
                        "kind": "Scalar",
                        "fieldName": name,
                        "arguments": arguments,
                    }),
                    Some(LinkedSelections { object, selections }) => json!({
                        "kind": "Linked",
                        "fieldName": name,
                        "arguments": arguments,
                        "concreteType": object,
                        "selections": selections.normalization_ast(),
                    }),
                }
            })
            .collect()
    }
}

impl SelectedField {
    /// Two selections of a field with different arguments need two keys.
    /// `getNetworkResponseKey` of `fetch.ts` returns the same key.
    fn response_key(&self) -> String {
        std::iter::once(self.name.to_string())
            .chain(
                self.arguments
                    .iter()
                    .map(|(name, variable)| format!("{name}___v_{variable}")),
            )
            .collect::<Vec<_>>()
            .join("____")
    }

    fn text(&self) -> String {
        if self.arguments.is_empty() {
            return self.name.to_string();
        }
        let arguments = self
            .arguments
            .iter()
            .map(|(name, index)| format!("{name}: ${index}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{}: {}({arguments})", self.response_key(), self.name)
    }
}

/// Each request that one of `plans` sends, with the plan that sends it. A
/// request starts at the first plan, which is the plan of a `fn`, and at the
/// records of each field that is not from the plugin.
pub(crate) fn requests<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    plans: &[ReachedPlan],
) -> DiagnosticResult<Vec<(PlanIndex, Request)>> {
    let mut starts = BTreeMap::from([(PlanIndex(0), None)]);
    for plan in plans {
        for (step, nested) in plan.steps(db, client)? {
            if let (PlanStep::Field(step), Some(nested)) = (step, nested)
                && graphql_field(db, client, config, step.field).is_none()
            {
                starts.insert(nested, step.field.wrap_some());
            }
        }
    }
    starts
        .into_iter()
        .filter_map(|(plan, field)| {
            request(db, client, config, plans, plan, field)
                .transpose()
                .map(|request| (plan, request?).wrap_ok())
        })
        .collect()
}

/// The request that starts at `plan`, the plan of a `fn` or of the records of
/// `field`. `None` if it would have no fields.
fn request<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    plans: &[ReachedPlan],
    plan: PlanIndex,
    field: Option<SelectableKey>,
) -> DiagnosticResult<Option<Request>> {
    let mut builder = RequestBuilder {
        db,
        client,
        config,
        plans,
        path: Vec::new(),
        variables: Vec::new(),
    };
    let mut selections = Selections::default();
    builder.select(None, plan, &mut selections)?;
    let (Some(entity), Some((selected, _))) = (
        record_entity(db, client, config, plans, plan)?,
        selections.0.first_key_value(),
    ) else {
        return None.wrap_ok();
    };
    let root = if entity == *query_type(db, client, config) {
        RequestRoot::Query
    } else if *is_node(db, client, config, entity) {
        let id = id_selections(db, client, config, entity);
        selections.0.extend(id.0);
        RequestRoot::Node
    } else {
        let start = match field {
            Some(field) => {
                let field = written_field_name(db, client, field);
                format!("`{field}` leads to `{entity}`")
            }
            None => format!("A nested `fn` is on `{entity}`"),
        };
        let selected = selected.name;
        return Diagnostic::new(
            format!(
                "{start}, but no query can ask for `{selected}` there, \
                 because `node(id: ID!): Node` cannot find a `{entity}`."
            ),
            field.and_then(|field| field_location(db, client, field)),
        )
        .wrap_err();
    };
    Request {
        root,
        object: name_in_store(db, client, config, entity),
        variables: builder.variables,
        selections,
    }
    .wrap_some()
    .wrap_ok()
}

/// The place of the name in the definition of `field`.
fn field_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<Location> {
    let mut definitions = selectable_definition_locations(db, client, field);
    definitions.next().map(location_in_file)
}

/// The type that has the GraphQL fields of `plan`, or the enum around it. An
/// `Option` does not count. `None` if the plan has no such field.
fn record_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    plans: &[ReachedPlan],
    plan: PlanIndex,
) -> DiagnosticResult<Option<EntityName>> {
    plans[plan.0]
        .steps(db, client)?
        .filter_map(|(step, nested)| match (step, nested) {
            (PlanStep::Field(step), _) => {
                let (object, _) = graphql_field(db, client, config, step.field)?;
                object.wrap_ok().wrap_some()
            }
            (PlanStep::Variant(step), Some(nested)) if step.entity == OPTION => {
                record_entity(db, client, config, plans, nested).transpose()
            }
            (PlanStep::Variant(step), _) => step.entity.wrap_ok().wrap_some(),
            (PlanStep::SelectionSet(_) | PlanStep::Loadable(_), _) => None,
        })
        .next()
        .transpose()
}

/// The field of the schema that `field` reads, and the object type that has it.
/// `None` if the plugin does not define `field`.
fn graphql_field<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    field: SelectableKey,
) -> Option<(EntityName, &'a ObjectField)> {
    let FieldOwner::Entity(entity) = field.entity() else {
        return None;
    };
    defined_field(db, client, config, entity, field.selectable)
}

/// The selections of a link to the type `name`, with only the field `id`.
/// `None` if the type has no selection set.
fn linked_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<LinkedSelections> {
    match type_kind(db, client, config, name).dereference()? {
        TypeKind::Object => LinkedSelections {
            object: name_in_store(db, client, config, name),
            selections: id_selections(db, client, config, name),
        }
        .wrap_some(),
        TypeKind::BuiltInScalar(_)
        | TypeKind::CustomScalar
        | TypeKind::Enum
        | TypeKind::Interface
        | TypeKind::Union
        | TypeKind::InputObject => None,
    }
}

/// The field `id` if `object` has it, because it is the key of an object in the
/// store.
fn id_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    object: EntityName,
) -> Selections {
    let name = "id".intern().to();
    let field = object_field(db, client, config, object, name).as_ref();
    let field = field.filter(|field| {
        let type_ = output_type(db, client, config, field.type_.named_type());
        field.arguments.is_empty() && matches!(type_, Ok(OutputType::Value(_)))
    });
    let arguments = Vec::new();
    let id = field.map(|_| (SelectedField { name, arguments }, None));
    Selections(id.into_iter().collect())
}

struct RequestBuilder<'a, TProfile: CompilationProfile> {
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    plans: &'a [ReachedPlan],
    /// The plans that contain the current one, each with the link that leads to
    /// it.
    path: Vec<(Option<SelectableKey>, &'a LoadablePlanKey)>,
    variables: Vec<RequestVariable>,
}

impl<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>
    RequestBuilder<'_, TProfile>
{
    /// Adds the GraphQL fields that `plan` selects. `link` leads to `plan`. If
    /// a plan is inside an equal one, and a link is in between, the query would
    /// have no end, which is an error.
    fn select(
        &mut self,
        link: Option<SelectableKey>,
        plan: PlanIndex,
        mutable_selections: &mut Selections,
    ) -> DiagnosticResult<()> {
        let plan = self.plans[plan.0].reference();
        let mut path = self.path.iter();
        if path.any(|(_, outer)| **outer == plan.key) {
            let Some(link) = path.map(|(link, _)| *link).chain([link]).flatten().next() else {
                return ().wrap_ok();
            };
            let location = field_location(self.db, self.client, link);
            let link = written_field_name(self.db, self.client, link);
            let message = format!(
                "A query has no end, because the selection set of `{link}` contains itself."
            );
            return Diagnostic::new(message, location).wrap_err();
        }
        self.path.push((link, plan.key.reference()));
        plan.steps(self.db, self.client)?
            .try_for_each(|(step, nested)| match (step, nested) {
                (PlanStep::Field(step), nested) => {
                    self.select_field(step, nested, mutable_selections)
                }
                (PlanStep::Variant(_), Some(nested)) => {
                    self.select(None, nested, mutable_selections)
                }
                (PlanStep::Variant(_) | PlanStep::SelectionSet(_) | PlanStep::Loadable(_), _) => {
                    ().wrap_ok()
                }
            })?;
        self.path.pop();
        ().wrap_ok()
    }

    fn select_field(
        &mut self,
        step: &ExecutionPlanStep,
        nested: Option<PlanIndex>,
        mutable_selections: &mut Selections,
    ) -> DiagnosticResult<()> {
        let (db, client, config) = (self.db, self.client, self.config);
        let name = step.field.selectable;
        let Some((_, field)) = graphql_field(db, client, config, step.field) else {
            return ().wrap_ok();
        };
        let type_ = field.type_.named_type();
        let arguments = field
            .arguments
            .iter()
            .zip(step.arguments.reference())
            .map(|(argument, value)| {
                (
                    argument.name,
                    self.variable(value, argument.type_.reference()),
                )
            })
            .collect();
        let selected = mutable_selections
            .0
            .entry(SelectedField { name, arguments })
            .or_insert_with(|| linked_selections(db, client, config, type_));
        match (selected, nested) {
            (Some(link), Some(nested)) => {
                self.select(step.field.wrap_some(), nested, &mut link.selections)
            }
            (None, _) | (_, None) => ().wrap_ok(),
        }
    }

    fn variable(
        &mut self,
        value: &ArgumentValue<LocalOrGlobal>,
        type_: &GraphQLType,
    ) -> VariableIndex {
        let index = self
            .variables
            .iter()
            .position(|variable| variable.value == *value && variable.type_ == *type_);
        VariableIndex(index.unwrap_or_else(|| {
            self.variables.push(RequestVariable {
                value: value.clone(),
                type_: type_.clone(),
            });
            self.variables.len() - 1
        }))
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::DiagnosticResult;
    use isograph_compiler::HostLanguage;
    use isograph_extract_typescript::TypeScriptHostLanguage;
    use prelude::Postfix;

    use crate::tests::{CLIENT, project, write};

    const SCHEMA: &str = "interface Node { id: ID! } \
        type Query { pet(id: ID!): Pet! node(id: ID!): Node } \
        type Pet implements Node { id: ID! name: String! friend: Pet! food: Food! } \
        type Food { id: ID brand: String! }";

    /// The text of each generated file of a project with `source` in a file.
    fn files(schema: &str, source: &str) -> DiagnosticResult<Vec<String>> {
        let mut db = project();
        write(&mut db, "schema.graphql", schema);
        write(&mut db, "src/a.ts", source);
        TypeScriptHostLanguage::generate_artifacts(db.reference(), CLIENT)?
            .into_iter()
            .map(|(_, file)| file.clone())
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    /// The text of each request of a project with `source` in a file.
    fn texts(source: &str) -> Vec<String> {
        let mut texts = files(SCHEMA, source)
            .expect("the literals have no error")
            .iter()
            .filter_map(|file| file.split_once("sendRequest(\"")?.1.split_once('"'))
            .map(|(text, _)| text.to_owned())
            .collect::<Vec<_>>();
        texts.sort();
        texts
    }

    #[test]
    fn a_request_has_a_field_once_for_each_set_of_arguments() {
        let source = r#"
export const Page = iso(`field Root.Page {
  a: pet("1") { name }
  b: pet("1") { friend { id } }
  c: pet("2") { name }
}`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(source),
            ["query ($v0: ID!, $v1: ID!) { \
              pet____id___v_v0: pet(id: $v0) { friend { id } id name } \
              pet____id___v_v1: pet(id: $v1) { id name } }"]
        );
    }

    #[test]
    fn a_nested_fn_has_a_request_of_its_own() {
        let source = r#"
export const Page = iso(`field Root.Page {
  pet("1") { name }
  load: fn(id: String) => pet(id) { friend { id } }
}`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(source),
            [
                "query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { friend { id } id } }",
                "query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { id name } }",
            ]
        );
    }

    #[test]
    fn a_nested_fn_that_captures_all_its_fields_has_no_request() {
        let source = r#"
export const Card = iso(`field Pet.Card { name, load: fn() => name }`)(() => null);
export const Page = iso(`field Root.Page { pet("1") { Card } }`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(source),
            ["query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { id name } }"]
        );
    }

    #[test]
    fn a_request_has_the_nullable_id_of_an_object() {
        let source = r#"
export const Page = iso(`field Root.Page { pet("1") { food { brand } } }`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(source),
            ["query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { food { brand id } id } }"]
        );
    }

    #[test]
    fn the_store_has_the_name_query_for_a_query_type_with_another_name() {
        let schema = "schema { query: query_root } \
            type query_root { version: String! link: query_root! }";
        let source = "
export const Page = iso(`field Root.Page { link { version } }`)(() => null);
iso(`fn() => Page`);
";
        let files = files(schema, source).expect("the literals have no error");
        let name = files
            .iter()
            .find(|file| file.contains("'query_root'") || file.contains("\"query_root\""));
        assert_eq!(name, None);
    }

    #[test]
    fn a_linked_client_field_has_a_request_of_its_own() {
        let source = r#"
export const neighbor = iso(`field Pet.neighbor to Option<Pet>`)(() => null);
export const Page = iso(`field Root.Page {
  pet("1") { name, neighbor { when Some { friend { id } } } }
}`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(source),
            [
                "query ($id: ID!) { node____id___v_id: node(id: $id) { ... on Pet { friend { id } id } } }",
                "query ($v0: ID!) { pet____id___v_v0: pet(id: $v0) { id name } }",
            ]
        );
    }

    #[test]
    fn the_type_of_a_record_is_that_of_its_graphql_fields() {
        let source = r#"
export const Empty = iso(`field Unit.Empty`)(() => null);
export const favorite = iso(`field Root.favorite to Option<Pet>`)(() => null);
iso(`fn() => favorite { when Some { name }, when None { Empty } }`);
"#;
        assert_eq!(
            texts(source),
            ["query ($id: ID!) { node____id___v_id: node(id: $id) { ... on Pet { id name } } }"]
        );
    }

    fn error(schema: &str, source: &str) -> String {
        let files = files(schema, source);
        files.expect_err("no query is possible").message.to_string()
    }

    #[test]
    fn a_pet_inside_an_enum_of_the_project_cannot_be_requested() {
        let source = r#"
iso(`enum Found { Pet(Pet), Nothing }`);
export const found = iso(`field Root.found to Found`)(() => null);
iso(`fn() => found { when Pet { name } }`);
"#;
        assert_eq!(
            error(SCHEMA, source),
            "`Root.found` leads to `Found`, but no query can ask for `name` there, \
             because `node(id: ID!): Node` cannot find a `Found`."
        );
    }

    #[test]
    fn a_nested_fn_on_an_object_needs_the_field_node_of_the_query_type() {
        let schema = "interface Node { id: ID! } \
            type Query { pet(id: ID!): Pet! } \
            type Pet implements Node { id: ID! name: String! }";
        let source = r#"
export const Page = iso(`field Root.Page { pet("1") { load: fn() => name } }`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            error(schema, source),
            "A nested `fn` is on `Pet`, but no query can ask for `name` there, \
             because `node(id: ID!): Node` cannot find a `Pet`."
        );
    }
}
