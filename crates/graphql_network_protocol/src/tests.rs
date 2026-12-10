use std::path::Path;

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use intern::string_key::Intern;
use isograph_compiler::{
    ClientId, CompilationProfile, DeclaredFieldError, DefinitionLocation, EmptyDirectiveSet,
    Entity, ExecutionPlan, ExecutionPlanError, ExecutionPlanStep, ExecutionPlanStepKind,
    FileMembership, IncludeFile, IsographDb, NetworkProtocol, Selectable,
    SelectableDeclarationDirectiveSet, SelectableKey, SelectableTarget, UnionWrapper, Wrapper,
    WrapperVariant, compiler_errors_in_file, entrypoint_execution_plan,
    iso_literal_validation_errors_in_file, schema_file_paths,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use span::Span;

use crate::{
    GraphQLNetworkProtocol, SchemaEntity, entity_named, fields_named, graphql_entities,
    graphql_schema_file_errors, graphql_selectables, graphql_selectables_named, parsed_schema_file,
};

struct GraphQLProfile;

impl CompilationProfile for GraphQLProfile {
    type HostLanguage = TypeScriptHostLanguage;
    type NetworkProtocol = GraphQLNetworkProtocol;
}

type Db = IsographDb<GraphQLProfile>;

const SCHEMA_FILE: FileMembership = FileMembership {
    source_file: IncludeFile::Skip,
    schema_file: IncludeFile::Include,
};

const CLIENT: ClientId = ClientId(1);

fn path(s: &str) -> RelativePathToSourceFile {
    s.intern().to()
}

fn entity(s: &str) -> EntityName {
    s.intern().to()
}

fn selectable(s: &str) -> SelectableName {
    s.intern().to()
}

/// A database with each `(path, contents)` on disk as a schema file. Every file is inserted
/// before the first lookup (integration.md, Known gap).
fn db_with(files: &[(&str, &str)]) -> Db {
    let mut db = Db::default();
    for (file, contents) in files {
        db.insert_disk_file(path(file), SCHEMA_FILE, contents.dereference().to_owned());
    }
    db
}

/// The location of the first `needle` in `contents`, the text of `file`.
fn located(file: &str, contents: &str, needle: &str) -> DefinitionLocation {
    let start = contents
        .find(needle)
        .expect("the fixture contains the needle");
    DefinitionLocation {
        path: path(file),
        span: Span::from_usize(start, start + needle.len()),
    }
}

/// The location of `name` at the start of the first `context` in `contents`.
fn located_in(file: &str, contents: &str, context: &str, name: &str) -> DefinitionLocation {
    let start = contents
        .find(context)
        .expect("the fixture contains the context");
    DefinitionLocation {
        path: path(file),
        span: Span::from_usize(start, start + name.len()),
    }
}

/// The type named `name`, which the fixture defines exactly once.
fn unique(db: &Db, name: &str) -> SchemaEntity {
    entity_named(db, CLIENT, entity(name))
        .cloned()
        .expect("the fixture defines this type exactly once")
}

/// Each schema file error message of `file` and the text its span covers.
fn schema_file_errors(db: &Db, file: &str, contents: &str) -> Vec<(String, String)> {
    graphql_schema_file_errors(db, CLIENT, path(file))
        .clone()
        .expect("the test inserted the file")
        .into_iter()
        .map(|error| {
            (
                error.item.to_string(),
                contents[error.location.as_usize_range()].to_owned(),
            )
        })
        .collect()
}

/// The selectable named `name` on `parent`, which the fixture defines exactly once.
fn field(db: &Db, parent: &str, name: &str) -> Selectable {
    match graphql_selectables_named(db, CLIENT, entity(parent), selectable(name)).as_slice() {
        [selectable] => selectable.clone(),
        [] | [_, _, ..] => panic!("the fixture defines `{parent}.{name}` exactly once"),
    }
}

fn parsed(wrapper: Wrapper<EntityName>) -> Option<SelectableTarget> {
    SelectableTarget::Parsed(wrapper).wrap_some()
}

/// The names of every selectable of `parent`, in order.
fn selectable_names(db: &Db, parent: &str) -> Vec<String> {
    graphql_selectables(db, CLIENT, entity(parent))
        .iter()
        .map(|selectable| selectable.name.to_string())
        .collect()
}

fn nullable(variant: WrapperVariant<EntityName>) -> Wrapper<EntityName> {
    Wrapper::Union(UnionWrapper(vec![variant, WrapperVariant::Null]))
}

#[test]
fn should_include_schema_file_includes_graphql_and_graphqls() {
    for file in ["a.graphql", "schema/a.graphqls"] {
        assert_eq!(
            GraphQLNetworkProtocol::should_include_schema_file(Path::new(file)),
            IncludeFile::Include,
            "{file}"
        );
    }
    for file in ["a.gql", "a.ts", "a.json", "graphql", ""] {
        assert_eq!(
            GraphQLNetworkProtocol::should_include_schema_file(Path::new(file)),
            IncludeFile::Skip,
            "{file}"
        );
    }
}

#[test]
fn schema_file_paths_are_disk_paths_and_the_clients_editor_buffer_paths_sorted() {
    let mut db = db_with(&[("b.graphql", ""), ("a.graphql", "")]);
    assert_eq!(
        schema_file_paths(&db, CLIENT).clone(),
        vec![path("a.graphql"), path("b.graphql")]
    );
    db.set_editor_buffer(CLIENT, path("c.graphql"), SCHEMA_FILE, String::new());
    db.set_editor_buffer(CLIENT, path("a.graphql"), SCHEMA_FILE, String::new());
    assert_eq!(
        schema_file_paths(&db, CLIENT).clone(),
        vec![path("a.graphql"), path("b.graphql"), path("c.graphql")]
    );
    assert_eq!(
        schema_file_paths(&db, ClientId(2)).clone(),
        vec![path("a.graphql"), path("b.graphql")]
    );
    db.remove_disk_file(path("b.graphql"));
    assert_eq!(
        schema_file_paths(&db, ClientId(2)).clone(),
        vec![path("a.graphql")]
    );
}

#[test]
fn parsed_schema_file_parses_the_clients_buffer_and_is_none_without_text() {
    let mut db = db_with(&[("a.graphql", "type Disk { a: A }")]);
    db.set_editor_buffer(
        CLIENT,
        path("a.graphql"),
        SCHEMA_FILE,
        "type Open { a: A }".to_owned(),
    );
    let definitions = |client: ClientId| {
        parsed_schema_file(&db, client, path("a.graphql"))
            .clone()
            .expect("the file has text")
            .definitions
            .len()
    };
    assert_eq!(definitions(CLIENT), 1);
    assert!(entity_named(&db, CLIENT, entity("Open")).is_some());
    assert_eq!(entity_named(&db, CLIENT, entity("Disk")), None);
    assert!(entity_named(&db, ClientId(2), entity("Disk")).is_some());
    assert_eq!(
        parsed_schema_file(&db, CLIENT, path("missing.graphql")).clone(),
        None
    );
}

#[test]
fn a_failed_schema_definition_is_one_schema_file_error_on_its_span() {
    let text = "type A { id: ID! }\ntype { x: Int }\nscalar ID";
    let db = db_with(&[("a.graphql", text)]);
    let errors = graphql_schema_file_errors(&db, CLIENT, path("a.graphql"))
        .clone()
        .expect("the test inserted the file");
    assert_eq!(
        errors
            .iter()
            .map(|error| &text[error.location.as_usize_range()])
            .collect::<Vec<_>>(),
        vec!["{"]
    );
    assert_eq!(
        graphql_schema_file_errors(&db, CLIENT, path("b.graphql")).clone(),
        None
    );
    let clean = db_with(&[("a.graphql", "type A { id: ID! }")]);
    assert_eq!(
        graphql_schema_file_errors(&clean, CLIENT, path("a.graphql")).clone(),
        Vec::new().wrap_some()
    );
}

#[test]
fn a_definition_merges_with_extensions_in_any_order_and_file() {
    for files in [
        [
            ("a.graphql", "type User { id: ID! }"),
            ("b.graphql", "extend type User { name: String }"),
        ],
        [
            ("a.graphql", "extend type User { name: String }"),
            ("b.graphql", "type User { id: ID! }"),
        ],
    ] {
        let db = db_with(&files);
        let user = unique(&db, "User");
        assert_eq!(user.extensions.len(), 1, "{files:?}");
        assert_ne!(user.definition.path, user.extensions[0].path, "{files:?}");
        assert_eq!(
            fields_named(&db, CLIENT, entity("User"), selectable("name"))
                .iter()
                .map(|field| field.path)
                .collect::<Vec<_>>(),
            vec![user.extensions[0].path],
            "{files:?}"
        );
        assert_eq!(
            fields_named(&db, CLIENT, entity("User"), selectable("id")).len(),
            1,
            "{files:?}"
        );
        assert_eq!(selectable_names(&db, "User"), ["id", "name", "__typename"]);
    }
}

#[test]
fn a_type_defined_twice_is_two_entities_and_an_error_on_each_definition() {
    let a = "type User { a: A } type Query { a: A }";
    let b = "type User { b: B }";
    let db = db_with(&[("a.graphql", a), ("b.graphql", b)]);
    assert_eq!(
        graphql_entities(&db, CLIENT, entity("User")).clone(),
        vec![
            Entity {
                name: entity("User"),
                definition: located("a.graphql", a, "User"),
            },
            Entity {
                name: entity("User"),
                definition: located("b.graphql", b, "User"),
            },
        ]
    );
    assert_eq!(entity_named(&db, CLIENT, entity("User")), None);
    assert!(graphql_selectables(&db, CLIENT, entity("User")).is_empty());
    let duplicate = (
        "Type `User` is defined more than once in the schema.",
        "User",
    );
    assert_eq!(
        schema_file_errors(&db, "a.graphql", a),
        messages(&[duplicate])
    );
    assert_eq!(
        schema_file_errors(&db, "b.graphql", b),
        messages(&[duplicate])
    );
    assert_eq!(graphql_entities(&db, CLIENT, entity("Query")).len(), 1);

    let text = "type User { a: A } type User { b: B }";
    let one_file = db_with(&[("a.graphql", text)]);
    assert_eq!(
        schema_file_errors(&one_file, "a.graphql", text),
        messages(&[duplicate, duplicate])
    );
}

#[test]
fn an_extension_without_a_definition_or_of_another_kind_is_an_error_on_its_name() {
    let text = "extend type User { a: A } type Other { a: A }";
    let db = db_with(&[("a.graphql", text)]);
    assert_eq!(
        schema_file_errors(&db, "a.graphql", text),
        messages(&[("Type `User` is extended but never defined.", "User")])
    );
    assert!(graphql_entities(&db, CLIENT, entity("User")).is_empty());
    assert!(entity_named(&db, CLIENT, entity("Other")).is_some());

    let text = "type User { a: A } extend input User { b: B }";
    let mismatch = db_with(&[("a.graphql", text)]);
    let errors = graphql_schema_file_errors(&mismatch, CLIENT, path("a.graphql"))
        .clone()
        .expect("the test inserted the file");
    assert_eq!(
        errors
            .iter()
            .map(|error| (error.item.to_string(), error.location))
            .collect::<Vec<_>>(),
        vec![(
            "An extension of `User` is not the kind of type `User` is defined as.".to_owned(),
            located_in("a.graphql", text, "User { b", "User").span
        )]
    );
    assert!(unique(&mismatch, "User").extensions.is_empty());
    assert_eq!(selectable_names(&mismatch, "User"), ["a", "__typename"]);
}

#[test]
fn a_definition_that_does_not_parse_is_not_defined_and_the_others_are() {
    let db = db_with(&[
        ("a.graphql", "type User { a: ! }"),
        ("b.graphql", "type Query { user: User }"),
    ]);
    assert!(graphql_entities(&db, CLIENT, entity("User")).is_empty());
    assert!(entity_named(&db, CLIENT, entity("Query")).is_some());
    assert_eq!(
        field(&db, "Query", "user").target,
        parsed(nullable(WrapperVariant::Inner(entity("User"))))
    );

    let same_file = db_with(&[("a.graphql", "type Broken { a: ! } type User { id: ID! }")]);
    assert!(entity_named(&same_file, CLIENT, entity("User")).is_some());
}

#[test]
fn a_name_the_schema_does_not_define_has_no_definition() {
    let db = db_with(&[(
        "a.graphql",
        "type User { id: ID! } type Query { a: Missing }",
    )]);
    assert!(graphql_entities(&db, CLIENT, entity("Nobody")).is_empty());
    assert!(graphql_entities(&db, CLIENT, entity("Missing")).is_empty());
    assert!(graphql_selectables_named(&db, CLIENT, entity("User"), selectable("nope")).is_empty());
    assert!(graphql_selectables_named(&db, CLIENT, entity("Nobody"), selectable("id")).is_empty());
    assert!(graphql_selectables(&db, CLIENT, entity("Nobody")).is_empty());
    assert_eq!(
        field(&db, "Query", "a").target,
        parsed(nullable(WrapperVariant::Inner(entity("Missing"))))
    );
}

#[test]
fn a_field_defined_twice_is_two_selectables_and_an_error_on_each_definition() {
    let text = "type User { id: ID! other: Int } extend type User { id: ID }";
    let db = db_with(&[("a.graphql", text)]);
    assert_eq!(
        graphql_selectables_named(&db, CLIENT, entity("User"), selectable("id")).len(),
        2
    );
    assert_eq!(
        graphql_selectables_named(&db, CLIENT, entity("User"), selectable("other")).len(),
        1
    );
    let duplicate = (
        "Field `User.id` is defined more than once in the schema.",
        "id",
    );
    assert_eq!(
        schema_file_errors(&db, "a.graphql", text),
        messages(&[duplicate, duplicate])
    );
}

#[test]
fn an_editor_buffer_that_breaks_a_type_removes_it_for_that_client_only() {
    let mut db = db_with(&[("a.graphql", "type User { id: ID! }")]);
    db.set_editor_buffer(
        CLIENT,
        path("a.graphql"),
        SCHEMA_FILE,
        "type User { id: ! }".to_owned(),
    );
    assert!(graphql_entities(&db, CLIENT, entity("User")).is_empty());
    assert_eq!(graphql_entities(&db, ClientId(2), entity("User")).len(), 1);
}

#[test]
fn every_kind_of_type_is_an_entity_located_at_its_name() {
    let schema = "scalar ID enum E { A } input I { a: Int } union U = T \
        interface Node { id: ID! } type T implements Node { id: ID! }";
    let db = db_with(&[("a.graphql", schema)]);
    for name in ["ID", "E", "I", "U", "Node"] {
        assert_eq!(
            graphql_entities(&db, CLIENT, entity(name)).len(),
            1,
            "{name}"
        );
    }
    assert_eq!(
        graphql_entities(&db, CLIENT, entity("T")).clone(),
        vec![Entity {
            name: entity("T"),
            definition: located_in("a.graphql", schema, "T implements", "T"),
        }]
    );
}

#[test]
fn a_field_targets_its_type_as_a_wrapper() {
    let schema = "type Query { pets: [Pet!]! pet: Pet maybe: [Pet] \"Its id.\" id: ID! }";
    let db = db_with(&[("a.graphql", schema)]);
    let pets = field(&db, "Query", "pets");
    assert_eq!(
        pets.target,
        parsed(Wrapper::List(Wrapper::Inner(entity("Pet")).boxed()))
    );
    assert_eq!(pets.parent_entity, entity("Query"));
    assert_eq!(
        pets.definition,
        located("a.graphql", schema, "pets").wrap_some()
    );
    assert_eq!(
        field(&db, "Query", "pet").target,
        parsed(nullable(WrapperVariant::Inner(entity("Pet"))))
    );
    assert_eq!(
        field(&db, "Query", "maybe").target,
        parsed(nullable(WrapperVariant::List(
            nullable(WrapperVariant::Inner(entity("Pet"))).boxed()
        )))
    );
    let id = field(&db, "Query", "id");
    assert_eq!(id.target, parsed(Wrapper::Inner(entity("ID"))));
    assert_eq!(
        id.description.map(|d| d.to_string()),
        "Its id.".to_owned().wrap_some()
    );
    let typename = field(&db, "Query", "__typename");
    assert_eq!(typename.target, parsed(Wrapper::Inner(entity("String"))));
    assert_eq!(typename.definition, None);
}

#[test]
fn a_union_refines_to_each_object_member_of_its_definition_and_extensions() {
    let schema = "union U = A | B type A { a: Int } type B { b: Int } type C { c: Int }";
    let extension = "extend union U = C";
    let db = db_with(&[("a.graphql", schema), ("b.graphql", extension)]);
    let as_a = field(&db, "U", "asA");
    assert_eq!(
        as_a.target,
        parsed(nullable(WrapperVariant::Inner(entity("A"))))
    );
    assert_eq!(
        as_a.definition,
        located_in("a.graphql", schema, "A {", "A").wrap_some()
    );
    assert_eq!(
        field(&db, "U", "asC").target,
        parsed(nullable(WrapperVariant::Inner(entity("C"))))
    );
    assert!(graphql_selectables_named(&db, CLIENT, entity("U"), selectable("asD")).is_empty());
    assert_eq!(
        selectable_names(&db, "U"),
        ["asA", "asB", "asC", "__typename"]
    );
}

#[test]
fn an_interface_refines_to_each_object_implementing_it_and_not_to_interfaces() {
    let db = db_with(&[
        (
            "a.graphql",
            "interface Node { id: ID! } type Pet implements Node { id: ID! } \
             interface Named implements Node { id: ID! } type Owner { id: ID! }",
        ),
        ("b.graphql", "extend type Owner implements Node"),
    ]);
    assert_eq!(
        field(&db, "Node", "asPet").target,
        parsed(nullable(WrapperVariant::Inner(entity("Pet"))))
    );
    assert_eq!(
        field(&db, "Node", "asOwner").target,
        parsed(nullable(WrapperVariant::Inner(entity("Owner"))))
    );
    assert!(
        graphql_selectables_named(&db, CLIENT, entity("Node"), selectable("asNamed")).is_empty()
    );
    assert_eq!(
        selectable_names(&db, "Node"),
        ["id", "asOwner", "asPet", "__typename"]
    );
}

#[test]
fn a_union_member_that_does_not_parse_has_no_refinement() {
    let db = db_with(&[(
        "a.graphql",
        "union U = A | B type A { a: ! } type B { b: Int }",
    )]);
    assert!(graphql_selectables_named(&db, CLIENT, entity("U"), selectable("asA")).is_empty());
    assert_eq!(selectable_names(&db, "U"), ["asB", "__typename"]);
}

#[test]
fn a_field_named_like_a_refinement_is_two_selectables_and_an_error_on_the_field() {
    let text =
        "interface I { asPet: Pet other: Int } type Pet implements I { asPet: Pet other: Int }";
    let db = db_with(&[("a.graphql", text)]);
    assert_eq!(
        graphql_selectables_named(&db, CLIENT, entity("I"), selectable("asPet")).len(),
        2
    );
    assert_eq!(
        graphql_selectables_named(&db, CLIENT, entity("I"), selectable("other")).len(),
        1
    );
    let errors = graphql_schema_file_errors(&db, CLIENT, path("a.graphql"))
        .clone()
        .expect("the test inserted the file");
    assert_eq!(
        errors
            .iter()
            .map(|error| (error.item.to_string(), error.location))
            .collect::<Vec<_>>(),
        vec![(
            "Field `I.asPet` is defined in the schema and is also a refinement.".to_owned(),
            located("a.graphql", text, "asPet").span
        )]
    );
}

#[test]
fn scalars_are_entities_and_the_selectables_of_a_broken_type_are_empty() {
    let db = db_with(&[("a.graphql", "scalar String type Broken { a: ! }")]);
    assert_eq!(graphql_entities(&db, CLIENT, entity("String")).len(), 1);
    assert!(graphql_selectables(&db, CLIENT, entity("String")).is_empty());
    assert!(graphql_selectables(&db, CLIENT, entity("Broken")).is_empty());
}

#[test]
fn adding_and_removing_a_schema_file_changes_lookups() {
    let mut db = db_with(&[("a.graphql", "type User { id: ID! }")]);
    let extensions = |db: &Db| unique(db, "User").extensions.len();
    assert_eq!(extensions(&db), 0);
    db.insert_disk_file(
        path("b.graphql"),
        SCHEMA_FILE,
        "extend type User { name: String }".to_owned(),
    );
    assert_eq!(extensions(&db), 1);
    db.remove_disk_file(path("b.graphql"));
    assert_eq!(extensions(&db), 0);
}

#[test]
fn a_deleted_schema_file_contributes_nothing() {
    let mut db = db_with(&[
        ("a.graphql", "type User { id: ID! }"),
        ("b.graphql", "type Gone"),
    ]);
    db.remove_disk_file(path("b.graphql"));
    assert!(entity_named(&db, CLIENT, entity("User")).is_some());
    assert_eq!(entity_named(&db, CLIENT, entity("Gone")), None);
}

const PET_DEMO_SCHEMA: [(&str, &str); 3] = [
    (
        "schema/schema.graphql",
        include_str!("../tests/fixtures/pet-demo/schema/schema.graphql"),
    ),
    (
        "schema/extensions.graphql",
        include_str!("../tests/fixtures/pet-demo/schema/extensions.graphql"),
    ),
    (
        "schema/scalars.graphql",
        include_str!("../tests/fixtures/pet-demo/schema/scalars.graphql"),
    ),
];

const SOURCE_FILE: FileMembership = FileMembership {
    source_file: IncludeFile::Include,
    schema_file: IncludeFile::Skip,
};

const PET_DEMO_SOURCES: [(&str, &str); 10] = [
    (
        "src/HomeRoute.ts",
        include_str!("../tests/fixtures/pet-demo/src/HomeRoute.ts"),
    ),
    (
        "src/Owner.ts",
        include_str!("../tests/fixtures/pet-demo/src/Owner.ts"),
    ),
    (
        "src/Pet.ts",
        include_str!("../tests/fixtures/pet-demo/src/Pet.ts"),
    ),
    (
        "src/PetBestFriendCard.ts",
        include_str!("../tests/fixtures/pet-demo/src/PetBestFriendCard.ts"),
    ),
    (
        "src/PetCheckinsCard.ts",
        include_str!("../tests/fixtures/pet-demo/src/PetCheckinsCard.ts"),
    ),
    (
        "src/PetDetailRoute.ts",
        include_str!("../tests/fixtures/pet-demo/src/PetDetailRoute.ts"),
    ),
    (
        "src/PetStatsCard.ts",
        include_str!("../tests/fixtures/pet-demo/src/PetStatsCard.ts"),
    ),
    (
        "src/PetSummaryCard.ts",
        include_str!("../tests/fixtures/pet-demo/src/PetSummaryCard.ts"),
    ),
    (
        "src/SetTagline.ts",
        include_str!("../tests/fixtures/pet-demo/src/SetTagline.ts"),
    ),
    (
        "src/SpeciesRoute.ts",
        include_str!("../tests/fixtures/pet-demo/src/SpeciesRoute.ts"),
    ),
];

/// A database with `schema` as schema files and `sources` as source files, every file
/// inserted before the first lookup.
fn project_db(schema: &[(&str, &str)], sources: &[(&str, &str)]) -> Db {
    let mut db = db_with(schema);
    for (file, contents) in sources {
        db.insert_disk_file(path(file), SOURCE_FILE, contents.dereference().to_owned());
    }
    db
}

/// The pet demo's sources with `replaced` substituted for the source of the same path and
/// `added` beside them.
fn pet_demo_sources<'a>(
    replaced: &[(&'a str, &'a str)],
    added: &[(&'a str, &'a str)],
) -> Vec<(&'a str, &'a str)> {
    PET_DEMO_SOURCES
        .iter()
        .map(|(file, contents)| {
            replaced
                .iter()
                .find(|(replaced_file, _)| replaced_file == file)
                .copied()
                .unwrap_or((file, contents))
        })
        .chain(added.iter().copied())
        .collect()
}

