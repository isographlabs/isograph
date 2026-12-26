use std::fmt::{self, Display, Formatter};

use prelude::Postfix;

use crate::diagram::{Diagram, LiteralBox, LiteralBoxKind, Node, NodeKind, node_id};

/// `compound` lets an arrow end at a box.
const STYLES: &str = "  \
  graph [compound=true rankdir=TB fontname=\"Helvetica\"]
  node [fontname=\"Helvetica\"]
";

/// The look of an arrow to a box.
const TO_BOX: &str = "penwidth=1.8";

const LOADABLE_LOOK: &str = "shape=hexagon style=filled color=\"#b37400\" fillcolor=\"#ffe8b3\"";

/// A directed graph in the DOT language. Graphviz draws a box around a subgraph
/// whose ID starts with `cluster`.
pub(crate) fn graphviz(diagram: &Diagram) -> impl Display {
    fmt::from_fn(move |out| {
        let arrows = diagram.arrows();
        writeln!(out, "digraph {{")?;
        out.write_str(STYLES)?;
        diagram.functions.iter().try_for_each(|function| {
            write_node(
                out,
                function.id.as_str(),
                function.label.reference(),
                LOADABLE_LOOK,
            )
        })?;
        diagram
            .boxes
            .iter()
            .try_for_each(|literal| write_box(out, literal))?;
        arrows
            .nodes
            .iter()
            .try_for_each(|(from, to)| writeln!(out, "  \"{from}\" -> \"{to}\""))?;
        arrows.boxes.iter().try_for_each(|(from, to)| {
            writeln!(
                out,
                "  \"{from}\" -> \"{}\" [lhead=\"cluster {to}\" {TO_BOX} minlen=3]",
                node_id(to, 0)
            )
        })?;
        arrows
            .own_box
            .iter()
            .try_for_each(|(from, to)| write_arrow_to_own_box(out, from, to))?;
        writeln!(out, "}}")
    })
}

/// An arrow to a box needs a node in the box, so a box without a node has an
/// invisible one.
fn write_box(
    out: &mut Formatter<'_>,
    LiteralBox {
        id,
        title,
        kind,
        nodes,
    }: &LiteralBox,
) -> fmt::Result {
    let color = match kind {
        LiteralBoxKind::Field => "#1f6feb",
        LiteralBoxKind::Loadable => "#b37400",
    };
    writeln!(out, "  subgraph \"cluster {id}\" {{")?;
    writeln!(
        out,
        "    graph [label=\"{}\" labeljust=l style=filled color=\"{color}\" fillcolor=\"{color}1a\"]",
        escaped(title)
    )?;
    if nodes.is_empty() {
        writeln!(out, "    \"{}\" [style=invis]", node_id(id, 0))?;
    }
    write_nodes(out, id, nodes)?;
    out.write_str("    {rank=same")?;
    (0..nodes.len()).try_for_each(|index| write!(out, "; \"{}\"", node_id(id, index)))?;
    writeln!(out, "}}\n  }}")
}

/// Graphviz does not end an arrow at the box that the arrow starts in. This
/// arrow ends at an invisible node under the title of the box.
fn write_arrow_to_own_box(out: &mut Formatter<'_>, from: &str, to: &str) -> fmt::Result {
    writeln!(out, "  subgraph \"cluster {to}\" {{")?;
    writeln!(
        out,
        "    \"{to}$title\" [shape=point style=invis width=0 height=0]"
    )?;
    writeln!(
        out,
        "    \"{to}$title\" -> \"{}\" [style=invis]",
        node_id(to, 0)
    )?;
    writeln!(out, "  }}")?;
    writeln!(
        out,
        "  \"{from}\" -> \"{to}$title\" [{TO_BOX} constraint=false]"
    )
}

/// `parent` is the ID of the box or of the node that `nodes` are in.
fn write_nodes(out: &mut Formatter<'_>, parent: &str, nodes: &[Node]) -> fmt::Result {
    nodes
        .iter()
        .enumerate()
        .try_for_each(|(index, Node { label, kind, nodes })| {
            let id = node_id(parent, index);
            let look = match kind {
                NodeKind::Field | NodeKind::FieldWithBox(_) => {
                    "shape=box style=\"filled,rounded\" color=\"#1f6feb\" fillcolor=\"#cfe5ff\""
                }
                NodeKind::Variant => {
                    "shape=ellipse style=filled color=\"#8250df\" fillcolor=\"#e6d6ff\""
                }
                NodeKind::Loadable => LOADABLE_LOOK,
            };
            out.write_str("  ")?;
            write_node(out, id.as_str(), label, look)?;
            write_nodes(out, id.as_str(), nodes)
        })
}

fn write_node(out: &mut Formatter<'_>, id: &str, label: &str, look: &str) -> fmt::Result {
    writeln!(out, "  \"{id}\" [label=\"{}\" {look}]", escaped(label))
}

/// A label has escape sequences like `\n` and entities like `&lt;`.
fn escaped(text: &str) -> impl Display {
    fmt::from_fn(move |out| {
        text.chars().try_for_each(|char| match char {
            '\\' => out.write_str("\\\\"),
            '"' => out.write_str("\\\""),
            '&' => out.write_str("&amp;"),
            _ => write!(out, "{char}"),
        })
    })
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use super::{STYLES, escaped, graphviz};
    use crate::diagram::tests::{EACH_KIND, diagram_of};

    #[test]
    fn each_kind_of_node_has_its_own_shape() {
        assert_eq!(
            graphviz(diagram_of(EACH_KIND).reference()).to_string(),
            format!(
                "digraph {{\n{STYLES}{}",
                r##"  "fn$1" [label="fn(id: String) => Page(id)" shape=hexagon style=filled color="#b37400" fillcolor="#ffe8b3"]
  subgraph "cluster fn$0" {
    graph [label="fn()" labeljust=l style=filled color="#b37400" fillcolor="#b374001a"]
    "fn$0$0" [label="Root.user to Option<User>" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
    {rank=same; "fn$0$0"}
  }
  subgraph "cluster Option.isSome" {
    graph [label="field Option<T>.isSome to Boolean" labeljust=l style=filled color="#1f6feb" fillcolor="#1f6feb1a"]
    "Option.isSome$0" [style=invis]
    {rank=same}
  }
  subgraph "cluster Root.Page" {
    graph [label="field Root.Page" labeljust=l style=filled color="#1f6feb" fillcolor="#1f6feb1a"]
    "Root.Page$0" [label="Root.user to Option<User>" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
    "Root.Page$0$0" [label="Option<T>.isSome to Boolean" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
    "Root.Page$0$1" [label="when Some" shape=ellipse style=filled color="#8250df" fillcolor="#e6d6ff"]
    "Root.Page$0$1$0" [label="User.id to String" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
    "Root.Page$1" [label="fn load" shape=hexagon style=filled color="#b37400" fillcolor="#ffe8b3"]
    "Root.Page$1$0" [label="Root.Page" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
    "Root.Page$2" [label="details" shape=hexagon style=filled color="#b37400" fillcolor="#ffe8b3"]
    "Root.Page$2$0" [label="Root.user to Option<User>" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
    {rank=same; "Root.Page$0"; "Root.Page$1"; "Root.Page$2"}
  }
  "Root.Page$0" -> "Root.Page$0$0"
  "Root.Page$0" -> "Root.Page$0$1"
  "Root.Page$0$1" -> "Root.Page$0$1$0"
  "Root.Page$1" -> "Root.Page$1$0"
  "Root.Page$2" -> "Root.Page$2$0"
  "fn$1" -> "Root.Page$0" [lhead="cluster Root.Page" penwidth=1.8 minlen=3]
  "Root.Page$0$0" -> "Option.isSome$0" [lhead="cluster Option.isSome" penwidth=1.8 minlen=3]
  subgraph "cluster Root.Page" {
    "Root.Page$title" [shape=point style=invis width=0 height=0]
    "Root.Page$title" -> "Root.Page$0" [style=invis]
  }
  "Root.Page$1$0" -> "Root.Page$title" [penwidth=1.8 constraint=false]
}
"##
            )
        );
    }

    #[test]
    fn a_label_has_no_character_that_ends_it() {
        assert_eq!(
            escaped(r#"a"b\n&lt;<c"#).to_string(),
            r#"a\"b\\n&amp;lt;<c"#
        );
    }
}
