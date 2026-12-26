use std::collections::BTreeMap;

use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{ClientId, iso_literal_validation_errors_in_file};
use lsp_types::{Position, Range};
use prelude::Postfix;

use super::{LSPRuntimeError, prepare_rename, rename};
use crate::test_profile::{db_with, source_path};

const CLIENT: ClientId = ClientId(1);
const FIELD: &str = "src/page.ts";

fn path(name: &str) -> RelativePathToSourceFile {
    source_path(name)
}

fn occurrence(text: &str, name: &str, index: usize) -> Range {
    let start = text
        .match_indices(name)
        .nth(index)
        .expect("the fixture contains this name")
        .0;
    let column = text[..start].encode_utf16().count() as u32;
    Range::new(
        Position::new(0, column),
        Position::new(0, column + name.len() as u32),
    )
}

fn readonly_error(entity: &str) -> LSPRuntimeError {
    LSPRuntimeError::RequestFailed(format!(
        "Cannot rename, because that would change the declaration of `{entity}`, which has \
         `@readonly`."
    ))
}

#[test]
fn a_parameter_rename_stays_inside_its_literal() {
    let text = "iso(`field String.a<T>(arg: T) { use(arg) }`); iso(`field String.b<T>(arg: T) { use(arg) }`)";
    let db = db_with(&[(FIELD, text)]);
    for (name, replacement) in [("T", "Item"), ("arg", "count")] {
        let declaration = occurrence(text, name, 0);
        let usage = occurrence(text, name, 1);
        assert_eq!(
            prepare_rename(db.reference(), CLIENT, path(FIELD), usage.start),
            usage.wrap_ok()
        );
        let edits = rename(
            db.reference(),
            CLIENT,
            path(FIELD),
            usage.start,
            replacement,
        )
        .expect("the parameter has one declaration and one use in the first field");
        assert_eq!(edits.len(), 1);
        let ranges = edits[path(FIELD).reference()].reference();
        assert_eq!(ranges.len(), 2);
        assert!(ranges.contains(declaration.reference()));
        assert!(ranges.contains(usage.reference()));
    }
}

#[test]
fn a_type_parameter_rename_stays_inside_its_function() {
    let text = "iso(`field Root.page<T>(arg: T) { a: fn<U>(key: U) => get<U>(key), b: fn<U>(key: U) => get<U>(key) }`)";
    let db = db_with(&[(FIELD, text)]);
    let at = |index| occurrence(text, "U", index);
    let rename_to =
        |range: Range, name| rename(db.reference(), CLIENT, path(FIELD), range.start, name);
    let mut edits = rename_to(at(4), "Item").expect("the second function declares `U` once");
    let ranges = edits
        .get_mut(path(FIELD).reference())
        .expect("the edits are in this file");
    ranges.sort_by_key(|range| range.start);
    assert_eq!(ranges.as_slice(), [at(3), at(4), at(5)]);
    for (range, name) in [(at(0), "T"), (occurrence(text, "T", 0), "U")] {
        assert!(matches!(
            rename_to(range, name),
            Err(LSPRuntimeError::RequestFailed(_))
        ));
    }
}

#[test]
fn a_standalone_type_parameter_has_an_editable_declaration_and_use() {
    let text = "struct Box<T>(T)";
    let model = path("src/box.iso");
    let db = db_with(&[("src/box.iso", text)]);
    let usage = occurrence(text, "T", 1);
    let edits = rename(db.reference(), CLIENT, model, usage.start, "Item")
        .expect("Box has one generic parameter");
    let ranges = edits[model.reference()].reference();
    assert_eq!(ranges.len(), 2);
    assert!(ranges.contains(occurrence(text, "T", 0).reference()));
    assert!(ranges.contains(usage.reference()));
}

#[test]
fn a_parameter_requires_an_editable_literal() {
    let text = "function other(iso) { iso(`field String.page(arg: Number)`);";
    let db = db_with(&[(FIELD, text)]);
    let cursor = occurrence(text, "arg", 0).start;
    assert_eq!(
        prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
        LSPRuntimeError::ExpectedError.wrap_err()
    );
    assert_eq!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "other"),
        LSPRuntimeError::ExpectedError.wrap_err()
    );
}

