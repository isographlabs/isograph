use std::collections::BTreeMap;

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, Location, SelectableName, VariableName,
};
use intern::string_key::Intern;
use iso_types::OPTION;
use isograph_compiler::{
    ArgumentValue, ClientId, CompilationProfile, ExecutionPlanStep, FieldOwner, IsographDb,
    LocalOrGlobal, PlanIndex, PlanStep, PluginFile, ReachedPlan, SelectableKey,
    selectable_definition_locations, written_field_name,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use typescript_artifacts::TypeScriptArtifact;

use crate::schema::{GraphQLType, ObjectField, is_node, object_field, possible_types, query_type};
use crate::{
    GraphQLConfig, branded, conversions_text, defined_field, input_conversion, linked_object,
    location_in_file, one_of, record_to_link, scalar_type,
};

#[derive(Debug)]
pub(crate) struct Request {
    query_type: EntityName,
    pub(crate) variables: Vec<RequestVariable>,
    selections: Selections,
    node: Option<Node>,
}

/// `selections` has the field `node(id: $id)` for this record.
#[derive(Debug)]
struct Node {
    record: RecordType,
    query_without_node: Option<QueryWithoutNode>,
}

/// The fields of the query type. They use the first variables of the request.
#[derive(Debug)]
struct QueryWithoutNode {
    variable_count: usize,
    selections: Selections,
}

#[derive(Debug)]
pub(crate) struct RequestVariable {
    pub(crate) value: ArgumentValue<LocalOrGlobal>,
    type_: GraphQLType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, derive_more::Display)]
enum VariableIndex {
    #[display("id")]
    Id,
    #[display("v{_0}")]
    Argument(usize),
}

#[derive(Clone, Debug, Default)]
struct Selections {
    fields: BTreeMap<SelectedField, Option<LinkedSelections>>,
    fragments: Option<BTreeMap<EntityName, Selections>>,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct SelectedField {
    name: SelectableName,
    arguments: Vec<(VariableName, VariableIndex)>,
}

#[derive(Clone, Debug)]
struct LinkedSelections {
    list_depth: usize,
    object: EntityName,
    selections: Selections,
}

impl Request {
    pub(crate) fn file<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &GraphQLConfig,
    ) -> PluginFile<TypeScriptHostLanguage> {
        let Self {
            query_type,
            variables,
            selections,
            node,
        } = self;
        let types = variables.iter().map(|variable| variable.type_.reference());
        let constants = conversions_text(db, client, config, types);
        let query_type_name = branded(query_type, "TypeName");
        let first_query = query(db, client, config, variables, selections);
        let (object, read, node_arguments) = match node {
            None => (query_type, "", "null".to_owned()),
            Some(Node {
                record: RecordType { options, entity },
                query_without_node,
            }) => {
                let to_link = |type_| record_to_link(db, client, config, type_, type_);
                let to_link = match possible_types(db, client, config, *entity) {
                    None => to_link(*entity),
                    Some(types) => one_of(*entity, types, |type_| {
                        if type_ == *query_type {
                            "() => null".to_owned()
                        } else {
                            to_link(type_)
                        }
                    }),
                };
                let to_link =
                    (0..*options).fold(to_link, |to_link, _| format!("read.some({to_link})"));
                let query_without_node = query_without_node.as_ref().map_or_default(
                    |QueryWithoutNode {
                         variable_count,
                         selections,
                     }| {
                        let variables = &variables[..*variable_count];
                        format!(", {}", query(db, client, config, variables, selections))
                    },
                );
                let read = "import * as read from '../read';\n";
                (entity, read, format!("{to_link}{query_without_node}"))
            }
        };
        let input = if variables.is_empty() {
            ""
        } else {
            "import * as input from '../input';\n"
        };
        let (variable_name, argument_name) = if variables.is_empty() && node.is_none() {
            ("", "")
        } else {
            (
                "import type { VariableName } from '../normalize';\n",
                "ArgumentName, ",
            )
        };
        let content = format!(
            "import {{ sendRequest }} from '../fetch';
{input}{variable_name}{read}import type {{ {argument_name}FieldName, TypeName }} from '../store';

{constants}export const request = sendRequest({first_query}, {query_type_name}, {node_arguments});
",
        );
        PluginFile::hashed(
            format!("requests/{object}").as_str(),
            TypeScriptArtifact(content),
        )
    }
}

