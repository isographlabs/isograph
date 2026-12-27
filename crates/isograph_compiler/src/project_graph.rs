use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::Peekable;

use common_lang_types::{SelectableName, SelectionName, VariantName};
use iso_types::{IsoType, root_type};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    ArmPattern, IsographResolutionNode as Node, LoadableDeclaration, LoadableDeclarationParent,
    Selection, SelectionItem, SelectionItemParent, SelectionSetParent, format_on_one_line,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::declaration_index::declaration_index;
use crate::field_declaration::{field_literal, split_arms};
use crate::iso_literals::iso_literal;
use crate::resolve_selection::{enum_variants, selected_field};
use crate::validation::{EnumSelection, ParentType};
use crate::{
    ClientId, CompilationProfile, EntityDefinition, IsographDb, SelectableFunction, SelectableKey,
    declared_field_keys, entity_definition, field_function, for_each_path_with_records,
    parsed_iso_literal,
};

/// The top-level `fn`s of a project and the fields that they reach.
#[derive(Debug, PartialEq, Eq)]
pub struct ProjectGraph<'db> {
    pub entry_points: BTreeSet<&'db EntryPoint>,
    /// The selection set of each field that a selection of the graph names. A
    /// field that is declared without a selection set is left out.
    pub fields: BTreeMap<SelectableKey, &'db Vec<GraphSelection>>,
}

/// A top-level `fn`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntryPoint {
    /// The text in front of the arrow, like `fn(id: UserId)`.
    pub header: String,
    pub selection: EntryPointSelection,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryPointSelection {
    /// A field without a selection set after it.
    Field(EntryPointField),
    Selections(Vec<GraphSelection>),
}

/// The field in `fn(id: UserId) => UserPage(id)`.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct EntryPointField {
    pub field: RootField,
    /// The text after the name, like `(id)`.
    pub arguments: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum RootField {
    Resolved(SelectableKey),
    /// `Root` has no field with this name.
    Unresolved(SelectableName),
}

/// A selection that resolves, and the selections directly in it.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct GraphSelection {
    pub item: GraphSelectionItem,
    /// In the order of `Ord`, not in the order of the literal.
    pub selections: Vec<GraphSelection>,
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum GraphSelectionItem {
    Field(SelectableKey),
    /// A `when` or an arm of a `match`.
    Variant(VariantName),
    /// A `fn`, by the name of its value in the selection set. `None` when it
    /// has no name, which is an error, and for a `fn` directly after another
    /// `fn`.
    Loadable(Option<SelectionName>),
    /// A selection set without a field, by the name of its value in the
    /// selection set around it.
    SelectionSet(SelectionName),
}

pub fn project_graph<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> ProjectGraph<'_> {
    let entry_points = entry_points(db, client).collect::<BTreeSet<_>>();
    let mut waiting = Vec::new();
    for entry_point in entry_points.reference() {
        add_fields_of_entry_point(entry_point, &mut waiting);
    }
    let mut fields = BTreeMap::new();
    while let Some(key) = waiting.pop() {
        if let Entry::Vacant(vacant) = fields.entry(key)
            && let Some(selections) = field_selections(db, client, key)
        {
            add_selected_fields(selections, &mut waiting);
            vacant.insert(selections);
        }
    }
    ProjectGraph {
        entry_points,
        fields,
    }
}

/// The fields that the selections of a literal name at any depth.
#[memo]
pub(crate) fn selected_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> BTreeSet<SelectableKey> {
    let mut fields = Vec::new();
    let selections = graph_selections(db, client, iso_literal_text.as_str());
    add_selected_fields(selections.as_slice(), &mut fields);
    fields.into_iter().collect()
}

/// The fields with a function of a plugin that a top-level `fn` or a `field` of
/// the project selects. It does not matter whether a `fn` reaches the `field`.
#[memo]
pub fn used_provided_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableKey> {
    let mut selected = Vec::new();
    entry_points(db, client)
        .for_each(|entry_point| add_fields_of_entry_point(entry_point, &mut selected));
    declared_field_keys(db, client)
        .iter()
        .filter_map(|field| field_selections(db, client, field.dereference()).as_ref())
        .for_each(|selections| add_selected_fields(selections, &mut selected));
    selected.retain(|field| {
        field_function(db, client, field.dereference())
            .as_ref()
            .is_ok_and(|function| *function == SelectableFunction::Provided)
    });
    selected.into_iter().collect()
}