#[test]
fn renaming_a_parameter_cannot_capture_a_name_or_change_its_token_kind() {
    let text = "iso(`field String.page<T>(arg: T) { use(arg, missing) }`)";
    let db = db_with(&[(FIELD, text)]);
    for (name, replacement) in [
        ("T", "Number"),
        ("arg", "true"),
        ("arg", "missing"),
        ("arg", " two"),
        ("arg", "x.y"),
    ] {
        let cursor = occurrence(text, name, 0).start;
        assert!(
            matches!(
                rename(db.reference(), CLIENT, path(FIELD), cursor, replacement),
                Err(LSPRuntimeError::RequestFailed(_))
            ),
            "{name} to {replacement}"
        );
    }
}

#[test]
fn rename_rejects_type_variant_and_type_parameter_names_without_an_uppercase_initial() {
    for (text, name, replacement) in [
        ("iso(`entity User`)", "User", "person"),
        ("iso(`struct Id(Number)`)", "Id", "_Id"),
        ("iso(`enum Choice { Small }`)", "Choice", "choice"),
        ("iso(`enum Choice { Small }`)", "Small", "_"),
        ("iso(`struct Box<T>(T)`)", "T", "item"),
    ] {
        let db = db_with(&[(FIELD, text)]);
        let cursor = occurrence(text, name, 0).start;
        assert!(
            matches!(
                rename(db.reference(), CLIENT, path(FIELD), cursor, replacement),
                Err(LSPRuntimeError::RequestFailed(message)) if message.contains("uppercase")
            ),
            "{name} to {replacement}"
        );
    }
}

#[test]
fn standalone_types_and_members_rename_their_uses_in_constructors() {
    let model = "src/model.iso";
    for (declaration, name, value, replacement) in [
        ("struct Box(Number)", "Box", "Box(1)", "Parcel"),
        (
            "struct Box { size: Number }",
            "size",
            "Box { size: 1 }",
            "length",
        ),
        ("enum Choice { Small }", "Small", "Choice.Small", "Tiny"),
    ] {
        let page = format!("iso(`field String.page {{ use({value}) }}`)");
        let db = db_with(&[(model, declaration), (FIELD, page.as_str())]);
        let usage = occurrence(page.as_str(), name, 0);
        let edits = rename(
            db.reference(),
            CLIENT,
            path(FIELD),
            usage.start,
            replacement,
        )
        .expect("the constructor and its declaration are editable");
        assert_eq!(
            edits,
            BTreeMap::from([
                (path(model), occurrence(declaration, name, 0).wrap_vec()),
                (path(FIELD), usage.wrap_vec()),
            ])
        );
    }
}

#[test]
fn a_variant_rename_edits_the_constructor_and_selection_but_keeps_the_alias() {
    let model = "enum Choice { Small, Large }";
    let page =
        "iso(`field Choice.page { size: when Small {}, Taken: when Large {}, use(Choice.Small) }`)";
    let db = db_with(&[("src/model.iso", model), (FIELD, page)]);
    let selection = occurrence(page, "Small", 0);
    assert_eq!(
        prepare_rename(db.reference(), CLIENT, path(FIELD), selection.start),
        selection.wrap_ok()
    );
    let edits = rename(
        db.reference(),
        CLIENT,
        path(FIELD),
        selection.start,
        "Taken",
    )
    .expect("the alias keeps the response name distinct");
    assert_eq!(
        edits,
        BTreeMap::from([
            (
                path("src/model.iso"),
                occurrence(model, "Small", 0).wrap_vec()
            ),
            (path(FIELD), vec![selection, occurrence(page, "Small", 1)]),
        ])
    );
}

#[test]
fn fields_and_variants_share_response_names() {
    let page = "iso(`field Choice.Label`); iso(`field Choice.page { when Small {}, Label }`)";
    let db = db_with(&[("src/model.iso", "enum Choice { Small }"), (FIELD, page)]);
    for (name, replacement) in [("Small", "Label"), ("Label", "Small")] {
        let cursor = occurrence(page, name, 0).start;
        assert!(
            matches!(
                rename(db.reference(), CLIENT, path(FIELD), cursor, replacement),
                Err(LSPRuntimeError::RequestFailed(_))
            ),
            "{name} to {replacement}"
        );
    }
}

