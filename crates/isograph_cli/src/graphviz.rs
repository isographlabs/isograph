use std::fmt::{self, Display, Formatter};

use prelude::Postfix;

use crate::diagram::{Diagram, LabelPart, LiteralBox, LiteralBoxKind, Node, NodeKind, node_id};

/// `compound` lets an arrow end at a box.
const STYLES: &str = "  \
  graph [compound=true rankdir=TB fontname=\"Avenir Next,Helvetica,Arial,sans-serif\" fontsize=17 nodesep=0.3 ranksep=0.45 pad=0.4 bgcolor=\"#ffffff\"]
  node [fontname=\"Avenir Next,Helvetica,Arial,sans-serif\" fontsize=15 fontcolor=\"#000000\" shape=box style=\"filled,rounded\" penwidth=1.2 margin=\"0.16,0.09\"]
  edge [color=\"#8d98a8\" penwidth=1.3 arrowsize=0.7]
";

/// The look of an arrow to a box.
const TO_BOX: &str = "color=\"#4f6fc4\" penwidth=1.8";

const LOADABLE_COLORS: &str = "color=\"#eeb0b0\" fillcolor=\"#fde8e8\"";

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
                LOADABLE_COLORS,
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
    let colors = match kind {
        LiteralBoxKind::Field => "color=\"#9db4ec\" fillcolor=\"#f3f6fe\"",
        LiteralBoxKind::Loadable => "color=\"#eeb0b0\" fillcolor=\"#fef6f6\"",
    };
    writeln!(out, "  subgraph \"cluster {id}\" {{")?;
    writeln!(
        out,
        "    graph [label=<{}> labeljust=l margin=14 style=\"filled,rounded\" penwidth=1.4 {colors}]",
        html(title)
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
            let colors = match kind {
                NodeKind::Field => "color=\"#a3d3bd\" fillcolor=\"#e6f4ee\"",
                NodeKind::FieldWithBox(_) => "color=\"#9db4ec\" fillcolor=\"#d5e0fb\"",
                NodeKind::Variant => "color=\"#f0cf8e\" fillcolor=\"#fff7e6\"",
                NodeKind::Loadable => "color=\"#c9b3ec\" fillcolor=\"#f1eafc\"",
            };
            out.write_str("  ")?;
            write_node(out, id.as_str(), label, colors)?;
            write_nodes(out, id.as_str(), nodes)
        })
}

fn write_node(out: &mut Formatter<'_>, id: &str, label: &[LabelPart], colors: &str) -> fmt::Result {
    writeln!(out, "  \"{id}\" [label=<{}> {colors}]", html(label))
}

/// A label between `<` and `>` is HTML with escape sequences like `\N`.
fn html(label: &[LabelPart]) -> impl Display {
    fmt::from_fn(move |out| {
        label.iter().try_for_each(|part| match part {
            LabelPart::Plain(text) => write!(out, "{}", escaped(text)),
            LabelPart::Bold(text) => write!(out, "<B>{}</B>", escaped(text)),
        })
    })
}

fn escaped(text: &str) -> impl Display {
    fmt::from_fn(move |out| {
        text.chars().try_for_each(|char| match char {
            '\\' => out.write_str("\\\\"),
            '&' => out.write_str("&amp;"),
            '<' => out.write_str("&lt;"),
            '>' => out.write_str("&gt;"),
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
    fn each_kind_of_node_has_its_own_color() {
        assert_eq!(
            graphviz(diagram_of(EACH_KIND).reference()).to_string(),
            format!(
                "digraph {{\n{STYLES}{}",
                r##"  "fn$1" [label=<fn(id: String) =&gt; <B>Page</B>(id)> color="#eeb0b0" fillcolor="#fde8e8"]
  subgraph "cluster fn$0" {
    graph [label=<fn()> labeljust=l margin=14 style="filled,rounded" penwidth=1.4 color="#eeb0b0" fillcolor="#fef6f6"]
    "fn$0$0" [label=<<B>Root.user</B> to <B>Option&lt;User&gt;</B>> color="#a3d3bd" fillcolor="#e6f4ee"]
    {rank=same; "fn$0$0"}
  }
  subgraph "cluster Option.isSome" {
    graph [label=<field <B>Option&lt;T&gt;.isSome</B> to <B>Boolean</B>> labeljust=l margin=14 style="filled,rounded" penwidth=1.4 color="#9db4ec" fillcolor="#f3f6fe"]
    "Option.isSome$0" [style=invis]
    {rank=same}
  }
  subgraph "cluster Root.Page" {
    graph [label=<field <B>Root.Page</B>> labeljust=l margin=14 style="filled,rounded" penwidth=1.4 color="#9db4ec" fillcolor="#f3f6fe"]
    "Root.Page$0" [label=<<B>Root.user</B> to <B>Option&lt;User&gt;</B>> color="#a3d3bd" fillcolor="#e6f4ee"]
    "Root.Page$0$0" [label=<<B>Option&lt;T&gt;.isSome</B> to <B>Boolean</B>> color="#9db4ec" fillcolor="#d5e0fb"]
    "Root.Page$0$1" [label=<when <B>Some</B>> color="#f0cf8e" fillcolor="#fff7e6"]
    "Root.Page$0$1$0" [label=<<B>User.id</B> to <B>String</B>> color="#a3d3bd" fillcolor="#e6f4ee"]
    "Root.Page$1" [label=<fn load> color="#c9b3ec" fillcolor="#f1eafc"]
    "Root.Page$1$0" [label=<<B>Root.Page</B>> color="#9db4ec" fillcolor="#d5e0fb"]
    "Root.Page$2" [label=<details> color="#c9b3ec" fillcolor="#f1eafc"]
    "Root.Page$2$0" [label=<<B>Root.user</B> to <B>Option&lt;User&gt;</B>> color="#a3d3bd" fillcolor="#e6f4ee"]
    {rank=same; "Root.Page$0"; "Root.Page$1"; "Root.Page$2"}
  }
  "Root.Page$0" -> "Root.Page$0$0"
  "Root.Page$0" -> "Root.Page$0$1"
  "Root.Page$0$1" -> "Root.Page$0$1$0"
  "Root.Page$1" -> "Root.Page$1$0"
  "Root.Page$2" -> "Root.Page$2$0"
  "fn$1" -> "Root.Page$0" [lhead="cluster Root.Page" color="#4f6fc4" penwidth=1.8 minlen=3]
  "Root.Page$0$0" -> "Option.isSome$0" [lhead="cluster Option.isSome" color="#4f6fc4" penwidth=1.8 minlen=3]
  subgraph "cluster Root.Page" {
    "Root.Page$title" [shape=point style=invis width=0 height=0]
    "Root.Page$title" -> "Root.Page$0" [style=invis]
  }
  "Root.Page$1$0" -> "Root.Page$title" [color="#4f6fc4" penwidth=1.8 constraint=false]
}
"##
            )
        );
    }

    #[test]
    fn a_label_has_no_character_that_ends_it() {
        assert_eq!(escaped(r"a<b>&lt;\n").to_string(), r"a&lt;b&gt;&amp;lt;\\n");
    }
}
