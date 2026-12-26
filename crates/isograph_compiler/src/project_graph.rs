use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::iter::Peekable;

use common_lang_types::{EntityName, SelectableName, SelectionName, VariantName};
use iso_types::IsoType;
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{
    ArmPattern, IsoLiteralItem, IsographResolutionNode as Node, LoadableDeclarationParent,
    SelectionItemParent,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{Span, WithSpan, WithSpanPostfix};

use crate::declaration_index::declaration_index;
use crate::field_declaration::field_literal;
use crate::resolve_selection::selected_field;
use crate::schema::literal_item;
use crate::type_parameter_for_path::{
    SelectingDeclaration, declarations_around_body, declarations_around_item,
};
use crate::{
    ClientId, CompilationProfile, DefinitionLocation, EntityDefinition, EntityKeyword, FieldOwner,
    IsographDb, LiteralId, LiteralSpan, SelectableKey, entity_definition, field_type,
    for_each_path_with_records, name_location, parsed_iso_literal,
};

/// The top-level `fn`s of a project, the fields that they reach, and the
/// entities that those fields are on.
#[derive(Debug, PartialEq, Eq)]
pub struct ProjectGraph<'db> {
    pub entry_points: Vec<EntryPoint<'db>>,
    /// Has every field that a selection of the graph names.
    pub fields: BTreeMap<SelectableKey, GraphField<'db>>,
    /// The entities of `fields` and of the variants that a selection names.
    pub entities: BTreeMap<EntityName, GraphEntity>,
}

#[derive(Debug, PartialEq, Eq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum GraphEntity {
    Entity,
    Struct,
    /// Every variant of the enum.
    Enum(BTreeSet<VariantName>),
}

/// A top-level `fn`.
#[derive(Debug, PartialEq, Eq)]
pub struct EntryPoint<'db> {
    /// The location of the keyword `fn`.
    pub location: DefinitionLocation,
    /// The field after the arrow. `None` for a selection set.
    pub selected: Option<SelectableName>,
    pub selections: &'db LiteralSelections,
}

#[derive(Debug, PartialEq, Eq)]
pub struct GraphField<'db> {
    /// `None` for a field without a type, and for a type with an error.
    pub type_: Option<&'db IsoType>,
    pub selections: &'db LiteralSelections,
}

/// The selections of a literal at any depth. A selection that does not resolve
/// is left out.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LiteralSelections {
    /// Each `fn` in a selection set, by the location of its keyword.
    pub loadables: BTreeMap<LiteralSpan, NestedLoadable>,
    pub fields: BTreeSet<(Selector, SelectableKey)>,
    /// The variants that exist.
    pub variants: BTreeSet<(Selector, (EntityName, VariantName))>,
    /// The same selections with the ones in each of them.
    pub tree: Vec<GraphSelection>,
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
}

/// The function whose call constructs a selection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Selector {
    /// The function of the `field` literal, or the top-level `fn`.
    Literal,
    /// The innermost `fn` around the selection, by the location of its keyword.
    Loadable(LiteralSpan),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NestedLoadable {
    pub selector: Selector,
    /// The name of its value in the selection set. `None` when it has no name,
    /// which is an error, and for a `fn` directly after another `fn`.
    pub name: Option<SelectionName>,
}

pub fn project_graph<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> ProjectGraph<'_> {
    let entry_points = declaration_index(db, client)
        .loadables
        .iter()
        .filter_map(|literal| entry_point(db, literal.dereference()))
        .collect::<Vec<_>>();
    let mut fields = BTreeMap::new();
    let mut waiting = entry_points
        .iter()
        .flat_map(|entry_point| selected_fields(entry_point.selections))
        .collect::<Vec<_>>();
    while let Some(key) = waiting.pop() {
        if let Entry::Vacant(vacant) = fields.entry(key) {
            let field = graph_field(db, client, key);
            waiting.extend(selected_fields(field.selections));
            vacant.insert(field);
        }
    }
    let literals = entry_points
        .iter()
        .map(|entry_point| entry_point.selections)
        .chain(fields.values().map(|field| field.selections));
    let entities = literals
        .flat_map(|literal| literal.variants.iter().map(|(_, (entity, _))| *entity))
        .chain(fields.keys().filter_map(|key| match key.entity() {
            FieldOwner::Entity(entity) => entity.wrap_some(),
            FieldOwner::EveryType => None,
        }))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(|name| {
            let definition = entity_definition(db, client, name).as_ref()?;
            let entity = match definition.keyword() {
                EntityKeyword::Entity => GraphEntity::Entity,
                EntityKeyword::Struct => GraphEntity::Struct,
                EntityKeyword::Enum => GraphEntity::Enum(variants(definition).collect()),
            };
            (name, entity).wrap_some()
        })
        .collect();
    ProjectGraph {
        entry_points,
        fields,
        entities,
    }
}

