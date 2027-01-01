use super::{FIXTURE, db_with, db_with_fixture, error, fixture_errors, related_starts};
use crate::entity_definition::id_member;
use crate::test_profile::{CLIENT, TestProfile, db_with_plugins, file, key, source_path, unmarked};
use crate::{
    IsographDb, QuickFix, ReaderSelectionItem, SelectableDeclarationDirectiveSet, SelectableKind,
    anonymous_field, config_errors, field_directive_set, field_header,
    iso_literal_validation_errors_in_file, loadable_text, root_type, selectable_kind,
    selectables_for_record,
};
use common_lang_types::{Diagnostic, EntityName};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::field_key;
use iso_types::{FieldType, IsoType};
use prelude::Postfix;

#[test]
fn each_match_arm_checks_its_own_aliases_and_directives() {
    let db = db_with_fixture(
        "iso(`field String.x`) iso(`enum E { A(String), B(E) }`) iso(`field String.e to E`) iso(`field String.page => { match e { B => match { A => { x, x } }, _ => { x @bad } } }`)",
    );
    let errors = fixture_errors(db.reference());
    assert!(errors.contains(&error(
        "x",
        "`x` is already selected here. Give one of them an alias, like `other: x`."
    )));
    assert!(errors.contains(&error(
        "@bad",
        "Selections do not accept the directive `@bad`."
    )));
}

#[test]
fn a_variant_requires_an_enum_parent() {
    for (declaration, field, message) in [
        (
            "struct Name(String)",
            "field Name",
            "`Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "struct Range { from: Number }",
            "field Range",
            "`Range` is a struct, so it has no variant `Some`.",
        ),
        (
            "entity User",
            "field User",
            "`User` is an opaque entity, so it has no variant `Some`.",
        ),
        (
            "entity User",
            "field Array<User>",
            "`Array<User>` is a list, so it has no variant `Some`.",
        ),
        (
            "entity User",
            "field<T> T",
            "`T` is a type parameter, so it has no variant `Some`.",
        ),
    ] {
        let db = db_with_fixture(
            format!("iso(`{declaration}`) iso(`{field}.page => {{ when Some {{}} }}`)").as_str(),
        );
        assert_eq!(fixture_errors(db.reference()), [error("Some", message)]);
    }
}

#[test]
fn nothing_can_be_selected_on_a_field_that_writes_an_opaque_type() {
    let db = db_with_fixture(
        "iso(`field Root.plain to _`) iso(`field Root.page => { plain { level } }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "{ level }",
            "Field `Root.plain` has type `_`. Nothing can be selected on a `_`."
        )]
    );
}

#[test]
fn an_arm_selects_nothing_from_an_opaque_payload() {
    for (arm, at) in [("{ level }", "level"), ("match {}", "Ok")] {
        let db = db_with_fixture(
            format!(
                "iso(`field Root.loaded to Result<_>`) \
                 iso(`field Root.page => {{ match loaded {{ Ok => {arm}, Err => {{}} }} }}`)"
            )
            .as_str(),
        );
        assert_eq!(
            fixture_errors(db.reference()),
            [error(
                at,
                "The payload of `Ok` has type `_`. Nothing can be selected on a `_`."
            )],
            "{arm}"
        );
    }
}

#[test]
fn an_arm_of_an_opaque_payload_can_be_empty() {
    let db = db_with_fixture(
        "iso(`field Root.loaded to Result<_>`) \
         iso(`field Root.page => { match loaded { Ok => {}, Err => {} } }`)",
    );
    assert_eq!(fixture_errors(db.reference()), []);
}

#[test]
fn nothing_can_be_selected_on_a_member_whose_type_parameter_is_an_opaque_type() {
    let db = db_with_fixture(
        "iso(`struct Edge<T> { node: T }`) iso(`field Root.edge to Edge<_>`) \
         iso(`field Root.page => { edge { node { level } } }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "level",
            "`node` has type `_`. Nothing can be selected on a `_`."
        )]
    );
}

#[test]
fn an_opaque_type_takes_no_type_arguments() {
    let db = db_with_fixture("iso(`field Root.loaded to Result<_<String>>`)");
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "_<String>",
            "Wrong number of type arguments: `_` takes 0, and this type passes 1."
        )]
    );
}

