use std::collections::BTreeMap;
use std::fmt::{self, Display};

use isograph_compiler::{
    ClientId, CompilationProfile, EntryPoint, FieldOwner, GraphEntity, GraphField, IsographDb,
    LiteralSelections, ParentKey, ParentKeyKind, ProjectGraph, SelectableKey, Selector,
    field_parent, project_graph,
};
use isograph_lsp::iso_literal_line_index;
use isograph_parser::DeclarationKeyword;
use pico_macros::memo;
use prelude::Postfix;

/// What a drawing of a project shows. Each ID consists of names, digits, `.`
/// and `$`.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Diagram {
    /// The top-level `fn`s, each before the `fn`s in its selection sets.
    pub functions: Vec<Node>,
    pub boxes: Vec<TypeBox>,
    pub arrows: Vec<Arrow>,
}

/// A box with the variants and the fields of one parent.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct TypeBox {
    pub id: String,
    pub title: String,
    pub kind: TypeBoxKind,
    pub nodes: Vec<Node>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum TypeBoxKind {
    Entity,
    Struct,
    Enum,
    EveryType,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Node {
    pub id: String,
    /// The lines of the label.
    pub lines: Vec<String>,
    pub kind: NodeKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum NodeKind {
    /// A `fn`.
    Loadable,
    Field,
    Variant,
}

/// An arrow from a function to something that it selects.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Arrow {
    pub from: String,
    pub to: String,
    pub selected_by: SelectedBy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum SelectedBy {
    Field,
    /// Calling the `fn` constructs the selection.
    Loadable,
}

/// This function is a memo because Pico keeps only a limited number of the
/// results that no memo reads.
#[memo]
pub(crate) fn diagram<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Diagram {
    let graph = project_graph(db, client);
    let entry_points = || {
        graph
            .entry_points
            .iter()
            .enumerate()
            .map(|(index, entry_point)| (format!("fn${index}"), entry_point))
    };
    let arrows_of_entry_points = entry_points()
        .flat_map(|(id, entry_point)| arrows(id, SelectedBy::Loadable, entry_point.selections));
    let arrows_of_fields = graph.fields.iter().flat_map(|(key, field)| {
        arrows(
            field_id(key.dereference()),
            SelectedBy::Field,
            field.selections,
        )
    });
    Diagram {
        functions: entry_points()
            .flat_map(|(id, entry_point)| {
                let lines = entry_point_lines(db, client, entry_point);
                nodes_of_literal(id, lines, NodeKind::Loadable, entry_point.selections)
            })
            .collect(),
        boxes: type_boxes(db, client, graph.reference()),
        arrows: arrows_of_entry_points.chain(arrows_of_fields).collect(),
    }
}

/// The file and the line of the `fn`, and the field that it selects.
fn entry_point_lines<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    EntryPoint {
        location, selected, ..
    }: &EntryPoint<'_>,
) -> Vec<String> {
    let path = location.path;
    let line = iso_literal_line_index(db, client, path)
        .as_ref()
        .expect("the file of a `fn` in the graph has a text")
        .range(location.span)
        .start
        .line
        + 1;
    std::iter::once(format!("{path}:{line}"))
        .chain(selected.map(|selected| selected.to_string()))
        .collect()
}

/// Fields on `Option<String>` and on every `Option` are in different boxes.
fn type_boxes<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    graph: &ProjectGraph<'_>,
) -> Vec<TypeBox> {
    let mut boxes = graph
        .entities
        .iter()
        .filter_map(|(name, entity)| match entity {
            GraphEntity::Enum(variants) if !variants.is_empty() => {
                let type_box = TypeBox {
                    id: name.to_string(),
                    title: format!("{entity} {name}"),
                    kind: TypeBoxKind::Enum,
                    nodes: variants
                        .iter()
                        .map(|variant| Node {
                            id: variant_id(name, variant),
                            lines: variant.to_string().wrap_vec(),
                            kind: NodeKind::Variant,
                        })
                        .collect(),
                };
                (type_box.id.clone(), type_box).wrap_some()
            }
            _ => None,
        })
        .collect::<BTreeMap<_, _>>();
    graph.fields.iter().for_each(|(key, field)| {
        let key = key.dereference();
        boxes
            .entry(parent_id(key))
            .or_insert_with_key(|id| {
                let title = parent_title(db, client, key);
                let (title, kind) = match key.entity() {
                    FieldOwner::Entity(name) => {
                        let entity = graph
                            .entities
                            .get(name.reference())
                            .expect("the graph has the entity of each of its fields");
                        let kind = match entity {
                            GraphEntity::Entity => TypeBoxKind::Entity,
                            GraphEntity::Struct => TypeBoxKind::Struct,
                            GraphEntity::Enum(_) => TypeBoxKind::Enum,
                        };
                        (format!("{entity} {title}"), kind)
                    }
                    FieldOwner::EveryType => (title, TypeBoxKind::EveryType),
                };
                TypeBox {
                    id: id.clone(),
                    title,
                    kind,
                    nodes: Vec::new(),
                }
            })
            .nodes
            .extend(nodes_of_literal(
                field_id(key),
                field_label(key, field).wrap_vec(),
                NodeKind::Field,
                field.selections,
            ));
    });
    boxes.into_values().collect()
}

