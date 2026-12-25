use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter};

use common_lang_types::VariantName;
use isograph_compiler::{
    ClientId, CompilationProfile, EntryPoint, FieldOwner, GraphEntity, GraphField, IsographDb,
    LiteralSelections, ParentKey, ParentKeyKind, ProjectGraph, SelectableKey, Selector,
    field_parent, project_graph,
};
use isograph_lsp::iso_literal_line_index;
use pico_macros::memo;
use prelude::Postfix;

/// The number of arrows that Mermaid accepts by default before version 13.
/// Version 13 accepts 5,000, and a diagram with more arrows than that also
/// exceeds `MAX_CHARACTERS`.
const MAX_ARROWS: usize = 500;
/// The number of UTF-16 code units that Mermaid accepts by default.
const MAX_CHARACTERS: usize = 50_000;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct Diagram {
    pub text: String,
    pub arrows: usize,
}

impl Diagram {
    pub(crate) fn limit_warning(&self) -> Option<String> {
        let arrows = self.arrows;
        let characters = self.text.encode_utf16().count();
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
}

/// A box of the diagram, which holds the variants and the fields of one parent.
struct TypeBox<'a> {
    title: String,
    /// `None` for the fields on every type.
    entity: Option<&'a GraphEntity>,
    variants: Vec<VariantName>,
    fields: Vec<(SelectableKey, &'a GraphField<'a>)>,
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
/// stadium is a variant of an enum. An arrow leads from a function to what it
/// selects. The arrows of a `fn` are dotted, because calling it constructs the
/// selections. This function is a memo because Pico keeps only a limited number
/// of the results that no memo reads.
#[memo]
pub(crate) fn mermaid<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Diagram {
    let graph = project_graph(db, client);
    Diagram {
        text: text(db, client, graph.reference()).to_string(),
        arrows: graph
            .entry_points
            .iter()
            .map(|entry_point| entry_point.selections)
            .chain(graph.fields.values().map(|field| field.selections))
            .map(|literal| literal.loadables.len() + literal.fields.len() + literal.variants.len())
            .sum::<usize>(),
    }
}

fn text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    graph: &ProjectGraph<'_>,
) -> impl Display {
    fmt::from_fn(move |out| {
        out.write_str(HEADER)?;
        out.write_str(STYLES)?;
        graph
            .entry_points
            .iter()
            .enumerate()
            .try_for_each(|(index, entry_point)| {
                let id = entry_point_id(index);
                let label = entry_point_label(db, client, entry_point);
                writeln!(out, "  {id}{{{{\"{label}\"}}}}:::fn")?;
                write_nested_loadables(out, id.as_str(), entry_point.selections)
            })?;
        type_boxes(db, client, graph)
            .iter()
            .try_for_each(|(id, type_box)| write_box(out, id, type_box))?;
        graph
            .entry_points
            .iter()
            .enumerate()
            .try_for_each(|(index, entry_point)| {
                let id = entry_point_id(index);
                write_edges(out, id.as_str(), "-.->", entry_point.selections)
            })?;
        graph.fields.iter().try_for_each(|(key, field)| {
            let id = field_id(key.dereference());
            write_edges(out, id.as_str(), "-->", field.selections)
        })
    })
}

/// The file and the line of the `fn`, and the field that it selects.
fn entry_point_label<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    EntryPoint {
        location, selected, ..
    }: &EntryPoint<'_>,
) -> impl Display {
    let line = iso_literal_line_index(db, client, location.path)
        .as_ref()
        .map(|line_index| line_index.range(location.span).start.line + 1);
    fmt::from_fn(move |out| {
        write!(out, "{}", escaped(location.path.to_string().as_str()))?;
        line.iter().try_for_each(|line| write!(out, ":{line}"))?;
        selected
            .iter()
            .try_for_each(|selected| write!(out, "<br/>{selected}"))
    })
}

/// The boxes by the `parent_id` of their fields. Fields on `Option<String>` and
/// on every `Option` are in different boxes.
fn type_boxes<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    graph: &'a ProjectGraph<'a>,
) -> BTreeMap<String, TypeBox<'a>> {
    let mut boxes = graph
        .entities
        .iter()
        .filter_map(|(name, entity)| match entity {
            GraphEntity::Enum(variants) if !variants.is_empty() => {
                let type_box = TypeBox {
                    title: name.to_string(),
                    entity: entity.wrap_some(),
                    variants: variants.iter().copied().collect(),
                    fields: Vec::new(),
                };
                (name.to_string(), type_box).wrap_some()
            }
            _ => None,
        })
        .collect::<BTreeMap<_, _>>();
    graph.fields.iter().for_each(|(key, field)| {
        boxes
            .entry(parent_id(key.dereference()))
            .or_insert_with(|| TypeBox {
                title: parent_title(db, client, key.dereference()),
                entity: match key.entity() {
                    FieldOwner::Entity(name) => graph.entities.get(name.reference()),
                    FieldOwner::EveryType => None,
                },
                variants: Vec::new(),
                fields: Vec::new(),
            })
            .fields
            .push((key.dereference(), field));
    });
    boxes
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
        ParentKeyKind::Specific(entity) => field_parent(db, client, field)
            .as_ref()
            .map_or_else(|_| entity.name().to_string(), ToString::to_string),
    }
}