#[test]
fn an_enum_error_says_which_field_or_payload_has_the_type() {
    for (target, body, message) in [
        (
            "Name",
            "renamed: choice { when Some {} }",
            "`choice` has type `Name`, and `Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "User",
            "choice { when Some {} }",
            "`choice` has type `User`, and `User` is an opaque entity, so it has no variant `Some`.",
        ),
        (
            "Array<User>",
            "choice { when Some {} }",
            "`choice` has type `Array<User>`, and `Array<User>` is a list, so it has no variant `Some`.",
        ),
        (
            "T",
            "choice { when Some {} }",
            "`choice` has type `T`, and `T` is a type parameter, so it has no variant `Some`.",
        ),
        (
            "Either<Name, T>",
            "choice { when Ok { when Some {} } }",
            "The payload of `Ok` has type `Name`, and `Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "Either<Name, T>",
            "match choice { Ok => { when Some {} }, Err => {} }",
            "The payload of `Ok` has type `Name`, and `Name` is a struct, so it has no variant `Some`.",
        ),
        (
            "Either<Name, T>",
            "match choice { _ => { when Some {} } }",
            "The payload of `_` is treated as a type parameter, so it has no variant `Some`.",
        ),
        (
            "Either<Name, T>",
            "match choice { _ => { itself { when Some {} } } }",
            "`itself` has the type of the payload of `_`, which is treated as a type parameter, so it has no variant `Some`.",
        ),
    ] {
        let db = db_with_fixture(
            format!(
                "iso(`struct Name(String)`) iso(`entity User`) iso(`enum Either<T, E> {{ Ok(T), Err(E) }}`) \
                 iso(`field<T> T.itself to T`) \
                 iso(`field<T> T.choice to {target}`) iso(`field<T> T.page => {{ {body} }}`)"
            )
            .as_str(),
        );
        assert_eq!(fixture_errors(db.reference()), [error("Some", message)]);
    }
}

#[test]
fn an_unknown_variant_is_reported_on_the_name_even_with_an_alias() {
    let db = db_with_fixture("iso(`field Option<String>.page => { absent: when Empty {} }`)");
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "Empty",
            "`Option<String>` declares no variant `Empty`."
        )]
    );
}

#[test]
fn an_incomplete_enum_cannot_rule_out_a_variant() {
    let db = db_with_fixture("iso(`enum Mode { 5 }`) iso(`field Mode.page => { when Off {} }`)");
    assert!(fixture_errors(db.reference()).is_empty());
}

#[test]
fn ok_rejects_a_field_of_the_error_type() {
    let db = db_with_fixture(
        "iso(`entity User`) iso(`entity Error`) iso(`field Error.message`) \
         iso(`enum Either<T, E> { Ok(T), Err(E) }`) \
         iso(`field Either<User, Error>.page => { when Ok { message } }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("message", "Field `User.message` is not defined.")]
    );
}

#[test]
fn a_variant_without_a_payload_selects_the_fields_of_unit() {
    let db = db_with_fixture(
        "iso(`field Unit.EmptyState`) iso(`field<T> T.describe`) \
         iso(`enum Mode { Off }`) iso(`field Mode.page => { when Off { EmptyState, describe, name } }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("name", "Field `Unit.name` is not defined.")]
    );
}

#[test]
fn a_variant_and_a_field_share_the_response_namespace() {
    let source = "iso(`field Option<String>.name`) iso(`field Option<String>.page => { Some: name, when Some {}, Some: {} }`)";
    let db = db_with_fixture(source);
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error(
                "Some",
                "`Some` is already selected here. Give one of them an alias, like `other: when Some { … }`."
            ),
            error(
                "Some",
                "`Some` is already selected here. Give one of them an alias, like `other: { … }`."
            ),
        ]
    );
    let first = source.find("Some").expect("the fixture selects `Some`");
    assert_eq!(related_starts(db.reference()), [first, first]);
}

#[test]
fn each_set_reports_its_duplicates_before_checks_on_its_selections() {
    let db = db_with_fixture(
        "iso(`field String.name`) iso(`field Option<String>.page => {
            outer: when Some @first { outer: name, inner: name, 1, inner: name @second }
            outer: when None {}
        }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error(
                "outer",
                "`outer` is already selected here. Give one of them an alias, like `other: when None { … }`."
            ),
            error("@first", "Selections do not accept the directive `@first`."),
            error(
                "inner",
                "`inner` is already selected here. Give one of them an alias, like `other: name`."
            ),
            error(
                "@second",
                "Selections do not accept the directive `@second`."
            ),
        ]
    );
}

#[test]
fn a_distinct_variant_alias_frees_the_variant_name_for_a_field() {
    let db = db_with_fixture(
        "iso(`field Option<String>.name`) iso(`field Option<String>.page => { Some: name, item: when Some {} }`)",
    );
    assert_eq!(fixture_errors(db.reference()), vec![]);
}

#[test]
fn a_partial_overlap_is_an_error() {
    let db = db_with_fixture(
        "iso(`enum Either<T, E> { Ok(T), Err(E) }`) \
         iso(`field<T> Either<T, String>.value`) \
         iso(`field<U> Either<U, String>.value`) \
         iso(`field<U> Either<Number, U>.value`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error(
                "value",
                "Field `Either<U, String>.value` is defined more than once."
            ),
            error(
                "value",
                "Field `Either<Number, U>.value` is defined more than once."
            ),
        ]
    );
}