/// Each validation error message of `file` and the text its span covers.
fn validation_errors(db: &Db, file: &str, contents: &str) -> Vec<(String, String)> {
    iso_literal_validation_errors_in_file(db, CLIENT, path(file))
        .clone()
        .expect("the test inserted the file")
        .into_iter()
        .map(|error| {
            (
                error.item.to_string(),
                contents[error.location.as_usize_range()].to_owned(),
            )
        })
        .collect()
}

/// Each compiler error message of `file` and the text its span covers.
fn compiler_errors(db: &Db, file: &str, contents: &str) -> Vec<(String, String)> {
    compiler_errors_in_file(db, CLIENT, path(file))
        .clone()
        .expect("the test inserted the file")
        .into_iter()
        .map(|error| {
            (
                error.item.to_string(),
                contents[error.location.as_usize_range()].to_owned(),
            )
        })
        .collect()
}

/// The pet demo with `added` source files.
fn pet_demo_with(added: &[(&str, &str)]) -> Db {
    project_db(&PET_DEMO_SCHEMA, &pet_demo_sources(&[], added))
}

fn messages(errors: &[(&str, &str)]) -> Vec<(String, String)> {
    errors
        .iter()
        .map(|(message, covered)| {
            (
                message.dereference().to_owned(),
                covered.dereference().to_owned(),
            )
        })
        .collect()
}