fn entry_points<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = &EntryPoint> {
    declaration_index(db, client)
        .loadables
        .iter()
        .filter_map(move |literal| {
            let literal = iso_literal(db, literal.dereference()).as_ref()?;
            entry_point(db, client, literal.iso_literal_text.clone()).as_ref()
        })
}

/// Adds the fields that the `fn` names at any depth.
fn add_fields_of_entry_point(entry_point: &EntryPoint, fields: &mut Vec<SelectableKey>) {
    match entry_point.selection.reference() {
        EntryPointSelection::Field(selected) => match selected.field {
            RootField::Resolved(key) => fields.push(key),
            RootField::Unresolved(_) => {}
        },
        EntryPointSelection::Selections(selections) => add_selected_fields(selections, fields),
    }
}

/// Adds the fields that `selections` name at any depth.
fn add_selected_fields(selections: &[GraphSelection], fields: &mut Vec<SelectableKey>) {
    fields.extend(
        selections
            .iter()
            .filter_map(|selection| match selection.item {
                GraphSelectionItem::Field(key) => key.wrap_some(),
                GraphSelectionItem::Variant(_)
                | GraphSelectionItem::Loadable(_)
                | GraphSelectionItem::SelectionSet(_) => None,
            }),
    );
    selections
        .iter()
        .map(|selection| selection.selections.as_slice())
        .for_each(|nested| add_selected_fields(nested, fields));
}

/// `None` when the literal is not a `fn`, and when the selection of the `fn`
/// did not parse.
#[memo]
fn entry_point<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> Option<EntryPoint> {
    let parsed = parsed_iso_literal(db, iso_literal_text.clone());
    let loadable = parsed.loadable()?;
    let formatted =
        |span| format_on_one_line(iso_literal_text.as_str(), parsed.tokens.as_slice(), span);
    let selection = match loadable.selection.as_ref().ok()?.item.as_ref() {
        SelectionItem::Field(
            selection @ Selection {
                selection_set: None,
                ..
            },
        ) => {
            let name = selection.name.item.0.unchecked_conversion();
            EntryPointSelection::Field(EntryPointField {
                field: selected_field(db, client, root_type().reference(), name)
                    .map_or(RootField::Unresolved(name), |selected| {
                        RootField::Resolved(selected.field)
                    }),
                arguments: formatted(arguments_span(selection)),
            })
        }
        SelectionItem::Field(_)
        | SelectionItem::Variant(_)
        | SelectionItem::SelectionSet(_)
        | SelectionItem::Loadable(_) => EntryPointSelection::Selections(graph_selections(
            db,
            client,
            iso_literal_text.reference(),
        )),
    };
    EntryPoint {
        header: formatted(header_span(loadable)),
        selection,
    }
    .wrap_some()
}

/// The keyword and the parameters.
fn header_span(loadable: &LoadableDeclaration) -> Span {
    let keyword = loadable.keyword.location;
    loadable
        .variable_definitions
        .as_ref()
        .map_or(keyword, |parameters| {
            Span::join(keyword, parameters.location)
        })
}

/// The type arguments and the arguments.
fn arguments_span(selection: &Selection) -> Span {
    let type_arguments = selection
        .type_arguments
        .iter()
        .flatten()
        .map(|list| list.location);
    let arguments = selection.arguments.iter().map(|list| list.location);
    let name = selection.name.location;
    let last = type_arguments.chain(arguments).last().unwrap_or(name);
    Span::new(name.end, last.end)
}

/// `None` when `field` is declared without a selection set.
#[memo]
fn field_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<Vec<GraphSelection>> {
    let source = field_literal(db, client, field)?;
    source.item.selection_set()?;
    graph_selections(db, client, source.text).wrap_some()
}