#[test]
fn a_message_names_a_field_with_the_type_parameters_that_its_declaration_writes() {
    for (literals, expected) in [
        (
            "iso(`field<T> Option<T>.a<U>(v: U) => { a<Array<U>>([v]) }`)",
            [
                error(
                    "a",
                    "`Option<T>.a` selects itself on the same record: `Option<T>.a` selects `Option<T>.a`.",
                ),
                error(
                    "v",
                    "`Option<T>.a` reaches itself with a larger argument: `Option<T>.a` selects `Option<T>.a` with `v` inside a list, a record or a payload.",
                ),
            ]
            .as_slice(),
        ),
        (
            "iso(`field<T> Option<T>.a(v: Number, v: Number)`)",
            &[error("v", "`Option<T>.a` declares `v` more than once.")],
        ),
        (
            "iso(`field<T> Option<T>.a`) iso(`field<U> Option<U>.A`)",
            &[error(
                "A",
                "The names of the fields `Option<U>.A` and `Option<T>.a` differ only in case.",
            )],
        ),
        (
            "iso(`field<T> Option<T>.a => { a }`) iso(`field<U> Option<U>.a => { a }`)",
            &[
                error(
                    "a",
                    "`Option<T>.a` selects itself on the same record: `Option<T>.a` selects `Option<T>.a`.",
                ),
                error("a", "Field `Option<U>.a` is defined more than once."),
                error(
                    "a",
                    "`Option<U>.a` selects itself on the same record: `Option<U>.a` selects `Option<U>.a`.",
                ),
            ],
        ),
        (
            "iso(`field<T> Option<T>.a(v: Number)`) iso(`field Option<String>.b => { a }`)",
            &[error("a", "Missing argument `v` for `Option<T>.a`.")],
        ),
        (
            "iso(`field<T> Option<T>.a`) iso(`field Option<String>.b => { a(1) { b } }`)",
            &[
                error(
                    "1",
                    "Too many arguments for `Option<T>.a`. Expected 0, got 1.",
                ),
                error(
                    "{ b }",
                    "Field `Option<T>.a` declares no `to`, so its type is `_`. Nothing can be selected on a `_`.",
                ),
            ],
        ),
    ] {
        assert_eq!(
            fixture_errors(db_with_fixture(literals).reference()),
            expected,
            "{literals}"
        );
    }
}

#[test]
fn a_rejected_overlap_does_not_hide_a_later_disjoint_field() {
    let db = db_with_fixture(
        "iso(`field Array<Number>.first`) \
         iso(`field<T> Array<T>.first`) \
         iso(`field Array<String>.first to String`) \
         iso(`field String.length`) \
         iso(`field Root.strings to Array<String>`) \
         iso(`field Root.page => { strings { first { length } } }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "first",
            "Field `Array<T>.first` is defined more than once."
        ),]
    );
}

#[test]
fn a_rejected_field_on_a_type_parameter_does_not_exclude_a_field_on_another_entity() {
    let db = db_with_fixture(
        "iso(`field String.first`) iso(`field<T> T.first`) iso(`field Number.first`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("first", "Field `T.first` is defined more than once.")]
    );
}

#[test]
fn a_repeated_type_parameter_of_a_field_counts_once() {
    for fixture in [
        "iso(`field Root.get<T, T>(value: T)`) iso(`field Root.page => { get<Number>(1) }`)",
        "iso(`field<T> Option<T>.get<T>(value: T)`) iso(`field Option<Number>.page => { get(1) }`)",
    ] {
        let db = db_with_fixture(fixture);
        assert_eq!(
            fixture_errors(db.reference()),
            [error(
                "T",
                "The type parameter `T` is declared more than once."
            )],
            "{fixture}"
        );
    }
}

#[test]
fn a_field_parameter_is_out_of_scope_in_the_parent() {
    let db = db_with_fixture("iso(`field Array<Option<T>>.use<T>(value: T)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        [error("T", "Entity `T` is not defined.")]
    );
}

#[test]
fn a_selection_checks_its_argument_and_resolves_children_with_the_substituted_target() {
    let db = db_with_fixture(
        "iso(`field<T> Array<T>.get<U>(key: U) to T`) \
         iso(`field Array<Number>.page => { get<String>(1) { missing } }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error("1", "A value of type `Number` does not fit `String`."),
            error("missing", "Field `Number.missing` is not defined."),
        ]
    );
}

#[test]
fn loadable_type_arguments_put_the_inferred_types_first() {
    let literal = r#"fn() => get<String>("key")"#;
    let db = db_with_fixture(format!("iso(`field<T> T.get<U>(key: U)`) iso(`{literal}`)").as_str());
    let field = anonymous_field(db.reference(), CLIENT, loadable_text(literal))
        .as_ref()
        .expect("the loadable supplies both type arguments");
    let ReaderSelectionItem::Field(selection) = field.selection.as_ref() else {
        panic!("the fixture selects a field")
    };
    assert!(
        selection
            .type_arguments
            .iter()
            .map(FieldType::to_string)
            .eq(["Root", "String"])
    );
}

#[test]
fn a_duplicate_argument_reports_its_own_type_error_and_takes_a_value() {
    let db = db_with_fixture(
        "iso(`field String.use(n: Number, n: Missing)`) iso(`field String.page => { use(1, 2) }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error("n", "`String.use` declares `n` more than once."),
            error("Missing", "Entity `Missing` is not defined."),
        ]
    );
}

