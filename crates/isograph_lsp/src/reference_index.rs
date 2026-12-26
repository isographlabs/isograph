use std::collections::BTreeMap;

use common_lang_types::{EntityName, PluginName, RelativePathToSourceFile, VariantName};
use isograph_compiler::{
    ClientId, CompilationProfile, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralId,
    LiteralRecords, LiteralSpan, SelectableKey, for_each_path_with_records,
    iso_literal_starts_in_file, iso_literals_in_file, member_key, parsed_iso_literal,
    provided_texts, selection_key, source_file_paths, type_parameter_for_path, variable_for_path,
};
use isograph_parser::{
    EntityNameWrapperParent, IsographResolutionNode as Node, Selection, SelectionNameWrapperParent,
    ValueKeyNameWrapperParent, ValueKeyNameWrapperPath, VariableNameWrapperParent,
    VariantNameWrapperParent, VariantNameWrapperPath, VariantSelection,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::markdown::document_iso_literal;

/// What the names in a literal refer to, by the location of the name. The
/// names that the literal defines and the uses of parameters are not in it.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LiteralReferences {
    pub(crate) entities: BTreeMap<LiteralSpan, EntityName>,
    /// The names of selections and of the keys of values.
    pub(crate) selectables: BTreeMap<LiteralSpan, SelectableKey>,
    /// The enum and the name of the variant.
    pub(crate) variants: BTreeMap<LiteralSpan, (EntityName, VariantName)>,
}

impl LiteralReferences {
    pub(crate) fn selected_field(&self, selection: &Selection) -> Option<SelectableKey> {
        self.selectables
            .get(LiteralSpan(selection.name.location).reference())
            .copied()
    }

    pub(crate) fn selected_variant(
        &self,
        selection: &VariantSelection,
    ) -> Option<(EntityName, VariantName)> {
        self.variant_at(LiteralSpan(selection.name.location))
    }

    /// The variant that `name` defines or refers to.
    pub(crate) fn variant(
        &self,
        name: &VariantNameWrapperPath<'_>,
    ) -> Option<(EntityName, VariantName)> {
        match name.parent.reference() {
            VariantNameWrapperParent::Declaration(variant) => {
                let entity = variant.parent.parent.parent.inner.name.item.0;
                (entity, name.inner.0).wrap_some()
            }
            VariantNameWrapperParent::Value(value) => {
                let name = value.inner.variant.as_ref().ok()?;
                self.variant_at(LiteralSpan(name.location))
            }
            VariantNameWrapperParent::Selection(variant) => self.selected_variant(variant.inner),
            VariantNameWrapperParent::MatchArm(arm) => {
                self.variant_at(LiteralSpan(arm.inner.pattern.location))
            }
        }
    }

    fn variant_at(&self, name: LiteralSpan) -> Option<(EntityName, VariantName)> {
        self.variants.get(name.reference()).copied()
    }
}

pub(crate) type Place = (RelativePathToSourceFile, FileSpan);

#[memo]
pub(crate) fn literal_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    iso_literal_text: String,
) -> LiteralReferences {
    let parsed = parsed_iso_literal(db, iso_literal_text);
    let mut entities = BTreeMap::new();
    let mut selectables = BTreeMap::new();
    let mut variants = BTreeMap::new();
    for_each_path_with_records(parsed, |path, records| {
        let location = LiteralSpan(path.location);
        match path.item {
            Node::EntityNameWrapper(name) => {
                if let EntityNameWrapperParent::TypeAnnotation(_) = name.parent.reference()
                    && type_parameter_for_path(name.reference()).is_none()
                {
                    entities.insert(location, name.inner.0);
                }
            }
            Node::SelectionNameWrapper(name) => {
                if let SelectionNameWrapperParent::Selection(selection) = name.parent.reference()
                    && let Ok(record) =
                        records.item_context(db, client, selection.parent.reference())
                    && let name = name.inner.0.unchecked_conversion()
                    && let Ok(key) = selection_key(db, client, record.reference(), name)
                {
                    selectables.insert(location, key);
                }
            }
            Node::ValueKeyNameWrapper(name) => {
                if let ValueKeyNameWrapperParent::ObjectEntry(_) = name.parent.reference() {
                    selectables.insert(location, member_of_value_key(db, client, name.reference()));
                }
            }
            Node::VariantNameWrapper(name) => {
                if let Some(entity) =
                    enum_of_reference(db, client, name.parent.reference(), records)
                {
                    variants.insert(location, (entity, name.inner.0));
                }
            }
            _ => {}
        }
    });
    LiteralReferences {
        entities,
        selectables,
        variants,
    }
}

/// `None` when `literal` does not exist.
pub(crate) fn literal_references_by_id<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<&LiteralReferences> {
    let document = document_iso_literal(db, literal).as_ref()?;
    literal_references(db, literal.client, document.iso_literal_text.clone()).wrap_some()
}