#[test]
fn the_pet_demo_has_no_compiler_errors() {
    let db = project_db(&PET_DEMO_SCHEMA, &PET_DEMO_SOURCES);
    for (file, contents) in PET_DEMO_SOURCES {
        assert_eq!(compiler_errors(&db, file, contents), vec![], "{file}");
    }
}

#[test]
fn a_file_with_a_validation_error_reports_no_generation_error() {
    let contents = "export const a = iso(`field Pet.a { b, nope }`)(() => 1)\nexport const b = iso(`field Pet.b { a }`)(() => 1)";
    let db = pet_demo_with(&[("src/a.ts", contents)]);
    assert_eq!(
        compiler_errors(&db, "src/a.ts", contents),
        messages(&[("Field `Pet.nope` is not defined.", "nope")])
    );
}

#[test]
fn a_response_name_twice_in_one_selection_set_is_an_error_on_the_second() {
    let cases = [
        ("pets { firstName, firstName }", vec!["firstName"]),
        ("pets { a: firstName, a: lastName }", vec!["a"]),
        ("pets { firstName, f: firstName }", vec![]),
        (
            "pets { firstName, potential_new_best_friends { firstName } }",
            vec![],
        ),
        (
            "pets { firstName, firstName, firstName }",
            vec!["firstName", "firstName"],
        ),
    ];
    for (body, covered) in cases {
        let contents = format!("export const a = iso(`field Query.a {{ {body} }}`)(() => 1)");
        let db = pet_demo_with(&[("src/a.ts", contents.as_str())]);
        let errors = compiler_errors(&db, "src/a.ts", contents.as_str());
        assert_eq!(
            errors
                .iter()
                .map(|(_, covered)| covered.as_str())
                .collect::<Vec<_>>(),
            covered,
            "{body}"
        );
        assert!(
            errors.iter().all(|(message, covered)| *message
                == format!("A field with name or alias `{covered}` has already been defined")),
            "{body}"
        );
    }
}