fn query<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    variables: &[RequestVariable],
    selections: &Selections,
) -> String {
    let id = selections.fields.keys().any(SelectedField::has_id_variable);
    let id = id
        .to_option()
        .map(|()| format!("${}: ID!", VariableIndex::Id));
    let arguments = variables.iter().enumerate().map(|(index, variable)| {
        let index = VariableIndex::Argument(index);
        format!("${index}: {}", variable.type_)
    });
    let declarations = id.into_iter().chain(arguments).collect::<Vec<_>>();
    let declarations = if declarations.is_empty() {
        String::new()
    } else {
        format!("({}) ", declarations.join(", "))
    };
    let text: serde_json::Value = format!("query {declarations}{}", selections.text(None)).to();
    let normalization_ast = selections.normalization_ast();
    let conversions = variables
        .iter()
        .map(|variable| input_conversion(db, client, config, variable.type_.reference()))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "{{ text: {text}, normalizationAst: {normalization_ast}, conversions: [{conversions}] }}"
    )
}

impl Selections {
    /// GraphQL does not allow an empty selection set.
    fn text(&self, fragment: Option<EntityName>) -> String {
        if self.fields.is_empty() {
            return "{ __typename }".to_owned();
        }
        let fields = self.fields.iter();
        let fields = fields.map(|(field, link)| field.text(fragment, link.as_ref()));
        let fragments = self.fragments().map(|(type_, selections)| {
            format!("... on {type_} {}", selections.text(type_.wrap_some()))
        });
        let selections = fields.chain(fragments).collect::<Vec<_>>().join(" ");
        format!("{{ {selections} }}")
    }

    fn normalization_ast(&self) -> String {
        let fields = self.fields.iter();
        let fields = fields.map(|(field, link)| field.normalization_ast_node(link.as_ref()));
        let fragments = self.fragments().map(|(type_, selections)| {
            format!(
                "{{ kind: 'InlineFragment', type: {}, selections: {} }}",
                branded(type_, "TypeName"),
                selections.normalization_ast(),
            )
        });
        let nodes = fields
            .chain(fragments)
            .map(|node| format!("  {},\n", node.replace('\n', "\n  ")))
            .collect::<Vec<_>>()
            .concat();
        format!("[\n{nodes}]")
    }

    fn insert(&mut self, name: SelectableName) {
        let arguments = Vec::new();
        self.fields.insert(SelectedField { name, arguments }, None);
    }

    fn first_field(&self) -> Option<&SelectedField> {
        self.fields.keys().next().or_else(|| {
            let mut fragments = self.fragments();
            fragments.find_map(|(_, selections)| selections.first_field())
        })
    }

    fn fragments(&self) -> impl Iterator<Item = (EntityName, &Selections)> {
        self.fragments
            .iter()
            .flatten()
            .filter(|(_, selections)| !selections.fields.is_empty())
            .map(|(type_, selections)| (type_.dereference(), selections))
    }

    fn concrete_type(&self, object: EntityName) -> String {
        let type_ = branded(object, "TypeName");
        let Some(fragments) = self.fragments.reference() else {
            return format!("concreteType: {type_}");
        };
        let possible_types = fragments
            .keys()
            .map(|possible| branded(possible, "TypeName"))
            .collect::<Vec<_>>()
            .join(", ");
        format!(
            "concreteType: null, abstractType: {{ name: {type_}, possibleTypes: [{possible_types}] }}"
        )
    }
}

impl SelectedField {
    fn has_id_variable(&self) -> bool {
        let mut variables = self.arguments.iter().map(|(_, variable)| *variable);
        variables.any(|variable| variable == VariableIndex::Id)
    }