fn selected_fields(selections: &LiteralSelections) -> impl Iterator<Item = SelectableKey> {
    selections.fields.iter().map(|(_, key)| key.dereference())
}

fn entry_point<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<EntryPoint<'_>> {
    let source = literal_item(db, literal)?;
    let IsoLiteralItem::Loadable(loadable) = source.item else {
        return None;
    };
    let selected = loadable
        .selection
        .as_ref()
        .ok()
        .and_then(|selection| selection.item.selected_field())
        .map(|selection| selection.name.item.0.unchecked_conversion());
    EntryPoint {
        location: name_location(db, literal, loadable.keyword.location)?,
        selected,
        selections: loadable_selections(
            db,
            literal.client,
            source.literal.iso_literal_text.clone(),
        ),
    }
    .wrap_some()
}

fn graph_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> GraphField<'_> {
    GraphField {
        type_: field_type(db, client, key)
            .as_ref()
            .and_then(|type_| type_.as_ref().ok()),
        selections: field_selections(db, client, key),
    }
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

/// What a top-level `fn` selects.
#[memo]
fn loadable_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> LiteralSelections {
    literal_selections(db, client, iso_literal_text.reference())
}

/// What the declaration of `field` selects.
#[memo]
fn field_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> LiteralSelections {
    field_literal(db, client, field).map_or_default(|source| {
        literal_selections(db, client, source.literal.iso_literal_text.reference())
    })
}

fn literal_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: &str,
) -> LiteralSelections {
    let parsed = parsed_iso_literal(db, iso_literal_text.to_owned());
    let mut literal = LiteralSelections {
        tree: graph_selections(db, client, iso_literal_text),
        ..LiteralSelections::default()
    };
    let mut insert_variant = |selector, record: IsoType, variant| {
        if let Some(entity) = record.entity_name()
            && let Some(definition) = entity_definition(db, client, entity)
            && variants(definition).any(|declared| declared == variant)
        {
            literal.variants.insert((selector, (entity, variant)));
        }
    };
    for_each_path_with_records(parsed, |path, records| match path.item {
        Node::LoadableDeclaration(loadable) => {
            if let LoadableDeclarationParent::Selection(parent) = loadable.parent.reference() {
                let name = match parent {
                    SelectionItemParent::AliasedSelection(selection) => {
                        selection.inner.response_name().map(|name| name.item.0)
                    }
                    SelectionItemParent::Loadable(_) => None,
                };
                let nested = NestedLoadable {
                    selector: selector_of_item(parent),
                    name,
                };
                let keyword = LiteralSpan(loadable.inner.keyword.location);
                literal.loadables.insert(keyword, nested);
            }
        }
        Node::Selection(selection) => {
            let parent = selection.parent.reference();
            let name = selection.inner.name.item.0.unchecked_conversion();
            if let Ok(record) = records.item_context(db, client, parent)
                && let Some(selected) = selected_field(db, client, record.reference(), name)
            {
                literal
                    .fields
                    .insert((selector_of_item(parent), selected.field));
            }
        }
        Node::VariantSelection(selection) => {
            let parent = selection.parent.reference();
            if let Ok(record) = records.item_context(db, client, parent) {
                insert_variant(
                    selector_of_item(parent),
                    record,
                    selection.inner.name.item.0,
                );
            }
        }
        Node::MatchArm(arm) => {
            let matched = arm.parent.parent.parent.reference();
            if let ArmPattern::Variant(name) = arm.inner.pattern.item.reference()
                && let Ok(record) = records.body_context(db, client, matched)
            {
                let selector = selector(|visit| declarations_around_body(matched, visit));
                insert_variant(selector, record, name.0);
            }
        }
        _ => {}
    });
    literal
}

fn selector_of_item(parent: &SelectionItemParent<'_>) -> Selector {
    selector(|visit| declarations_around_item(parent, visit))
}