/// The compiler errors of a `field` declaration whose literal is `literal`, beside the pet demo
/// and a schema extension with a list argument.
fn argument_errors_of(literal: &str) -> Vec<(String, String)> {
    let contents = format!("export const a = iso(`{literal}`)(() => 1)");
    let schema = (
        "schema/tagged.graphql",
        "extend type Query { tagged(tags: [String!]!): [Pet!]! }",
    );
    let schema_files: Vec<(&str, &str)> = PET_DEMO_SCHEMA.iter().copied().chain([schema]).collect();
    let db = project_db(
        &schema_files,
        &pet_demo_sources(&[], &[("src/a.ts", contents.as_str())]),
    );
    compiler_errors(&db, "src/a.ts", contents.as_str())
}

#[test]
fn schema_field_arguments_are_checked_against_the_schema() {
    let query =
        |body: &str| format!("field Query.a($id: ID!, $name: String!, $n: Int) {{ {body} }}");
    let cases = [
        (
            "pet { id }",
            vec![(
                "`Query.pet` requires the argument `id`, and this selection does not pass it.",
                "pet",
            )],
        ),
        (
            "pet(id: $id, petId: 1) { id }",
            vec![("`Query.pet` takes no argument `petId`.", "petId")],
        ),
        ("pets { checkins { id } }", vec![]),
        (
            "viewer { newsfeed(limit: 1) { asAdItem { id } } }",
            vec![(
                "`Viewer.newsfeed` requires the argument `skip`, and this selection does not pass it.",
                "newsfeed",
            )],
        ),
        (
            "viewer { newsfeed(limit: 1, skip: 0) { asAdItem(x: 1) { id } } }",
            vec![("`NewsfeedItem.asAdItem` takes no argument `x`.", "x")],
        ),
    ];
    for (body, expected) in cases {
        let literal = query(body);
        let errors = argument_errors_of(literal.as_str());
        assert_eq!(errors, messages(&expected), "{body}");
    }
}

