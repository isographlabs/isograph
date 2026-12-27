use super::{db_with_fixture, error, fixture_errors};
use crate::schema::id_member;
use crate::test_profile::{CLIENT, file, key};
use crate::{
    FieldSelf, ReaderSelectionItem, SelectedSelf, SelectedTarget, declared_field_keys, field_self,
    selectable_reader_selection_set, written_field_name,
};
use intern::string_key::Intern;
use prelude::Postfix;

const SCHEMA: [&str; 8] = [
    "entity Portrait",
    "struct President { name: String, portrait: Portrait }",
    "struct Term { number: Number, president: President, next: Option<Term> }",
    "struct Edge<T> { node: T }",
    "struct Connection<T> { edges: Array<Edge<T>>, rows: Array<Array<T>>, page: Option<Array<T>> }",
    "struct Name(String)",
    "struct Blank {}",
    "field Root.terms to Connection<Term>",
];

fn errors_with(literals: &[&str]) -> Vec<(String, String)> {
    let contents = file([SCHEMA.as_slice(), literals].concat().as_slice());
    fixture_errors(db_with_fixture(contents.as_str()).reference())
}

#[test]
fn a_member_is_selected_wherever_a_field_with_the_same_target_is() {
    for literal in [
        "field Term.Card { number, president, label: number }",
        "field Term.Card { president { name, portrait } }",
        "field Term.Card { details: { president { name } } }",
        "field Term.Card { fn() => president { name } }",
        "field Term.Card { next { when Some { number }, when None {} } }",
        "field Term.Card { match next { Some => { number }, None => {} } }",
        "field Option<Term>.Card { when Some { president { name } } }",
        "field<T> Edge<T>.Card { node }",
        "field Edge<Term>.Card { node { number } }",
        "fn() => terms { edges { node { president { name } } } }",
        "fn() => terms { page { when Some {} } }",
    ] {
        assert_eq!(errors_with(&[literal]), [], "{literal}");
    }
}

#[test]
fn one_level_of_a_list_member_is_unwrapped() {
    let first = "field<T> Array<T>.first to T";
    assert_eq!(
        errors_with(&[first, "fn() => terms { rows { first { number } } }"]),
        []
    );
    assert_eq!(
        errors_with(&["fn() => terms { rows { number } }"]),
        [error(
            "number",
            "Field `Array<Term>.number` is not defined."
        )]
    );
}

/// The type of `node` is `T`, and the selection set reads the value of `node`
/// also when `T` stands for a list.
#[test]
fn a_member_whose_type_is_a_parameter_is_not_unwrapped() {
    assert_eq!(
        errors_with(&["field Edge<Array<Term>>.Card { node { number } }"]),
        [error(
            "number",
            "Field `Array<Term>.number` is not defined."
        )]
    );
}

#[test]
fn a_selection_that_a_field_could_not_have_is_the_same_error_on_a_member() {
    for (literal, expected) in [
        (
            "field Term.Card { number(1) }",
            error(
                "1",
                "Too many arguments for `Term.number`. Expected 0, got 1.",
            ),
        ),
        (
            "field Term.Card { number<String> }",
            error(
                "number",
                "Wrong number of type arguments: `number` takes 0, and this selection passes 1.",
            ),
        ),
        (
            "field Term.Card { president { age } }",
            error("age", "Field `President.age` is not defined."),
        ),
        (
            "field Term.Card { president { when Some {} } }",
            error(
                "Some",
                "`president` has type `President`, and `President` is a struct, so it has no variant `Some`.",
            ),
        ),
        (
            "field Blank.Card { value }",
            error("value", "Field `Blank.value` is not defined."),
        ),
        (
            "field Name.Card { value }",
            error("value", "Field `Name.value` is not defined."),
        ),
    ] {
        assert_eq!(errors_with(&[literal]), [expected], "{literal}");
    }
}

#[test]
fn a_member_that_did_not_parse_can_have_any_name() {
    for declaration in ["struct Broken { a: Number, 5 }", "struct Broken { 5 }"] {
        assert_eq!(
            errors_with(&[declaration, "field Broken.Card { b }"]),
            [],
            "{declaration}"
        );
    }
}

#[test]
fn a_member_whose_type_has_an_error_is_still_defined() {
    let db = db_with_fixture(
        file(&[
            "struct Broken { a: Missing }",
            "field Broken.Card { a { b } }",
        ])
        .as_str(),
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("Missing", "Entity `Missing` is not defined.")]
    );
}

