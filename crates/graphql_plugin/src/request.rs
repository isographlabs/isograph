use std::collections::BTreeMap;

use common_lang_types::{DiagnosticResult, EntityName, SelectableName, VariableName};
use intern::string_key::Intern;
use iso_types::ROOT;
use isograph_compiler::{
    ArgumentValue, ClientId, CompilationProfile, ExecutionPlanStep, FieldOwner, IsographDb,
    LoadablePlanKey, LocalOrGlobal, PlanIndex, PlanStep, PluginFile, ReachedPlan, reached_plans,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::{ErrClone, Postfix};
use serde_json::json;
use typescript_artifacts::TypeScriptArtifact;

use crate::schema::{GraphQLType, is_node, name_in_store, object_field, query_type};
use crate::{GraphQLConfig, defined_field, linked_object, scalar_type};

/// The fields of one object that the plan of a `fn` constructs.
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
    /// The record of the nested `fn`. The request finds it with
    /// `node(id: $id)`.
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
    pub(crate) fn file(&self) -> PluginFile<TypeScriptHostLanguage> {
        let text = serde_json::Value::from(self.text());
        let object = self.object;
        let normalization_ast = self.normalization_ast();
        let content = format!(
            "import {{ sendRequest }} from '../fetch';

export const request = sendRequest({text}, {normalization_ast:#});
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

/// The request of `request_root` for the plan `root` of a `fn`. `None` if the
/// plan constructs no field of that object, or if `node(id)` cannot find the
/// object. For the query type, the plans that `root` reaches count too.
pub(crate) fn request<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    root: &LoadablePlanKey,
    request_root: RequestRoot,
) -> DiagnosticResult<Option<Request>> {
    let plans = reached_plans(db, client, root.clone()).clone_err()?;
    let (entity, object, plan_count) = match request_root {
        RequestRoot::Query => {
            let query_type = query_type(db, client, config).dereference();
            let name = name_in_store(db, client, config, query_type);
            (*ROOT, name, plans.len())
        }
        RequestRoot::Node => {
            let entity = record_entity(db, client, plans[0].reference())?
                .filter(|entity| is_node(db, client, config, entity.dereference()).dereference());
            let Some(entity) = entity else {
                return None.wrap_ok();
            };
            (entity, entity, 1)
        }
    };
    let mut builder = RequestBuilder {
        db,
        client,
        config,
        plans,
        path: Vec::new(),
        variables: Vec::new(),
    };
    let mut selections = Selections::default();
    (0..plan_count)
        .try_for_each(|index| builder.select(entity, PlanIndex(index), &mut selections))?;
    if selections.0.is_empty() {
        return None.wrap_ok();
    }
    match request_root {
        RequestRoot::Query => {}
        RequestRoot::Node => builder.select_id(entity, &mut selections),
    }
    Request {
        root: request_root,
        object,
        variables: builder.variables,
        selections,
    }
    .wrap_some()
    .wrap_ok()
}

/// The entity of the record of `plan`. Each field of a record is on its entity
/// or on every type. `None` if the plan has no field on an entity.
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
            PlanStep::Variant(_) | PlanStep::SelectionSet(_) | PlanStep::Loadable(_) => None,
        })
        .wrap_ok()
}

struct RequestBuilder<'a, TProfile: CompilationProfile> {
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    plans: &'a [ReachedPlan],
    /// The plans that contain the current one.
    path: Vec<&'a LoadablePlanKey>,
    variables: Vec<RequestVariable>,
}

impl<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>
    RequestBuilder<'_, TProfile>
{
    /// Adds the GraphQL fields that `plan` selects on `entity`. A plan can
    /// reach itself, but a GraphQL query cannot, so nothing is added for a plan
    /// inside an equal one.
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
                (PlanStep::Variant(_), Some(nested)) => {
                    self.select(entity, nested, mutable_selections)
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
        entity: EntityName,
        step: &ExecutionPlanStep,
        nested: Option<PlanIndex>,
        mutable_selections: &mut Selections,
    ) -> DiagnosticResult<()> {
        let Self {
            db, client, config, ..
        } = self;
        let (owner, name) = (step.field.entity(), step.field.selectable);
        if owner != FieldOwner::Entity(entity) {
            return ().wrap_ok();
        }
        let Some((_, field)) = defined_field(db, client.dereference(), config, entity, name) else {
            return ().wrap_ok();
        };
        let linked = linked_object(db, client.dereference(), config, field.type_.reference());
        let link = linked.map(|object| LinkedSelections {
            object: name_in_store(db, client.dereference(), config, object),
            selections: Selections::default(),
        });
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
            .or_insert(link);
        if let (Some(object), Some(link)) = (linked, selected) {
            self.select_id(object, &mut link.selections);
            if let Some(nested) = nested {
                self.select(object, nested, &mut link.selections)?;
            }
        }
        ().wrap_ok()
    }

    /// Adds `id` if `object` has this field, because it is the key of an object
    /// in the store.
    fn select_id(&self, object: EntityName, mutable_selections: &mut Selections) {
        let name = "id".intern().to();
        let field = object_field(self.db, self.client, self.config, object, name).as_ref();
        if field.is_some_and(|field| {
            field.arguments.is_empty() && scalar_type(field.type_.reference()).is_some()
        }) {
            let arguments = Vec::new();
            let id = SelectedField { name, arguments };
            mutable_selections.0.insert(id, None);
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
    use isograph_compiler::HostLanguage;
    use isograph_extract_typescript::TypeScriptHostLanguage;
    use prelude::Postfix;

    use crate::tests::{CLIENT, project, write};

    /// The text of each generated file of a project with `source` in a file.
    fn files(schema: &str, source: &str) -> Vec<String> {
        let mut db = project();
        write(&mut db, "schema.graphql", schema);
        write(&mut db, "src/a.ts", source);
        TypeScriptHostLanguage::generate_artifacts(db.reference(), CLIENT)
            .expect("the literals have no error")
            .into_iter()
            .map(|(_, file)| file.clone())
            .collect()
    }

    /// The text of each request of a project with `source` in a file.
    fn texts(source: &str) -> Vec<String> {
        let schema = "interface Node { id: ID! } \
            type Query { pet(id: ID!): Pet! node(id: ID!): Node } \
            type Pet implements Node { id: ID! name: String! friend: Pet! food: Food! } \
            type Food { id: ID brand: String! }";
        let mut texts = files(schema, source)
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
        let files = files(schema, source);
        let name = files
            .iter()
            .find(|file| file.contains("'query_root'") || file.contains("\"query_root\""));
        assert_eq!(name, None);
    }
}