#[test]
fn a_field_rename_below_a_builtin_variant_uses_the_instantiated_payload() {
    let fields = "iso(`field String.name`); iso(`field Number.name`)";
    let page = "iso(`field Option<String>.page { when Some { name } }`)";
    let db = db_with(&[("src/fields.ts", fields), (FIELD, page)]);
    let usage = occurrence(page, "name", 0);
    let edits = rename(db.reference(), CLIENT, path(FIELD), usage.start, "label")
        .expect("the Some payload is String");
    assert_eq!(
        edits,
        BTreeMap::from([
            (
                path("src/fields.ts"),
                occurrence(fields, "name", 0).wrap_vec()
            ),
            (path(FIELD), usage.wrap_vec()),
        ])
    );
}

#[test]
fn an_ambiguous_variant_cannot_determine_the_field_to_rename() {
    let page = "iso(`field Choice.page { when Item { name } }`)";
    let db = db_with(&[
        (
            "src/model.iso",
            "enum Choice { Item(String), Item(Number) }",
        ),
        (
            "src/names.ts",
            "iso(`field String.name`); iso(`field Number.name`)",
        ),
        (FIELD, page),
    ]);
    let cursor = occurrence(page, "name", 0).start;
    assert!(matches!(
        prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("Choice.Item")
    ));
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "title"),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("Choice.Item")
    ));
}

#[test]
fn a_rename_leaves_a_use_under_a_parent_that_does_not_resolve() {
    let name = "iso(`field Pet.name to String`)";
    let db = db_with(&[
        ("src/pet.ts", "iso(`entity Pet`)"),
        ("src/name.ts", name),
        ("src/owner.ts", "iso(`field Missing.owner to Pet`)"),
        (FIELD, "iso(`field Missing.card { owner { name } }`)"),
    ]);
    let declaration = occurrence(name, "name", 0);
    assert_eq!(
        rename(
            db.reference(),
            CLIENT,
            path("src/name.ts"),
            declaration.start,
            "title"
        ),
        BTreeMap::from([(path("src/name.ts"), declaration.wrap_vec())]).wrap_ok()
    );
}

#[test]
fn an_enum_that_is_defined_twice_blocks_a_rename_under_its_variant() {
    let page = "iso(`field Choice.page { when Item { name } }`)";
    let db = db_with(&[
        ("src/model.iso", "enum Choice { Item(String) }"),
        ("src/other.iso", "enum Choice { Other }"),
        ("src/name.ts", "iso(`field String.name`)"),
        (FIELD, page),
    ]);
    let cursor = occurrence(page, "name", 0).start;
    assert!(matches!(
        prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("Choice")
    ));
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "title"),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("Choice")
    ));
}

#[test]
fn a_variant_rename_requires_a_verified_parent_field() {
    let page = "iso(`field String.page { next { when Item {} } }`)";
    let db = db_with(&[
        ("src/model.iso", "enum Choice { Item }"),
        ("src/other.ts", "iso(`field String.next to Choice`); const"),
        (FIELD, page),
    ]);
    let cursor = occurrence(page, "Item", 0).start;
    assert!(matches!(
        prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/other.ts")
    ));
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "Other"),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/other.ts")
    ));
}

#[test]
fn an_entity_without_its_host_type_is_a_definition_of_its_name() {
    let text = "struct User(Number)";
    let db = db_with(&[("src/a.iso", "entity User"), ("src/b.iso", text)]);
    let file = path("src/b.iso");
    let messages = iso_literal_validation_errors_in_file(db.reference(), CLIENT, file)
        .as_ref()
        .expect("the test inserted the file")
        .iter()
        .map(|error| error.message)
        .collect::<Vec<_>>();
    assert_eq!(messages, ["Entity `User` is defined more than once."]);
    let cursor = occurrence(text, "User", 0).start;
    assert_eq!(
        rename(db.reference(), CLIENT, file, cursor, "Person"),
        LSPRuntimeError::RequestFailed(
            "Cannot rename `User` without a unique definition.".to_owned()
        )
        .wrap_err()
    );
}

