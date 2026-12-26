use std::collections::BTreeSet;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, EntityName, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use intern::string_key::Intern;
use isograph_parser::{
    LineEnding, StandaloneItem, format_standalone_declaration, parse_iso_literal, standalone_items,
};
use prelude::Postfix;

use crate::{ProvidedDeclarations, declarations_of_schema};

fn schema_path() -> RelativePathToSourceFile {
    let directory = AbsolutePath::try_from(std::env::temp_dir())
        .expect("the path of the temporary directory is absolute");
    let path = AbsolutePath::try_from(directory.as_path().join("schema.graphql"))
        .expect("the path of the temporary directory is absolute");
    let directory = CurrentWorkingDirectory::try_from(directory.reference())
        .expect("the path of the temporary directory is UTF-8");
    relative_path_from_absolute_and_working_directory(directory, path.reference())
        .expect("the path is UTF-8")
}

fn provided(schema: &str) -> ProvidedDeclarations {
    let built_in_entities = ["Number", "Option", "Root", "String"]
        .map(|name| name.intern().to::<EntityName>())
        .to::<BTreeSet<_>>();
    declarations_of_schema(schema_path(), schema, built_in_entities.reference())
}

/// The declarations, formatted without `@source`.
fn declarations(schema: &str) -> String {
    let ProvidedDeclarations {
        iso_text, errors, ..
    } = provided(schema);
    assert_eq!(errors, []);
    without_sources(iso_text.as_str())
}

fn without_sources(iso_text: &str) -> String {
    declarations_in(iso_text)
        .map(|declaration| {
            let text = declaration
                .split("@source(")
                .enumerate()
                .map(|(index, part)| match index {
                    0 => part,
                    _ => &part[end_of_group(part)..],
                })
                .collect::<String>();
            formatted(text.as_str()) + "\n"
        })
        .collect()
}

/// The offset after the parenthesis that closes a group which is already open
/// at the start of `text`.
fn end_of_group(text: &str) -> usize {
    text.char_indices()
        .scan(1, |depth, (offset, character)| {
            match character {
                '(' => *depth += 1,
                ')' => *depth -= 1,
                _ => {}
            }
            (offset, *depth).wrap_some()
        })
        .find(|(_, depth)| *depth == 0)
        .map(|(offset, _)| offset + 1)
        .expect("the group of `@source` is closed")
}

fn declarations_in(iso_text: &str) -> impl Iterator<Item = &str> {
    standalone_items(iso_text).filter_map(|item| match item {
        StandaloneItem::Declaration(range) => iso_text[range].wrap_some(),
        StandaloneItem::Comment(_) => None,
    })
}

fn formatted(declaration: &str) -> String {
    let parsed = parse_iso_literal(declaration);
    assert_eq!(parsed.errors, [], "{declaration}");
    format_standalone_declaration(declaration, parsed.tokens.as_slice(), LineEnding::Lf)
}

/// The text in the schema and the message of each error.
fn errors(schema: &str) -> Vec<(&str, String)> {
    provided(schema)
        .errors
        .into_iter()
        .map(|error| {
            assert_eq!(error.location.path, schema_path());
            (
                &schema[error.location.span.0.as_usize_range()],
                error.message.to_string(),
            )
        })
        .collect()
}