fn write_box(out: &mut Formatter<'_>, parent: &str, type_box: &TypeBox<'_>) -> fmt::Result {
    let (keyword, class) = match type_box.entity {
        Some(entity) => (format!("{entity} "), format!("{entity}Box")),
        None => (String::new(), "entityBox".to_owned()),
    };
    let id = format!("n$type${parent}");
    let title = escaped(type_box.title.as_str());
    writeln!(out, "  subgraph {id}[\"{keyword}{title}\"]")?;
    type_box.variants.iter().try_for_each(|variant| {
        let id = variant_id(parent, variant);
        writeln!(out, "    {id}([\"{variant}\"]):::variant")
    })?;
    type_box.fields.iter().try_for_each(|(key, field)| {
        let id = field_id(key.dereference());
        let type_ = field
            .type_
            .map_or_else(String::new, |type_| format!(": {type_}"));
        let label = format!("{}{type_}", key.selectable);
        let label = escaped(label.as_str());
        writeln!(out, "    {id}(\"{label}\"):::computed")?;
        write_nested_loadables(out, id.as_str(), field.selections)
    })?;
    writeln!(out, "  end")?;
    writeln!(out, "  class {id} {class}")
}

/// Writes a node for each `fn` in the selection sets of the literal of `owner`.
fn write_nested_loadables(
    out: &mut Formatter<'_>,
    owner: &str,
    selections: &LiteralSelections,
) -> fmt::Result {
    selections.loadables.iter().try_for_each(|(span, nested)| {
        let id = selector_id(owner, Selector::Loadable(span.dereference()));
        let name = nested
            .name
            .map_or_else(String::new, |name| format!(" {name}"));
        writeln!(out, "    {id}{{{{\"fn{name}\"}}}}:::fn")
    })
}

/// `arrow` is the arrow from the literal itself. A `fn` in it has its own.
fn write_edges(
    out: &mut Formatter<'_>,
    owner: &str,
    arrow: &str,
    selections: &LiteralSelections,
) -> fmt::Result {
    let loadables = selections.loadables.iter().map(|(span, nested)| {
        let target = selector_id(owner, Selector::Loadable(span.dereference()));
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
        .try_for_each(|(selector, target)| {
            let arrow = match selector {
                Selector::Literal => arrow,
                Selector::Loadable(_) => "-.->",
            };
            writeln!(out, "  {} {arrow} {target}", selector_id(owner, selector))
        })
}

fn selector_id(owner: &str, selector: Selector) -> String {
    match selector {
        Selector::Literal => owner.to_owned(),
        Selector::Loadable(keyword) => format!("{owner}.fn${}", keyword.0.start),
    }
}

// Each ID starts with `n$`, because Mermaid reads an ID that starts with a word
// like `end` as a keyword.

fn entry_point_id(index: usize) -> String {
    format!("n$fn${index}")
}

fn field_id(key: SelectableKey) -> String {
    format!("n${}.{}", parent_id(key), key.selectable)
}

fn variant_id(entity: impl Display, variant: impl Display) -> String {
    format!("n${entity}.when.{variant}")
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
    use isograph_compiler::{ClientId, IsographDb};
    use prelude::Postfix;

    use super::{Diagram, HEADER, STYLES, escaped, mermaid};
    use crate::test_profile::{TestProfile, source_path};

    fn diagram(contents: &str) -> Diagram {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(source_path("src/a.ts"), contents.to_owned());
        mermaid(db.reference(), ClientId(1)).clone()
    }

    #[test]
    fn each_kind_of_node_has_its_own_shape() {
        let diagram = diagram(
            "iso(`struct User { id: String }`); iso(`field User.end to End`); iso(`enum End { Now }`);
             iso(`field Root.user to Option<User>`);
             iso(`fn() => user { when Some { load: fn() => end { when Now {} } } }`);",
        );
        assert_eq!(diagram.arrows, 5);
        assert_eq!(
            diagram.text,
            format!(
                "{HEADER}{STYLES}{}",
                r#"  n$fn$0{{"src/a.ts:3<br/>user"}}:::fn
    n$fn$0.fn$33{{"fn load"}}:::fn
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
    n$Root.user("user: Option#lt;User>"):::computed
  end
  class n$type$Root entityBox
  subgraph n$type$User["struct User"]
    n$User.end("end: End"):::computed
  end
  class n$type$User structBox
  n$fn$0 -.-> n$fn$0.fn$33
  n$fn$0 -.-> n$Root.user
  n$fn$0.fn$33 -.-> n$User.end
  n$fn$0 -.-> n$Option.when.Some
  n$fn$0.fn$33 -.-> n$End.when.Now
"#
            )
        );
    }

    #[test]
    fn a_project_without_a_fn_has_no_nodes() {
        assert_eq!(
            diagram("iso(`field Root.a`);"),
            Diagram {
                text: format!("{HEADER}{STYLES}"),
                arrows: 0,
            }
        );
    }

    #[test]
    fn a_field_on_a_specific_type_has_a_box_of_its_own() {
        let text = diagram(
            "iso(`field Option<String>.x`); iso(`field Root.a to Option<String>`);
             iso(`fn() => a { x }`);",
        )
        .text;
        assert!(text.contains("  subgraph n$type$Option$String[\"enum Option#lt;String>\"]\n    n$Option$String.x(\"x\"):::computed\n  end\n"), "{text}");
    }

    #[test]
    fn the_fields_on_every_type_have_a_box() {
        let text = diagram("iso(`field<T> T.x`); iso(`fn() => x`);").text;
        assert!(
            text.contains(
                "  subgraph n$type$$every_type[\"every type\"]\n    n$$every_type.x(\"x\"):::computed\n  end\n"
            ),
            "{text}"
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
            Diagram { text, arrows }.limit_warning().is_some()
        };
        assert!(!has_warning(50_000, 500));
        assert!(has_warning(50_001, 500));
        assert!(has_warning(50_000, 501));
    }
}