#[test]
fn aliases_have_no_rename_target() {
    for (text, name) in [
        (
            "iso(`field String.name`); iso(`field String.page { label: name }`)",
            "label",
        ),
        (
            "iso(`enum Choice { Small }`); iso(`field Choice.page { label: when Small {} }`)",
            "label",
        ),
    ] {
        let db = db_with(&[(FIELD, text)]);
        let cursor = occurrence(text, name, 0).start;
        assert_eq!(
            prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
            LSPRuntimeError::ExpectedError.wrap_err(),
            "{text}"
        );
        assert_eq!(
            rename(db.reference(), CLIENT, path(FIELD), cursor, "other"),
            LSPRuntimeError::ExpectedError.wrap_err(),
            "{text}"
        );
    }
}

#[test]
fn rename_refuses_the_names_in_a_declaration_with_the_readonly_directive() {
    for (text, name, entity) in [
        (
            "iso(`enum Choice @readonly { None, Some(String) }`)",
            "Choice",
            "Choice",
        ),
        (
            "iso(`enum Choice @readonly { None, Some(String) }`)",
            "None",
            "Choice",
        ),
        ("iso(`struct Pair<T> @readonly { first: T }`)", "T", "Pair"),
        (
            "iso(`struct Pair<T> @readonly { first: T }`)",
            "first",
            "Pair",
        ),
        ("iso(`field String.page`)", "String", "String"),
        (
            "iso(`field Option<String>.page { when Some {} }`)",
            "Some",
            "Option",
        ),
    ] {
        let db = db_with(&[(FIELD, text)]);
        let cursor = occurrence(text, name, 0).start;
        assert_eq!(
            prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
            readonly_error(entity).wrap_err(),
            "{name}"
        );
        assert_eq!(
            rename(db.reference(), CLIENT, path(FIELD), cursor, "Other"),
            readonly_error(entity).wrap_err(),
            "{name}"
        );
    }
}

#[test]
fn rename_refuses_a_name_that_a_declaration_with_the_readonly_directive_uses() {
    let item = "struct Item(String)";
    let db = db_with(&[
        ("src/item.iso", item),
        ("src/foo.iso", "enum Foo<T> @readonly { A(T), B(Item) }"),
    ]);
    let file = path("src/item.iso");
    let cursor = occurrence(item, "Item", 0).start;
    assert_eq!(
        prepare_rename(db.reference(), CLIENT, file, cursor),
        readonly_error("Foo").wrap_err()
    );
    for new_name in ["Thing", "T"] {
        assert_eq!(
            rename(db.reference(), CLIENT, file, cursor, new_name),
            readonly_error("Foo").wrap_err(),
            "{new_name}"
        );
    }
}

#[test]
fn rename_refuses_a_field_with_the_readonly_directive_and_the_names_that_it_uses() {
    let item = "struct Item(String)";
    let field = "iso(`field Item.pair<T>(first: T) to T @readonly`)";
    let page = "iso(`field Item.page { pair(\"a\") }`)";
    let db = db_with(&[
        ("src/item.iso", item),
        ("src/pair.ts", field),
        (FIELD, page),
    ]);
    for (file, text, name) in [
        ("src/item.iso", item, "Item"),
        ("src/pair.ts", field, "pair"),
        ("src/pair.ts", field, "first"),
        (FIELD, page, "pair"),
    ] {
        assert_eq!(
            rename(
                db.reference(),
                CLIENT,
                path(file),
                occurrence(text, name, 0).start,
                "other"
            ),
            readonly_error("Item.pair").wrap_err(),
            "{file} {name}"
        );
    }
}

#[test]
fn an_entity_can_get_the_name_of_a_type_parameter_of_a_built_in_entity() {
    let text = "struct Item(String)";
    let db = db_with(&[("src/types.iso", text)]);
    let file = path("src/types.iso");
    let name = occurrence(text, "Item", 0);
    assert_eq!(
        rename(db.reference(), CLIENT, file, name.start, "T"),
        BTreeMap::from([(file, name.wrap_vec())]).wrap_ok()
    );
}

#[test]
fn an_unaliased_field_rename_cannot_create_an_invalid_response_key() {
    let text = "iso(`field String.name`); iso(`field String.page { label: name, name }`)";
    let db = db_with(&[(FIELD, text)]);
    let cursor = occurrence(text, "name", 0).start;
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "label"),
        Err(LSPRuntimeError::RequestFailed(_))
    ));
}

