use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, DefinitionLocation, IsographDb, LiteralId, LiteralSpan,
    SourceDirective, entity_definition_locations, introducing_type_and_name_location,
    selectable_definition_locations, selectable_for_selectable_name_path, type_parameter_for_path,
    variable_for_path, variant_definitions, written_source,
};
use isograph_parser::{
    EntityNameWrapperParent, IsographResolutionNode as Node, SelectionItem,
    SelectionNameWrapperParent, ValueKeyNameWrapperParent, ValueKeyNameWrapperPath,
    VariantNameWrapperParent, VariantNameWrapperPath,
};
use prelude::Postfix;

use crate::hover::{file_span_of_literal_span, resolved_position_at_lsp_position};
use crate::reference_index::{literal_references_by_id, member_of_value_key};

#[derive(Debug, PartialEq)]
pub enum DefinitionTarget<'a> {
    Source(SourceDirective<'a>),
    Definitions(Vec<DefinitionLocation>),
}

pub fn definition_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> DefinitionTarget<'_> {
    let Some((literal, node, _)) = resolved_position_at_lsp_position(db, client, path, position)
    else {
        return DefinitionTarget::Definitions(Vec::new());
    };
    match source_of_declared_name(node.reference()) {
        Some(source) => DefinitionTarget::Source(source),
        None => DefinitionTarget::Definitions(
            definitions_of_name(db, literal, node.reference()).unwrap_or_default(),
        ),
    }
}

fn source_of_declared_name<'a>(node: &Node<'a>) -> Option<SourceDirective<'a>> {
    let directives = match node {
        Node::EntityNameWrapper(name) => match name.parent.reference() {
            EntityNameWrapperParent::EntityDeclaration(declaration) => {
                declaration.inner.directive_set.as_ref()
            }
            EntityNameWrapperParent::TypeAnnotation(_)
            | EntityNameWrapperParent::TargetType(_)
            | EntityNameWrapperParent::Unwrap(_) => None,
        },
        Node::SelectableNameWrapper(name) => name.parent.inner.directive_set.as_ref(),
        Node::VariantNameWrapper(name) => match name.parent.reference() {
            VariantNameWrapperParent::Declaration(variant) => variant.inner.directive_set.as_ref(),
            VariantNameWrapperParent::Value(_)
            | VariantNameWrapperParent::MatchArm(_)
            | VariantNameWrapperParent::Selection(_) => None,
        },
        _ => None,
    };
    written_source(directives)
}

fn definitions_of_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    node: &Node<'_>,
) -> Option<Vec<DefinitionLocation>> {
    let client = literal.client;
    let references = || literal_references_by_id(db, literal);
    let in_literal = |name| {
        definition_in_literal(db, literal, name)
            .wrap_vec()
            .wrap_some()
    };
    let of_field = |field| selectable_definition_locations(db, client, field).collect::<Vec<_>>();
    let of_variant = |(entity, name)| {
        variant_definitions(db, client, entity, name)
            .flatten()
            .collect::<Vec<_>>()
    };
    match node {
        Node::EntityNameWrapper(name) => match type_parameter_for_path(name) {
            Some(parameter) => in_literal(LiteralSpan(parameter.location)),
            None => entity_definition_locations(db, client, name.inner.0)
                .flatten()
                .collect::<Vec<_>>()
                .wrap_some(),
        },
        Node::TypeParameterNameWrapper(name) => {
            in_literal(LiteralSpan(name.parent.inner.item.location))
        }
        Node::VariableNameWrapper(name) => {
            in_literal(LiteralSpan(variable_for_path(name)?.name.location))
        }
        Node::LayerNameWrapper(name) => in_literal(introducing_type_and_name_location(name)?.1),
        Node::SelectableNameWrapper(name) => {
            match selectable_for_selectable_name_path(db, client, name) {
                Ok(field) => of_field(field).wrap_some(),
                Err(_) => in_literal(LiteralSpan(name.parent.inner.name.location)),
            }
        }
        Node::ValueKeyNameWrapper(name) => {
            let mut definitions = of_field(member_of_value_key(db, client, name));
            add_declaration(&mut definitions, declared_value_key(db, literal, name));
            definitions.wrap_some()
        }
        Node::SelectionNameWrapper(name) => match name.parent.reference() {
            SelectionNameWrapperParent::Selection(selection) => {
                references()?.selected_field(selection.inner).map(of_field)
            }
            SelectionNameWrapperParent::AliasedSelection(selection) => {
                match selection.inner.item.item.reference() {
                    SelectionItem::SelectionSet(_) | SelectionItem::UnwrappedSelectionSet(_) => {
                        None
                    }
                    item @ (SelectionItem::Field(_) | SelectionItem::Loadable(_)) => references()?
                        .selected_field(item.selected_field()?)
                        .map(of_field),
                    SelectionItem::Variant(variant) => {
                        references()?.selected_variant(variant).map(of_variant)
                    }
                }
            }
        },
        Node::VariantNameWrapper(name) => {
            let mut definitions = references()?.variant(name).map(of_variant)?;
            add_declaration(&mut definitions, declared_variant(db, literal, name));
            definitions.wrap_some()
        }
        _ => None,
    }
}