/// The selections of a literal. The ones in a selection that does not resolve
/// do not resolve either. A `_` arm is not a selection of the graph, so what it
/// contains is in the selection around it. The same holds for a selection set
/// without a field and without a name. A set directly after `fn() =>` belongs
/// to the `fn`, and any other set without a name is an error. The execution plan
/// has no `_` arm that no variant uses, so what such an arm contains is left out.
fn graph_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: &str,
) -> Vec<GraphSelection> {
    let has_variant = |record: &IsoType, variant| {
        record
            .entity_name()
            .and_then(|entity| entity_definition(db, client, entity).as_ref())
            .is_some_and(|definition| variants(definition).any(|declared| declared == variant))
    };
    let parsed = parsed_iso_literal(db, iso_literal_text.to_owned());
    let mut items = Vec::new();
    let mut unused_arm = None::<Span>;
    for_each_path_with_records(parsed, |path, records| {
        if unused_arm.is_some_and(|arm| arm.contains(path.location)) {
            return;
        }
        let item = match path.item {
            Node::LoadableDeclaration(loadable) => match loadable.parent.reference() {
                LoadableDeclarationParent::Literal(_) => None,
                LoadableDeclarationParent::Selection(parent) => records
                    .item_context(db, client, parent)
                    .ok()
                    .map(|_| GraphSelectionItem::Loadable(value_name(parent))),
            },
            Node::SelectionSet(set) => match set.parent.reference() {
                SelectionSetParent::Item(parent) => records
                    .item_context(db, client, parent)
                    .ok()
                    .and_then(|_| value_name(parent))
                    .map(GraphSelectionItem::SelectionSet),
                SelectionSetParent::SelectableDeclaration(_)
                | SelectionSetParent::Selection(_)
                | SelectionSetParent::VariantSelection(_) => None,
            },
            Node::Selection(selection) => records
                .selected_field(db, client, selection.reference())
                .map(|selected| GraphSelectionItem::Field(selected.field)),
            Node::VariantSelection(selection) => {
                let variant = selection.inner.name.item.0;
                records
                    .item_context(db, client, selection.parent.reference())
                    .ok()
                    .filter(|record| has_variant(record, variant))
                    .map(|_| GraphSelectionItem::Variant(variant))
            }
            Node::MatchArm(arm) => match arm.inner.pattern.item.reference() {
                ArmPattern::Variant(variant) => records
                    .body_context(db, client, arm.parent.parent.parent.reference())
                    .ok()
                    .filter(|record| has_variant(record, variant.0))
                    .map(|_| GraphSelectionItem::Variant(variant.0)),
                ArmPattern::Wildcard(_) => {
                    let arms = arm.parent.parent.reference();
                    let record = records.body_context(db, client, arms.parent.reference());
                    let variants = record.as_ref().ok().and_then(|record| {
                        let target = ParentType {
                            type_: record,
                            type_source: None,
                        };
                        enum_variants(db, client, target, EnumSelection::Match, &mut |_| {})
                    });
                    if let Some(MemberNames::Complete(variants)) = variants
                        && let named = split_arms(arms.inner).named
                        && variants.keys().all(|variant| named.contains_key(variant))
                    {
                        unused_arm = path.location.wrap_some();
                    }
                    None
                }
            },
            _ => None,
        };
        items.extend(item.map(|item| item.with_span(path.location)));
    });
    let literal = Span::from_usize(0, iso_literal_text.len());
    selections_in(literal, &mut items.into_iter().peekable())
}

fn variants(definition: &EntityDefinition) -> impl Iterator<Item = VariantName> {
    let names = match definition.body.reference() {
        Ok(ConstructorShape::Enum(
            MemberNames::Complete(names) | MemberNames::Incomplete(names),
        )) => names.wrap_some(),
        Ok(
            ConstructorShape::Opaque | ConstructorShape::Wrapper(()) | ConstructorShape::Record(_),
        )
        | Err(_) => None,
    };
    names.into_iter().flat_map(BTreeMap::keys).copied()
}