#[test]
fn a_field_rename_cannot_overlap_a_generic_field_or_capture_an_unknown_selection() {
    let text = "iso(`field Option<String>.name`); iso(`field<T> Option<T>.label`); iso(`field Option<String>.page { missing }`)";
    let db = db_with(&[(FIELD, text)]);
    let cursor = occurrence(text, "name", 0).start;
    for replacement in ["label", "missing"] {
        assert!(
            matches!(
                rename(db.reference(), CLIENT, path(FIELD), cursor, replacement),
                Err(LSPRuntimeError::RequestFailed(_))
            ),
            "{replacement}"
        );
    }
}

#[test]
fn a_loadable_of_a_missing_field_does_not_block_a_rename_on_another_type() {
    let text = "iso(`field String.a`); iso(`fn() => broken`)";
    let db = db_with(&[(FIELD, text)]);
    let name = occurrence(text, "a", 0);
    assert_eq!(
        rename(db.reference(), CLIENT, path(FIELD), name.start, "broken"),
        BTreeMap::from([(path(FIELD), name.wrap_vec())]).wrap_ok()
    );
}

#[test]
fn an_entity_rename_cannot_capture_a_type_parameter_in_another_file() {
    let model = "src/model.iso";
    let declaration = "struct Box(Number)";
    let db = db_with(&[
        (model, declaration),
        (FIELD, "iso(`field String.a<T>(arg: T) to Box`)"),
    ]);
    let cursor = occurrence(declaration, "Box", 0).start;
    assert!(matches!(
        rename(db.reference(), CLIENT, path(model), cursor, "T"),
        Err(LSPRuntimeError::RequestFailed(_))
    ));
}

#[test]
fn a_rename_can_change_the_case_of_its_own_name_and_not_match_another_name() {
    let text = "iso(`struct Pet(Number)`); iso(`struct User(Number)`); \
                iso(`field String.name`); iso(`field String.page`); \
                iso(`field Array<String>.sum`); iso(`field Array<Number>.sum`)";
    let db = db_with(&[(FIELD, text)]);
    let rename_to = |name, new_name| {
        let start = occurrence(text, name, 0).start;
        rename(&db, CLIENT, path(FIELD), start, new_name)
    };
    for (name, new_name) in [("Pet", "PET"), ("page", "Page")] {
        let range = occurrence(text, name, 0);
        assert_eq!(
            rename_to(name, new_name),
            BTreeMap::from([(path(FIELD), range.wrap_vec())]).wrap_ok()
        );
    }
    for (name, new_name) in [("Pet", "USER"), ("page", "Name"), ("sum", "Sum")] {
        assert!(
            matches!(
                rename_to(name, new_name),
                Err(LSPRuntimeError::RequestFailed(_))
            ),
            "{name} to {new_name}"
        );
    }
}

#[test]
fn a_rename_to_an_undefined_name_names_the_field_and_the_file_that_uses_it() {
    let names = "iso(`entity User`); iso(`field User.name`)";
    let db = db_with(&[
        ("src/names.ts", names),
        ("src/card.ts", "iso(`field User.Card { title }`)"),
    ]);
    let start = occurrence(names, "name", 0).start;
    assert!(matches!(
        rename(&db, CLIENT, path("src/names.ts"), start, "title"),
        Err(LSPRuntimeError::RequestFailed(message))
            if message.contains("`src/card.ts` uses `User.title`")
    ));
}

#[test]
fn a_rename_ignores_an_undefined_selection_on_a_type_where_the_old_name_is_ambiguous() {
    let user = "iso(`entity User`); iso(`field User.sum`)";
    let db = db_with(&[
        ("src/user.ts", user),
        (
            "src/array.ts",
            "iso(`field Array<String>.sum`); iso(`field<T> Array<T>.sum`)",
        ),
        ("src/card.ts", "iso(`field<T> Array<T>.Card { title }`)"),
    ]);
    let start = occurrence(user, "sum", 0).start;
    assert!(rename(&db, CLIENT, path("src/user.ts"), start, "title").is_ok());
}