/// The member of a struct that a declaration or a value names.
pub(crate) fn member_of_value_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: &ValueKeyNameWrapperPath<'_>,
) -> SelectableKey {
    let name = path.inner.0.unchecked_conversion();
    member_key(db, client, entity_of_value_key(path), name)
}

/// The struct whose declaration or value has the key.
pub(crate) fn entity_of_value_key(path: &ValueKeyNameWrapperPath<'_>) -> EntityName {
    match path.parent.reference() {
        ValueKeyNameWrapperParent::ObjectEntry(entry) => {
            entry.parent.parent.parent.inner.entity.item.name.item.0
        }
        ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
            key.parent.parent.parent.inner.name.item.0
        }
    }
}

/// The enum of a variant that a literal refers to. `None` for the name of a
/// variant in its declaration.
fn enum_of_reference<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &VariantNameWrapperParent<'_>,
    records: &mut LiteralRecords,
) -> Option<EntityName> {
    match parent {
        VariantNameWrapperParent::Declaration(_) => None,
        VariantNameWrapperParent::Value(value) => value.inner.entity.item.name.item.0.wrap_some(),
        VariantNameWrapperParent::Selection(variant) => records
            .item_context(db, client, variant.parent.reference())
            .ok()?
            .entity_name(),
        VariantNameWrapperParent::MatchArm(arm) => records
            .body_context(db, client, arm.parent.parent.parent.reference())
            .ok()?
            .entity_name(),
    }
}

pub(crate) fn project_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<
    Item = (
        RelativePathToSourceFile,
        IsoLiteralStartIndex,
        &LiteralReferences,
    ),
> {
    source_file_paths(db, client).iter().flat_map(move |path| {
        let path = path.dereference();
        let literals = iso_literals_in_file(db, client, path).iter().flatten();
        let starts = iso_literal_starts_in_file(db, client, path)
            .iter()
            .flatten();
        literals.zip(starts).map(move |(literal, start)| {
            let references = literal_references(db, client, literal.iso_literal_text.clone());
            (path, start.dereference(), references)
        })
    })
}

/// What each provided declaration refers to, with its plugin and its text.
pub(crate) fn plugin_references<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (PluginName, &str, &LiteralReferences)> {
    provided_texts(db, client).map(move |(id, text)| {
        let references = literal_references(db, client, text.to_owned());
        (id.plugin, text, references)
    })
}

#[memo]
pub(crate) fn entity_uses<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Vec<Place> {
    uses_in_project(db, client, name, |references| {
        references.entities.reference()
    })
}

#[memo]
pub(crate) fn selectable_uses<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Vec<Place> {
    uses_in_project(db, client, field, |references| {
        references.selectables.reference()
    })
}

#[memo]
pub(crate) fn variant_uses<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> Vec<Place> {
    uses_in_project(db, client, (entity, name), |references| {
        references.variants.reference()
    })
}

/// The plugin of the first provided declaration that refers to `target`. `list`
/// returns the names of one kind.
pub(crate) fn plugin_that_uses<TProfile: CompilationProfile, T: PartialEq>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: T,
    list: impl Fn(&LiteralReferences) -> &BTreeMap<LiteralSpan, T>,
) -> Option<PluginName> {
    plugin_references(db, client)
        .find(|(_, _, references)| list(references).values().any(|name| *name == target))
        .map(|(plugin, _, _)| plugin)
}

/// `list` returns the names of one kind.
fn uses_in_project<TProfile: CompilationProfile, T: PartialEq>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    target: T,
    list: impl Fn(&LiteralReferences) -> &BTreeMap<LiteralSpan, T>,
) -> Vec<Place> {
    let target = target.reference();
    project_references(db, client)
        .flat_map(|(path, start, references)| {
            list(references)
                .iter()
                .filter(move |(_, name)| name.dereference() == target)
                .map(move |(location, _)| (path, location.in_file(start)))
        })
        .collect::<Vec<_>>()
}

/// The uses of the type parameter that `literal` defines at `parameter`.
/// `None` when `literal` does not exist.
pub(crate) fn type_parameter_uses<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    parameter: LiteralSpan,
) -> Option<Vec<Place>> {
    uses_in_literal(db, literal, |node| {
        matches!(node, Node::EntityNameWrapper(name)
            if type_parameter_for_path(name)
                .is_some_and(|found| found.location == parameter.0))
    })
}

/// The uses of the variable that `literal` defines at `variable`. `None` when
/// `literal` does not exist.
pub(crate) fn variable_uses<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    variable: LiteralSpan,
) -> Option<Vec<Place>> {
    uses_in_literal(db, literal, |node| {
        matches!(node, Node::VariableNameWrapper(name)
            if matches!(name.parent, VariableNameWrapperParent::Usage(_))
                && variable_for_path(name)
                    .is_some_and(|found| found.name.location == variable.0))
    })
}