/// The name of the value of an item in the selection set that the item is in.
fn value_name(parent: &SelectionItemParent<'_>) -> Option<SelectionName> {
    match parent {
        SelectionItemParent::AliasedSelection(selection) => {
            selection.inner.response_name().map(|name| name.item.0)
        }
        SelectionItemParent::Loadable(_) => None,
    }
}

/// Takes the selections in `span` from the front of `items`, which has each
/// selection in front of the ones in it.
fn selections_in(
    span: Span,
    items: &mut Peekable<impl Iterator<Item = WithSpan<GraphSelectionItem>>>,
) -> Vec<GraphSelection> {
    let mut selections = Vec::new();
    while let Some(item) = items.next_if(|item| span.contains(item.location)) {
        selections.push(GraphSelection {
            item: item.item,
            selections: selections_in(item.location, items),
        });
    }
    selections.sort();
    selections
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use prelude::Postfix;

    use super::{
        EntryPointSelection, GraphSelection, GraphSelectionItem, ProjectGraph, RootField,
        project_graph, used_provided_fields,
    };
    use crate::IsographDb;
    use crate::test_profile::{CLIENT, TestProfile, db_with, file, key};

    fn project(literals: &[&str]) -> IsographDb<TestProfile> {
        db_with(&[("src/a.ts", file(literals).as_str())])
    }

    #[test]
    fn a_provided_field_is_used_if_a_literal_of_the_project_selects_it() {
        let provided = "
            struct User { id: String }
            field Root.start @provided
            field Root.user to User @provided
            field User.name @provided
            field User.email @provided
            field User.unused @provided
        ";
        let literals = file(&[
            "fn() => start",
            "field Root.NothingSelectsThis { user { id, load: fn() => { name } } }",
            "field User.Card { email }",
        ]);
        let db = db_with(&[
            ("src/provided.iso", provided),
            ("src/a.ts", literals.as_str()),
        ]);
        assert_eq!(
            used_provided_fields(db.reference(), CLIENT),
            &BTreeSet::from([
                key("Root", "start"),
                key("Root", "user"),
                key("User", "email"),
                key("User", "name"),
            ])
        );
    }

    /// Each selection with the ones in it in braces.
    fn outline(selections: &[GraphSelection]) -> String {
        selections
            .iter()
            .map(|GraphSelection { item, selections }| {
                let item = match item {
                    GraphSelectionItem::Field(key) => {
                        format!("{}.{}", key.entity(), key.selectable)
                    }
                    GraphSelectionItem::Variant(name) => format!("when {name}"),
                    GraphSelectionItem::Loadable(None) => "fn".to_owned(),
                    GraphSelectionItem::Loadable(Some(name)) => format!("fn {name}"),
                    GraphSelectionItem::SelectionSet(name) => name.to_string(),
                };
                match selections.as_slice() {
                    [] => item,
                    selections => format!("{item} {{ {} }}", outline(selections)),
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    /// The text of each top-level `fn`, with an outline of its selection set.
    fn entry_points(graph: &ProjectGraph<'_>) -> Vec<String> {
        graph
            .entry_points
            .iter()
            .map(|entry_point| {
                let selection = match entry_point.selection.reference() {
                    EntryPointSelection::Field(selected) => {
                        let name = match selected.field {
                            RootField::Resolved(key) => key.selectable,
                            RootField::Unresolved(name) => name,
                        };
                        format!("{name}{}", selected.arguments)
                    }
                    EntryPointSelection::Selections(selections) => {
                        format!("{{ {} }}", outline(selections))
                    }
                };
                format!("{} => {selection}", entry_point.header)
            })
            .collect()
    }

    /// Each field with a selection set, with an outline of the set.
    fn fields(graph: &ProjectGraph<'_>) -> Vec<String> {
        graph
            .fields
            .iter()
            .map(|(key, selections)| {
                let selections = outline(selections);
                format!("{}.{} {{ {selections} }}", key.entity(), key.selectable)
            })
            .collect()
    }

    #[test]
    fn the_graph_has_the_selection_sets_that_a_fn_reaches() {
        let db = project(&[
            "struct User { id: String }",
            "field User.name to String { id }",
            "field User.unused { id }",
            "field Root.user to User",
            "field Root.Page { user { name, missing { id } } }",
            "fn() => Page",
        ]);
        assert_eq!(
            fields(project_graph(db.reference(), CLIENT).reference()),
            [
                "Root.Page { Root.user { User.name } }",
                "User.name { User.id }"
            ]
        );
    }

    #[test]
    fn a_selection_contains_the_selections_in_its_braces() {
        let db = project(&[
            "enum End { Now, Later(String) }",
            "field<T> T.x",
            "field Root.end to End",
            "fn() => {
                load: fn() => fn() => end { when Now {}, x },
                a: end { x, x },
                match end { Later => { x }, _ => { x } },
                details: { x },
                missing { load: fn() => x }
            }",
        ]);
        assert_eq!(
            entry_points(project_graph(db.reference(), CLIENT).reference()),
            ["fn() => { \
                Root.end { every_type.x, every_type.x }, \
                Root.end { every_type.x, when Later { every_type.x } }, \
                fn load { fn { Root.end { every_type.x, when Now } } }, \
                details { every_type.x } \
            }"]
        );
    }

    #[test]
    fn a_field_that_selects_itself_is_in_the_graph_once() {
        let db = project(&[
            "field Root.next to Option<Root>",
            "field Root.Lineage { next { when Some { Lineage } } }",
            "fn() => Lineage",
        ]);
        assert_eq!(
            fields(project_graph(db.reference(), CLIENT).reference()),
            ["Root.Lineage { Root.next { when Some { Root.Lineage } } }"]
        );
    }

    #[test]
    fn an_entry_point_has_the_text_of_its_parameters_and_arguments() {
        let db = project(&[
            "field Root.Page(size: Number, name: String)",
            "fn(size: Number) => Page(\n  size\n  \"a\"\n)",
            "fn() => missing<Number>",
        ]);
        assert_eq!(
            entry_points(project_graph(db.reference(), CLIENT).reference()),
            [
                "fn() => missing<Number>",
                "fn(size: Number) => Page(size, \"a\")"
            ]
        );
    }

    #[test]
    fn a_fn_whose_selection_did_not_parse_is_left_out() {
        let db = project(&["fn() =>"]);
        assert!(
            project_graph(db.reference(), CLIENT)
                .entry_points
                .is_empty()
        );
    }

    #[test]
    fn the_graph_has_the_variants_and_the_fields_of_the_arms_of_a_match() {
        let db = project(&[
            "entity User",
            "field User.name",
            "field Root.maybe to Option<User>",
            "fn() => { m: match maybe { Some => { name }, _ => {} } }",
        ]);
        assert_eq!(
            entry_points(project_graph(db.reference(), CLIENT).reference()),
            ["fn() => { Root.maybe { when Some { User.name } } }"]
        );
    }

    #[test]
    fn a_wildcard_arm_that_no_variant_uses_is_not_in_the_graph() {
        let db = project(&[
            "field<T> T.x",
            "field Root.maybe to Option<String>",
            "fn() => match maybe { None => {}, Some => {}, _ => { x } }",
        ]);
        assert_eq!(
            entry_points(project_graph(db.reference(), CLIENT).reference()),
            ["fn() => { Root.maybe { when None, when Some } }"]
        );
    }

    #[test]
    fn a_project_without_a_fn_has_an_empty_graph() {
        let db = project(&["field Root.a"]);
        assert_eq!(
            project_graph(db.reference(), CLIENT),
            ProjectGraph {
                entry_points: [].into(),
                fields: [].into(),
            }
        );
    }

    #[test]
    fn only_a_variant_that_the_enum_has_is_selected() {
        let db = project(&[
            "enum End { Now, Later }",
            "field Root.end to End",
            "fn() => { when Nope {}, end { when Later {}, when Never {} } }",
        ]);
        assert_eq!(
            entry_points(project_graph(db.reference(), CLIENT).reference()),
            ["fn() => { Root.end { when Later } }"]
        );
    }
}