#[test]
fn a_field_with_the_name_of_a_member_of_the_same_record_is_defined_twice() {
    for (field, name, message) in [
        (
            "field Term.number to Number",
            "number",
            "Field `Term.number` is defined more than once.",
        ),
        (
            "field Edge<Term>.node",
            "node",
            "Field `Edge<Term>.node` is defined more than once, and a record of type `Edge<Term>` matches this declaration and the earlier one.",
        ),
        (
            "field<T> T.portrait",
            "portrait",
            "Field `T.portrait` is defined more than once, and a record of type `President` matches this declaration and the earlier one.",
        ),
    ] {
        assert_eq!(errors_with(&[field]), [error(name, message)], "{field}");
    }
    for field in ["field President.number", "field Name.name"] {
        assert_eq!(errors_with(&[field]), [], "{field}");
    }
}

#[test]
fn a_field_on_a_type_parameter_and_a_member_are_compared_in_path_order() {
    let on_struct = |name: &str| {
        error(
            "id",
            format!("Field `{name}.id` is defined more than once, and a record of type `{name}` matches this declaration and the earlier one.").as_str(),
        )
    };
    let (every, s, o) = (
        "field<T> T.id",
        "struct S { id: Number }",
        "struct O { id: Number }",
    );
    assert_eq!(
        errors_with(&[s, every, o]),
        [error(
            "id",
            "Field `T.id` is defined more than once, and a record of type `S` matches this declaration and the earlier one."
        )]
    );
    assert_eq!(
        errors_with(&[every, s, o]),
        [on_struct("S"), on_struct("O")]
    );
    assert_eq!(
        errors_with(&[every, s, "field S.id"]),
        [on_struct("S"), on_struct("S")]
    );
}

#[test]
fn a_member_after_a_field_on_one_of_its_records_is_defined_twice() {
    assert_eq!(
        errors_with(&["field Pair<Number>.first", "struct Pair<T> { first: T }"]),
        [error(
            "first",
            "Field `Pair<T>.first` is defined more than once, and a record of type `Pair<Number>` matches this declaration and the earlier one."
        )]
    );
}

#[test]
fn a_struct_with_a_broken_parameter_of_its_own_name_defines_no_field_of_other_records() {
    assert_eq!(
        errors_with(&["struct T<T, 5> { id: T }", "field Number.y { id }"]).last(),
        error("id", "Field `Number.id` is not defined.")
            .wrap_some()
            .as_ref()
    );
}

#[test]
fn a_selection_reads_the_first_of_a_field_and_a_member() {
    let field = "field Counter.total(size: Number)";
    let member = "struct Counter { total: Number }";
    let selection = "field Counter.Card { total(1) }";
    let twice = error("total", "Field `Counter.total` is defined more than once.");
    assert_eq!(
        errors_with(&[member, field, selection]),
        [
            twice.clone(),
            error(
                "1",
                "Too many arguments for `Counter.total`. Expected 0, got 1."
            )
        ]
    );
    assert_eq!(errors_with(&[field, member, selection]), [twice]);
}

#[test]
fn the_members_of_a_struct_that_is_defined_twice_are_no_further_errors() {
    assert_eq!(
        errors_with(&[
            "struct Name { first: String }",
            "struct Term { number: Number }"
        ]),
        [
            error("Name", "Entity `Name` is defined more than once."),
            error("Term", "Entity `Term` is defined more than once."),
        ]
    );
}

#[test]
fn a_struct_that_is_defined_again_adds_no_member() {
    assert_eq!(
        errors_with(&[
            "struct Term { year: Number }",
            "struct Number { value: Number }",
            "field Term.Card { year, number { value } }",
        ]),
        [
            error("Term", "Entity `Term` is defined more than once."),
            error("Number", "Entity `Number` is defined more than once."),
            error("year", "Field `Term.year` is not defined."),
            error("value", "Field `Number.value` is not defined."),
        ]
    );
}

#[test]
fn a_field_can_select_itself_through_a_member() {
    assert_eq!(
        errors_with(&[
            "field Edge<Term>.Card { node { edge { Card } } }",
            "field Term.edge to Edge<Term>"
        ]),
        []
    );
    assert_eq!(
        errors_with(&[
            "struct Node { next: Node }",
            "field Node.Card { next { Card }, Card }"
        ]),
        [error(
            "Card",
            "`Node.Card` selects itself on the same record: `Node.Card` selects `Node.Card`."
        )]
    );
}