#[test]
fn a_schema_is_a_formatted_iso_file() {
    let schema = r#"type Query { viewer: User! }

type User implements Node {
  id: ID!
  "A \"👤\".\nIts name." name: String
}

interface Node { id: ID! }
"#;
    let expected = r#"// The Isograph compiler generated this file. Do not edit it.
// The compiler replaces it.
// It declares the types and the fields of a GraphQL schema.

struct Query @readonly @source(
  "schema.graphql"
  Option.Some(
    SourceRange {
      start: SourcePosition { line: 1, column: 6 }
      end: SourcePosition { line: 1, column: 11 }
    }
  )
) {}

field Query.viewer to User @readonly @provided @source(
  "schema.graphql"
  Option.Some(
    SourceRange {
      start: SourcePosition { line: 1, column: 14 }
      end: SourcePosition { line: 1, column: 20 }
    }
  )
)

field Root.query to Query @readonly @provided @disposable

struct User @readonly @source(
  "schema.graphql"
  Option.Some(
    SourceRange {
      start: SourcePosition { line: 3, column: 6 }
      end: SourcePosition { line: 3, column: 10 }
    }
  )
) {
  id: String @id @source(
    "schema.graphql"
    Option.Some(
      SourceRange {
        start: SourcePosition { line: 4, column: 3 }
        end: SourcePosition { line: 4, column: 5 }
      }
    )
  )
}

field User.name to Option<String> @readonly @provided @source(
  "schema.graphql"
  Option.Some(
    SourceRange {
      start: SourcePosition { line: 5, column: 26 }
      end: SourcePosition { line: 5, column: 30 }
    }
  )
) @description("A \"👤\".\nIts name.")
"#;
    assert_eq!(provided(schema).iso_text, expected);
}

#[test]
fn only_a_type_that_implements_node_has_an_id_as_a_member() {
    let schema = "
        type Query { a: A! b: B! c: C! d: D! }
        type A implements Node { id: ID! }
        type B { id: ID! }
        type C { name: String! }
        extend type C implements Node { id: ID! }
        type D implements Resource { id: ID! }
        interface Resource implements Node { id: ID! }
        interface Node { id: ID! }
    ";
    let expected = "\
struct A @readonly {
  id: String @id
}
struct B @readonly {}
field B.id to String @readonly @provided
struct C @readonly {
  id: String @id
}
field C.name to String @readonly @provided
struct D @readonly {
  id: String @id
}
struct Query @readonly {}
field Query.a to A @readonly @provided
field Query.b to B @readonly @provided
field Query.c to C @readonly @provided
field Query.d to D @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn the_type_of_a_field_leaves_out_the_outermost_list() {
    let schema = "type Query {
        a: String!  b: String
        c: [String!]!  d: [String!]
        e: [String]!  f: [String]
        g: [[Int!]!]!  h: [[Float]]
    }";
    let expected = "\
struct Query @readonly {}
field Query.a to String @readonly @provided
field Query.b to Option<String> @readonly @provided
field Query.c to String @readonly @provided
field Query.d to String @readonly @provided
field Query.e to Option<String> @readonly @provided
field Query.f to Option<String> @readonly @provided
field Query.g to Array<Number> @readonly @provided
field Query.h to Option<Array<Option<Number>>> @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn the_function_of_a_field_depends_on_its_outermost_type() {
    let schema = "type Query { a: Int! b: Int c: [Int]! d: [Int] }";
    let functions = provided(schema)
        .functions
        .into_iter()
        .map(|((parent, name), function)| (format!("{parent}.{name}"), function.0))
        .collect::<Vec<_>>();
    assert_eq!(
        functions,
        [
            ("Query.a", "readRecord"),
            ("Query.b", "readRecord"),
            ("Query.c", "readRecords"),
            ("Query.d", "readNullableRecords"),
            ("Root.query", "request"),
        ]
        .map(|(field, function)| (field.to_owned(), function))
    );
}