    /// `getNetworkResponseKey` of `normalize.ts` returns the same key. The
    /// fragments of two types need two keys, because GraphQL does not allow one
    /// key for `String` and `String!`.
    fn response_key(&self, fragment: Option<EntityName>) -> String {
        let fragment = fragment.map_or_default(|type_| format!("{type_}__"));
        std::iter::once(format!("{fragment}{}", self.name))
            .chain(
                self.arguments
                    .iter()
                    .map(|(name, variable)| format!("{name}___v_{variable}")),
            )
            .collect::<Vec<_>>()
            .join("____")
    }

    fn text(&self, fragment: Option<EntityName>, link: Option<&LinkedSelections>) -> String {
        let key = self.response_key(fragment);
        let name = self.name;
        let selections = link.map_or_default(|link| {
            let selections = link.selections.text(None);
            if self.has_id_variable() {
                format!(" {{ ... on {} {selections} }}", link.object)
            } else {
                format!(" {selections}")
            }
        });
        if self.arguments.is_empty() {
            return match fragment {
                None => format!("{key}{selections}"),
                Some(_) => format!("{key}: {name}{selections}"),
            };
        }
        let arguments = self
            .arguments
            .iter()
            .map(|(name, index)| format!("{name}: ${index}"))
            .collect::<Vec<_>>()
            .join(", ");
        format!("{key}: {name}({arguments}){selections}")
    }

    fn normalization_ast_node(&self, link: Option<&LinkedSelections>) -> String {
        let name = branded(self.name, "FieldName");
        let arguments = self
            .arguments
            .iter()
            .map(|(name, variable)| {
                let variable = branded(variable, "VariableName");
                format!("[{}, {variable}]", branded(name, "ArgumentName"))
            })
            .collect::<Vec<_>>()
            .join(", ");
        match link {
            None => format!("{{ kind: 'Scalar', fieldName: {name}, arguments: [{arguments}] }}"),
            Some(link) => format!(
                "{{ kind: 'Linked', fieldName: {name}, arguments: [{arguments}], listDepth: {}, {}, selections: {} }}",
                link.list_depth,
                link.selections.concrete_type(link.object),
                link.selections.normalization_ast(),
            ),
        }
    }
}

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
    let query_type = query_type(db, client, config).dereference();
    let new_builder = || RequestBuilder {
        db,
        client,
        config,
        plans,
        path: Vec::new(),
        links: Vec::new(),
        request: Request {
            query_type,
            variables: Vec::new(),
            selections: Selections::default(),
            node: None,
        },
    };
    let mut query = new_builder();
    for plan in starts.keys() {
        query.select_query(*plan)?;
    }
    let mut builders = BTreeMap::from([(PlanIndex(0), query)]);
    for (plan, field) in starts {
        let builder = builders.entry(plan).or_insert_with(new_builder);
        builder.select_node(plan, field)?;
    }
    builders
        .into_iter()
        .map(|(plan, builder)| (plan, builder.request))
        .filter(|(_, request)| !request.selections.fields.is_empty())
        .collect::<Vec<_>>()
        .wrap_ok()
}

fn field_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<Location> {
    let mut definitions = selectable_definition_locations(db, client, field);
    definitions.next().map(location_in_file)
}

#[derive(Debug)]
struct RecordType {
    options: usize,
    entity: EntityName,
}

fn record_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    plans: &[ReachedPlan],
    plan: PlanIndex,
) -> DiagnosticResult<Option<RecordType>> {
    let record = |entity| RecordType { options: 0, entity }.wrap_ok().wrap_some();
    plans[plan.0]
        .steps(db, client)?
        .filter_map(|(step, nested)| match (step, nested) {
            (PlanStep::Field(step), _) => {
                graphql_field(db, client, config, step.field)?;
                match step.field.entity() {
                    FieldOwner::Entity(entity) => record(entity),
                    FieldOwner::EveryType => None,
                }
            }
            (PlanStep::Variant(step), Some(nested)) if step.entity == OPTION => {
                record_type(db, client, config, plans, nested)
                    .transpose()
                    .map(|record| {
                        let RecordType { options, entity } = record?;
                        let options = options + 1;
                        RecordType { options, entity }.wrap_ok()
                    })
            }
            (PlanStep::Variant(step), _) => record(step.entity),
            (PlanStep::SelectionSet(_) | PlanStep::Loadable(_), _) => None,
        })
        .next()
        .transpose()
}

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

