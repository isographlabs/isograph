use std::fmt::{self, Display};

use isograph_compiler::{
    ClientId, CompilationProfile, EntryPointField, EntryPointSelection, GraphSelection,
    GraphSelectionItem, IsographDb, ParentKey, ParentKeyKind, ProjectGraph, RootField,
    SelectableKey, field_type, project_graph, written_field_name,
};
use isograph_parser::DeclarationKeyword;
use pico_macros::memo;
use prelude::Postfix;

/// What a drawing of a project shows. Each ID consists of names, digits, `.`
/// and `$`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Diagram {
    /// The top-level `fn`s that select a field without a selection set after
    /// it.
    pub functions: Vec<FunctionNode>,
    pub boxes: Vec<LiteralBox>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct FunctionNode {
    pub id: String,
    pub label: Vec<LabelPart>,
    /// The ID of the box of the selected field. `None` when the field has no
    /// box.
    pub field_box: Option<String>,
}

/// A box with the selection set of one literal.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct LiteralBox {
    pub id: String,
    pub title: Vec<LabelPart>,
    pub kind: LiteralBoxKind,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum LiteralBoxKind {
    Field,
    /// A top-level `fn`.
    Loadable,
}

/// A selection. Its ID is the `node_id` of its position.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Node {
    pub label: Vec<LabelPart>,
    pub kind: NodeKind,
    /// The selections directly in this one.
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum NodeKind {
    /// A field that is declared without a selection set.
    Field,
    /// A field that is declared with a selection set, by the ID of its box.
    FieldWithBox(String),
    Variant,
    /// A `fn` in a selection set, or a selection set without a field.
    Loadable,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum LabelPart {
    Plain(String),
    Bold(String),
}

/// The arrows of a diagram. Each is the ID of its start and the ID of its end.
#[derive(Default)]
pub(crate) struct Arrows {
    /// From a node to each node directly in it.
    pub nodes: Vec<(String, String)>,
    /// From a node to the box of its field, when the node is not in that box.
    pub boxes: Vec<(String, String)>,
    /// From a node to the box that it is in. The field selects itself.
    pub own_box: Vec<(String, String)>,
}

/// The ID of the node at `index` in a box or in a node, whose ID is `parent`.
pub(crate) fn node_id(parent: &str, index: usize) -> String {
    format!("{parent}${index}")
}

impl Diagram {
    pub(crate) fn arrows(&self) -> Arrows {
        let mut arrows = Arrows::default();
        let from_functions = self
            .functions
            .iter()
            .filter_map(|function| (function.id.clone(), function.field_box.clone()?).wrap_some());
        arrows.boxes.extend(from_functions);
        self.boxes
            .iter()
            .flat_map(|literal| {
                let id = literal.id.as_str();
                let nodes = literal.nodes.iter().enumerate();
                nodes.map(move |(index, node)| (id, node_id(id, index), node))
            })
            .for_each(|(literal, id, node)| arrows.add_node(literal, id, node));
        arrows
    }
}

impl Arrows {
    pub(crate) fn len(&self) -> usize {
        self.nodes.len() + self.boxes.len() + self.own_box.len()
    }

    /// `literal` is the ID of the box that the node is in.
    fn add_node(&mut self, literal: &str, id: String, Node { kind, nodes, .. }: &Node) {
        nodes.iter().enumerate().for_each(|(index, node)| {
            let nested = node_id(id.as_str(), index);
            self.nodes.push((id.clone(), nested.clone()));
            self.add_node(literal, nested, node);
        });
        if let NodeKind::FieldWithBox(field_box) = kind {
            let arrows = if field_box == literal {
                &mut self.own_box
            } else {
                &mut self.boxes
            };
            arrows.push((id, field_box.clone()));
        }
    }
}

/// This function is a memo because Pico keeps only a limited number of the
/// results that no memo reads.
#[memo]
pub(crate) fn diagram<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Diagram {
    let graph = project_graph(db, client);
    let nodes = |selections| nodes(db, client, graph.reference(), selections);
    let mut functions = Vec::new();
    let mut boxes = Vec::new();
    graph
        .entry_points
        .iter()
        .enumerate()
        .for_each(|(index, entry_point)| {
            let id = format!("{}${index}", DeclarationKeyword::Fn.into_str());
            let header = entry_point.header.as_str();
            match entry_point.selection.reference() {
                EntryPointSelection::Field(selected) => functions.push(FunctionNode {
                    id,
                    label: function_label(header, selected),
                    field_box: match selected.field {
                        RootField::Resolved(field) => box_of_field(graph.reference(), field),
                        RootField::Unresolved(_) => None,
                    },
                }),
                EntryPointSelection::Selections(selections) => boxes.push(LiteralBox {
                    id,
                    title: LabelPart::Plain(header.to_owned()).wrap_vec(),
                    kind: LiteralBoxKind::Loadable,
                    nodes: nodes(selections),
                }),
            }
        });
    boxes.extend(graph.fields.iter().map(|(field, selections)| {
        let field = field.dereference();
        let keyword = format!("{} ", DeclarationKeyword::Field.into_str());
        LiteralBox {
            id: field_id(field),
            title: std::iter::once(LabelPart::Plain(keyword))
                .chain(field_label(db, client, field))
                .collect(),
            kind: LiteralBoxKind::Field,
            nodes: nodes(selections),
        }
    }));
    Diagram { functions, boxes }
}

fn function_label(
    header: &str,
    EntryPointField { field, arguments }: &EntryPointField,
) -> Vec<LabelPart> {
    let name = match field {
        RootField::Resolved(key) => key.selectable,
        RootField::Unresolved(name) => name.dereference(),
    };
    vec![
        LabelPart::Plain(format!("{header} => ")),
        LabelPart::Bold(name.to_string()),
        LabelPart::Plain(arguments.clone()),
    ]
}

/// The parent, the name and the type as the first definition of `field` writes
/// them.
fn field_label<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> impl Iterator<Item = LabelPart> {
    let name = written_field_name(db, client, field).to_string();
    let type_ = field_type(db, client, field)
        .iter()
        .flatten()
        .flat_map(|type_| {
            [
                LabelPart::Plain(" to ".to_owned()),
                LabelPart::Bold(type_.to_string()),
            ]
        });
    std::iter::once(LabelPart::Bold(name)).chain(type_)
}

fn nodes<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    graph: &ProjectGraph<'_>,
    selections: &[GraphSelection],
) -> Vec<Node> {
    selections
        .iter()
        .map(|GraphSelection { item, selections }| {
            let (label, kind) = match item {
                GraphSelectionItem::Field(field) => {
                    let field = field.dereference();
                    (
                        field_label(db, client, field).collect(),
                        box_of_field(graph, field).map_or(NodeKind::Field, NodeKind::FieldWithBox),
                    )
                }
                GraphSelectionItem::Variant(name) => (
                    vec![
                        LabelPart::Plain("when ".to_owned()),
                        LabelPart::Bold(name.to_string()),
                    ],
                    NodeKind::Variant,
                ),
                GraphSelectionItem::Loadable(name) => {
                    let keyword = DeclarationKeyword::Fn.into_str();
                    let text =
                        name.map_or_else(|| keyword.to_owned(), |name| format!("{keyword} {name}"));
                    (LabelPart::Plain(text).wrap_vec(), NodeKind::Loadable)
                }
                GraphSelectionItem::SelectionSet(name) => (
                    LabelPart::Plain(name.to_string()).wrap_vec(),
                    NodeKind::Loadable,
                ),
            };
            Node {
                label,
                kind,
                nodes: nodes(db, client, graph, selections),
            }
        })
        .collect()
}