pub(crate) fn add_declaration(
    definitions: &mut Vec<DefinitionLocation>,
    declaration: Option<DefinitionLocation>,
) {
    if let Some(declaration) = declaration
        && !definitions.contains(declaration.reference())
    {
        definitions.push(declaration);
    }
}

pub(crate) fn declared_value_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: &ValueKeyNameWrapperPath<'_>,
) -> Option<DefinitionLocation> {
    match name.parent.reference() {
        ValueKeyNameWrapperParent::RecordKeyDeclaration(key) => {
            definition_in_literal(db, literal, LiteralSpan(key.inner.key.location)).wrap_some()
        }
        ValueKeyNameWrapperParent::ObjectEntry(_) => None,
    }
}

pub(crate) fn declared_variant<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: &VariantNameWrapperPath<'_>,
) -> Option<DefinitionLocation> {
    match name.parent.reference() {
        VariantNameWrapperParent::Declaration(variant) => {
            definition_in_literal(db, literal, LiteralSpan(variant.inner.name.location)).wrap_some()
        }
        VariantNameWrapperParent::Value(_)
        | VariantNameWrapperParent::MatchArm(_)
        | VariantNameWrapperParent::Selection(_) => None,
    }
}

pub(crate) fn definition_in_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: LiteralSpan,
) -> DefinitionLocation {
    DefinitionLocation {
        path: literal.path,
        span: file_span_of_literal_span(db, literal, name),
    }
}

#[cfg(test)]
mod tests {
    use isograph_compiler::{
        ClientId, ConfigFile, ConfigText, DefinitionLocation, FileSpan, IsographDb, SourceDirective,
    };
    use lsp_types::Position;
    use pico::Database;
    use prelude::Postfix;
    use span::Span;

    use super::{DefinitionTarget, definition_at_lsp_position};
    use crate::lsp_test_profile::{
        SILLY_TEXT, TestProfile, client, db_with, db_with_silly_plugin, hover_text, source_path,
    };
    use crate::{ReferencesUnderCursor, references_at_lsp_position};

    const PET: &str = "iso(`entity Pet`)";
    const FULL_NAME: &str = "iso(`field Pet.fullName => { id }`)";

    fn position_of(contents: &str, needle: &str) -> Position {
        Position::new(
            0,
            contents
                .find(needle)
                .expect("the fixture contains the needle") as u32,
        )
    }

    fn definition(
        db: &IsographDb<TestProfile>,
        file: &str,
        position: Position,
    ) -> Vec<DefinitionLocation> {
        match definition_at_lsp_position(db, client(), source_path(file), position) {
            DefinitionTarget::Definitions(definitions) => definitions,
            DefinitionTarget::Source(source) => panic!("the name has the source {source:?}"),
        }
    }

    fn located(file: &str, contents: &str, needle: &str) -> DefinitionLocation {
        let start = contents
            .find(needle)
            .expect("the fixture contains the needle");
        DefinitionLocation {
            path: source_path(file),
            span: FileSpan(Span::from_usize(start, start + needle.len())),
        }
    }

    #[test]
    fn a_name_of_a_member_and_a_field_leads_to_every_definition() {
        let field = "iso(`field Term.number`)";
        let model = "iso(`struct Term { number: Number, number: String }`)";
        let page = "iso(`field Term.page => { number }`)";
        let db = db_with(&[
            ("src/field.ts", field),
            ("src/model.ts", model),
            ("src/page.ts", page),
        ]);
        let found = definition(db.reference(), "src/page.ts", position_of(page, "number"))
            .into_iter()
            .map(|name| (name.path, name.span.0.start as usize))
            .collect::<Vec<_>>();
        let expected = [("src/field.ts", field), ("src/model.ts", model)]
            .into_iter()
            .flat_map(|(file, contents)| {
                contents
                    .match_indices("number")
                    .map(move |(start, _)| (source_path(file), start))
            })
            .collect::<Vec<_>>();
        assert_eq!(found, expected);
    }

    #[test]
    fn a_declaration_with_an_undefined_type_still_leads_to_its_source() {
        let model = "iso(`struct User @source(\"a\", Option.None) { id: Missing }`)";
        let db = db_with(&[("src/model.ts", model)]);
        assert_eq!(
            definition_at_lsp_position(
                db.reference(),
                client(),
                source_path("src/model.ts"),
                position_of(model, "User")
            ),
            DefinitionTarget::Source(SourceDirective {
                file: "a",
                position: None,
            })
        );
    }

    #[test]
    fn a_nested_arm_resolves_on_the_outer_variants_payload() {
        let schema = "iso(`enum Mode { Off, On }`) iso(`field String.mode to Option<Mode>`)";
        let usage =
            "iso(`field String.page => { match mode { Some => match { Off => {}, _ => {} } } }`)";
        let db = db_with(&[("src/m.ts", schema), ("src/p.ts", usage)]);
        let position = position_of(usage, "Off");
        assert_eq!(
            definition(db.reference(), "src/p.ts", position),
            located("src/m.ts", schema, "Off").wrap_vec()
        );
        assert_eq!(
            hover_text(db.reference(), "src/p.ts", position).as_deref(),
            "variant **Off** of `Mode`".wrap_some()
        );
        assert_eq!(
            hover_text(db.reference(), "src/p.ts", position_of(usage, "_")).as_deref(),
            "This arm handles every variant without a named arm.".wrap_some()
        );
    }