#[test]
fn argument_values_are_type_checked() {
    let query = |body: &str| {
        format!("field Query.a($id: ID!, $name: String!, $n: Int, $ns: [Int!]) {{ {body} }}")
    };
    let cases = [
        (
            "pet(id: $name) { id }",
            vec![(
                "Mismatched type. Received $name, with type String!, expected ID!.",
                "$name",
            )],
        ),
        (
            "pet(id: $nope) { id }",
            vec![("This variable is not defined: $nope", "$nope")],
        ),
        (
            "petByName(name: 1) { id }",
            vec![(
                "Expected input of type String!, found an integer literal.",
                "1",
            )],
        ),
        (
            "pet(id: null) { id }",
            vec![("Expected non null input of type ID!, found null", "null")],
        ),
        ("pet(id: 1) { id }", vec![]),
        ("pet(id: \"1\") { id }", vec![]),
        ("pets { checkins(limit: $n) { id } }", vec![]),
        ("pets { checkins(limit: null) { id } }", vec![]),
        (
            "pets { checkins(limit: 3000000000) { id } }",
            vec![(
                "`3000000000` is outside GraphQL's 32-bit `Int` range.",
                "3000000000",
            )],
        ),
        (
            "pet(id: $n) { id }",
            vec![(
                "Mismatched type. Received $n, with type Int, expected ID!.",
                "$n",
            )],
        ),
        (
            "petsBySpecies(species: \"CAT\") { id }",
            vec![(
                "Expected input of type PetSpecies!, found a string literal.",
                "\"CAT\"",
            )],
        ),
        ("tagged(tags: \"a\") { id }", vec![]),
        (
            "tagged(tags: [\"a\", 1]) { id }",
            vec![(
                "Expected input of type String!, found an integer literal.",
                "1",
            )],
        ),
        ("tagged(tags: []) { id }", vec![]),
        (
            "tagged(tags: [[\"a\"]]) { id }",
            vec![(
                "Expected input of type String!, found a list literal.",
                "[\"a\"]",
            )],
        ),
        (
            "tagged(tags: $ns) { id }",
            vec![(
                "Mismatched type. Received $ns, with type [Int!], expected [String!]!.",
                "$ns",
            )],
        ),
    ];
    for (body, expected) in cases {
        let literal = query(body);
        assert_eq!(
            argument_errors_of(literal.as_str()),
            messages(&expected),
            "{body}"
        );
    }
}