#[test]
fn a_field_that_is_defined_again_checks_its_selections_with_its_own_arguments() {
    let db = db_with_fixture(
        "iso(`field Root.take(n: Number)`) iso(`field Root.page(x: Number)`) iso(`field Root.page(y: Number) => { a: take(y), b: take(x) }`)",
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error("page", "Field `Root.page` is defined more than once."),
            error("x", "Undeclared variable `x` in `Root.page`."),
        ]
    );
}

#[test]
fn a_selection_is_an_error_unless_a_field_with_a_broken_parent_can_match_the_record() {
    for (fields, expected) in [
        (
            "iso(`field Missing.name`)",
            "Field `Pet<String>.name` is not defined."
                .to_owned()
                .wrap_some(),
        ),
        (
            "iso(`field Missing.name`) iso(`field User.name`)",
            "Field `Pet<String>.name` is not defined."
                .to_owned()
                .wrap_some(),
        ),
        (
            "iso(`field User.name`) iso(`field<T> Pet<T, Strin>.name`)",
            None,
        ),
        (
            "iso(`field User.name`) iso(`field<T> T<String>.name`)",
            None,
        ),
    ] {
        let declarations = format!("iso(`entity Pet<T>`) iso(`entity User`) {fields}");
        let page = "iso(`field Pet<String>.page => { name }`)";
        let db = db_with(&[("src/fields.ts", declarations.as_str()), (FIXTURE, page)]);
        assert_eq!(
            fixture_errors(db.reference())
                .into_iter()
                .map(|(_, message)| message)
                .collect::<Vec<_>>(),
            expected.into_iter().collect::<Vec<_>>(),
            "{fields}"
        );
    }
}

#[test]
fn a_selection_set_below_a_name_that_is_not_defined_has_no_errors() {
    for selection_set in ["{ e, e }", "{ { e } }", "{ e @first }"] {
        for (literal, broken) in [
            (
                format!("field Root.page => {{ missing {selection_set} }}"),
                error("missing", "Field `Root.missing` is not defined."),
            ),
            (
                format!("field Missing.page => {selection_set}"),
                error("Missing", "Entity `Missing` is not defined."),
            ),
        ] {
            let source = format!("iso(`{literal}`)");
            let db = db_with(&[
                ("src/e.ts", "iso(`field Root.e`)"),
                (FIXTURE, source.as_str()),
            ]);
            assert_eq!(fixture_errors(db.reference()), [broken], "{literal}");
        }
    }
}

#[test]
fn a_repeated_name_is_an_error_below_each_field_that_is_defined() {
    let definitions = [
        "entity Pet",
        "field Root.pet to Pet",
        "field Root.opt to Option<Pet>",
        "field Root.g<T>(a: T) to Pet",
        "field Root.broken to Missing",
        "enum Half { Off, On(Pet), ?? }",
        "field Root.half to Half",
        "field Root.n",
    ]
    .map(|literal| format!("iso(`{literal}`)"))
    .join(" ");
    for selection in [
        "g<Missing>(1) { x, x }",
        "g<Number, Number>(1) { x, x }",
        "broken { x, x }",
        "match half { Off => {}, _ => { x, x } }",
        "match opt { _ => { x, x }, None => {} }",
        "match opt { None => {}, ?? => {}, _ => { x, x } }",
        "match opt { Nope => { x, x }, _ => {} }",
        "match opt { None => { x, x }, Some => {} }",
        "match pet { A => { x, x } }",
        "opt { a: when Nope { x, x } }",
        "n { x, x }",
        "pet { a: { x, x } }",
    ] {
        let source = format!("iso(`field Root.page => {{ {selection} }}`)");
        let db = db_with(&[
            ("src/definitions.ts", definitions.as_str()),
            (FIXTURE, source.as_str()),
        ]);
        let repeated = error(
            "x",
            "`x` is already selected here. Give one of them an alias, like `other: x`.",
        );
        let count = fixture_errors(db.reference())
            .iter()
            .filter(|error| **error == repeated)
            .count();
        assert_eq!(count, 1, "{selection}");
    }
}