#[test]
fn a_nested_selection_requires_a_unique_parent_field() {
    let page = "iso(`field String.page { next { name } }`)";
    let cursor = occurrence(page, "name", 0).start;
    for (first, second) in [("String", "Number"), ("Number", "String")] {
        let parents =
            format!("iso(`field<T> T.next to {first}`); iso(`field<T> T.next to {second}`)");
        let db = db_with(&[
            (FIELD, page),
            ("src/parents.ts", parents.as_str()),
            (
                "src/names.ts",
                "iso(`field String.name`); iso(`field Number.name`)",
            ),
        ]);
        assert!(matches!(
            prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
            Err(LSPRuntimeError::RequestFailed(message)) if message.contains("`T.next`")
        ));
        assert!(matches!(
            rename(db.reference(), CLIENT, path(FIELD), cursor, "title"),
            Err(LSPRuntimeError::RequestFailed(message)) if message.contains("`T.next`")
        ));
    }
}

#[test]
fn a_nested_selection_cannot_be_renamed_through_an_unverified_parent() {
    let direct = "iso(`field String.page { next { name } }`)";
    let indirect =
        "iso(`field String.page { next { friend { name } } }`); iso(`field User.friend to User`)";
    let broken = "iso(`field String.next to User`); const";
    for (page, untrusted) in [
        (direct, broken),
        (indirect, broken),
        (
            "iso(`field String.page { next { when Some { name } } }`)",
            "iso(`field String.next to Option<User>`); const",
        ),
    ] {
        let cursor = occurrence(page, "name", 0).start;
        let db = db_with(&[
            (FIELD, page),
            ("src/user.ts", "iso(`entity User`); iso(`field User.name`)"),
            ("src/other.ts", untrusted),
        ]);
        assert!(matches!(
            prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
            Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/other.ts")
        ));
        assert!(
            matches!(
                rename(db.reference(), CLIENT, path(FIELD), cursor, "title"),
                Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/other.ts")
            ),
            "{untrusted}"
        );
    }
}

#[test]
fn a_field_rename_requires_a_unique_parent_type() {
    let text = "iso(`field User.name`)";
    let db = db_with(&[
        (FIELD, text),
        (
            "src/user.ts",
            "iso(`entity User`); iso(`struct User(Number)`)",
        ),
    ]);
    let cursor = occurrence(text, "name", 0).start;
    assert!(matches!(
        prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("User")
    ));
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "title"),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("User")
    ));
}

#[test]
fn a_field_on_a_generic_parent_requires_verified_type_arguments() {
    let text = "iso(`field Option<User>.name`)";
    let db = db_with(&[(FIELD, text), ("src/other.ts", "iso(`entity User`); const")]);
    let cursor = occurrence(text, "name", 0).start;
    assert!(matches!(
        prepare_rename(db.reference(), CLIENT, path(FIELD), cursor),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/other.ts")
    ));
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "title"),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/other.ts")
    ));
}

#[test]
fn a_conflicting_root_does_not_block_a_rename_in_a_set_of_a_function() {
    let text = "iso(`field<T> T.every to String`); iso(`fn() => { every }`)";
    let db = db_with(&[("src/root.iso", "struct Root(String)"), (FIELD, text)]);
    assert_eq!(
        rename(
            db.reference(),
            CLIENT,
            path(FIELD),
            occurrence(text, "every", 0).start,
            "fresh"
        ),
        BTreeMap::from([(
            path(FIELD),
            vec![occurrence(text, "every", 1), occurrence(text, "every", 0)]
        )])
        .wrap_ok()
    );
}

#[test]
fn a_place_that_cannot_be_edited_is_reported_before_an_invalid_name() {
    let text = "iso(`field String.name`)";
    let broken = "iso(`field String.page { name }`); const";
    let db = db_with(&[(FIELD, text), ("src/other.ts", broken)]);
    let cursor = occurrence(text, "name", 0).start;
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "bad.name"),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/other.ts")
    ));
}

#[test]
fn an_unrelated_unverified_literal_does_not_block_a_schema_rename() {
    let text = "struct Box(Number)";
    let db = db_with(&[
        ("src/box.iso", text),
        ("src/other.ts", "iso(`entity Unrelated`); const"),
    ]);
    let model = path("src/box.iso");
    let name = occurrence(text, "Box", 0);
    assert_eq!(
        prepare_rename(db.reference(), CLIENT, model, name.start),
        name.wrap_ok()
    );
    assert_eq!(
        rename(db.reference(), CLIENT, model, name.start, "Parcel"),
        BTreeMap::from([(model, name.wrap_vec())]).wrap_ok()
    );
}