#[test]
fn input_object_values_have_the_input_objects_fields() {
    let mutation = |input: &str| {
        format!(
            "field Mutation.b($id: ID!) {{ set_pet_tagline(input: {input}) {{ pet {{ id }} }} }}"
        )
    };
    let cases = [
        ("{ id: $id, tagline: \"x\" }", vec![]),
        (
            "{ id: $id }",
            vec![(
                "`SetPetTaglineParams` requires the field `tagline`, and this object does not have it.",
                "{ id: $id }",
            )],
        ),
        (
            "{ id: $id, tagline: \"x\", taglin: \"y\" }",
            vec![("`SetPetTaglineParams` has no field `taglin`.", "taglin")],
        ),
        (
            "{ id: $id, tagline: 1 }",
            vec![(
                "Expected input of type String!, found an integer literal.",
                "1",
            )],
        ),
        (
            "\"x\"",
            vec![(
                "Expected input of type SetPetTaglineParams!, found a string literal.",
                "\"x\"",
            )],
        ),
    ];
    for (input, expected) in cases {
        let literal = mutation(input);
        assert_eq!(
            argument_errors_of(literal.as_str()),
            messages(&expected),
            "{input}"
        );
    }
}

#[test]
fn a_client_field_selections_values_are_checked_against_its_variables() {
    let cases = [
        ("pets { PetCheckinsCard(limit: 5) }", vec![]),
        (
            "pets { PetCheckinsCard(limit: \"x\") }",
            vec![(
                "Expected input of type Int, found a string literal.",
                "\"x\"",
            )],
        ),
        (
            "pets { PetCheckinsCard(limt: 5) }",
            vec![(
                "`Pet.PetCheckinsCard` declares no variable `$limt`.",
                "limt",
            )],
        ),
    ];
    for (body, expected) in cases {
        let literal = format!("field Query.a {{ {body} }}");
        assert_eq!(
            argument_errors_of(literal.as_str()),
            messages(&expected),
            "{body}"
        );
    }
}