/// `visit_declarations` passes the innermost declaration first. The last one is
/// the declaration of the literal.
fn selector<'a>(
    visit_declarations: impl FnOnce(&mut dyn FnMut(SelectingDeclaration<'a>)),
) -> Selector {
    let mut declarations = Vec::new();
    visit_declarations(&mut |declaration| declarations.push(declaration));
    match declarations.as_slice() {
        [SelectingDeclaration::Loadable(loadable), _, ..] => {
            Selector::Loadable(LiteralSpan(loadable.keyword.location))
        }
        _ => Selector::Literal,
    }
}

/// The selections of a literal. The ones in a selection that does not resolve
/// do not resolve either. A selection set without a field and a `_` arm are not
/// selections of the graph, so what they contain is in the selection around
/// them.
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
    for_each_path_with_records(parsed, |path, records| {
        let item = match path.item {
            Node::LoadableDeclaration(loadable) => match loadable.parent.reference() {
                LoadableDeclarationParent::Literal(_) => None,
                LoadableDeclarationParent::Selection(parent) => {
                    let name = match parent {
                        SelectionItemParent::AliasedSelection(selection) => {
                            selection.inner.response_name().map(|name| name.item.0)
                        }
                        SelectionItemParent::Loadable(_) => None,
                    };
                    records
                        .item_context(db, client, parent)
                        .ok()
                        .map(|_| GraphSelectionItem::Loadable(name))
                }
            },
            Node::Selection(selection) => {
                let name = selection.inner.name.item.0.unchecked_conversion();
                records
                    .item_context(db, client, selection.parent.reference())
                    .ok()
                    .and_then(|record| selected_field(db, client, record.reference(), name))
                    .map(|selected| GraphSelectionItem::Field(selected.field))
            }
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
                ArmPattern::Wildcard(_) => None,
            },
            _ => None,
        };
        items.extend(item.map(|item| item.with_span(path.location)));
    });
    let literal = Span::from_usize(0, iso_literal_text.len());
    selections_in(literal, &mut items.into_iter().peekable())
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
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::Span;

    use super::{
        GraphEntity, GraphSelection, GraphSelectionItem, ProjectGraph, Selector, project_graph,
    };
    use crate::test_profile::{CLIENT, TestProfile, db_with, file, key};
    use crate::{IsographDb, LiteralSpan};

    fn project(literals: &[&str]) -> IsographDb<TestProfile> {
        db_with(&[("src/a.ts", file(literals).as_str())])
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
                };
                match selections.as_slice() {
                    [] => item,
                    selections => format!("{item} {{ {} }}", outline(selections)),
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn field_names(graph: &ProjectGraph<'_>) -> Vec<String> {
        graph
            .fields
            .keys()
            .map(|key| format!("{}.{}", key.entity(), key.selectable))
            .collect()
    }

    #[test]
    fn the_graph_has_the_fields_that_a_fn_reaches_and_resolve() {
        let db = project(&[
            "entity User",
            "field User.name to String",
            "field User.unused",
            "field Root.user to User",
            "field Root.Page { user { name, missing } }",
            "fn() => Page",
        ]);
        assert_eq!(
            field_names(project_graph(db.reference(), CLIENT).reference()),
            ["Root.Page", "Root.user", "User.name"]
        );
    }

    #[test]
    fn a_nested_fn_selects_what_is_in_it() {
        let db = project(&[
            "field Root.a",
            "field Root.b",
            "fn() => { a, load: fn() => b }",
        ]);
        let nested = Selector::Loadable(LiteralSpan(Span::new(19, 21)));
        assert_eq!(
            project_graph(db.reference(), CLIENT).entry_points[0]
                .selections
                .fields,
            [
                (Selector::Literal, key("Root", "a")),
                (nested, key("Root", "b"))
            ]
            .into()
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
            outline(
                project_graph(db.reference(), CLIENT).entry_points[0]
                    .selections
                    .tree
                    .as_slice()
            ),
            "\
                Root.end { every_type.x, every_type.x }, \
                Root.end { every_type.x, when Later { every_type.x } }, \
                every_type.x, \
                fn load { fn { Root.end { every_type.x, when Now } } }"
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
            field_names(project_graph(db.reference(), CLIENT).reference()),
            ["Root.Lineage", "Root.next"]
        );
    }

    #[test]
    fn a_member_of_a_struct_is_in_the_graph_with_its_declared_type() {
        let db = project(&[
            "struct Term { number: Number }",
            "struct Page { terms: Array<Term> }",
            "field Root.page to Page",
            "fn() => page { terms { number } }",
        ]);
        let graph = project_graph(db.reference(), CLIENT);
        assert_eq!(
            field_names(graph.reference()),
            ["Page.terms", "Root.page", "Term.number"]
        );
        assert_eq!(
            graph.fields[key("Page", "terms").reference()]
                .type_
                .map(ToString::to_string),
            "Array<Term>".to_owned().wrap_some()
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
        let some = ("Option".intern().to(), "Some".intern().to());
        let graph = project_graph(db.reference(), CLIENT);
        let selections = graph.entry_points[0].selections.reference();
        assert_eq!(
            selections.fields,
            [
                (Selector::Literal, key("Root", "maybe")),
                (Selector::Literal, key("User", "name")),
            ]
            .into()
        );
        assert_eq!(selections.variants, [(Selector::Literal, some)].into());
    }

    #[test]
    fn a_project_without_a_fn_has_an_empty_graph() {
        let db = project(&["field Root.a"]);
        assert_eq!(
            project_graph(db.reference(), CLIENT),
            ProjectGraph {
                entry_points: Vec::new(),
                fields: [].into(),
                entities: [].into(),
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
        let graph = project_graph(db.reference(), CLIENT);
        let end = "End".intern().to();
        let later = (end, "Later".intern().to());
        assert_eq!(
            graph.entry_points[0].selections.variants,
            [(Selector::Literal, later)].into()
        );
        assert_eq!(
            graph.entities[end.reference()],
            GraphEntity::Enum([later.1, "Now".intern().to()].into())
        );
    }
}