fn config_with(plugins: &str) -> String {
    format!(r#"{{ "source_files": ["src/**"], "plugins": {plugins} }}"#)
}

fn plugin_db(plugins: &str, literals: &[&str]) -> IsographDb<TestProfile> {
    db_with_plugins(
        config_with(plugins).as_str(),
        &[(FIXTURE, file(literals).as_str())],
    )
}

#[test]
fn a_selection_finds_the_field_of_a_plugin() {
    let db = plugin_db(
        r#"{ "a": [["Root", "silly"], ["T", "generic"]] }"#,
        &["field Root.Page => { silly, generic }"],
    );
    assert_eq!(fixture_errors(db.reference()), []);
}

#[test]
fn a_selection_set_on_a_field_of_a_plugin_reads_its_target() {
    let db = plugin_db(
        r#"{ "a": [["Root", "silly to Name"]] }"#,
        &[
            "entity Name",
            "field Name.x",
            "field Root.Page => { silly { x } }",
        ],
    );
    assert_eq!(fixture_errors(db.reference()), []);
    let kind = selectable_kind(db.reference(), CLIENT, key("Root", "silly"));
    let target = "Name".intern().to::<EntityName>();
    assert_eq!(kind, &SelectableKind::To(target.wrap_some()).wrap_ok());
}

#[test]
fn a_target_of_a_field_of_a_plugin_can_name_the_type_parameter_of_the_parent() {
    let db = plugin_db(
        r#"{ "a": [["T", "same to T"]] }"#,
        &["field Root.Page => { same { missing } }"],
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("missing", "Field `Root.missing` is not defined.")]
    );
}

#[test]
fn a_selection_set_on_a_field_with_an_invalid_target_has_no_error() {
    let db = plugin_db(
        r#"{ "a": [["Root", "silly to Edge"]] }"#,
        &["entity Edge<T>", "field Root.Page => { silly { node } }"],
    );
    assert_eq!(fixture_errors(db.reference()), []);
}

#[test]
fn an_error_in_a_type_of_a_plugin_is_at_the_plugin_in_the_config() {
    for (definition, message) in [
        (
            r#"["String<T>", "silly"]"#,
            "The plugin `a` gives the field `String<T>.silly` the parent `String<T>`. Wrong number of type arguments: `String` takes 0, and this type passes 1.",
        ),
        (
            r#"["Root", "silly(size: Missing)"]"#,
            "The plugin `a` gives the field `Root.silly` the parameter `size: Missing`. Entity `Missing` is not defined.",
        ),
        (
            r#"["Root", "silly to Missing"]"#,
            "The plugin `a` gives the field `Root.silly` the target `Missing`. Entity `Missing` is not defined.",
        ),
        (
            r#"["T", "silly to String<T>"]"#,
            "The plugin `a` gives the field `T.silly` the target `String<T>`. Wrong number of type arguments: `String` takes 0, and this type passes 1.",
        ),
        (
            r#"["Root", "silly to String<T>"]"#,
            "The plugin `a` gives the field `Root.silly` the target `String<T>`. The type parameter `T` is not declared.",
        ),
        (
            r#"["T", "silly<T>(value: T)"]"#,
            "The plugin `a` gives the field `T.silly` the type parameter `T`. The type parameter `T` is declared more than once.",
        ),
        (
            r#"["U", "struct name: String"], ["Root", "silly<U>(value: U)"]"#,
            "The plugin `a` gives the field `Root.silly` the type parameter `U`. The type parameter `U` has the name of a type, so the name would refer to two types.",
        ),
        (
            r#"["Pet", "struct mood: Missing"]"#,
            "The plugin `a` gives the entity `Pet` the key `mood: Missing`. Entity `Missing` is not defined.",
        ),
        (
            r#"["Mood", "enum Happy, Hungry: Missing"]"#,
            "The plugin `a` gives the entity `Mood` the variant `Hungry(Missing)`. Entity `Missing` is not defined.",
        ),
        (
            r#"["Name", "wrapper Missing"]"#,
            "The plugin `a` gives the entity `Name` the payload `Missing`. Entity `Missing` is not defined.",
        ),
        (
            r#"["Pair", "<T, T> struct first: T"]"#,
            "The plugin `a` gives the entity `Pair` the type parameter `T`. The type parameter `T` is declared more than once.",
        ),
    ] {
        let plugins = format!(r#"{{ "a": ^[{definition}]^, "b": [] }}"#);
        let (config, spans) = unmarked(config_with(plugins.as_str()).as_str());
        let db = db_with_plugins(config.as_str(), &[]);
        assert_eq!(
            config_errors(db.reference(), CLIENT),
            &[Diagnostic::new(message, spans.first().copied())]
        );
    }
}

#[test]
fn an_error_that_a_plugin_returns_is_at_the_plugin_in_the_config_once() {
    for (definitions, page) in [
        (
            r#"["Pet", "error: No."]"#,
            "field Root.Page(pet: Pet) => { loud }",
        ),
        (
            r#"["Pet", "error: No."], ["Root", "pet to Pet"]"#,
            "field Root.Page => { pet { name }, loud }",
        ),
        (
            r#"["Root.silly", "error: No."], ["Root.pet", "error: No."]"#,
            "field Root.Page => { silly, pet, loud }",
        ),
        (
            r#"["entity_names", "error: No."], ["Pet", "error: No."]"#,
            "field Root.Page(pet: Pet) => { loud }",
        ),
        (
            r#"["Root.field_names", "error: No."], ["Root.silly", "error: No."]"#,
            "field Root.Page => { silly, loud }",
        ),
    ] {
        let plugins = format!(r#"{{ "a": ^[{definitions}, ["Root", "loud"]]^ }}"#);
        let (config, spans) = unmarked(config_with(plugins.as_str()).as_str());
        let db = db_with_plugins(config.as_str(), &[(FIXTURE, file(&[page]).as_str())]);
        assert_eq!(
            config_errors(db.reference(), CLIENT),
            &[Diagnostic::new("No.", spans.first().copied())],
            "{definitions}"
        );
        assert_eq!(fixture_errors(db.reference()), [], "{definitions}");
    }
}

#[test]
fn a_type_in_front_of_a_selection_set_with_an_error_of_a_plugin_is_not_undefined() {
    let db = plugin_db(
        r#"{ "a": [["Stay", "error: No."], ["Root", "loud"]] }"#,
        &["field Root.Page => Stay* { loud }"],
    );
    assert_eq!(fixture_errors(db.reference()), []);
}

#[test]
fn an_error_of_additions_is_reported_unless_the_fn_reaches_another_error() {
    for (page, expected) in [
        ("field Root.Page => { x: fn() => Page }", ["No."].as_slice()),
        ("field Root.Page => { Page }", &[]),
    ] {
        let config = config_with(r#"{ "a": [["additions", "unlisted error: No."]] }"#);
        let source = file(&[page, "fn() => Page"]);
        let db = db_with_plugins(config.as_str(), &[(FIXTURE, source.as_str())]);
        let messages = config_errors(db.reference(), CLIENT)
            .iter()
            .map(|error| error.message.lookup());
        assert_eq!(messages.collect::<Vec<_>>(), expected, "{page}");
    }
}

#[test]
fn a_use_of_a_name_in_no_list_shows_the_error_of_the_plugin() {
    let db = plugin_db(
        r#"{ "a": [["Pet", "unlisted error: No pet."], ["Root.silly", "unlisted error: No silly."]] }"#,
        &["field Root.Page(pet: Pet) => { silly }"],
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("Pet", "No pet."), error("silly", "No silly.")]
    );
    assert_eq!(config_errors(db.reference(), CLIENT), &[]);
}

#[test]
fn a_selection_on_an_entity_in_no_list_shows_the_error_of_the_field() {
    let db = plugin_db(
        r#"{ "a": [
            ["entity_names", "error: No list."],
            ["Pet", "struct name: String"],
            ["Pet.silly", "error: No silly."]
        ] }"#,
        &["field Pet.Card => { silly }"],
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error("silly", "No silly.")]
    );
}