#[test]
fn the_pet_demo_has_no_validation_errors() {
    let db = project_db(&PET_DEMO_SCHEMA, &PET_DEMO_SOURCES);
    for (file, contents) in PET_DEMO_SOURCES {
        assert_eq!(validation_errors(&db, file, contents), vec![], "{file}");
    }
}

#[test]
fn an_input_object_field_is_a_selectable() {
    let schema = "input Filter { and: [Filter!] } extend input Filter { name: String! }";
    let db = db_with(&[("a.graphql", schema)]);
    assert_eq!(
        field(&db, "Filter", "and").target,
        parsed(nullable(WrapperVariant::List(
            Wrapper::Inner(entity("Filter")).boxed()
        )))
    );
    assert_eq!(
        field(&db, "Filter", "name").target,
        parsed(Wrapper::Inner(entity("String")))
    );
    assert_eq!(selectable_names(&db, "Filter"), ["and", "name"]);
}

#[test]
fn an_input_field_defined_twice_is_two_selectables_and_an_error_on_each_definition() {
    let text = "input F { a: Int a: Int }";
    let db = db_with(&[("a.graphql", text)]);
    assert_eq!(
        graphql_selectables_named(&db, CLIENT, entity("F"), selectable("a")).len(),
        2
    );
    let duplicate = (
        "Input field `F.a` is defined more than once in the schema.",
        "a",
    );
    assert_eq!(
        schema_file_errors(&db, "a.graphql", text),
        messages(&[duplicate, duplicate])
    );
}

