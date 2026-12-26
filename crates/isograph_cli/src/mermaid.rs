use std::fmt::{self, Display, Formatter};

use prelude::Postfix;

use crate::diagram::{Diagram, LiteralBox, LiteralBoxKind, Node, NodeKind, node_id};

/// The number of arrows that Mermaid accepts by default before version 13.
/// Version 13 accepts 5,000, and a diagram with more arrows than that also
/// exceeds `MAX_CHARACTERS`.
const MAX_ARROWS: usize = 500;
/// The number of UTF-16 code units that Mermaid accepts by default.
const MAX_CHARACTERS: usize = 50_000;

/// `text` is the flowchart, which has `arrows` arrows.
pub(crate) fn limit_warning(text: &str, arrows: usize) -> Option<String> {
    let characters = text.encode_utf16().count();
    (arrows > MAX_ARROWS || characters > MAX_CHARACTERS)
        .to_option()
        .map(|()| {
            format!(
                "warning: the diagram has {arrows} arrows and {characters} characters. \
                 By default, Mermaid draws at most {MAX_CHARACTERS} characters and, before \
                 version 13, at most {MAX_ARROWS} arrows."
            )
        })
}

/// The default look of Mermaid 12 draws a shadow below each node, and its
/// arrows end in front of their target.
const HEADER: &str = "\
---
config:
  look: classic
---
flowchart TB
  classDef fn fill:#ffe8b3,stroke:#b37400,color:#000
  classDef computed fill:#cfe5ff,stroke:#1f6feb,color:#000
  classDef variant fill:#e6d6ff,stroke:#8250df,color:#000
  classDef fieldBox fill:#1f6feb1a,stroke:#1f6feb,color:#000
  classDef fnBox fill:#b374001a,stroke:#b37400,color:#000
";

/// The opening and the closing characters of the shape, and the class.
const LOADABLE_LOOK: (&str, &str, &str) = ("{{", "}}", "fn");

/// A Mermaid flowchart. A hexagon is a `fn` or a selection set without a field,
/// a rounded node is a field, and a stadium is a variant of an enum. A thick
/// arrow leads to the box of a field.
/// Each ID starts with `n$`, because Mermaid reads an ID that starts with a
/// word like `end` as a keyword.
pub(crate) fn mermaid(diagram: &Diagram) -> impl Display {
    fmt::from_fn(move |out| {
        let arrows = diagram.arrows();
        out.write_str(HEADER)?;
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
            .try_for_each(|(from, to)| writeln!(out, "  n${from} --> n${to}"))?;
        arrows
            .boxes
            .iter()
            .chain(arrows.own_box.iter())
            .try_for_each(|(from, to)| writeln!(out, "  n${from} ==> n${to}"))?;
        // An arrow to a box removes the class that the box has before it.
        diagram
            .boxes
            .iter()
            .try_for_each(|LiteralBox { id, kind, .. }| {
                writeln!(out, "  class n${id} {}", class_of_box(kind.dereference()))
            })
    })
}

fn class_of_box(kind: LiteralBoxKind) -> &'static str {
    match kind {
        LiteralBoxKind::Field => "fieldBox",
        LiteralBoxKind::Loadable => "fnBox",
    }
}

/// Mermaid draws no border around a subgraph without a node, so a box without a
/// node is itself a node.
fn write_box(
    out: &mut Formatter<'_>,
    LiteralBox {
        id, title, nodes, ..
    }: &LiteralBox,
) -> fmt::Result {
    if nodes.is_empty() {
        return writeln!(out, "  n${id}(\"{}\")", escaped(title));
    }
    writeln!(out, "  subgraph n${id}[\"{}\"]", escaped(title))?;
    write_nodes(out, id, nodes)?;
    writeln!(out, "  end")
}