fn box_of_field(graph: &ProjectGraph<'_>, field: SelectableKey) -> Option<String> {
    graph
        .fields
        .contains_key(field.reference())
        .to_option()
        .map(|()| field_id(field))
}

/// Two definitions with the same parent and other names for its type parameters
/// have the same ID. The ID of `field<T> Result<T, String>.x` is
/// `Result$0$String.x`.
fn field_id(field: SelectableKey) -> String {
    let name = field.selectable;
    match field.parent().kind() {
        ParentKeyKind::EveryType => format!("$every_type.{name}"),
        ParentKeyKind::General(parent) => format!("{parent}.{name}"),
        ParentKeyKind::Specific(parent) => format!(
            "{}{}.{name}",
            parent.name(),
            type_arguments_id(parent.arguments())
        ),
    }
}

fn type_arguments_id(arguments: &[ParentKey]) -> impl Display {
    fmt::from_fn(move |out| {
        arguments.iter().try_for_each(|argument| match argument {
            ParentKey::Position(index) => write!(out, "${index}"),
            ParentKey::Entity(entity) => {
                let arguments = type_arguments_id(entity.arguments()).to_string();
                write!(out, "${}{arguments}", entity.name())
            }
        })
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use isograph_compiler::{ClientId, IsographDb};
    use prelude::Postfix;

    use super::{Diagram, diagram};
    use crate::test_profile::{TestProfile, source_path};

    /// Has every kind of node, of box and of arrow, a box without a node, and a
    /// field that selects itself.
    pub(crate) const EACH_KIND: &str = "\
        iso(`struct User { id: String }`);
        iso(`field<T> Option<T>.isSome to Boolean {}`);
        iso(`field Root.user to Option<User>`);
        iso(`field Root.Page { user { isSome, when Some { id } }, load: fn() => Page,
            details: { user } }`);
        iso(`fn(id: String) => Page(id)`); iso(`fn() => { user }`);";

    pub(crate) fn diagram_of(contents: &str) -> Diagram {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(source_path("src/a.ts"), contents.to_owned());
        diagram(db.reference(), ClientId(1)).clone()
    }

    fn box_ids(contents: &str) -> Vec<String> {
        diagram_of(contents)
            .boxes
            .into_iter()
            .map(|literal| literal.id)
            .collect()
    }

    #[test]
    fn a_project_without_a_fn_has_no_nodes() {
        assert_eq!(
            diagram_of("iso(`field Root.a {}`);"),
            Diagram {
                functions: Vec::new(),
                boxes: Vec::new(),
            }
        );
    }

    #[test]
    fn two_fns_with_the_same_text_are_one_node() {
        let diagram = diagram_of("iso(`field Root.a {}`); iso(`fn() => a`); iso(`fn() => a`);");
        assert_eq!(diagram.functions.len(), 1);
    }

    #[test]
    fn a_fn_whose_field_does_not_resolve_is_a_node_without_an_arrow() {
        let diagram = diagram_of("iso(`fn() => missing`);");
        assert_eq!((diagram.functions.len(), diagram.arrows().len()), (1, 0));
    }

    #[test]
    fn a_field_on_a_specific_type_has_a_box_of_its_own() {
        assert_eq!(
            box_ids(
                "iso(`field Option<String>.x {}`); iso(`field Root.a to Option<String> {}`);
                 iso(`fn() => a { x }`);",
            ),
            ["fn$0", "Option$String.x", "Root.a"]
        );
    }

    #[test]
    fn a_field_on_every_type_has_a_box() {
        assert_eq!(
            box_ids("iso(`field<T> T.x {}`); iso(`fn() => x`);"),
            ["$every_type.x"]
        );
    }
}