#[test]
fn each_built_in_scalar_has_an_entity_and_a_custom_scalar_keeps_its_name() {
    let schema = "
        scalar DateTime
        scalar ID
        type Query { a: ID! b: String! c: Int! d: Float! e: Boolean! f: DateTime! }
    ";
    let expected = "\
struct Query @readonly {}
field Query.a to String @readonly @provided
field Query.b to String @readonly @provided
field Query.c to Number @readonly @provided
field Query.d to Number @readonly @provided
field Query.e to Boolean @readonly @provided
field Query.f to DateTime @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn an_enum_has_a_variant_for_each_value() {
    let schema = r#"
        type Query { a: Order! b: [Order!] }
        "The order"
        enum Order { CREATED_ASC "The old one" created_asc _1536X1536 }
        extend enum Order { ASC }
    "#;
    let expected = "\
enum Order @readonly @description(\"The order\") {
  ASC
  CREATED_ASC
  Created_asc @description(\"The old one\")
  V_1536X1536
}
struct Query @readonly {}
field Query.a to Order @readonly @provided
field Query.b to Order @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_variant_whose_name_is_taken_gets_an_underscore() {
    let schema = "
        type Query { a: A! }
        enum A { asc ASC _1 V_1 Asc }
    ";
    let expected = "\
enum A @readonly {
  ASC
  Asc
  Asc_
  V_1
  V_1_
}
struct Query @readonly {}
field Query.a to A @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_repeated_enum_value_and_an_extension_of_another_type_are_errors() {
    let schema = "
        type Query { a: A! }
        enum A { B C B }
        extend enum Query { D }
    ";
    assert_eq!(
        errors(schema),
        [
            ("B", "The enum value `A.B` is defined more than once."),
            ("Query", "Type `Query` is not an enum."),
        ]
        .map(|(text, message)| (text, message.to_owned()))
    );
}

#[test]
fn a_union_has_a_variant_for_each_type() {
    let schema = "
        type Query { a: search! }
        union search = users | _Post
        extend union search = Ad
        type users { b: Int! }
        type _Post { c: Int! }
        type Ad { d: Int! }
    ";
    let expected = "\
struct Ad @readonly {}
field Ad.d to Number @readonly @provided
struct Query @readonly {}
field Query.a to Search @readonly @provided
field Root.query to Query @readonly @provided @disposable
enum Search @readonly {
  Ad(Ad)
  Users(Users)
  V_Post(V_Post)
}
struct Users @readonly {}
field Users.b to Number @readonly @provided
struct V_Post @readonly {}
field V_Post.c to Number @readonly @provided
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_union_with_a_type_that_has_no_variant_is_an_error() {
    let schema = "
        type Query { a: A! }
        union A = Query | Query | Missing | Node
        interface Node { id: ID! }
        extend union Query = A
    ";
    assert_eq!(
        errors(schema),
        [
            ("Query", "Union `A` has the type `Query` more than once."),
            ("Missing", "Type `Missing` is not defined."),
            (
                "Node",
                "`Node` is an interface. Only a field can have it as its type.",
            ),
            ("Query", "Type `Query` is not a union."),
        ]
        .map(|(text, message)| (text, message.to_owned()))
    );
}

#[test]
fn an_interface_is_an_enum_of_the_object_types_that_implement_it() {
    let schema = "
        type Query { actor: Actor! actors: [Actor] }
        interface Actor { login(short: Boolean): String! team: Team }
        type Bot implements Actor
        type users
        extend type users implements Member & Actor
        type _App implements Member
        interface Member
        extend interface Member implements Actor
        type Team { a: Int! }
    ";
    let expected = "\
enum Actor @readonly {
  Bot(Bot)
  Users(Users)
  V_App(V_App)
}
field Actor.login(short: Option<Boolean>) to String @readonly @provided
field Actor.team to Option<Team> @readonly @provided
struct Bot @readonly {}
struct Query @readonly {}
field Query.actor to Actor @readonly @provided
field Query.actors to Option<Actor> @readonly @provided
field Root.query to Query @readonly @provided @disposable
struct Team @readonly {}
field Team.a to Number @readonly @provided
struct Users @readonly {}
struct V_App @readonly {}
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn an_interface_that_no_type_implements_is_an_enum_without_variants() {
    let schema = "type Query { a: Empty } interface Empty { b: Int! }";
    let expected = "\
enum Empty @readonly {}
field Empty.b to Number @readonly @provided
struct Query @readonly {}
field Query.a to Option<Empty> @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn the_source_of_a_variant_is_the_name_after_implements() {
    let schema = "\
type Query { a: A! }
interface A
interface B implements A
type C implements B
interface D implements A
type E implements B & A & D
";
    let iso_text = provided(schema).iso_text;
    let enum_ = declarations_in(iso_text.as_str())
        .next()
        .expect("the first declaration is the enum");
    let expected = r#"enum A @readonly @source(
  "schema.graphql"
  Option.Some(
    SourceRange {
      start: SourcePosition { line: 2, column: 11 }
      end: SourcePosition { line: 2, column: 12 }
    }
  )
) {
  C(C) @source(
    "schema.graphql"
    Option.Some(
      SourceRange {
        start: SourcePosition { line: 4, column: 19 }
        end: SourcePosition { line: 4, column: 20 }
      }
    )
  )
  E(E) @source(
    "schema.graphql"
    Option.Some(
      SourceRange {
        start: SourcePosition { line: 6, column: 23 }
        end: SourcePosition { line: 6, column: 24 }
      }
    )
  )
}"#;
    assert_eq!(enum_, expected);
}

#[test]
fn interfaces_that_implement_each_other_have_the_same_variants() {
    let schema = "
        type Query { a: A! b: B! }
        interface A implements B
        interface B implements A
        type C implements A
    ";
    let expected = "\
enum A @readonly {
  C(C)
}
enum B @readonly {
  C(C)
}
struct C @readonly {}
struct Query @readonly {}
field Query.a to A @readonly @provided
field Query.b to B @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn an_id_stays_a_member_while_the_interface_node_does_not_parse() {
    let schema = "type Query implements Node { id: ID! } interface Node { id: }";
    let expected = "\
struct Query @readonly {
  id: String @id
}
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(
        without_sources(provided(schema).iso_text.as_str()),
        expected
    );
}

#[test]
fn a_type_can_implement_only_an_interface() {
    let schema = "
        type Query implements Missing
        interface A implements Query
        extend interface Query { a: Int! }
    ";
    assert_eq!(
        errors(schema),
        [
            ("Missing", "Type `Missing` is not defined."),
            ("Query", "Type `Query` is not an interface."),
            ("Query", "Type `Query` is not an interface."),
        ]
        .map(|(text, message)| (text, message.to_owned()))
    );
}

#[test]
fn an_argument_and_a_member_of_an_input_object_write_each_list() {
    let schema = r#"
        type Query {
          pets("The number of pets" first: Int! = 10, after: String, filter: Filter): [Int!]!
        }
        input Filter { tags: [String!]! "The age" age: Int! = 0 or: [Filter] }
        extend input Filter { days: [[Day!]!] }
        enum Day { MONDAY }
    "#;
    let expected = "\
enum Day @readonly {
  MONDAY
}
struct Filter @readonly {
  age: Number @description(\"The age\")
  days: Option<Array<Array<Day>>>
  or: Option<Array<Option<Filter>>>
  tags: Array<String>
}
struct Query @readonly {}
field Query.pets(
  first: Number @description(\"The number of pets\")
  after: Option<String>
  filter: Option<Filter>
) to Number @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn an_argument_and_a_member_can_have_a_type_that_starts_with_an_underscore() {
    let schema = "
        type Query { tokens(filter: Token_filter, subgraphError: _ErrorPolicy_! = deny): Int! }
        input Token_filter { _and: [Token_filter] symbols: _text }
        enum _ErrorPolicy_ { allow }
        scalar _text
    ";
    let expected = "\
struct Query @readonly {}
field Query.tokens(
  filter: Option<Token_filter>
  subgraphError: V_ErrorPolicy_
) to Number @readonly @provided
field Root.query to Query @readonly @provided @disposable
struct Token_filter @readonly {
  _and: Option<Array<Option<Token_filter>>>
  symbols: Option<V_text>
}
enum V_ErrorPolicy_ @readonly {
  Allow
}
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn an_argument_or_a_member_whose_name_is_taken_or_not_valid_gets_an_underscore() {
    let schema = "
        type Query { a(true: B, true_: Int, x: Int, X: Int): Int! }
        input B { true: Int, x: Int, X: Int }
    ";
    let expected = "\
struct B @readonly {
  X: Option<Number>
  true: Option<Number>
  x_: Option<Number>
}
struct Query @readonly {}
field Query.a(
  true__: Option<B>
  true_: Option<Number>
  x: Option<Number>
  X: Option<Number>
) to Number @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_member_of_an_extension_has_its_own_source() {
    let schema = "\
type Query { a(b: B): Int! }
input B
extend input B { c: Int! }
";
    let iso_text = provided(schema).iso_text;
    let struct_ = declarations_in(iso_text.as_str())
        .next()
        .expect("the first declaration is the struct");
    let expected = r#"struct B @readonly @source(
  "schema.graphql"
  Option.Some(
    SourceRange {
      start: SourcePosition { line: 2, column: 7 }
      end: SourcePosition { line: 2, column: 8 }
    }
  )
) {
  c: Number @source(
    "schema.graphql"
    Option.Some(
      SourceRange {
        start: SourcePosition { line: 3, column: 18 }
        end: SourcePosition { line: 3, column: 19 }
      }
    )
  )
}"#;
    assert_eq!(struct_, expected);
}

#[test]
fn an_error_in_an_argument_or_a_member_is_at_that_place() {
    let schema = "
        type Query { a(b: Missing1!, c: Int, c: Int): Int! d(e: E, f: Missing2, g: Node!): Int! }
        input E { g: Missing3 h: Int h: Int i: Node }
        interface Node { id: ID! }
        extend input Query { k: Int }
    ";
    assert_eq!(
        errors(schema),
        [
            ("Missing1", "Type `Missing1` is not defined."),
            ("c", "Field `Query.a` has the argument `c` more than once."),
            ("Missing2", "Type `Missing2` is not defined."),
            (
                "Node",
                "`Node` is an interface. Only a field can have it as its type.",
            ),
            ("Missing3", "Type `Missing3` is not defined."),
            ("h", "Field `E.h` is defined more than once."),
            (
                "Node",
                "`Node` is an interface. Only a field can have it as its type.",
            ),
            ("Query", "Type `Query` is not an input object."),
        ]
        .map(|(text, message)| (text, message.to_owned()))
    );
}

#[test]
fn a_schema_names_its_query_type() {
    let schema = "
        schema { query: Start mutation: Query }
        type Start { a: Int! }
        type Query { b: Int! }
    ";
    let expected = "\
field Root.query to Start @readonly @provided @disposable
struct Start @readonly {}
field Start.a to Number @readonly @provided
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn types_that_name_each_other_are_declared_once() {
    let schema = "
        type Query { person: Person! query: Query! }
        type Person { friends: [Person!]! }
    ";
    let expected = "\
struct Person @readonly {}
field Person.friends to Person @readonly @provided
struct Query @readonly {}
field Query.person to Person @readonly @provided
field Query.query to Query @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn mutations_are_left_out() {
    let schema = "
        type Query { a: Int! }
        type Mutation { b: B! }
        type B { c: Undefined! }
    ";
    let expected = "\
struct Query @readonly {}
field Query.a to Number @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_type_that_starts_with_an_underscore_has_a_prefix_and_a_field_keeps_its_name() {
    let schema = "
        type Query { _service: _Service! entities: _text }
        type _Service { _id: ID! }
        scalar _text
    ";
    let expected = "\
struct Query @readonly {}
field Query._service to V_Service @readonly @provided
field Query.entities to Option<V_text> @readonly @provided
field Root.query to Query @readonly @provided @disposable
struct V_Service @readonly {}
field V_Service._id to String @readonly @provided
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_schema_without_a_query_type_is_one_error_at_the_start() {
    let expected = [("", "The schema has no query type.".to_owned())];
    assert_eq!(errors(""), expected);
    assert_eq!(errors("type A { b: Int! }"), expected);
    assert_eq!(errors("scalar Query"), expected);
}

#[test]
fn a_type_without_fields_is_an_empty_struct() {
    let expected = "\
struct Query @readonly {}
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations("type Query"), expected);
}

#[test]
fn a_keyword_of_iso_is_the_name_of_a_field() {
    let schema = "type Query { field: Int! fn: Int! struct: Int! to: Int! true: Int! when: Int! }";
    let names = ["field", "fn", "struct", "to", "true", "when"];
    let expected = names
        .map(|name| format!("field Query.{name} to Number @readonly @provided\n"))
        .concat();
    assert_eq!(
        declarations(schema),
        format!(
            "struct Query @readonly {{}}\n{expected}\
             field Root.query to Query @readonly @provided @disposable\n"
        )
    );
}

#[test]
fn a_field_with_an_undefined_type_is_an_error_at_the_type() {
    let schema = "type Query { a: [Missing!] b: Int! }";
    assert_eq!(
        errors(schema),
        [("Missing", "Type `Missing` is not defined.".to_owned())]
    );
    assert_eq!(
        without_sources(provided(schema).iso_text.as_str()),
        "\
struct Query @readonly {}
field Query.b to Number @readonly @provided
field Root.query to Query @readonly @provided @disposable
"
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
    assert_eq!(errors("schema { query }"), expected("colon (':')"));
}

#[test]
fn the_name_of_a_type_that_did_not_parse_is_taken() {
    let schema = "type Query { a: user! } type user type User { a: }";
    let expected = "\
struct Query @readonly {}
field Query.a to User_ @readonly @provided
field Root.query to Query @readonly @provided @disposable
struct User_ @readonly {}
";
    assert_eq!(
        without_sources(provided(schema).iso_text.as_str()),
        expected
    );
}

#[test]
fn an_entity_has_the_name_of_its_type_with_an_uppercase_letter_at_the_start() {
    let schema = "
        schema { query: query_root }
        type query_root { users: [users!]! timezone: timestamptz! }
        type users { camelCase: Int! }
        scalar timestamptz
    ";
    let expected = "\
struct Query_root @readonly {}
field Query_root.timezone to Timestamptz @readonly @provided
field Query_root.users to Users @readonly @provided
field Root.query to Query_root @readonly @provided @disposable
struct Users @readonly {}
field Users.camelCase to Number @readonly @provided
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_type_with_the_name_of_a_built_in_entity_gets_an_underscore() {
    let schema = "
        schema { query: Root }
        type Root { a: option! b: Number! c: Int! d: string! e: String! }
        type option
        scalar Number
        scalar string
    ";
    let expected = "\
struct Option_ @readonly {}
field Root.query to Root_ @readonly @provided @disposable
struct Root_ @readonly {}
field Root_.a to Option_ @readonly @provided
field Root_.b to Number_ @readonly @provided
field Root_.c to Number @readonly @provided
field Root_.d to String_ @readonly @provided
field Root_.e to String @readonly @provided
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_name_that_is_taken_gets_an_underscore() {
    let schema = "
        type Query { url: Url! URL: URL! a: date! b: Date! c: Date_! }
        scalar Url
        scalar URL
        scalar date
        scalar Date
        scalar Date_
    ";
    let expected = "\
struct Query @readonly {}
field Query.URL to URL @readonly @provided
field Query.a to Date__ @readonly @provided
field Query.b to Date @readonly @provided
field Query.c to Date_ @readonly @provided
field Query.url_ to Url_ @readonly @provided
field Root.query to Query @readonly @provided @disposable
";
    assert_eq!(declarations(schema), expected);
}

#[test]
fn a_repeated_field_is_an_error() {
    assert_eq!(
        errors("type Query { a: Int! b: Int! a: String! }"),
        [("a", "Field `Query.a` is defined more than once.".to_owned())]
    );
}

#[test]
fn a_second_definition_and_an_extension_of_another_type_are_errors() {
    let schema = "
        schema { query: Query }
        extend schema { query: A }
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
            ("A", "The schema has more than one query type."),
            ("A", "Type `A` is defined more than once."),
            ("I", "Type `I` is not an object type."),
            ("Missing", "Type `Missing` is not defined."),
        ]
        .map(|(text, message)| (text, message.to_owned()))
    );
}