#[test]
fn the_parent_of_a_field_decides_what_its_function_receives_as_self() {
    for (field, expected) in [
        ("field User.Card", "`User.id` of `User`"),
        ("field<T> Row<T>.Label", "`Row<T>.key` of `Row<T>`"),
        ("field Row<Number>.Label", "`Row<T>.key` of `Row<Number>`"),
        ("field Root.Page", "Root"),
        ("field Name.asString", "Name"),
        ("field Edge<Term>.Card", "Edge<Term>"),
        ("field Option<Term>.Card", "Option<Term>"),
        ("field<T> Array<T>.first", "Array<T>"),
        ("field<T> T.foo", "a record of an unknown type"),
        ("field Broken.Card", "`Broken.id` of `Broken`"),
    ] {
        let literals = [
            SCHEMA.as_slice(),
            &[
                "struct User { name: String, id: Number @id }",
                "struct Row<T> { key: T @id, value: String }",
                "struct Broken { id: Missing @id }",
                field,
            ],
        ]
        .concat();
        let db = db_with_fixture(file(literals.as_slice()).as_str());
        let declared = declared_field_keys(db.reference(), CLIENT)
            .iter()
            .find(|declared| **declared != key("Root", "terms"))
            .expect("the fixture declares one more field")
            .dereference();
        let received = match field_self(db.reference(), CLIENT, declared)
            .expect("the parent of the field resolves")
        {
            FieldSelf::Record(record) => record.to_string(),
            FieldSelf::UnknownRecord => "a record of an unknown type".to_owned(),
            FieldSelf::Id(id) => {
                let member = written_field_name(db.reference(), CLIENT, id.member);
                format!("`{member}` of `{}`", id.record)
            }
        };
        assert_eq!(received, expected, "{field}");
    }
}

#[test]
fn a_selection_without_a_selection_set_reads_the_self_of_its_record() {
    for (literal, expected) in [
        ("field Term.Card { user }", "the ID `id: Number`"),
        ("field Term.Card { users }", "the ID `id: Number`"),
        ("field Term.Card { successor }", "the ID `id: Number`"),
        ("field Edge<User>.Card { node }", "the ID `id: Number`"),
        ("field<T> Edge<Row<T>>.Card { node }", "the ID `key: T`"),
        ("field Edge<Row<User>>.Card { node }", "the ID `key: User`"),
        ("field<T> Edge<T>.Card { node }", "the record `T`"),
        ("field Term.Card { edge }", "the record `Edge<User>`"),
        ("field Term.Card { maybe }", "the record `Option<User>`"),
        ("field Term.Card { name }", "the record `Name`"),
        ("field Term.Card { root }", "the record `Root`"),
    ] {
        let db = db_with_fixture(
            file(&[
                "struct Name(String)",
                "struct User { id: Number @id, name: Name }",
                "struct Row<T> { key: T @id, value: String }",
                "struct Edge<T> { node: T }",
                "struct Term { user: User, users: Array<User>, edge: Edge<User>, maybe: Option<User>, name: Name, root: Root }",
                "field Term.successor to User",
                literal,
            ])
            .as_str(),
        );
        let card = declared_field_keys(db.reference(), CLIENT)
            .iter()
            .find(|declared| **declared != key("Term", "successor"))
            .expect("the fixture declares `Card`")
            .dereference();
        let selection_set = selectable_reader_selection_set(db.reference(), CLIENT, card)
            .as_ref()
            .expect("the selection set of `Card` has no error")
            .as_ref()
            .expect("`Card` has a selection set");
        let received = selection_set
            .0
            .values()
            .map(|item| match item {
                ReaderSelectionItem::Field(selection) => match selection.target.reference() {
                    SelectedTarget::RecordSelf(SelectedSelf { key: None, type_ }) => {
                        format!("the record `{type_}`")
                    }
                    SelectedTarget::RecordSelf(SelectedSelf {
                        key: Some(key),
                        type_,
                    }) => format!("the ID `{key}: {type_}`"),
                    target @ (SelectedTarget::Opaque | SelectedTarget::Body(_)) => {
                        panic!("the fixture writes no such target: {target:?}")
                    }
                },
                item => panic!("the fixture selects one field: {item:?}"),
            })
            .collect::<Vec<_>>();
        assert_eq!(received, [expected], "{literal}");
    }
}

#[test]
fn a_member_reads_the_record_also_when_the_struct_has_an_id() {
    let db = db_with_fixture(file(&["struct User { id: Number @id, name: String }"]).as_str());
    let received = field_self(db.reference(), CLIENT, key("User", "name"));
    assert!(matches!(received, Ok(FieldSelf::Record(_))), "{received:?}");
}

#[test]
fn the_id_of_a_struct_is_unknown_when_a_part_that_could_declare_it_did_not_parse() {
    for (declaration, expected) in [
        (
            "struct A { a: Number, id: Number @id, 5 }",
            Ok(Some(key("A", "id"))),
        ),
        ("struct A { a: Number }", Ok(None)),
        (
            "struct A { a: Number @ }",
            Err("A directive name did not parse."),
        ),
        (
            "struct A { a: Number, 5 }",
            Err("A key of `A` did not parse."),
        ),
        ("struct A", Err("A key of `A` did not parse.")),
    ] {
        let db = db_with_fixture(file(&[declaration]).as_str());
        let id = id_member(db.reference(), CLIENT, "A".intern().to());
        assert_eq!(
            id.clone().map_err(|error| error.message.to_string()),
            expected.map_err(str::to_owned),
            "{declaration}"
        );
    }
}