#[test]
fn a_selection_passes_its_arguments_to_the_field_of_a_plugin() {
    let plugins =
        r#"{ "a": [["Edge<T>", "silly(first: T, global: Number @global, second: String)"]] }"#;
    for (selection, errors) in [
        (r#"silly(1, "a")"#, [].as_slice()),
        (
            r#"silly("b", "a")"#,
            &[error(
                "\"b\"",
                "A value of type `String` does not fit `Number`.",
            )],
        ),
        (
            "silly(1)",
            &[error(
                "silly",
                "Missing argument `second` for `Edge<T>.silly`.",
            )],
        ),
    ] {
        let page = format!("field Edge<Number>.Page => {{ {selection} }}");
        let db = plugin_db(plugins, &["entity Edge<T>", page.as_str()]);
        assert_eq!(fixture_errors(db.reference()), errors, "{selection}");
    }
}

#[test]
fn a_field_of_a_plugin_can_have_type_parameters_of_its_own() {
    let plugins = r#"{ "a": [["T", "silly<U>(value: U) to U"]] }"#;
    for (selection, expected) in [
        (
            r#"silly<String>("a") { missing }"#,
            error("missing", "Field `String.missing` is not defined."),
        ),
        (
            r#"silly<Number>("a") { missing }"#,
            error("\"a\"", "A value of type `String` does not fit `Number`."),
        ),
    ] {
        let page = format!("field Root.Page => {{ {selection} }}");
        let db = plugin_db(plugins, &[page.as_str()]);
        assert_eq!(
            fixture_errors(db.reference()).first(),
            expected.wrap_some().as_ref(),
            "{selection}"
        );
    }
}

#[test]
fn a_field_of_a_plugin_can_be_disposable() {
    let db = plugin_db(r#"{ "a": [["Root", "silly to String @disposable"]] }"#, &[]);
    assert_eq!(
        field_directive_set(db.reference(), CLIENT, key("Root", "silly")),
        &SelectableDeclarationDirectiveSet::Disposable.wrap_ok()
    );
}

#[test]
fn a_quick_fix_removes_an_extra_argument_of_the_field_of_a_plugin() {
    let db = plugin_db(
        r#"{ "a": [["Root", "silly"]] }"#,
        &["field Root.Page => { silly(1) }"],
    );
    let errors =
        iso_literal_validation_errors_in_file(db.reference(), CLIENT, source_path(FIXTURE));
    let fixes = errors
        .iter()
        .flatten()
        .flat_map(|error| error.code_actions.iter())
        .map(|fix| match fix {
            QuickFix::EditLiteral(edit) => edit.title.lookup(),
            QuickFix::CreateField(_) => "",
        })
        .collect::<Vec<_>>();
    assert_eq!(fixes, ["Remove extra arguments from `silly`"]);
}

#[test]
fn a_global_of_a_field_of_a_plugin_has_one_type_in_a_fn() {
    let db = plugin_db(
        r#"{ "a": [["Root", "silly(g: String @global)"]] }"#,
        &[
            "field Root.other(g: Number @global)",
            "fn() => { other, silly }",
        ],
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "fn",
            "The global `g` has the type `Number` in `Root.other` and the type `String` in `Root.silly`. A field or a `fn` can reach only one type for each global."
        )]
    );
}

