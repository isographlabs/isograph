use std::collections::BTreeMap;
use std::fmt::Display;

use common_lang_types::{DiagnosticResult, EntityName, SelectableName, VariableName};
use intern::string_key::Intern;
use iso_types::ROOT;
use isograph_compiler::{
    ArgumentValue, ClientId, CompilationProfile, ExecutionPlanStep, FieldOwner, IsographDb,
    LoadablePlanKey, LocalOrGlobal, PlanIndex, PlanStep, PluginFile, ReachedPlan, reached_plans,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::{ErrClone, Postfix};
use typescript_artifacts::TypeScriptArtifact;

use crate::schema::{GraphQLType, is_node, object_field, query_type};
use crate::{GraphQLConfig, branded, defined_field, input_conversion, linked_object, scalar_type};

#[derive(Debug)]
pub(crate) struct Request {
    root: RequestRoot,
    query_type: EntityName,
    object: EntityName,
    pub(crate) variables: Vec<RequestVariable>,
    selections: Selections,
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum RequestRoot {
    Query,
    Node,
}

#[derive(Debug)]
pub(crate) struct RequestVariable {
    pub(crate) value: ArgumentValue<LocalOrGlobal>,
    type_: GraphQLType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, derive_more::Display)]
#[display("v{_0}")]
struct VariableIndex(usize);

#[derive(Debug, Default)]
struct Selections(BTreeMap<SelectedField, Option<LinkedSelections>>);

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SelectedField {
    name: SelectableName,
    arguments: Vec<(VariableName, VariableIndex)>,
}

#[derive(Debug)]
struct LinkedSelections {
    list_depth: usize,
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

    pub(crate) fn file(&self) -> PluginFile<TypeScriptHostLanguage> {
        let text = serde_json::Value::from(self.text());
        let (query_type, object) = (self.query_type, self.object);
        let normalization_ast = self.normalization_ast();
        let query_type = branded(query_type, "TypeName");
        let conversions = self.variables.iter();
        let conversions = conversions
            .map(|variable| input_conversion(variable.type_.reference()))
            .collect::<Vec<_>>()
            .join(", ");
        let (read, to_link) = match self.root {
            RequestRoot::Query => ("", "null".to_owned()),
            RequestRoot::Node => (
                "import * as read from '../read';\n",
                format!("read.idOf(read.object({}))", branded(object, "TypeName")),
            ),
        };
        let input = if self.variables.is_empty() {
            ""
        } else {
            "import * as input from '../input';\n"
        };
        let (variable_name, argument_name) = match self.root {
            RequestRoot::Query if self.variables.is_empty() => ("", ""),
            RequestRoot::Query | RequestRoot::Node => (
                "import type { VariableName } from '../normalize';\n",
                "ArgumentName, ",
            ),
        };
        let content = format!(
            "import {{ sendRequest }} from '../fetch';
{input}{variable_name}{read}import type {{ {argument_name}FieldName, TypeName }} from '../store';

export const request = sendRequest({text}, {query_type}, {normalization_ast}, [{conversions}], {to_link});
"
        );
        PluginFile::hashed(
            format!("requests/{object}").as_str(),
            TypeScriptArtifact(content),
        )
    }

    fn normalization_ast(&self) -> String {
        match self.root {
            RequestRoot::Query => self.selections.normalization_ast(),
            RequestRoot::Node => {
                let arguments = [("id", "id")].into_iter();
                let link = (0, self.object, self.selections.reference()).wrap_some();
                normalization_ast_nodes([normalization_ast_node("node", arguments, link)])
            }
        }
    }
}

impl Selections {
    /// GraphQL does not allow an empty selection set.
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

    fn normalization_ast(&self) -> String {
        normalization_ast_nodes(self.0.iter().map(|(field, link)| {
            let link = link.as_ref();
            let link = link.map(|link| (link.list_depth, link.object, link.selections.reference()));
            normalization_ast_node(field.name, field.arguments.iter().copied(), link)
        }))
    }
}

fn normalization_ast_nodes(nodes: impl IntoIterator<Item = String>) -> String {
    let nodes = nodes
        .into_iter()
        .map(|node| format!("  {},\n", node.replace('\n', "\n  ")))
        .collect::<Vec<_>>()
        .concat();
    format!("[\n{nodes}]")
}

fn normalization_ast_node(
    name: impl Display,
    arguments: impl Iterator<Item = (impl Display, impl Display)>,
    link: Option<(usize, EntityName, &Selections)>,
) -> String {
    let name = branded(name, "FieldName");
    let arguments = arguments
        .map(|(name, variable)| {
            let variable = branded(variable, "VariableName");
            format!("[{}, {variable}]", branded(name, "ArgumentName"))
        })
        .collect::<Vec<_>>()
        .join(", ");
    match link {
        None => format!("{{ kind: 'Scalar', fieldName: {name}, arguments: [{arguments}] }}"),
        Some((list_depth, object, selections)) => format!(
            "{{ kind: 'Linked', fieldName: {name}, arguments: [{arguments}], listDepth: {list_depth}, concreteType: {}, selections: {} }}",
            branded(object, "TypeName"),
            selections.normalization_ast(),
        ),
    }
}

impl SelectedField {
    /// `getNetworkResponseKey` of `normalize.ts` returns the same key.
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

pub(crate) fn request<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    root: &LoadablePlanKey,
    request_root: RequestRoot,
) -> DiagnosticResult<Option<Request>> {
    let plans = reached_plans(db, client, root.clone()).clone_err()?;
    let query_type = query_type(db, client, config).dereference();
    let (entity, object, plan_count) = match request_root {
        RequestRoot::Query => (*ROOT, query_type, plans.len()),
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
        query_type,
        object,
        variables: builder.variables,
        selections,
    }
    .wrap_some()
    .wrap_ok()
}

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
    path: Vec<&'a LoadablePlanKey>,
    variables: Vec<RequestVariable>,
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
            list_depth: field.type_.list_depth(),
            object,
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

    fn texts(source: &str) -> Vec<String> {
        let mut db = project();
        write(
            &mut db,
            "schema.graphql",
            "interface Node { id: ID! } \
             type Query { pet(id: ID!): Pet! node(id: ID!): Node } \
             type Pet implements Node { id: ID! name: String! friend: Pet! food: Food! } \
             type Food { id: ID brand: String! }",
        );
        write(&mut db, "src/a.ts", source);
        let mut texts = TypeScriptHostLanguage::generate_artifacts(db.reference(), CLIENT)
            .expect("the literals have no error")
            .into_iter()
            .filter_map(|(_, file)| file.split_once("sendRequest(\"")?.1.split_once('"'))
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
}
