use std::fmt::{self, Display, Formatter};

use prelude::Postfix;

use crate::diagram::{Arrow, Diagram, Node, NodeKind, SelectedBy, TypeBox, TypeBoxKind};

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

/// The default look of Mermaid 12 draws some dotted arrows as solid lines.
const HEADER: &str = "\
---
config:
  look: classic
---
flowchart LR
";

const STYLES: &str = "  \
  classDef fn fill:#ffe8b3,stroke:#b37400,color:#000
  classDef computed fill:#cfe5ff,stroke:#1f6feb,color:#000
  classDef variant fill:#e6d6ff,stroke:#8250df,color:#000
  classDef structBox fill:#8888881a,stroke:#888888
  classDef enumBox fill:#8250df1a,stroke:#8250df
  classDef entityBox fill:#1f883d1a,stroke:#1f883d
";

/// A Mermaid flowchart. A hexagon is a `fn`, a rounded node is a field, and a
/// stadium is a variant of an enum. The arrows of a `fn` are dotted. Each ID
/// starts with `n$`, because Mermaid reads an ID that starts with a word like
/// `end` as a keyword.
pub(crate) fn mermaid(diagram: &Diagram) -> impl Display {
    fmt::from_fn(move |out| {
        out.write_str(HEADER)?;
        out.write_str(STYLES)?;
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
                let arrow = match selected_by {
                    SelectedBy::Field => "-->",
                    SelectedBy::Loadable => "-.->",
                };
                writeln!(out, "  n${from} {arrow} n${to}")
            },
        )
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
    writeln!(out, "  subgraph n$type${id}[\"{}\"]", escaped(title))?;
    nodes.iter().try_for_each(|node| {
        out.write_str("    ")?;
        write_node(out, node)
    })?;
    writeln!(out, "  end")?;
    let class = match kind {
        TypeBoxKind::Entity | TypeBoxKind::EveryType => "entityBox",
        TypeBoxKind::Struct => "structBox",
        TypeBoxKind::Enum => "enumBox",
    };
    writeln!(out, "  class n$type${id} {class}")
}

fn write_node(out: &mut Formatter<'_>, Node { id, lines, kind }: &Node) -> fmt::Result {
    let (open, close, class) = match kind {
        NodeKind::Loadable => ("{{", "}}", "fn"),
        NodeKind::Field => ("(", ")", "computed"),
        NodeKind::Variant => ("([", "])", "variant"),
    };
    write!(out, "n${id}{open}\"")?;
    lines.iter().enumerate().try_for_each(|(index, line)| {
        if index > 0 {
            out.write_str("<br/>")?;
        }
        write!(out, "{}", escaped(line))
    })?;
    writeln!(out, "\"{close}:::{class}")
}

/// A Mermaid label has entities like `#lt;`.
fn escaped(text: &str) -> impl Display {
    fmt::from_fn(move |out| {
        text.chars().try_for_each(|char| match char {
            '#' => out.write_str("#35;"),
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

    use super::{HEADER, STYLES, escaped, limit_warning, mermaid};
    use crate::diagram::tests::{EACH_KIND, diagram_of};

    #[test]
    fn each_kind_of_node_has_its_own_shape() {
        assert_eq!(
            mermaid(diagram_of(EACH_KIND).reference()).to_string(),
            format!(
                "{HEADER}{STYLES}{}",
                r#"  n$fn$0{{"src/a.ts:3<br/>page"}}:::fn
  n$fn$1{{"src/a.ts:4<br/>user"}}:::fn
  n$fn$1.fn$33{{"fn load"}}:::fn
  subgraph n$type$End["enum End"]
    n$End.when.Now(["Now"]):::variant
  end
  class n$type$End enumBox
  subgraph n$type$Option["enum Option"]
    n$Option.when.None(["None"]):::variant
    n$Option.when.Some(["Some"]):::variant
  end
  class n$type$Option enumBox
  subgraph n$type$Root["entity Root"]
    n$Root.page("page"):::computed
    n$Root.user("user: Option#lt;User>"):::computed
  end
  class n$type$Root entityBox
  subgraph n$type$User["struct User"]
    n$User.end("end: End"):::computed
  end
  class n$type$User structBox
  n$fn$0 -.-> n$Root.page
  n$fn$1 -.-> n$fn$1.fn$33
  n$fn$1 -.-> n$Root.user
  n$fn$1.fn$33 -.-> n$User.end
  n$fn$1 -.-> n$Option.when.Some
  n$fn$1.fn$33 -.-> n$End.when.Now
  n$Root.page --> n$Root.user
"#
            )
        );
    }

    #[test]
    fn a_label_has_no_character_that_ends_it() {
        assert_eq!(
            escaped("a\"b#c&d<e").to_string(),
            "a#quot;b#35;c#amp;d#lt;e"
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