    #[test]
    fn a_variant_alias_and_name_lead_to_the_same_member() {
        let declaration = "iso(`enum Mode { Off, On }`)";
        let usage = "iso(`field Mode.page => { hidden: when Off {} }`)";
        let db = db_with(&[("src/m.ts", declaration), ("src/p.ts", usage)]);
        for name in ["hidden", "Off"] {
            assert_eq!(
                definition(db.reference(), "src/p.ts", position_of(usage, name)),
                located("src/m.ts", declaration, "Off").wrap_vec()
            );
        }
        let Some(ReferencesUnderCursor::Target(found)) = references_at_lsp_position(
            db.reference(),
            client(),
            source_path("src/m.ts"),
            position_of(declaration, "Off"),
        ) else {
            panic!("Off is selected in the page")
        };
        assert_eq!(
            found.references[source_path("src/p.ts").reference()],
            [lsp_types::Range::new(
                position_of(usage, "Off"),
                position_of(usage, " {}"),
            )]
        );
    }

    #[test]
    fn a_variant_without_braces_still_goes_to_its_definition() {
        let declaration = "iso(`enum Mode { Off }`)";
        let usage = "iso(`field Mode.page => { when Off }`)";
        let db = db_with(&[("src/m.ts", declaration), ("src/p.ts", usage)]);
        assert_eq!(
            definition(db.reference(), "src/p.ts", position_of(usage, "Off")),
            located("src/m.ts", declaration, "Off").wrap_vec()
        );
    }