#[test]
fn a_selection_checks_the_members_and_the_variants_of_an_entity_of_a_plugin() {
    let db = plugin_db(
        r#"{ "a": [
            ["Pet", "struct name: String, mood: Mood, toys: Array<Food>"],
            ["Mood", "enum Happy, Hungry: Food"],
            ["Food", "struct wants: String"]
        ] }"#,
        &[
            "field Pet.nick",
            "field Pet.Card(other: Pet) => { name, nick, a, toys { wants, b }, mood { when Hungry { wants, c }, when D {} } }",
        ],
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error("a", "Field `Pet.a` is not defined."),
            error("b", "Field `Food.b` is not defined."),
            error("c", "Field `Food.c` is not defined."),
            error("D", "`Mood` declares no variant `D`."),
        ]
    );
}

#[test]
fn a_value_of_an_entity_of_a_plugin_is_checked() {
    let db = plugin_db(
        r#"{ "a": [["Food", "struct wants: String"], ["Mood", "enum Happy, Hungry: Food"]] }"#,
        &[
            "field Root.feed(mood: Mood)",
            "field Root.Page => { a: feed(Mood.Happy), b: feed(Mood.Hungry(Food { wants: 1 })) }",
        ],
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [error(
            "1",
            "A value of type `Number` does not fit `String`."
        )]
    );
}

#[test]
fn a_plugin_can_define_a_wrapper_and_a_type_with_a_type_parameter() {
    let db = plugin_db(
        r#"{ "a": [["Name", "wrapper String"], ["Pair", "<T> struct first: T"]] }"#,
        &[
            "field Root.greet(name: Name)",
            "field Root.Page => { greet(Name(1)) }",
            "field Pair<Name>.Card => { first { missing } }",
        ],
    );
    assert_eq!(
        fixture_errors(db.reference()),
        [
            error("1", "A value of type `Number` does not fit `String`."),
            error("missing", "Field `Name.missing` is not defined."),
        ]
    );
}

