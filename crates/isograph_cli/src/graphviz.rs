use std::fmt::{self, Display, Formatter};

use crate::diagram::{Arrow, Diagram, Node, NodeKind, SelectedBy, TypeBox, TypeBoxKind};

/// A directed graph in the DOT language. Graphviz draws a box around a subgraph
/// whose ID starts with `cluster`.
pub(crate) fn graphviz(diagram: &Diagram) -> impl Display {
    fmt::from_fn(move |out| {
        writeln!(out, "digraph {{")?;
        writeln!(out, "  graph [rankdir=LR fontname=\"Helvetica\"]")?;
        writeln!(out, "  node [fontname=\"Helvetica\"]")?;
        diagram.functions.iter().try_for_each(|node| {
            out.write_str("  ")?;
            write_node(out, node)
        })?;
        diagram
            .boxes
            .iter()
            .try_for_each(|type_box| write_box(out, type_box))?;
        diagram.arrows.iter().try_for_each(
            |Arrow {
                 from,
                 to,
                 selected_by,
             }| {
                let style = match selected_by {
                    SelectedBy::Field => "solid",
                    SelectedBy::Loadable => "dashed",
                };
                writeln!(out, "  \"{from}\" -> \"{to}\" [style={style}]")
            },
        )?;
        writeln!(out, "}}")
    })
}

fn write_box(
    out: &mut Formatter<'_>,
    TypeBox {
        id,
        title,
        kind,
        nodes,
    }: &TypeBox,
) -> fmt::Result {
    let color = match kind {
        TypeBoxKind::Entity | TypeBoxKind::EveryType => "#1f883d",
        TypeBoxKind::Struct => "#888888",
        TypeBoxKind::Enum => "#8250df",
    };
    writeln!(out, "  subgraph \"cluster {id}\" {{")?;
    writeln!(
        out,
        "    graph [label=\"{}\" style=filled color=\"{color}\" fillcolor=\"{color}1a\"]",
        escaped(title)
    )?;
    nodes.iter().try_for_each(|node| {
        out.write_str("    ")?;
        write_node(out, node)
    })?;
    writeln!(out, "  }}")
}

fn write_node(out: &mut Formatter<'_>, Node { id, lines, kind }: &Node) -> fmt::Result {
    let look = match kind {
        NodeKind::Loadable => "shape=hexagon style=filled color=\"#b37400\" fillcolor=\"#ffe8b3\"",
        NodeKind::Field => {
            "shape=box style=\"filled,rounded\" color=\"#1f6feb\" fillcolor=\"#cfe5ff\""
        }
        NodeKind::Variant => "shape=ellipse style=filled color=\"#8250df\" fillcolor=\"#e6d6ff\"",
    };
    write!(out, "\"{id}\" [label=\"")?;
    lines.iter().enumerate().try_for_each(|(index, line)| {
        if index > 0 {
            out.write_str("\\n")?;
        }
        write!(out, "{}", escaped(line))
    })?;
    writeln!(out, "\" {look}]")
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

    use super::{escaped, graphviz};
    use crate::diagram::tests::{EACH_KIND, diagram_of};

    #[test]
    fn each_kind_of_node_has_its_own_shape() {
        assert_eq!(
            graphviz(diagram_of(EACH_KIND).reference()).to_string(),
            r##"digraph {
  graph [rankdir=LR fontname="Helvetica"]
  node [fontname="Helvetica"]
  "fn$0" [label="src/a.ts:3\npage" shape=hexagon style=filled color="#b37400" fillcolor="#ffe8b3"]
  "fn$1" [label="src/a.ts:4\nuser" shape=hexagon style=filled color="#b37400" fillcolor="#ffe8b3"]
  "fn$1.fn$33" [label="fn load" shape=hexagon style=filled color="#b37400" fillcolor="#ffe8b3"]
  subgraph "cluster End" {
    graph [label="enum End" style=filled color="#8250df" fillcolor="#8250df1a"]
    "End.when.Now" [label="Now" shape=ellipse style=filled color="#8250df" fillcolor="#e6d6ff"]
  }
  subgraph "cluster Option" {
    graph [label="enum Option" style=filled color="#8250df" fillcolor="#8250df1a"]
    "Option.when.None" [label="None" shape=ellipse style=filled color="#8250df" fillcolor="#e6d6ff"]
    "Option.when.Some" [label="Some" shape=ellipse style=filled color="#8250df" fillcolor="#e6d6ff"]
  }
  subgraph "cluster Root" {
    graph [label="entity Root" style=filled color="#1f883d" fillcolor="#1f883d1a"]
    "Root.page" [label="page" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
    "Root.user" [label="user: Option<User>" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
  }
  subgraph "cluster User" {
    graph [label="struct User" style=filled color="#888888" fillcolor="#8888881a"]
    "User.end" [label="end: End" shape=box style="filled,rounded" color="#1f6feb" fillcolor="#cfe5ff"]
  }
  "fn$0" -> "Root.page" [style=dashed]
  "fn$1" -> "fn$1.fn$33" [style=dashed]
  "fn$1" -> "Root.user" [style=dashed]
  "fn$1.fn$33" -> "User.end" [style=dashed]
  "fn$1" -> "Option.when.Some" [style=dashed]
  "fn$1.fn$33" -> "End.when.Now" [style=dashed]
  "Root.page" -> "Root.user" [style=solid]
}
"##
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