#[test]
fn unrelated_host_errors_do_not_block_a_schema_rename() {
    let text = "iso(`field String.name`)";
    let db = db_with(&[
        (FIELD, text),
        (
            "src/other.ts",
            "const message = `unfinished`; const other = ;",
        ),
    ]);
    let name = occurrence(text, "name", 0);
    let edits = rename(db.reference(), CLIENT, path(FIELD), name.start, "title")
        .expect("the other file contains no Isograph declarations");
    assert_eq!(edits, BTreeMap::from([(path(FIELD), name.wrap_vec())]));
}

#[test]
fn an_incomplete_host_file_cannot_produce_a_partial_schema_rename() {
    let text = "iso(`field String.name`)";
    let db = db_with(&[
        (FIELD, text),
        ("src/other.ts", "iso(`field String.page { name }`"),
    ]);
    let cursor = occurrence(text, "name", 0).start;
    assert!(matches!(
        rename(db.reference(), CLIENT, path(FIELD), cursor, "label"),
        Err(LSPRuntimeError::RequestFailed(_))
    ));
}

#[test]
fn the_undefined_head_of_a_value_does_not_block_a_type_parameter_rename() {
    let text = "iso(`field String.page<T>(arg: T) { use(Item(1)) }`)";
    let db = db_with(&[(FIELD, text)]);
    let parameter = occurrence(text, "T", 0);
    assert!(rename(db.reference(), CLIENT, path(FIELD), parameter.start, "Item").is_ok());
}

const TERM: &str =
    "iso(`struct President { name: String }`); iso(`struct Term { president: President }`)";
const MODEL: &str = "src/model.ts";

#[test]
fn a_member_is_renamed_at_its_key_in_each_value_and_at_each_selection() {
    let page = r#"iso(`field Term.Card(a: President) { president { name } }`); iso(`field Term.page { Card(President { name: "" }) }`)"#;
    let db = db_with(&[(MODEL, TERM), (FIELD, page)]);
    let key = occurrence(TERM, "name", 0);
    let selection = occurrence(page, "name", 0);
    let value = occurrence(page, "name", 1);
    for (file, cursor) in [(MODEL, key), (FIELD, selection), (FIELD, value)] {
        assert_eq!(
            rename(db.reference(), CLIENT, path(file), cursor.start, "title"),
            BTreeMap::from([
                (path(MODEL), key.wrap_vec()),
                (path(FIELD), vec![selection, value])
            ])
            .wrap_ok()
        );
    }
}

#[test]
fn a_member_and_a_field_of_one_record_cannot_get_the_same_name() {
    let page = "iso(`field Term.Card(a: Term, b: President)`); iso(`field<T> T.every`); iso(`field Term.page { missing, Card(Term { undefined: 1 }, President { other: 1 }) }`)";
    let db = db_with(&[(MODEL, TERM), (FIELD, page)]);
    let member = (MODEL, occurrence(TERM, "president", 0));
    let card = (FIELD, occurrence(page, "Card", 0));
    let every = (FIELD, occurrence(page, "every", 0));
    let renamed = |(file, cursor): (&str, Range), name| {
        rename(db.reference(), CLIENT, path(file), cursor.start, name)
    };
    for (target, name) in [
        (member, "Card"),
        (member, "every"),
        (member, "missing"),
        (member, "undefined"),
        (card, "president"),
        (every, "president"),
    ] {
        assert!(
            matches!(
                renamed(target, name),
                Err(LSPRuntimeError::RequestFailed(_))
            ),
            "{name}"
        );
    }
    assert!(renamed(member, "other").is_ok());
}

#[test]
fn a_selection_under_a_member_requires_an_editable_key() {
    let page = "iso(`field Term.Card { president { name } }`)";
    let broken = "iso(`struct Term { president: President }`); const";
    let db = db_with(&[
        (MODEL, "iso(`struct President { name: String }`)"),
        ("src/term.ts", broken),
        (FIELD, page),
    ]);
    assert!(matches!(
        rename(
            db.reference(),
            CLIENT,
            path(FIELD),
            occurrence(page, "name", 0).start,
            "title"
        ),
        Err(LSPRuntimeError::RequestFailed(message)) if message.contains("src/term.ts")
    ));
}