struct RequestBuilder<'a, TProfile: CompilationProfile> {
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    config: &'a GraphQLConfig,
    plans: &'a [ReachedPlan],
    path: Vec<PlanIndex>,
    links: Vec<PlanIndex>,
    request: Request,
}

impl<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>
    RequestBuilder<'_, TProfile>
{
    fn select_query(&mut self, plan: PlanIndex) -> DiagnosticResult<()> {
        let query_type = self.request.query_type;
        let mut selections = std::mem::take(&mut self.request.selections);
        self.select(plan, &|object| object == query_type, &mut selections)?;
        self.request.selections = selections;
        ().wrap_ok()
    }

    fn select_node(
        &mut self,
        plan: PlanIndex,
        field: Option<SelectableKey>,
    ) -> DiagnosticResult<()> {
        let (db, client, config) = (self.db, self.client, self.config);
        let Some(record) = record_type(db, client, config, self.plans, plan)? else {
            return ().wrap_ok();
        };
        let entity = record.entity;
        let query_type = self.request.query_type;
        let query_variable_count = self.request.variables.len();
        let possible_types = possible_types(db, client, config, entity).as_ref();
        let mut selections = Selections {
            fields: BTreeMap::new(),
            fragments: possible_types.map(|types| {
                let fragments = types.iter();
                fragments
                    .map(|type_| (*type_, Selections::default()))
                    .collect()
            }),
        };
        self.select(plan, &|object| object != query_type, &mut selections)?;
        let Some(selected) = selections.first_field() else {
            return ().wrap_ok();
        };
        let is_missing = |type_: &EntityName| {
            *type_ != query_type && !is_node(db, client, config, *type_).dereference()
        };
        let missing = match possible_types {
            Some(types) => types.iter().copied().find(is_missing),
            None => entity.wrap_some().filter(is_missing),
        };
        if let Some(missing) = missing {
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
                     because `node(id: ID!): Node` cannot find a `{missing}`."
                ),
                field.and_then(|field| field_location(db, client, field)),
            )
            .wrap_err();
        }
        self.select_id(entity, &mut selections);
        let node = SelectedField {
            name: "node".intern().to(),
            arguments: ("id".intern().to(), VariableIndex::Id).wrap_vec(),
        };
        let link = LinkedSelections {
            list_depth: 0,
            object: entity,
            selections,
        };
        let request = &mut self.request;
        let can_be_without_id =
            record.options > 0 || possible_types.is_some_and(|types| types.contains(&query_type));
        let query_without_node = (can_be_without_id && !request.selections.fields.is_empty())
            .to_option()
            .map(|()| QueryWithoutNode {
                variable_count: query_variable_count,
                selections: request.selections.clone(),
            });
        request.selections.fields.insert(node, link.wrap_some());
        request.node = Node {
            record,
            query_without_node,
        }
        .wrap_some();
        ().wrap_ok()
    }

    /// A variant can lead back to a plan in the path.
    fn select(
        &mut self,
        plan: PlanIndex,
        is_selected: &dyn Fn(EntityName) -> bool,
        mutable_selections: &mut Selections,
    ) -> DiagnosticResult<()> {
        if self.path.contains(&plan) {
            return ().wrap_ok();
        }
        self.path.push(plan);
        self.plans[plan.0]
            .steps(self.db, self.client)?
            .try_for_each(|(step, nested)| match (step, nested) {
                (PlanStep::Field(step), nested) => {
                    self.select_field(step, nested, is_selected, mutable_selections)
                }
                (PlanStep::Variant(step), Some(nested)) => {
                    let fragments = mutable_selections.fragments.as_mut();
                    let fragments = fragments.filter(|_| step.entity != OPTION);
                    let type_ = step.variant.unchecked_conversion();
                    match fragments.and_then(|fragments| fragments.get_mut(&type_)) {
                        Some(fragment) => self.select(nested, is_selected, fragment),
                        None => self.select(nested, is_selected, mutable_selections),
                    }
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
        is_selected: &dyn Fn(EntityName) -> bool,
        mutable_selections: &mut Selections,
    ) -> DiagnosticResult<()> {
        let Self {
            db, client, config, ..
        } = self;
        let name = step.field.selectable;
        let field = graphql_field(db, client.dereference(), config, step.field);
        let Some((_, field)) = field.filter(|(object, _)| is_selected(*object)) else {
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
            .fields
            .entry(SelectedField { name, arguments })
            .or_insert(link);
        if let (Some(object), Some(link)) = (linked, selected) {
            self.select_id(object, &mut link.selections);
            if let Some(nested) = nested {
                if self.links.contains(&nested) {
                    let location = field_location(self.db, self.client, step.field);
                    let field = written_field_name(self.db, self.client, step.field);
                    let message = format!(
                        "A query has no end, because the selection set of `{field}` contains itself."
                    );
                    return Diagnostic::new(message, location).wrap_err();
                }
                self.links.push(nested);
                let path = std::mem::take(&mut self.path);
                self.select(nested, &|_| true, &mut link.selections)?;
                self.path = path;
                self.links.pop();
            }
        }
        ().wrap_ok()
    }

    fn select_id(&self, object: EntityName, mutable_selections: &mut Selections) {
        let name = "id".intern().to();
        let field = object_field(self.db, self.client, self.config, object, name).as_ref();
        let has_id = field.is_some_and(|field| {
            field.arguments.is_empty()
                && scalar_type(self.db, self.client, self.config, field.type_.reference()).is_ok()
        });
        if has_id {
            mutable_selections.insert(name);
        }
        if let Some(types) = possible_types(self.db, self.client, self.config, object) {
            mutable_selections.insert("__typename".intern().to());
            let fragments = mutable_selections.fragments.get_or_insert_default();
            for type_ in types {
                let fragment = fragments.entry(*type_).or_default();
                if !has_id {
                    self.select_id(*type_, fragment);
                }
            }
        }
    }

    fn variable(
        &mut self,
        value: &ArgumentValue<LocalOrGlobal>,
        type_: &GraphQLType,
    ) -> VariableIndex {
        let variables = &mut self.request.variables;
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
        type Pet implements Node { id: ID! name: String! friend: Pet! food: Food! query: Query } \
        type Food { id: ID brand: String! }";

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

    fn texts(source: &str) -> Vec<String> {
        let mut texts = files(SCHEMA, source)
            .expect("the literals have no error")
            .iter()
            .filter_map(|file| file.split_once("sendRequest({ text: \"")?.1.split_once('"'))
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

    #[test]
    fn the_fields_of_root_below_a_linked_client_field_are_in_the_query_of_the_fn() {
        let source = r#"
iso(`enum Found { Root(Root), Query(Query), Nothing }`);
export const root = iso(`field Pet.root to Root`)(() => null);
export const found = iso(`field Pet.found to Found`)(() => null);
export const Page = iso(`field Root.Page {
  pet("1") {
    root { pet("2") { name } }
    found { when Root { pet("3") { name } }, when Query { pet("4") { name } } }
  }
}`)(() => null);
iso(`fn() => Page`);
"#;
        assert_eq!(
            texts(source),
            ["query ($v0: ID!, $v1: ID!, $v2: ID!, $v3: ID!) { \
              pet____id___v_v0: pet(id: $v0) { id } \
              pet____id___v_v1: pet(id: $v1) { id name } \
              pet____id___v_v2: pet(id: $v2) { id name } \
              pet____id___v_v3: pet(id: $v3) { id name } }"]
        );
    }

    #[test]
    fn a_link_to_the_query_type_keeps_its_fields() {
        let source = r#"
export const found = iso(`field Root.found to Option<Query>`)(() => null);
iso(`fn() => {
  pet("1") { query { when Some { pet("2") { name } } } }
  found { when Some { pet("2") { name } } }
}`);
"#;
        assert_eq!(
            texts(source),
            ["query ($v0: ID!, $v1: ID!) { \
              pet____id___v_v0: pet(id: $v0) { id query { pet____id___v_v1: pet(id: $v1) { id name } } } \
              pet____id___v_v1: pet(id: $v1) { id name } }"]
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
}