const QUERY_SCHEMA: (&str, &str) = ("schema.graphql", "type Query { name: String }");

#[test]
fn an_entrypoint_on_an_entity_the_protocol_defines_has_a_plan() {
    let db = project_db(
        &[QUERY_SCHEMA],
        &[(
            "src/a.ts",
            "export const Page = iso(`field Query.Page`)(() => 1); iso(`entrypoint Query.Page`);",
        )],
    );
    let page = SelectableKey {
        entity: entity("Query"),
        selectable: selectable("Page"),
    };
    assert_eq!(
        entrypoint_execution_plan(&db, CLIENT, page.entity, page.selectable).clone(),
        ExecutionPlan(vec![ExecutionPlanStep {
            field: page,
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            data: None,
            kind: ExecutionPlanStepKind::Opaque,
        }])
        .wrap_ok()
    );
}

#[test]
fn a_selection_of_a_selectable_without_a_field_declaration_is_a_lookup_error() {
    let db = project_db(
        &[QUERY_SCHEMA],
        &[(
            "src/a.ts",
            "export const Page = iso(`field Query.Page { name }`)(() => 1); iso(`entrypoint Query.Page`);",
        )],
    );
    let plan = entrypoint_execution_plan(&db, CLIENT, entity("Query"), selectable("Page")).clone();
    let Err(ExecutionPlanError::Field(DeclaredFieldError::Lookup(diagnostic))) = plan else {
        panic!("expected a lookup error, found {plan:?}");
    };
    assert_eq!(
        diagnostic.0.message,
        "Field `Query.name` has no `field` declaration."
    );
}