    #[test]
    fn a_selection_resolves_to_a_field_declared_in_another_file() {
        let selecting = "iso(`field Pet.x => { fullName }`)";
        let db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/fullName.ts", FULL_NAME),
            ("src/x.ts", selecting),
        ]);
        let at = position_of(selecting, "fullName");
        assert_eq!(
            hover_text(&db, "src/x.ts", at),
            "field **Pet.fullName**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(&db, "src/x.ts", at),
            located("src/fullName.ts", FULL_NAME, "fullName").wrap_vec()
        );
        let pet = position_of(selecting, "Pet");
        assert_eq!(
            hover_text(&db, "src/x.ts", pet),
            "entity **Pet**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(&db, "src/x.ts", pet),
            located("src/Pet.ts", PET, "Pet").wrap_vec()
        );
    }

    #[test]
    fn a_field_of_a_plugin_has_a_hover_text_and_a_definition() {
        let selecting = "iso(`field Root.x => { silly(\"loud\") }`)";
        let db = db_with_silly_plugin(&[("src/x.ts", selecting)]);
        let at = position_of(selecting, "silly");
        assert_eq!(
            hover_text(&db, "src/x.ts", at).as_deref(),
            "`field Root.silly(text: String) to String`\n\nThe *silly* text.\n\n`text`: What it says."
                .wrap_some()
        );
        assert_eq!(
            hover_text(&db, "src/x.ts", position_of(selecting, "loud")).as_deref(),
            "`String`\n\nparameter of `Root.silly`: `text: String`\n\nWhat it says.".wrap_some()
        );
        assert_eq!(
            definition(&db, "src/x.ts", at),
            [located("silly.txt", SILLY_TEXT, "silly")]
        );
    }

    #[test]
    fn an_entity_of_a_plugin_has_a_hover_text_and_a_definition() {
        let text = "iso(`field SillyPet.x => { name }`)";
        let db = db_with_silly_plugin(&[("src/x.ts", text)]);
        for (name, expected) in [
            ("SillyPet", "struct **SillyPet**\n\nA pet of the plugin."),
            (
                "name",
                "field **SillyPet.name**: **String**\n\nWhat it is called.",
            ),
        ] {
            let at = position_of(text, name);
            assert_eq!(
                hover_text(&db, "src/x.ts", at).as_deref(),
                expected.wrap_some()
            );
            assert_eq!(
                definition(&db, "src/x.ts", at),
                [located("silly.txt", SILLY_TEXT, name)]
            );
        }
    }

    #[test]
    fn a_variant_of_a_plugin_has_a_hover_text() {
        let text = "iso(`field SillyMood.x => { when Hungry {} }`)";
        let db = db_with_silly_plugin(&[("src/x.ts", text)]);
        assert_eq!(
            hover_text(&db, "src/x.ts", position_of(text, "Hungry")).as_deref(),
            "variant **Hungry** of `SillyMood`, with a payload of type `String`\n\nIt wants something."
                .wrap_some()
        );
    }

    #[test]
    fn a_name_that_a_plugin_and_a_literal_define_leads_to_both() {
        let text = "iso(`entity SillyPet`) iso(`field Root.silly`)";
        let db = db_with_silly_plugin(&[("src/x.ts", text)]);
        for name in ["SillyPet", "silly"] {
            assert_eq!(
                definition(&db, "src/x.ts", position_of(text, name)),
                [
                    located("silly.txt", SILLY_TEXT, name),
                    located("src/x.ts", text, name)
                ]
            );
        }
    }

    #[test]
    fn a_nested_selection_selects_on_the_target_of_its_parent() {
        let owner = "iso(`field Pet.owner to User @description(\"The owner\")`)";
        let name = "iso(`field User.name`)";
        let usage = "iso(`field Pet.x => { owner { name } }`)";
        let db = db_with(&[
            ("src/types.ts", "iso(`entity Pet`) iso(`entity User`)"),
            ("src/owner.ts", owner),
            ("src/name.ts", name),
            ("src/x.ts", usage),
        ]);
        assert_eq!(
            definition(db.reference(), "src/x.ts", position_of(usage, "name")),
            located("src/name.ts", name, "name").wrap_vec()
        );
        assert_eq!(
            hover_text(db.reference(), "src/x.ts", position_of(usage, "owner")).as_deref(),
            "field **Pet.owner**: **User**\n\nThe owner".wrap_some()
        );
    }

    #[test]
    fn a_selection_set_under_a_field_without_a_target_resolves_nothing() {
        let plain = "iso(`field Pet.plain @description(\"No target\")`)";
        let selecting = "iso(`field Pet.x => { plain { id } }`)";
        let db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/id.ts", "iso(`field Pet.id`)"),
            ("src/plain.ts", plain),
            ("src/x.ts", selecting),
        ]);
        let id = position_of(selecting, "id");
        assert_eq!(hover_text(&db, "src/x.ts", id), None);
        assert_eq!(definition(&db, "src/x.ts", id), vec![]);
        assert_eq!(
            hover_text(&db, "src/x.ts", position_of(selecting, "plain")),
            "field **Pet.plain**\n\nNo target".to_owned().wrap_some()
        );
    }

    #[test]
    fn a_duplicated_entity_has_every_definition_in_source_order() {
        let selecting = "iso(`field Pet.x => { id }`)";
        let twice = "iso(`entity Pet`) iso(`entity Pet`)";
        let second_in_twice = DefinitionLocation {
            path: source_path("src/Pet.ts"),
            span: FileSpan(Span::from_usize(
                twice.rfind("Pet").expect("the fixture names Pet twice"),
                twice.len() - 2,
            )),
        };
        for (files, definitions) in [
            (
                vec![
                    ("src/Pet2.ts", PET),
                    ("src/x.ts", selecting),
                    ("src/Pet.ts", PET),
                ],
                vec![
                    located("src/Pet.ts", PET, "Pet"),
                    located("src/Pet2.ts", PET, "Pet"),
                ],
            ),
            (
                vec![("src/Pet.ts", twice), ("src/x.ts", selecting)],
                vec![located("src/Pet.ts", twice, "Pet"), second_in_twice],
            ),
        ] {
            let db = db_with(&files);
            let pet = position_of(selecting, "Pet");
            assert_eq!(
                hover_text(&db, "src/x.ts", pet),
                "entity **Pet**".to_owned().wrap_some(),
                "{files:?}"
            );
            assert_eq!(definition(&db, "src/x.ts", pet), definitions, "{files:?}");
        }
    }

    #[test]
    fn hover_on_a_declared_type_describes_that_declaration() {
        let text = "iso(`struct E(Number) @description(\"first\")`) \
                    iso(`enum E @description(\"second\") { P }`) \
                    iso(`struct String(Number)`)";
        let db = db_with(&[("src/a.ts", text)]);
        for (name, expected) in [
            ("E @description(\"second", "enum **E**\n\nsecond"),
            ("String", "struct **String**"),
        ] {
            assert_eq!(
                hover_text(&db, "src/a.ts", position_of(text, name)).as_deref(),
                expected.wrap_some()
            );
        }
    }

    #[test]
    fn a_duplicated_field_has_every_definition_but_only_the_first_hover() {
        let first = "iso(`field Root.name to String`)";
        let later = "iso(`field Root.name to Number`)";
        let usage = "iso(`fn() => name`)";
        let db = db_with(&[
            ("src/b.ts", later),
            ("src/a.ts", first),
            ("src/x.ts", usage),
        ]);
        let at = position_of(usage, "name");
        assert_eq!(
            definition(db.reference(), "src/x.ts", at),
            vec![
                located("src/a.ts", first, "name"),
                located("src/b.ts", later, "name")
            ]
        );
        assert_eq!(
            hover_text(db.reference(), "src/x.ts", at).as_deref(),
            "field **Root.name**: **String**".wrap_some()
        );
    }

    #[test]
    fn a_member_of_a_later_definition_is_found_only_from_its_declaration() {
        let first = "iso(`struct A { x: Number }`) iso(`enum E { P }`)";
        let later = "iso(`struct A { x: String, y: Number }`) iso(`enum E { P, Q }`)";
        let usage = "iso(`field Root.g => { f(A { x: 1, y: 1 }, E.P, E.Q) }`)";
        let db = db_with(&[
            ("src/a.ts", first),
            ("src/b.ts", later),
            ("src/x.ts", usage),
        ]);
        for (name, defined) in [("x:", true), ("P", true), ("y", false), ("Q", false)] {
            let member = &name[..1];
            let located_in = |file, text: &str| {
                let start = text.find(name).expect("the fixture contains the name");
                DefinitionLocation {
                    path: source_path(file),
                    span: FileSpan(Span::from_usize(start, start + member.len())),
                }
            };
            let mut expected = Vec::new();
            if defined {
                expected.push(located_in("src/a.ts", first));
            }
            assert_eq!(
                definition(&db, "src/x.ts", position_of(usage, name)),
                expected,
                "{member}"
            );
            expected.push(located_in("src/b.ts", later));
            let declaration = position_of(later, name);
            assert_eq!(
                definition(&db, "src/b.ts", declaration),
                expected,
                "{member}"
            );
            let Some(ReferencesUnderCursor::Target(found)) =
                references_at_lsp_position(&db, client(), source_path("src/b.ts"), declaration)
            else {
                panic!("the declaration of {member} finds itself")
            };
            assert_eq!(found.declarations, expected, "{member}");
            assert_eq!(!found.references.is_empty(), defined, "{member}");
        }
    }

    #[test]
    fn a_broken_literal_elsewhere_does_not_change_a_lookup() {
        let selecting = "iso(`field Pet.x => { fullName }`)";
        let files = [
            ("src/Pet.ts", PET),
            ("src/fullName.ts", FULL_NAME),
            ("src/x.ts", selecting),
        ];
        let clean = db_with(&files);
        let broken = db_with(
            &[
                files.as_slice(),
                &[("src/broken.ts", "iso(`field Pet.y => { ) }`)")],
            ]
            .concat(),
        );
        for needle in ["fullName", "Pet"] {
            let at = position_of(selecting, needle);
            assert!(hover_text(&clean, "src/x.ts", at).is_some());
            assert_eq!(
                hover_text(&broken, "src/x.ts", at),
                hover_text(&clean, "src/x.ts", at)
            );
            assert_eq!(
                definition(&broken, "src/x.ts", at),
                definition(&clean, "src/x.ts", at)
            );
        }
    }

    #[test]
    fn a_literal_with_parse_errors_contributes_what_it_parsed() {
        let broken = "iso(`field Root.fullName => { ) }`)";
        let usage = "iso(`fn() => fullName`)";
        let db = db_with(&[("src/fullName.ts", broken), ("src/use.ts", usage)]);
        assert_eq!(
            definition(db.reference(), "src/use.ts", position_of(usage, "fullName")),
            located("src/fullName.ts", broken, "fullName").wrap_vec()
        );
    }

    #[test]
    fn a_clients_buffer_counts_for_that_client_only() {
        let usage = "iso(`fn() => name`)";
        let field = "iso(`field Root.name`)";
        let mut db = db_with(&[("src/use.ts", usage)]);
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":["src/**"]}"#.to_owned(),
        )));
        db.set_editor_buffer(client(), source_path("src/name.ts"), field.to_owned());
        let at = position_of(usage, "name");
        assert_eq!(
            definition(db.reference(), "src/use.ts", at),
            located("src/name.ts", field, "name").wrap_vec()
        );
        assert_eq!(
            definition_at_lsp_position(db.reference(), ClientId(2), source_path("src/use.ts"), at),
            DefinitionTarget::Definitions(Vec::new())
        );
    }

    #[test]
    fn a_file_that_is_not_a_source_file_contributes_nothing() {
        let usage = "iso(`field Pet.name`)";
        let mut db = db_with(&[("src/use.ts", usage)]);
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":["src/**"]}"#.to_owned(),
        )));
        db.insert_disk_file(source_path("other/Pet.ts"), PET.to_owned());
        db.set_editor_buffer(client(), source_path("other/Open.ts"), PET.to_owned());
        assert!(definition(db.reference(), "src/use.ts", position_of(usage, "Pet")).is_empty());
    }

    #[test]
    fn a_type_in_a_payload_hovers_as_its_struct_and_leads_to_every_declaration() {
        let structs = "iso(`struct Cursor(String)`) iso(`struct W(Cursor)`)";
        let later = "iso(`entity Cursor`)";
        let db = db_with(&[("src/a.ts", structs), ("src/z.ts", later)]);
        let at = Position::new(
            0,
            structs.rfind("Cursor").expect("the fixture names Cursor") as u32,
        );
        assert_eq!(
            hover_text(db.reference(), "src/a.ts", at),
            "struct **Cursor**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(db.reference(), "src/a.ts", at),
            vec![
                located("src/a.ts", structs, "Cursor"),
                located("src/z.ts", later, "Cursor"),
            ]
        );
    }

    #[test]
    fn a_built_in_entity_leads_to_its_declaration_and_then_to_later_ones() {
        let (_, built_ins) = isograph_compiler::built_ins_file();
        for (name, hover) in [
            (
                "Option",
                "enum **Option**\n\nA value that can be missing. It is `Some` with a value of type `T`, or `None`.",
            ),
            (
                "Root",
                "entity **Root**\n\nThe start of an application. A `fn` literal selects a field of `Root`.",
            ),
        ] {
            let contents = format!("iso(`struct Cursor({name})`)");
            let at = position_of(contents.as_str(), name);
            let later = format!("iso(`struct {name}(String)`)");
            // `A` sorts before `_`.
            let db = db_with(&[("src/a.ts", contents.as_str()), ("A.ts", later.as_str())]);
            assert_eq!(
                hover_text(db.reference(), "src/a.ts", at),
                hover.to_owned().wrap_some()
            );
            assert_eq!(
                definition(db.reference(), "src/a.ts", at),
                vec![
                    located("__isograph/sources/built_ins.iso", built_ins.as_str(), name),
                    located("A.ts", later.as_str(), name),
                ]
            );
        }
    }

    #[test]
    fn a_nested_selection_uses_the_instantiated_parent_for_definition() {
        let number = "iso(`field Option<Number>.item`)";
        let text = "iso(`field Option<String>.item`)";
        let usage = concat!(
            "iso(`field<T> Array<T>.wrap to Option<T>`) ",
            "iso(`field Array<String>.page => { wrap { item } }`)",
        );
        let db = db_with(&[
            ("src/a.ts", number),
            ("src/b.ts", text),
            ("src/x.ts", usage),
        ]);
        assert_eq!(
            definition(db.reference(), "src/x.ts", position_of(usage, "item")),
            located("src/b.ts", text, "item").wrap_vec()
        );
    }

    #[test]
    fn a_selection_hover_substitutes_both_parent_and_field_parameters() {
        let field = "iso(`field<T> Option<T>.pair<U> to Either<T, U>`) iso(`enum Either<T, E> { Ok(T), Err(E) }`)";
        let usage = "iso(`field Option<Number>.page => { pair<String> }`)";
        let db = db_with(&[("src/a.ts", field), ("src/x.ts", usage)]);
        assert_eq!(
            hover_text(db.reference(), "src/x.ts", position_of(usage, "pair")).as_deref(),
            "field **Option.pair**: **Either<Number, String>**\n\n`T` is `Number`\n\n`U` is `String`".wrap_some()
        );
    }

    #[test]
    fn a_type_parameter_of_a_function_resolves_inside_the_function() {
        let field = "iso(`field Root.get<K>(key: K) to Option<K>`)";
        let usage = "iso(`field Root.page => { load: fn<U>(key: U) => fn() => get<U>(key) }`)";
        let db = db_with(&[("src/a.ts", field), ("src/x.ts", usage)]);
        for needle in ["U) =>", "U>(key)"] {
            let at = position_of(usage, needle);
            assert_eq!(
                definition(db.reference(), "src/x.ts", at),
                located("src/x.ts", usage, "U").wrap_vec(),
                "{needle}"
            );
            assert_eq!(
                hover_text(db.reference(), "src/x.ts", at).as_deref(),
                "type parameter **U**".wrap_some(),
                "{needle}"
            );
        }
        for needle in ["get", "load"] {
            assert_eq!(
                hover_text(db.reference(), "src/x.ts", position_of(usage, needle)).as_deref(),
                "`field Root.get<K>(key: K) to Option<K>`\n\n`K` is `U`".wrap_some(),
                "{needle}"
            );
        }
    }

    #[test]
    fn an_invalid_application_does_not_navigate_to_a_bare_field() {
        let usage = "iso(`field Root<Number>.page => { name }`)";
        let db = db_with(&[("src/a.ts", "iso(`field Root.name`)"), ("src/x.ts", usage)]);
        assert!(definition(db.reference(), "src/x.ts", position_of(usage, "name")).is_empty());
    }

    #[test]
    fn a_matched_selection_lists_every_overlapping_definition() {
        let first = "iso(`field Option<Number>.item`)";
        let later = "iso(`field<T> Option<T>.item`)";
        let usage = "iso(`field Option<Number>.page => { item }`)";
        let db = db_with(&[
            ("src/a.ts", first),
            ("src/b.ts", later),
            ("src/x.ts", usage),
        ]);
        assert_eq!(
            definition(db.reference(), "src/x.ts", position_of(usage, "item")),
            vec![
                located("src/a.ts", first, "item"),
                located("src/b.ts", later, "item"),
            ]
        );
    }

    #[test]
    fn a_selection_cannot_navigate_to_a_field_rejected_for_overlap() {
        let fields = "iso(`field Option<Number>.item`) iso(`field<T> Option<T>.item`)";
        let usage = "iso(`field<U> Option<U>.page => { item }`)";
        let db = db_with(&[("src/a.ts", fields), ("src/x.ts", usage)]);
        assert!(definition(db.reference(), "src/x.ts", position_of(usage, "item")).is_empty());
    }

    #[test]
    fn a_duplicate_type_parameter_declaration_leads_to_its_own_span() {
        let field = "iso(`field<T> Option<T>.pick<T> to T`)";
        let db = db_with(&[("src/x.ts", field)]);
        let at = position_of(field, "T> to");
        assert_eq!(
            definition(db.reference(), "src/x.ts", at),
            DefinitionLocation {
                path: source_path("src/x.ts"),
                span: FileSpan(Span::new(at.character, at.character + 1)),
            }
            .wrap_vec()
        );
    }

    #[test]
    fn a_nested_argument_refers_only_to_its_enclosing_fields_parameter() {
        let file = "src/page.ts";
        let source = "iso(`field Root.Page(number: Number) => { show([number]) }`) \
                      iso(`field Root.Card(number: Number) => { show([number]) }`)";
        let db = db_with(&[(file, source)]);
        let declaration = located(file, source, "number");
        let usage = lsp_types::Range::new(position_of(source, "number]"), position_of(source, "]"));
        assert_eq!(
            definition(db.reference(), file, usage.start),
            declaration.wrap_vec()
        );
        assert_eq!(
            references_at_lsp_position(
                db.reference(),
                client(),
                source_path(file),
                position_of(source, "number:"),
            ),
            ReferencesUnderCursor::Target(crate::References {
                declarations: declaration.wrap_vec(),
                references: std::collections::BTreeMap::from([(
                    source_path(file),
                    usage.wrap_vec()
                )]),
            })
            .wrap_some()
        );
    }

    #[test]
    fn a_variable_in_a_directive_refers_to_no_parameter() {
        let field = "iso(`field String.a(size: String) @description(size)`)";
        let db = db_with(&[("src/a.ts", field)]);
        let at = position_of(field, "size)");
        assert_eq!(definition(db.reference(), "src/a.ts", at), vec![]);
        assert_eq!(hover_text(db.reference(), "src/a.ts", at), None);
    }

    #[test]
    fn references_contain_every_definition_of_a_name() {
        for (text, name) in [
            ("iso(`field Root.x`) iso(`field Root.x`)", "x"),
            ("iso(`struct String(Number)`)", "String"),
        ] {
            let db = db_with(&[("src/a.ts", text)]);
            let position = position_of(text, name);
            assert_eq!(
                references_at_lsp_position(
                    db.reference(),
                    client(),
                    source_path("src/a.ts"),
                    position
                ),
                ReferencesUnderCursor::Target(crate::References {
                    declarations: definition(db.reference(), "src/a.ts", position),
                    references: std::collections::BTreeMap::new(),
                })
                .wrap_some(),
                "{text}"
            );
        }
    }

    #[test]
    fn the_references_of_a_name_that_a_plugin_defines_are_its_place_and_its_uses() {
        let place = |name| located("silly.txt", SILLY_TEXT, name).wrap_vec();
        for (text, name, after, declarations) in [
            (
                "iso(`field Root.x => { silly }`)",
                "silly",
                " }`",
                place("silly"),
            ),
            (
                "iso(`field SillyMood.x`)",
                "SillyMood",
                ".x",
                place("SillyMood"),
            ),
            (
                "iso(`field SillyMood.x => { when Hungry {} }`)",
                "Hungry",
                " {}",
                Vec::new(),
            ),
        ] {
            let db = db_with_silly_plugin(&[("src/x.ts", text)]);
            let at = position_of(text, name);
            assert_eq!(
                references_at_lsp_position(db.reference(), client(), source_path("src/x.ts"), at),
                ReferencesUnderCursor::Target(crate::References {
                    declarations,
                    references: std::collections::BTreeMap::from([(
                        source_path("src/x.ts"),
                        lsp_types::Range::new(at, position_of(text, after)).wrap_vec()
                    )]),
                })
                .wrap_some(),
                "{name}"
            );
        }
    }

    #[test]
    fn references_exclude_uses_of_the_same_name_on_a_different_parent() {
        let fields = "iso(`field Option<Number>.item`) iso(`field Option<String>.item`)";
        let number = "iso(`field Option<Number>.page => { item }`)";
        let text = "iso(`field Option<String>.page => { item }`)";
        let db = db_with(&[
            ("src/a.ts", fields),
            ("src/b.ts", number),
            ("src/c.ts", text),
        ]);
        let Some(ReferencesUnderCursor::Target(found)) = references_at_lsp_position(
            db.reference(),
            client(),
            source_path("src/a.ts"),
            position_of(fields, "item"),
        ) else {
            panic!("the first declaration has a reference")
        };
        let start = position_of(number, "item");
        let end = position_of(number, " }");
        assert_eq!(
            found.references,
            std::collections::BTreeMap::from([(
                source_path("src/b.ts"),
                lsp_types::Range::new(start, end).wrap_vec()
            )])
        );
    }

    #[test]
    fn a_field_whose_parent_does_not_resolve_goes_to_its_own_definition() {
        for field in ["iso(`field Missing.x`)", "iso(`field Option<Missing>.x`)"] {
            let db = db_with(&[("src/a.ts", field)]);
            assert_eq!(
                definition(db.reference(), "src/a.ts", position_of(field, "x`")),
                located("src/a.ts", field, "x").wrap_vec(),
                "{field}"
            );
        }
    }

    #[test]
    fn a_field_whose_parent_does_not_resolve_is_not_the_field_on_its_entity() {
        let broken = "iso(`field Pet<String>.name`)";
        let db = db_with(&[
            ("src/Pet.ts", PET),
            ("src/a.ts", "iso(`field Pet.name to String`)"),
            ("src/b.ts", broken),
        ]);
        let name = position_of(broken, "name");
        assert_eq!(
            definition(db.reference(), "src/b.ts", name),
            located("src/b.ts", broken, "name").wrap_vec()
        );
        assert_eq!(
            references_at_lsp_position(db.reference(), client(), source_path("src/b.ts"), name),
            ReferencesUnderCursor::NoTarget.wrap_some()
        );
    }

    #[test]
    fn hover_for_an_unresolved_parent_keeps_the_field_header() {
        let field = "iso(`field Missing<String>.fetch to String`)";
        let db = db_with(&[("src/a.ts", field)]);
        assert_eq!(
            hover_text(db.reference(), "src/a.ts", position_of(field, "fetch")).as_deref(),
            "`field Missing<String>.fetch to String`".wrap_some()
        );
    }

    #[test]
    fn member_hover_keeps_the_written_type_when_resolution_fails() {
        for (text, member, expected) in [
            (
                "iso(`struct Config { host: Missing }`)",
                "host",
                "key **host** of `Config`, of type `Missing`",
            ),
            (
                "iso(`enum Answer { Yes(Missing) }`)",
                "Yes",
                "variant **Yes** of `Answer`, with a payload of type `Missing`",
            ),
        ] {
            let db = db_with(&[("src/a.ts", text)]);
            assert_eq!(
                hover_text(db.reference(), "src/a.ts", position_of(text, member)).as_deref(),
                expected.wrap_some()
            );
        }
    }

    #[test]
    fn hover_on_a_key_survives_a_mistake_in_its_type() {
        let declaration = "iso(`struct Bad { a: Array<,> }`)";
        let value = "iso(`field Root.page => { show(Bad { a: 1 }) }`)";
        let db = db_with(&[("src/a.ts", declaration), ("src/x.ts", value)]);
        for (file, contents, expected) in [
            (
                "src/a.ts",
                declaration,
                "key **a** of `Bad`, of type `Array<?>`",
            ),
            ("src/x.ts", value, "key **a** of `Bad`"),
        ] {
            assert_eq!(
                hover_text(db.reference(), file, position_of(contents, "a:")).as_deref(),
                expected.wrap_some()
            );
        }
    }

    #[test]
    fn hover_on_a_key_survives_a_mistake_in_the_type_parameters() {
        let declaration = "iso(`struct Pair<T, 5> { a: Array<T> }`)";
        let value = "iso(`field Root.page => { show(Pair { a: 1 }) }`)";
        let db = db_with(&[("src/a.ts", declaration), ("src/x.ts", value)]);
        assert_eq!(
            hover_text(db.reference(), "src/x.ts", position_of(value, "a:")).as_deref(),
            "key **a** of `Pair`, of type `Array<T>`".wrap_some()
        );
    }

    #[test]
    fn hover_on_a_declared_key_shows_the_type_that_this_declaration_writes() {
        let first = "iso(`struct Range { from: Number }`)";
        let second = "iso(`struct Range { from: String }`)";
        let db = db_with(&[("src/a.ts", first), ("src/b.ts", second)]);
        assert_eq!(
            hover_text(db.reference(), "src/b.ts", position_of(second, "from")).as_deref(),
            "key **from** of `Range`, of type `String`".wrap_some()
        );
    }

    #[test]
    fn hover_names_the_parameter_of_an_argument_only_before_text_that_did_not_parse() {
        let avatar = "iso(`field User.avatar(size: Number, shape: Shape)`)";
        let usage = "iso(`field User.page(x: Shape) => { avatar(1 2, x) }`)";
        let db = db_with(&[
            ("src/User.ts", "iso(`entity User`)"),
            ("src/a.ts", avatar),
            ("src/x.ts", usage),
        ]);
        let hover = |needle| hover_text(db.reference(), "src/x.ts", position_of(usage, needle));
        assert_eq!(
            hover("1").as_deref(),
            "`Number`\n\nparameter of `User.avatar`: `size: Number`".wrap_some()
        );
        assert_eq!(hover("x) }").as_deref(), "`x: Shape`".wrap_some());
    }

    #[test]
    fn hover_on_an_argument_writes_the_parent_of_the_field_as_its_declaration_does() {
        let pick = "iso(`field<T> Option<T>.pick<U>(first: T, second: U)`)";
        let usage = "iso(`field Option<Number>.page => { pick<String>(1, \"a\") }`)";
        let db = db_with(&[("src/a.ts", pick), ("src/x.ts", usage)]);
        assert_eq!(
            hover_text(db.reference(), "src/x.ts", position_of(usage, "1")).as_deref(),
            "`Number`\n\nparameter of `Option<T>.pick`: `first: T`".wrap_some()
        );
    }

    #[test]
    fn hover_does_not_confuse_a_duplicate_field_parameter_with_the_parent_parameter() {
        let field = "iso(`field<T> Option<T>.pick<T> to T`)";
        let usage = "iso(`field Option<Number>.page => { pick<String> }`)";
        let db = db_with(&[("src/a.ts", field), ("src/x.ts", usage)]);
        assert_eq!(
            hover_text(db.reference(), "src/x.ts", position_of(usage, "pick")).as_deref(),
            "`field<T> Option<T>.pick to T`".wrap_some()
        );
    }
}
