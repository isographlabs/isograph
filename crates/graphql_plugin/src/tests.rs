use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, EntityName, PluginFile, PluginPath, ProvidedDeclarations, ProvidedEntityBody,
    RelativePathToSourceFile,
};
use intern::string_key::Intern;
use iso_types::root_type;
use prelude::Postfix;
use serde_json::json;

use crate::{declarations_of_schema, files};

fn provided(schema: &str) -> ProvidedDeclarations {
    let path = RelativePathToSourceFile::in_config_directory("schema.graphql")
        .expect("the path is in the directory");
    let built_in_entities = ["Number", "Option", "Root", "String"]
        .map(|name| name.intern().to::<EntityName>())
        .to::<BTreeSet<_>>();
    let file = PluginFile {
        path,
        contents: schema,
    };
    declarations_of_schema(file, built_in_entities.reference())
}

/// The name and the type of each field that is not a field of `Root`.
fn types_of_fields(schema: &str) -> Vec<(String, String)> {
    provided(schema)
        .fields
        .into_iter()
        .filter(|field| field.parent != root_type())
        .map(|field| {
            let target = field.target.expect("each field has a type");
            (field.name.to_string(), target.to_string())
        })
        .collect()
}

/// The text in the schema and the message of each error.
fn errors(schema: &str) -> Vec<(&str, String)> {
    provided(schema)
        .errors
        .into_iter()
        .map(|error| {
            assert_eq!(error.location.path.to_string(), "schema.graphql");
            (
                &schema[error.location.span.0.as_usize_range()],
                error.message.to_string(),
            )
        })
        .collect()
}

#[test]
fn the_schema_is_the_only_file() {
    assert_eq!(
        files(json!({ "schema": "schema.graphql" }).reference()),
        PluginPath("schema.graphql".to_owned()).wrap_vec().wrap_ok()
    );
}

#[test]
fn an_unknown_key_is_an_error() {
    assert_eq!(
        files(json!({ "schem": "schema.graphql" }).reference()),
        Diagnostic::new("unknown field `schem`, expected `schema`", ()).wrap_err()
    );
}

#[test]
fn the_function_of_a_field_depends_on_its_outermost_list_and_on_its_parent() {
    let functions = provided("type Query { a: Int! b: Int c: [[Int]]! d: [Int] }")
        .fields
        .into_iter()
        .map(|field| (format!("{}.{}", field.parent, field.name), field.function.0))
        .collect::<BTreeMap<_, _>>();
    let expected = [
        ("Query.a", "readRecord"),
        ("Query.b", "readRecord"),
        ("Query.c", "readRecords"),
        ("Query.d", "readNullableRecords"),
        ("Root.a", "readRootRecord"),
        ("Root.b", "readRootRecord"),
        ("Root.c", "readRootRecords"),
        ("Root.d", "readNullableRootRecords"),
    ]
    .map(|(field, function)| (field.to_owned(), function));
    assert_eq!(functions, expected.to());
}

#[test]
fn a_struct_has_no_id_if_the_interface_node_does_not_declare_it() {
    let schema = "
        type Query implements Node { id: ID! name: String! }
        interface Node { name: String! }
    ";
    let provided = provided(schema);
    let query = provided
        .entities
        .iter()
        .find(|entity| entity.name == "Query")
        .expect("the object type is declared");
    let ProvidedEntityBody::Struct(struct_) = query.body.reference() else {
        panic!("an object type is a struct");
    };
    assert_eq!(struct_.id, None);
}

#[test]
fn a_schema_without_a_query_type_is_one_error_at_the_start() {
    let expected = [("", "The schema has no query type.".to_owned())];
    assert_eq!(errors(""), expected);
    assert_eq!(errors("type A { b: Int! }"), expected);
}

#[test]
fn a_field_with_an_undefined_type_is_an_error_and_keeps_the_name_of_the_type() {
    let schema = "type Query { a: [Missing!] }";
    assert_eq!(
        errors(schema),
        [("Missing", "Type `Missing` is not defined.".to_owned())]
    );
    assert_eq!(
        types_of_fields(schema),
        [("a".to_owned(), "Missing".to_owned())]
    );
}

#[test]
fn a_definition_that_did_not_parse_is_one_error() {
    let expected = |found: &str| {
        [(
            "}",
            format!("Expected {found}, found closing brace ('}}')."),
        )]
    };
    assert_eq!(
        errors("type Query { a: A! } type A { b }"),
        expected("colon (':')")
    );
    assert_eq!(errors("type Query { b }"), expected("colon (':')"));
}

#[test]
fn an_extension_that_did_not_parse_leaves_the_definition() {
    let schema = "extend type Query { a: } type Query { b: Int! }";
    assert_eq!(errors(schema).len(), 1);
    assert_eq!(
        types_of_fields(schema),
        [("b".to_owned(), "Number".to_owned())]
    );
}

#[test]
fn the_name_of_a_type_that_did_not_parse_is_taken() {
    let schema = "type Query { a: user! b: User! } type user type User { a: }";
    assert_eq!(
        types_of_fields(schema),
        [("a", "User_"), ("b", "User")].map(|(name, type_)| (name.to_owned(), type_.to_owned()))
    );
}

#[test]
fn a_repeated_field_is_an_error() {
    assert_eq!(
        errors("type Query { a: Int! b: Int! a: String! }"),
        [("a", "`a` is defined more than once.".to_owned())]
    );
}

#[test]
fn a_second_definition_and_an_extension_of_another_type_are_errors() {
    let schema = "
        type Query { a: A! }
        type A { b: Int! }
        type A { c: Int! }
        interface I { d: Int! }
        extend type I { e: Int! }
        extend type Missing { f: Int! }
    ";
    assert_eq!(
        errors(schema),
        [
            ("A", "Type `A` is defined more than once."),
            ("I", "Type `I` has no definition that this can extend."),
            (
                "Missing",
                "Type `Missing` has no definition that this can extend.",
            ),
        ]
        .map(|(text, message)| (text, message.to_owned()))
    );
}

#[test]
fn a_repeated_enum_value_is_an_error() {
    assert_eq!(
        errors("type Query enum A { B C B }"),
        [("B", "`B` is defined more than once.".to_owned())]
    );
}

#[test]
fn an_undefined_type_of_a_union_is_an_error() {
    assert_eq!(
        errors("type Query union A = Query | Missing"),
        [("Missing", "Type `Missing` is not defined.".to_owned())]
    );
}

#[test]
fn an_error_in_an_argument_or_a_member_is_at_that_place() {
    let schema = "
        type Query { a(b: Missing1!, c: Int, c: Int): Int! d(e: E, f: Missing2): Int! }
        input E { g: Missing3 h: Int h: Int }
    ";
    assert_eq!(
        errors(schema),
        [
            ("h", "`h` is defined more than once."),
            ("Missing3", "Type `Missing3` is not defined."),
            ("c", "`c` is defined more than once."),
            ("Missing1", "Type `Missing1` is not defined."),
            ("Missing2", "Type `Missing2` is not defined."),
        ]
        .map(|(text, message)| (text, message.to_owned()))
    );
}