/// The name of the type. Type arguments are as the first definition of `field`
/// writes them.
fn parent_title<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> String {
    match field.parent().kind() {
        ParentKeyKind::EveryType => "every type".to_owned(),
        ParentKeyKind::General(name) => name.to_string(),
        ParentKeyKind::Specific(_) => field_parent(db, client, field)
            .as_ref()
            .expect("the graph has only fields whose parent type resolved")
            .to_string(),
    }
}

fn field_label(key: SelectableKey, field: &GraphField<'_>) -> String {
    let name = key.selectable;
    field
        .type_
        .map_or_else(|| name.to_string(), |type_| format!("{name}: {type_}"))
}

/// The node of a literal, and a node for each `fn` in its selection sets.
fn nodes_of_literal(
    id: String,
    lines: Vec<String>,
    kind: NodeKind,
    selections: &LiteralSelections,
) -> impl Iterator<Item = Node> {
    let literal = id.clone();
    let keyword = DeclarationKeyword::Fn.into_str();
    let nested = selections.loadables.iter().map(move |(span, nested)| Node {
        id: selector_id(literal.as_str(), Selector::Loadable(span.dereference())),
        lines: nested
            .name
            .map_or_else(|| keyword.to_owned(), |name| format!("{keyword} {name}"))
            .wrap_vec(),
        kind: NodeKind::Loadable,
    });
    std::iter::once(Node { id, lines, kind }).chain(nested)
}

/// `selected_by` is the function of the literal itself.
fn arrows(
    literal: String,
    selected_by: SelectedBy,
    selections: &LiteralSelections,
) -> impl Iterator<Item = Arrow> {
    let owner = literal.clone();
    let loadables = selections.loadables.iter().map(move |(span, nested)| {
        let target = selector_id(owner.as_str(), Selector::Loadable(span.dereference()));
        (nested.selector, target)
    });
    let fields = selections
        .fields
        .iter()
        .map(|(selector, key)| (selector.dereference(), field_id(key.dereference())));
    let variants = selections
        .variants
        .iter()
        .map(|(selector, (entity, variant))| (selector.dereference(), variant_id(entity, variant)));
    loadables
        .chain(fields)
        .chain(variants)
        .map(move |(selector, to)| Arrow {
            from: selector_id(literal.as_str(), selector),
            to,
            selected_by: match selector {
                Selector::Literal => selected_by,
                Selector::Loadable(_) => SelectedBy::Loadable,
            },
        })
}

fn selector_id(literal: &str, selector: Selector) -> String {
    match selector {
        Selector::Literal => literal.to_owned(),
        Selector::Loadable(keyword) => format!("{literal}.fn${}", keyword.0.start),
    }
}

fn field_id(key: SelectableKey) -> String {
    format!("{}.{}", parent_id(key), key.selectable)
}

fn variant_id(entity: impl Display, variant: impl Display) -> String {
    format!("{entity}.when.{variant}")
}

/// Two definitions with the same parent and other names for its type parameters
/// have the same ID, like `Result$0$String` for `Result<T, String>`.
fn parent_id(field: SelectableKey) -> String {
    match field.parent().kind() {
        ParentKeyKind::EveryType => "$every_type".to_owned(),
        ParentKeyKind::General(name) => name.to_string(),
        ParentKeyKind::Specific(entity) => {
            format!("{}{}", entity.name(), type_arguments_id(entity.arguments()))
        }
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

    use super::{Diagram, Node, NodeKind, TypeBox, TypeBoxKind, diagram};
    use crate::test_profile::{TestProfile, source_path};

    /// Has every kind of node, of box and of arrow, except for the box of the
    /// fields on every type.
    pub(crate) const EACH_KIND: &str = "\
        iso(`struct User { id: String }`); iso(`field User.end to End`); iso(`enum End { Now }`);
        iso(`field Root.user to Option<User>`); iso(`field Root.page { user }`);
        iso(`fn() => page`);
        iso(`fn() => user { when Some { load: fn() => end { when Now {} } } }`);";

    pub(crate) fn diagram_of(contents: &str) -> Diagram {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(source_path("src/a.ts"), contents.to_owned());
        diagram(db.reference(), ClientId(1)).clone()
    }

    fn box_with_x(id: &str, title: &str, kind: TypeBoxKind) -> TypeBox {
        TypeBox {
            id: id.to_owned(),
            title: title.to_owned(),
            kind,
            nodes: Node {
                id: format!("{id}.x"),
                lines: "x".to_owned().wrap_vec(),
                kind: NodeKind::Field,
            }
            .wrap_vec(),
        }
    }

    #[test]
    fn a_project_without_a_fn_has_no_nodes() {
        assert_eq!(
            diagram_of("iso(`field Root.a`);"),
            Diagram {
                functions: Vec::new(),
                boxes: Vec::new(),
                arrows: Vec::new(),
            }
        );
    }

    #[test]
    fn a_field_on_a_specific_type_has_a_box_of_its_own() {
        let diagram = diagram_of(
            "iso(`field Option<String>.x`); iso(`field Root.a to Option<String>`);
             iso(`fn() => a { x }`);",
        );
        let expected = box_with_x("Option$String", "enum Option<String>", TypeBoxKind::Enum);
        assert!(diagram.boxes.contains(expected.reference()), "{diagram:?}");
    }

    #[test]
    fn the_fields_on_every_type_have_a_box() {
        assert_eq!(
            diagram_of("iso(`field<T> T.x`); iso(`fn() => x`);").boxes,
            box_with_x("$every_type", "every type", TypeBoxKind::EveryType).wrap_vec()
        );
    }
}
