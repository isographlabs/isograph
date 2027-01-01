use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DefinitionLocation, Diagnostic, DiagnosticResult, EntityName, Location, SelectableName,
    TextSource, VariableName,
};
use intern::string_key::Intern;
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
    GraphQLType, is_node, list_depth, nullability, object_field, query_type,
};
use crate::{GraphQLConfig, defined_field, imports, input_conversion, linked_object};

#[derive(Debug)]
pub(crate) struct Request {
    node_type: Option<GraphQLType>,
    object: EntityName,
    pub(crate) variables: Vec<RequestVariable>,
    selections: Selections,
}

/// The object whose fields a request has.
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

/// The position in `Request::variables`. The text of the request has `$v0` for
/// the first variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, derive_more::Display)]
#[display("v{_0}")]
struct VariableIndex(usize);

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
    arguments: Vec<(VariableName, VariableIndex)>,
}

#[derive(Debug)]
struct LinkedSelections {
    object: EntityName,
    list_depth: usize,
    selections: Selections,
}

impl Request {
    fn text(&self) -> String {
        let (id, selections) = match self.node_type {
            None => (None, self.selections.text()),
            Some(_) => (
                "$id: ID!".to_owned().wrap_some(),
                format!(
                    "node(id: $id) {{ ... on {} {} }}",
                    self.object,
                    self.selections.text_with_id()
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
        format!("query {variables}{{ {selections} }}")
    }

    pub(crate) fn file(&self, query_type: EntityName) -> PluginFile<TypeScriptHostLanguage> {
        let text = serde_json::Value::from(self.text());
        let object = self.object;
        let (root, selections) = match &self.node_type {
            None => (RequestRoot::Query, self.selections.written()),
            Some(type_) => (
                RequestRoot::Node,
                written_selection(
                    "node",
                    "node",
                    "{ name: 'id' as ArgumentName, value: 'Id' }",
                    &nullability(type_),
                    &written_link(object, 0, &self.selections.written_with_id()),
                ),
            ),
        };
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
        let argument_import = if self.node_type.is_some() || !self.variables.is_empty() {
            "import type { ArgumentName } from '@isograph/runtime';\n"
        } else {
            ""
        };
        let variable_import = if self.variables.is_empty() {
            ""
        } else {
            "import type { GraphQLVariableIndex } from '../validateGraphqlResponse';\n"
        };
        let store_types = if self.node_type.is_some()
            || self.selections.0.values().any(|field| field.link.is_some())
        {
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

impl Selections {
    fn text(&self) -> String {
        self.0
            .iter()
            .map(|(field, response)| {
                let link = response
                    .link
                    .as_ref()
                    .map_or_default(|link| format!(" {}", link.selections.text_with_id()));
                format!("{}{link}", field.text())
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    /// The selection set of an object that has an ID.
    fn text_with_id(&self) -> String {
        let selections = self.text();
        if selections.is_empty() {
            "{ id }".to_owned()
        } else {
            format!("{{ id {selections} }}")
        }
    }

    fn written(&self) -> String {
        self.0
            .iter()
            .map(|(field, response)| {
                let args = field
                    .arguments
                    .iter()
                    .map(|(name, index)| written_binding(*name, *index))
                    .collect::<Vec<_>>()
                    .join(", ");
                let link = response.link.as_ref().map_or_else(
                    || "null".to_owned(),
                    |link| {
                        written_link(
                            link.object,
                            link.list_depth,
                            &link.selections.written_with_id(),
                        )
                    },
                );
                written_selection(
                    &field.response_key(),
                    field.name.to_string().as_str(),
                    &args,
                    &response.nullable,
                    &link,
                )
            })
            .collect::<Vec<_>>()
            .join(",\n")
    }

    fn written_with_id(&self) -> String {
        let id = written_selection("id", "id", "", &[false], "null");
        if self.0.is_empty() {
            id
        } else {
            format!("{id},\n{}", self.written())
        }
    }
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

fn written_link(object: EntityName, depth: usize, selections: &str) -> String {
    let selections = written_selection_list(selections).replace('\n', "\n  ");
    format!(
        "{{\n  type: '{object}' as TypeName,\n  listDepth: {depth} as ListDepth,\n  selections: {selections}\n}}"
    )
}

fn written_binding(name: VariableName, index: VariableIndex) -> String {
    format!(
        "{{ name: '{name}' as ArgumentName, value: {} as GraphQLVariableIndex }}",
        index.0
    )
}

impl SelectedField {
    /// Two selections of a field with different arguments need two keys.
    fn response_key(&self) -> String {
        std::iter::once(self.name.to_string())
            .chain(self.arguments.iter().map(|(_, index)| index.to_string()))
            .collect::<Vec<_>>()
            .join("__")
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
    [RequestRoot::Query, RequestRoot::Node]
        .into_iter()
        .filter_map(|root| request(&mut builder, root).transpose())
        .collect()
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
    links: Vec<&'a LoadablePlanKey>,
    variables: Vec<RequestVariable>,
}

fn request<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
    mutable_builder: &mut RequestBuilder<'_, TProfile>,
    request_root: RequestRoot,
) -> DiagnosticResult<Option<Request>> {
    let RequestBuilder {
        db,
        client,
        config,
        plans,
        ..
    } = *mutable_builder;
    let (entity, object, plan_count, node_type) = match request_root {
        RequestRoot::Query => {
            let query_type = query_type(db, client, config).dereference();
            (*ROOT, query_type, plans.len(), None)
        }
        RequestRoot::Node => {
            let entity = record_entity(db, client, plans[0].reference())?
                .filter(|entity| is_node(db, client, config, entity.dereference()).dereference());
            let Some(entity) = entity else {
                return None.wrap_ok();
            };
            let query = query_type(db, client, config).dereference();
            let Some(field) =
                object_field(db, client, config, query, "node".intern().to()).as_ref()
            else {
                return None.wrap_ok();
            };
            (entity, entity, 1, field.type_.clone().wrap_some())
        }
    };
    let mut selections = Selections::default();
    (0..plan_count)
        .try_for_each(|index| mutable_builder.select(entity, PlanIndex(index), &mut selections))?;
    (!selections.0.is_empty())
        .to_option()
        .map(|()| Request {
            node_type,
            object,
            variables: std::mem::take(&mut mutable_builder.variables),
            selections,
        })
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
        let link = linked_object(db, client.dereference(), config, field.type_.reference());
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
            .or_insert_with(|| ResponseField {
                nullable: nullability(field.type_.reference()),
                link: link.map(|object| LinkedSelections {
                    object,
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
             type Pet implements Node { id: ID! name: String! friend: Pet! }",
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
            texts(source),
            ["query ($v0: ID!, $v1: ID!) { \
              pet__v0: pet(id: $v0) { id friend { id } name } \
              pet__v1: pet(id: $v1) { id name } }"]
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
            texts(source),
            [
                "query ($v0: ID!) { pet__v0: pet(id: $v0) { id friend { id } } }",
                "query ($v0: ID!) { pet__v0: pet(id: $v0) { id name } }",
            ]
        );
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
            texts(source),
            ["query ($v0: ID!) { pet__v0: pet(id: $v0) { id name } }"]
        );
    }
}