fn uses_in_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    refers: impl Fn(&Node<'_>) -> bool,
) -> Option<Vec<Place>> {
    let document = document_iso_literal(db, literal).as_ref()?;
    let parsed = parsed_iso_literal(db, document.iso_literal_text.clone());
    let start = document.iso_literal_start_index;
    let mut uses = Vec::new();
    parsed.for_each_path(|path| {
        if refers(path.item.reference()) {
            uses.push((literal.path, LiteralSpan(path.location).in_file(start)));
        }
    });
    uses.wrap_some()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use common_lang_types::{EntityName, SelectableName};
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::Span;

    use super::{
        LiteralReferences, entity_uses, literal_references, selectable_uses, type_parameter_uses,
        variable_uses,
    };
    use crate::test_profile::{TestProfile, db_with, source_path};
    use isograph_compiler::{
        ClientId, FileSpan, IsographDb, LiteralId, LiteralSpan, SelectableKey,
    };

    const CLIENT: ClientId = ClientId(1);
    const PET: &str = "iso(`entity Pet`)";
    const OWNER: &str = "iso(`field Pet.owner to Pet { id }`)";

    fn db(files: &[&str]) -> IsographDb<TestProfile> {
        let names = (0..files.len())
            .map(|index| format!("src/{index}.ts"))
            .collect::<Vec<_>>();
        let files = names
            .iter()
            .map(String::as_str)
            .zip(files.iter().copied())
            .collect::<Vec<_>>();
        db_with(files.as_slice())
    }

    /// The literal of the standalone file `src/x.iso`.
    fn literal() -> LiteralId {
        LiteralId {
            client: CLIENT,
            path: source_path("src/x.iso"),
            index: 0,
        }
    }

    fn references<'a>(db: &'a IsographDb<TestProfile>, literal: &str) -> &'a LiteralReferences {
        literal_references(db, CLIENT, literal.to_owned())
    }

    /// The types that `literal` refers to, in source order.
    fn entities(literal: &str) -> Vec<String> {
        references(db(&[]).reference(), literal)
            .entities
            .values()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
    }

    /// The fields that `literal` refers to in a project with `files`, in source
    /// order.
    fn selectables(files: &[&str], literal: &str) -> Vec<String> {
        references(db(files).reference(), literal)
            .selectables
            .values()
            .map(|field| format!("{}.{}", field.entity(), field.selectable))
            .collect::<Vec<_>>()
    }

    /// The variants that `literal` refers to in a project with `files`, in
    /// source order.
    fn variants(files: &[&str], literal: &str) -> Vec<String> {
        references(db(files).reference(), literal)
            .variants
            .values()
            .map(|(entity, name)| format!("{entity}.{name}"))
            .collect::<Vec<_>>()
    }

    #[test]
    fn a_type_annotation_refers_to_a_type_and_a_declaration_does_not() {
        assert_eq!(entities("entity Pet"), Vec::<String>::new());
        assert_eq!(
            entities("field Pet.x(id: ID, ids: Key) to Owner"),
            ["Pet", "ID", "Key", "Owner"]
        );
    }

    #[test]
    fn an_anonymous_field_selects_from_root() {
        assert_eq!(selectables(&[], "fn() => Home"), ["Root.Home"]);
    }

    #[test]
    fn the_uses_in_a_project_have_locations_in_their_files() {
        let contents = "iso(`entity Pet`)\niso(`field Pet.x { id }`)";
        let db = db_with(&[("src/x.ts", contents)]);
        let place = |text: &str, length: usize| {
            let start = contents.find(text).expect("the fixture contains the text");
            let span = FileSpan(Span::from_usize(start, start + length));
            [(source_path("src/x.ts"), span)]
        };
        let pet = "Pet".intern().to::<EntityName>();
        assert_eq!(
            entity_uses(db.reference(), CLIENT, pet).as_slice(),
            place("Pet.x", 3)
        );
        let id = SelectableKey::bare(pet, "id".intern().to());
        assert_eq!(
            selectable_uses(db.reference(), CLIENT, id).as_slice(),
            place("id", 2)
        );
    }

    #[test]
    fn match_arguments_refer_to_the_enclosing_fields_variables() {
        let text = "field Pet.page(n: Number) { match owner { Some => { pick(n) } } }";
        let db = db_with(&[("src/x.iso", text)]);
        let at = |pattern: &str| {
            let start = text.find(pattern).expect("the fixture contains `n` twice");
            Span::from_usize(start, start + 1)
        };
        assert_eq!(
            variable_uses(db.reference(), literal(), LiteralSpan(at("n:"))),
            [(source_path("src/x.iso"), FileSpan(at("n)")))]
                .to_vec()
                .wrap_some()
        );
    }

    #[test]
    fn references_follow_nested_match_arms_to_their_declared_payloads() {
        let schema =
            "iso(`field String.result to Option<Result<String, Number>>`) iso(`field String.size`)";
        let literal =
            "field String.page { match result { Some => match { Ok => { size } }, _ => {} } }";
        assert_eq!(
            selectables(&[schema], literal),
            ["String.result", "String.size"]
        );
        assert_eq!(variants(&[schema], literal), ["Option.Some", "Result.Ok"]);
    }

    #[test]
    fn selections_resolve_top_down_through_pointers() {
        assert_eq!(
            selectables(
                &[PET, OWNER],
                "field Pet.x { owner { n: fullName, bogus } }"
            ),
            ["Pet.owner", "Pet.fullName", "Pet.bogus"]
        );
    }

    #[test]
    fn parameters_still_resolve_under_an_unknown_field() {
        let text = "field Pet.x<T>(arg: T) { unknown { name<T>(arg) } }";
        let db = db_with(&[("src/x.iso", text)]);
        let spans = |name: &str| {
            text.match_indices(name)
                .map(|(start, _)| Span::from_usize(start, start + name.len()))
                .collect::<Vec<_>>()
        };
        let places = |uses: &[Span]| {
            uses.iter()
                .map(|span| (source_path("src/x.iso"), FileSpan(span.dereference())))
                .collect::<Vec<_>>()
                .wrap_some()
        };
        let types = spans("T");
        assert_eq!(
            type_parameter_uses(db.reference(), literal(), LiteralSpan(types[0])),
            places(&types[1..])
        );
        let variables = spans("arg");
        assert_eq!(
            variable_uses(db.reference(), literal(), LiteralSpan(variables[0])),
            places(&variables[1..])
        );
    }

    #[test]
    fn a_failed_lookup_stops_its_branch_and_not_its_siblings() {
        let files = [
            PET,
            "iso(`field Pet.plain { id }`)",
            "iso(`field Pet.lost to Gone { id }`)",
        ];
        assert_eq!(
            selectables(
                &files,
                "field Pet.x { plain { a }, lost { b }, missing { c }, id }"
            ),
            ["Pet.plain", "Pet.lost", "Pet.missing", "Pet.id"]
        );
        assert_eq!(
            selectables(&files, "field Gone.y { z }"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn variant_aliases_are_not_references_and_siblings_use_their_own_payloads() {
        let literal = "field Result<String, Number>.page { left: when Ok { item }, right: when Err { item } }";
        assert_eq!(variants(&[], literal), ["Result.Ok", "Result.Err"]);
        assert_eq!(selectables(&[], literal), ["String.item", "Number.item"]);
    }

    #[test]
    fn a_key_in_a_value_and_a_selection_refer_to_the_same_member() {
        let edge = "iso(`struct Edge<T> { node: T }`)";
        let literal = "field Edge<Pet>.page(pet: Pet) { node, page(Edge<Pet> { node: pet }) }";
        let db = db(&[PET, edge]);
        let node = "node".intern().to::<SelectableName>();
        let selectables = references(db.reference(), literal).selectables.values();
        let nodes = selectables
            .filter(|field| field.selectable == node)
            .collect::<Vec<_>>();
        let [selected, constructed] = nodes.as_slice() else {
            panic!("the literal has two references to `node`");
        };
        assert_eq!(selected, constructed);
    }

    #[test]
    fn a_duplicated_parent_entity_does_not_stop_the_selection_walk() {
        assert_eq!(selectables(&[PET, PET], "field Pet.x { id }"), ["Pet.id"]);
    }

    #[test]
    fn a_literal_with_parse_errors_contributes_what_it_parsed() {
        assert_eq!(entities("field Pet.x to"), ["Pet"]);
        assert_eq!(selectables(&[PET], "field Pet.x { a, ) }"), ["Pet.a"]);
    }

    #[test]
    fn a_literal_without_a_declaration_has_no_references() {
        for literal in ["fieldd Pet.x { id }", "field Pet.", "", "  "] {
            assert_eq!(
                references(db(&[PET]).reference(), literal),
                &LiteralReferences {
                    entities: BTreeMap::new(),
                    selectables: BTreeMap::new(),
                    variants: BTreeMap::new(),
                },
                "{literal:?}"
            );
        }
    }

    #[test]
    fn the_types_in_the_body_of_a_type_are_references_in_source_order() {
        assert_eq!(entities("struct W(Cursor)"), ["Cursor"]);
        assert_eq!(entities("struct E(5)"), Vec::<String>::new());
        assert_eq!(
            entities("struct Page { next: Cursor, count: Number }"),
            ["Cursor", "Number"]
        );
        assert_eq!(
            entities("enum Position { At(Cursor), First, Bad(5), After(Number) }"),
            ["Cursor", "Number"]
        );
    }
}