#[test]
fn a_struct_of_a_plugin_can_have_an_id() {
    let db = plugin_db(r#"{ "a": [["Pet", "struct(name) name: String"]] }"#, &[]);
    assert_eq!(
        id_member(db.reference(), CLIENT, "Pet".intern().to()),
        &key("Pet", "name").wrap_some().wrap_ok()
    );
}

#[test]
fn a_literal_cannot_define_the_entity_of_a_plugin() {
    for (literal, span, message) in [
        (
            "struct Pet { name: String }",
            "Pet",
            "Entity `Pet` is defined more than once. The earlier definition is in the plugin `a`.",
        ),
        (
            "entity PET",
            "PET",
            "The names of the entities `PET` and `Pet` differ only in case. The earlier definition is in the plugin `a`.",
        ),
        (
            "field Pet.name",
            "name",
            "Field `Pet.name` is defined more than once. The earlier definition is in the plugin `a`.",
        ),
    ] {
        let db = plugin_db(r#"{ "a": [["Pet", "struct name: String"]] }"#, &[literal]);
        assert_eq!(fixture_errors(db.reference()), [error(span, message)]);
    }
}

#[test]
fn completion_offers_the_field_of_a_plugin() {
    let db = plugin_db(r#"{ "a": [["Root", "silly"]] }"#, &[]);
    assert_eq!(
        selectables_for_record(db.reference(), CLIENT, root_type().to())
            .iter()
            .map(|candidate| candidate.name.to_string())
            .collect::<Vec<_>>(),
        ["silly"]
    );
}

#[test]
fn a_literal_cannot_define_the_field_of_a_plugin() {
    for (plugins, literal, span, message) in [
        (
            r#"{ "a": [["Root", "silly"]] }"#,
            "field Root.silly",
            "silly",
            "Field `Root.silly` is defined more than once. The earlier definition is in the plugin `a`.",
        ),
        (
            r#"{ "a": [["Root", "silly"]] }"#,
            "field Root.Silly",
            "Silly",
            "The names of the fields `Root.Silly` and `Root.silly` differ only in case. The earlier definition is in the plugin `a`.",
        ),
        (
            r#"{ "a": [["Name", "first"]] }"#,
            "struct Name { first: String }",
            "first",
            "Field `Name.first` is defined more than once. The earlier definition is in the plugin `a`.",
        ),
        (
            r#"{ "a": [["Root", "silly"]] }"#,
            "field<T> T.silly",
            "silly",
            "Field `T.silly` is defined more than once. The earlier definition is in the plugin `a`.",
        ),
    ] {
        assert_eq!(
            fixture_errors(plugin_db(plugins, &[literal]).reference()),
            [error(span, message)]
        );
    }
}

/// The names are in both orders, because the order of interned names decides
/// which of two definitions with the same ID replaces the other.
#[test]
fn a_literal_conflicts_with_one_of_two_fields_that_a_plugin_has_on_an_entity() {
    for (name, other) in [("loud", "Loud"), ("Loud", "loud")] {
        let db = plugin_db(
            format!(r#"{{ "a": [["Edge<String>", "{name}"], ["Edge<Number>", "{other}"]] }}"#)
                .as_str(),
            &[
                "entity Edge<T>",
                format!("field Edge<Number>.{name}").as_str(),
            ],
        );
        let message = format!(
            "The names of the fields `Edge<Number>.{name}` and `Edge<Number>.{other}` differ only in case. The earlier definition is in the plugin `a`."
        );
        assert_eq!(
            fixture_errors(db.reference()),
            [error(name, message.as_str())]
        );
    }
}

#[test]
fn a_conflict_between_plugins_is_an_error_at_the_later_plugin_in_the_config() {
    for (plugins, message) in [
        (
            r#"{ "a": [["Root", "silly"]], "b": ^[["Root", "silly"]]^ }"#,
            "Field `Root.silly` is defined more than once, by the plugin `a` and by the plugin `b`.",
        ),
        (
            r#"{ "b": [["T", "silly"]], "a": ^[["Root", "silly"], ["String", "silly"]]^ }"#,
            "These fields have the same name, and a record can match more than one of them: `Root.silly` by the plugin `a`, `String.silly` by the plugin `a`, `T.silly` by the plugin `b`.",
        ),
        (
            r#"{ "a": ^[["T", "silly"], ["Root", "silly"]]^ }"#,
            "These fields have the same name, and a record can match more than one of them: `Root.silly` by the plugin `a`, `T.silly` by the plugin `a`.",
        ),
        (
            r#"{ "a": [["Root", "x"], ["Root", "X"]], "b": ^[["Root", "x"], ["Root", "X"]]^ }"#,
            "The names of these fields differ only in case: `Root.X` by the plugin `a` and by the plugin `b`, `Root.x` by the plugin `a` and by the plugin `b`.",
        ),
        (
            r#"{ "a": [["Pet", "struct name: String"]], "b": ^[["Pet", "struct name: Number"]]^ }"#,
            "Entity `Pet` is defined more than once, by the plugin `a` and by the plugin `b`.",
        ),
        (
            r#"{ "a": [["Pet", "struct name: String"]], "b": ^[["Pet", "name"]]^ }"#,
            "Field `Pet.name` is defined more than once, by the plugin `a` and by the plugin `b`.",
        ),
    ] {
        let (config, spans) = unmarked(config_with(plugins).as_str());
        let db = db_with_plugins(config.as_str(), &[]);
        let [span] = spans.as_slice() else {
            panic!("the test marks one value");
        };
        assert_eq!(
            config_errors(db.reference(), CLIENT),
            &[Diagnostic::new(message, span.dereference().wrap_some())]
        );
    }
}

#[test]
fn fields_of_plugins_without_a_common_record_do_not_conflict() {
    let db = plugin_db(
        r#"{ "a": [["Edge<String>", "node"]], "b": [["Edge<Number>", "node"]] }"#,
        &["entity Edge<T>"],
    );
    assert_eq!(config_errors(db.reference(), CLIENT), &[]);
}

#[test]
fn a_selection_of_a_field_that_two_plugins_define_has_no_error() {
    let db = plugin_db(
        r#"{ "a": [["Root", "silly"]], "b": [["Root", "silly"]] }"#,
        &["field Root.Page => { silly }"],
    );
    assert_eq!(fixture_errors(db.reference()), []);
}

#[test]
fn a_field_or_a_type_is_not_undefined_while_the_config_of_a_plugin_has_an_error() {
    let literals = file(&[
        "field Root.feed(food: Food, text: String)",
        "field Root.Page(food: Food) => { silly, feed($food, Text(1)) }",
    ]);
    for config in [config_with(r#"{ "a": 1 }"#), "{}".to_owned()] {
        let db = db_with_plugins(config.as_str(), &[(FIXTURE, literals.as_str())]);
        assert_eq!(fixture_errors(db.reference()), [], "{config}");
    }
}

#[test]
fn the_header_of_a_field_of_a_plugin_has_its_type_parameters() {
    let db = plugin_db(r#"{ "a": [["T", "generic"]] }"#, &[]);
    let parent = IsoType::Parameter("T".intern().to());
    let field = field_key("generic".intern().to(), parent.reference());
    assert_eq!(
        field_header(db.reference(), CLIENT, field),
        &"field<T> T.generic".to_owned().wrap_ok()
    );
}
