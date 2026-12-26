use std::fmt::{self, Display, Formatter};
use std::ops::Range;

use prelude::Postfix;

use crate::diagram::{Diagram, LabelPart, LiteralBox, LiteralBoxKind, Node, NodeKind, node_id};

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
  flowchart:
    wrappingWidth: 600
---
flowchart TB
  classDef fn fill:#fde8e8,stroke:#eeb0b0,color:#000
  classDef field fill:#e6f4ee,stroke:#a3d3bd,color:#000
  classDef fieldWithBox fill:#d5e0fb,stroke:#9db4ec,color:#000
  classDef variant fill:#fff7e6,stroke:#f0cf8e,color:#000
  classDef nestedFn fill:#f1eafc,stroke:#c9b3ec,color:#000
  classDef fieldBox fill:#f3f6fe,stroke:#9db4ec,color:#000
  classDef fnBox fill:#fef6f6,stroke:#eeb0b0,color:#000
";

/// A Mermaid flowchart. A thick arrow leads to the box of a field. Each ID
/// starts with `n$`, because Mermaid reads an ID that starts with a word like
/// `end` as a keyword.
pub(crate) fn mermaid(diagram: &Diagram) -> impl Display {
    fmt::from_fn(move |out| {
        let arrows = diagram.arrows();
        out.write_str(HEADER)?;
        diagram.functions.iter().try_for_each(|function| {
            write_node(out, function.id.as_str(), function.label.reference(), "fn")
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
        let nodes = arrows.nodes.len();
        write_arrow_color(out, 0..nodes, "#8d98a8")?;
        write_arrow_color(out, nodes..arrows.len(), "#4f6fc4")?;
        // An arrow to a box removes the class that the box has before it.
        diagram
            .boxes
            .iter()
            .try_for_each(|LiteralBox { id, kind, .. }| {
                writeln!(out, "  class n${id} {}", class_of_box(kind.dereference()))
            })
    })
}

/// Mermaid numbers the arrows in their order in the text.
fn write_arrow_color(
    out: &mut Formatter<'_>,
    mut arrows: Range<usize>,
    color: &str,
) -> fmt::Result {
    let Some(first) = arrows.next() else {
        return ().wrap_ok();
    };
    write!(out, "  linkStyle {first}")?;
    arrows.try_for_each(|index| write!(out, ",{index}"))?;
    writeln!(out, " stroke:{color}")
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
        return writeln!(out, "  n${id}(\"{}\")", html(title));
    }
    writeln!(out, "  subgraph n${id}[\"{}\"]", html(title))?;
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
            let class = match kind {
                NodeKind::Field => "field",
                NodeKind::FieldWithBox(_) => "fieldWithBox",
                NodeKind::Variant => "variant",
                NodeKind::Loadable => "nestedFn",
            };
            out.write_str("  ")?;
            write_node(out, id.as_str(), label, class)?;
            write_nodes(out, id.as_str(), nodes)
        })
}

fn write_node(out: &mut Formatter<'_>, id: &str, label: &[LabelPart], class: &str) -> fmt::Result {
    writeln!(out, "  n${id}(\"{}\"):::{class}", html(label))
}

/// The text of a label can have HTML tags.
fn html(label: &[LabelPart]) -> impl Display {
    fmt::from_fn(move |out| {
        label.iter().try_for_each(|part| match part {
            LabelPart::Plain(text) => write!(out, "{}", escaped(text)),
            LabelPart::Bold(text) => write!(out, "<b>{}</b>", escaped(text)),
        })
    })
}

/// A Mermaid label has entities like `#lt;`. In a label with a tag, Mermaid
/// decodes `#92;` before it replaces `\n` with a line break, so a tag separates
/// the two characters.
fn escaped(text: &str) -> impl Display {
    fmt::from_fn(move |out| {
        text.chars().try_for_each(|char| match char {
            '#' => out.write_str("#35;"),
            '\\' => out.write_str("#92;<wbr>"),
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
    fn each_kind_of_node_has_its_own_class() {
        assert_eq!(
            mermaid(diagram_of(EACH_KIND).reference()).to_string(),
            format!(
                "{HEADER}{}",
                r#"  n$fn$1("fn(id: String) => <b>Page</b>(id)"):::fn
  subgraph n$fn$0["fn()"]
    n$fn$0$0("<b>Root.user</b> to <b>Option#lt;User></b>"):::field
  end
  n$Option.isSome("field <b>Option#lt;T>.isSome</b> to <b>Boolean</b>")
  subgraph n$Root.Page["field <b>Root.Page</b>"]
    n$Root.Page$0("<b>Root.user</b> to <b>Option#lt;User></b>"):::field
    n$Root.Page$0$0("<b>Option#lt;T>.isSome</b> to <b>Boolean</b>"):::fieldWithBox
    n$Root.Page$0$1("when <b>Some</b>"):::variant
    n$Root.Page$0$1$0("<b>User.id</b> to <b>String</b>"):::field
    n$Root.Page$1("fn load"):::nestedFn
    n$Root.Page$1$0("<b>Root.Page</b>"):::fieldWithBox
    n$Root.Page$2("details"):::nestedFn
    n$Root.Page$2$0("<b>Root.user</b> to <b>Option#lt;User></b>"):::field
  end
  n$Root.Page$0 --> n$Root.Page$0$0
  n$Root.Page$0 --> n$Root.Page$0$1
  n$Root.Page$0$1 --> n$Root.Page$0$1$0
  n$Root.Page$1 --> n$Root.Page$1$0
  n$Root.Page$2 --> n$Root.Page$2$0
  n$fn$1 ==> n$Root.Page
  n$Root.Page$0$0 ==> n$Option.isSome
  n$Root.Page$1$0 ==> n$Root.Page
  linkStyle 0,1,2,3,4 stroke:#8d98a8
  linkStyle 5,6,7 stroke:#4f6fc4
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
            "a#quot;b#35;c#amp;d#lt;e#92;<wbr>n"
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