/// `parent` is the ID of the box or of the node that `nodes` are in.
fn write_nodes(out: &mut Formatter<'_>, parent: &str, nodes: &[Node]) -> fmt::Result {
    nodes
        .iter()
        .enumerate()
        .try_for_each(|(index, Node { label, kind, nodes })| {
            let id = node_id(parent, index);
            let look = match kind {
                NodeKind::Field | NodeKind::FieldWithBox(_) => ("(", ")", "computed"),
                NodeKind::Variant => ("([", "])", "variant"),
                NodeKind::Loadable => LOADABLE_LOOK,
            };
            out.write_str("  ")?;
            write_node(out, id.as_str(), label, look)?;
            write_nodes(out, id.as_str(), nodes)
        })
}

fn write_node(
    out: &mut Formatter<'_>,
    id: &str,
    label: &str,
    (open, close, class): (&str, &str, &str),
) -> fmt::Result {
    writeln!(out, "  n${id}{open}\"{}\"{close}:::{class}", escaped(label))
}

/// A Mermaid label has entities like `#lt;`, and `\n` is a line break.
fn escaped(text: &str) -> impl Display {
    fmt::from_fn(move |out| {
        text.chars().try_for_each(|char| match char {
            '#' => out.write_str("#35;"),
            '\\' => out.write_str("#92;"),
            '"' => out.write_str("#quot;"),
            '&' => out.write_str("#amp;"),
            '<' => out.write_str("#lt;"),
            _ => write!(out, "{char}"),
        })
    })
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use super::{HEADER, escaped, limit_warning, mermaid};
    use crate::diagram::tests::{EACH_KIND, diagram_of};

    #[test]
    fn each_kind_of_node_has_its_own_shape() {
        assert_eq!(
            mermaid(diagram_of(EACH_KIND).reference()).to_string(),
            format!(
                "{HEADER}{}",
                r#"  n$fn$1{{"fn(id: String) => Page(id)"}}:::fn
  subgraph n$fn$0["fn()"]
    n$fn$0$0("Root.user to Option#lt;User>"):::computed
  end
  n$Option.isSome("field Option#lt;T>.isSome to Boolean")
  subgraph n$Root.Page["field Root.Page"]
    n$Root.Page$0("Root.user to Option#lt;User>"):::computed
    n$Root.Page$0$0("Option#lt;T>.isSome to Boolean"):::computed
    n$Root.Page$0$1(["when Some"]):::variant
    n$Root.Page$0$1$0("User.id to String"):::computed
    n$Root.Page$1{{"fn load"}}:::fn
    n$Root.Page$1$0("Root.Page"):::computed
    n$Root.Page$2{{"details"}}:::fn
    n$Root.Page$2$0("Root.user to Option#lt;User>"):::computed
  end
  n$Root.Page$0 --> n$Root.Page$0$0
  n$Root.Page$0 --> n$Root.Page$0$1
  n$Root.Page$0$1 --> n$Root.Page$0$1$0
  n$Root.Page$1 --> n$Root.Page$1$0
  n$Root.Page$2 --> n$Root.Page$2$0
  n$fn$1 ==> n$Root.Page
  n$Root.Page$0$0 ==> n$Option.isSome
  n$Root.Page$1$0 ==> n$Root.Page
  class n$fn$0 fnBox
  class n$Option.isSome fieldBox
  class n$Root.Page fieldBox
"#
            )
        );
    }

    #[test]
    fn a_label_has_no_character_that_ends_it() {
        assert_eq!(
            escaped(r#"a"b#c&d<e\n"#).to_string(),
            "a#quot;b#35;c#amp;d#lt;e#92;n"
        );
    }

    #[test]
    fn a_diagram_above_a_limit_of_mermaid_has_a_warning() {
        let has_warning = |characters: usize, arrows| {
            let text = "a".repeat(characters);
            limit_warning(text.as_str(), arrows).is_some()
        };
        assert!(!has_warning(50_000, 500));
        assert!(has_warning(50_001, 500));
        assert!(has_warning(50_000, 501));
    }
}
