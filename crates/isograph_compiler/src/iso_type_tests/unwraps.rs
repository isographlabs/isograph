use prelude::Postfix;

use super::{FIXTURE, db_with, db_with_fixture, error, fixture_errors, fixture_path};
use crate::iso_literal_validation_errors_in_file;
use crate::test_profile::{CLIENT, file, unmarked};

fn literal_errors(literal: &str) -> Vec<(String, String)> {
    let source = format!("iso(`{literal}`)");
    let db = db_with(&[
        (
            "src/types.ts",
            "iso(`struct Pet { name: String }`) iso(`enum Stay { AtHome }`)",
        ),
        (FIXTURE, source.as_str()),
    ]);
    fixture_errors(db.reference())
}

#[test]
fn an_unwrap_is_defined() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Loading* { name }"),
        [error("Loading", "Entity `Loading` is not defined.")]
    );
}

#[test]
fn an_enum_without_unwrappable_cannot_be_an_unwrap() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Stay* { name }"),
        [error(
            "Stay",
            "Expected `Cell` or an enum with `@unwrappable`, found `Stay`."
        )]
    );
}

fn errors_with_an_unwrap_of_stay(stay: &str) -> Vec<(String, String)> {
    let types = format!("iso(`struct Pet {{ name: String }}`) iso(`{stay}`)");
    let db = db_with(&[
        ("src/types.ts", types.as_str()),
        (FIXTURE, "iso(`field Pet.PetCard => Stay* { name }`)"),
    ]);
    fixture_errors(db.reference())
}

#[test]
fn an_enum_without_a_body_cannot_be_an_unwrap() {
    assert_eq!(
        errors_with_an_unwrap_of_stay("enum Stay<T>"),
        [error(
            "Stay",
            "Expected `Cell` or an enum with `@unwrappable`, found `Stay`."
        )]
    );
}

#[test]
fn an_enum_with_a_directive_that_did_not_parse_has_no_error_as_an_unwrap() {
    assert_eq!(
        errors_with_an_unwrap_of_stay("enum Stay<T> @ { Away, AtHome(T) }"),
        []
    );
}

#[test]
fn an_unwrap_introduces_exactly_one_name() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Async(*await, *now) { name }"),
        [error("Async", "Expected one name, found 2.")]
    );
}

#[test]
fn an_unwrap_cannot_introduce_an_underscore() {
    assert_eq!(
        literal_errors("field Pet.PetCard => Async(*_) { name }"),
        [error("*_", "The name `_` is not allowed here.")]
    );
}

#[test]
fn a_name_that_is_introduced_a_second_time_is_an_error_at_the_second_one() {
    for literal in [
        "field Pet.PetCard => Async(*x) Result(^*x^) { name }",
        "field Pet.PetCard => Async(*x) { later: Result(^*x^) { name } }",
        "field Pet.PetCard => Async(*x) { load: fn() => Result(^*x^) { name } }",
        "field Pet.PetCard => Async(*x) { Result(^*x^) name }",
        "field Pet.PetCard => { a: Async(*x) { name }, b: Result(*x) { name } }",
    ] {
        let literals = file(&["struct Pet { name: String }", literal]);
        let (source, expected) = unmarked(literals.as_str());
        let db = db_with_fixture(source.as_str());
        let errors = iso_literal_validation_errors_in_file(db.reference(), CLIENT, fixture_path())
            .iter()
            .flatten()
            .map(|error| (error.location, error.message.to_string()))
            .collect::<Vec<_>>();
        let message = "The name `*x` is declared more than once.";
        let expected = expected
            .into_iter()
            .map(|location| (location, message.to_owned()))
            .collect::<Vec<_>>();
        assert_eq!(errors, expected, "{literal}");
    }
}

#[test]
fn the_four_built_in_types_can_be_unwraps() {
    assert_eq!(
        literal_errors(
            "field Pet.PetCard => Cell* Async(*await) Result* Option(*nonNull) { name }"
        ),
        []
    );
}

fn errors_of_selection(type_of_name: &str, selections: &str) -> Vec<(String, String)> {
    let types =
        format!("iso(`struct Pet {{ id: String }}`) iso(`field Pet.name to {type_of_name}`)");
    let literal = format!("iso(`field Pet.PetCard => {selections}`)");
    let db = db_with(&[
        ("src/types.ts", types.as_str()),
        (FIXTURE, literal.as_str()),
    ]);
    fixture_errors(db.reference())
}

#[test]
fn the_entries_are_not_checked_if_text_in_the_parentheses_of_a_type_did_not_parse() {
    assert_eq!(
        errors_of_selection("Async<String>", "Async(*await *now) { *now name }"),
        []
    );
}

#[test]
fn a_name_at_a_cell_without_a_layer_of_its_type_inside_is_at_a_layer_of_another_type() {
    assert_eq!(
        errors_of_selection("Async<Cell<String>>", "Async(*await) { *await *_ name }"),
        [error(
            "*await",
            "`*await` does not fit `Async<Cell<String>>`."
        )]
    );
}

#[test]
fn a_name_that_is_not_in_scope_is_the_only_error_at_its_selection() {
    assert_eq!(
        errors_of_selection("Async<String>", "{ *catch *_ *_ name }"),
        [error("*catch", "The name `*catch` is not in scope.")]
    );
}

#[test]
fn a_name_is_in_scope_for_the_selection_after_its_unwrap_and_not_beside_it() {
    assert_eq!(
        errors_of_selection(
            "Async<String>",
            "{ Async(*await) *await name, other: *await name }"
        ),
        [error("*await", "The name `*await` is not in scope.")]
    );
}

#[test]
fn a_cell_inside_the_enum_of_a_field_around_the_selection_is_not_around_it() {
    for selections in [
        "Async* { access { describe } }",
        "Async* { match access { Denied => { text }, Granted => {} } }",
        "Async* { access { when Denied { text } } }",
    ] {
        let literal = format!("iso(`field Pet.PetCard => {selections}`)");
        let db = db_with(&[
            (
                "src/types.ts",
                "iso(`struct Pet { id: String }`) iso(`struct Reason { code: String }`) \
                 iso(`enum Access<T> { Denied(Reason), Granted(T) }`) \
                 iso(`field<T> Access<T>.describe to Async<String>`) \
                 iso(`field Pet.access to Access<Cell<Pet>>`) \
                 iso(`field Reason.text to Async<String>`)",
            ),
            (FIXTURE, literal.as_str()),
        ]);
        assert_eq!(fixture_errors(db.reference()), [], "{selections}");
    }
}

#[test]
fn a_cell_that_stays_is_not_around_the_fields_in_the_braces_on_it() {
    let db = db_with(&[
        (
            "src/types.ts",
            "iso(`entity Pet`) iso(`field Root.pet to Cell<Pet>`) \
             iso(`field<T> T.slow to Async<Number>`)",
        ),
        (FIXTURE, "iso(`field Root.Page => Async* { pet { slow } }`)"),
    ]);
    assert_eq!(fixture_errors(db.reference()), []);
}

fn errors_of_page(selections: &str) -> Vec<(String, String)> {
    let literal = format!("iso(`field Root.Page(id: String) => {selections}`)");
    let db = db_with(&[
        (
            "src/types.ts",
            "iso(`struct Pet { owner: Cell<Pet> }`) iso(`struct Crate<T> { content: T }`) \
             iso(`field Root.crate to Crate<Cell<Pet>>`) \
             iso(`field Root.pet(id: String) to Cell<Async<Result<Option<Pet>>>>`) \
             iso(`field Root.favoritePet to Cell<Pet>`) \
             iso(`field Pet.name to Cell<Async<Result<String>>>`) \
             iso(`enum Fetched<T> { Failed, Done(Option<T>) }`) \
             iso(`field Root.fetched to Cell<Fetched<Result<Pet>>>`)",
        ),
        (FIXTURE, literal.as_str()),
    ]);
    fixture_errors(db.reference())
}

const MATCH_ON_A_CELL: &str = "`pet` has type `Cell<Async<Result<Option<Pet>>>>`, and `Cell<Async<Result<Option<Pet>>>>` is an opaque entity, so it has no variants to match.";

#[test]
fn braces_and_a_match_are_on_the_type_without_the_layers_that_an_unwrap_removes() {
    for (selections, errors) in [
        ("Cell* Async* Result* Option* { pet(id) { name } }", vec![]),
        ("{ Cell* Async* Result* Option* pet(id) { name } }", vec![]),
        (
            "{ Cell* match pet(id) { Pending => {}, Ready => {} } }",
            vec![],
        ),
        (
            "Cell* Async* { match pet(id) { Err => {}, Ok => {} } }",
            vec![],
        ),
        (
            "Cell* Async* { match pet(id) { Pending => {}, Ready => {} } }",
            vec![
                error(
                    "Pending",
                    "`Result<Option<Pet>>` declares no variant `Pending`.",
                ),
                error(
                    "Ready",
                    "`Result<Option<Pet>>` declares no variant `Ready`.",
                ),
                error(
                    "{ Pending => {}, Ready => {} }",
                    "This match needs an arm for `Err`.",
                ),
                error(
                    "{ Pending => {}, Ready => {} }",
                    "This match needs an arm for `Ok`.",
                ),
            ],
        ),
        (
            "Cell* { match pet(id) { Pending => {}, Ready => {} } }",
            vec![],
        ),
        (
            "{ match pet(id) { Pending => {}, Ready => {} } }",
            vec![error("pet", MATCH_ON_A_CELL)],
        ),
        (
            "Cell* { pet(id) { name } }",
            vec![error(
                "name",
                "Field `Async<Result<Option<Pet>>>.name` is not defined.",
            )],
        ),
    ] {
        assert_eq!(errors_of_page(selections), errors, "{selections}");
    }
}

#[test]
fn braces_are_on_a_cell_that_no_unwrap_removes() {
    for (selections, errors) in [
        ("Cell* { favoritePet { name } }", vec![]),
        (
            "{ favoritePet { name } }",
            vec![error("name", "Field `Cell<Pet>.name` is not defined.")],
        ),
        ("Cell* { favoritePet { owner { name } } }", vec![]),
        ("Cell* { crate { content { name } } }", vec![]),
        ("{ pet: Cell* { favoritePet { name } } }", vec![]),
    ] {
        assert_eq!(errors_of_page(selections), errors, "{selections}");
    }
}

#[test]
fn an_unwrap_removes_the_layers_of_a_payload_that_are_not_layers_of_the_field() {
    let errors = |selections: &str| {
        let literal = format!("iso(`field Root.Page => {selections}`)");
        let db = db_with(&[
            (
                "src/types.ts",
                "iso(`struct Pet { name: String }`) \
                 iso(`enum Either<A, B> { Left(A), Right(B) }`) \
                 iso(`enum Plural<T> { One(T), Many(Array<T>) }`) \
                 iso(`enum Home { Inside(Cell<Async<Pet>>), Outside }`) \
                 iso(`field Root.either to Either<Cell<Pet>, String>`) \
                 iso(`field Root.plural to Plural<Cell<Pet>>`) \
                 iso(`field Root.home to Home`)",
            ),
            (FIXTURE, literal.as_str()),
        ]);
        fixture_errors(db.reference())
    };
    for selections in [
        "Cell* { match either { Left => { name }, Right => {} } }",
        "Cell* { plural { when One { name } } }",
        "Cell* { plural { when Many { name } } }",
        "Cell* Async* { home { when Inside { name } } }",
        "Async* { match home { Inside => {}, Outside => {} } }",
    ] {
        assert_eq!(errors(selections), [], "{selections}");
    }
    assert_eq!(
        errors("Async* Cell* { home { when Inside { name } } }"),
        [error("Inside", "`Async*` does not fit `Cell<Async<Pet>>`.")]
    );
}

#[test]
fn a_cell_in_the_payload_of_a_variant_is_around_the_braces_of_its_arm_and_of_the_wildcard() {
    for arm in ["Some => { later }", "_ => { later }"] {
        let literal =
            format!("iso(`fn() => Async* Cell* {{ match pet {{ None => {{}}, {arm} }} }}`)");
        let db = db_with(&[
            (
                "src/types.ts",
                "iso(`entity Pet`) iso(`field Root.pet to Option<Cell<Pet>>`) \
                 iso(`field<T> T.later to Async<String>`)",
            ),
            (FIXTURE, literal.as_str()),
        ]);
        assert_eq!(
            fixture_errors(db.reference()),
            [error("later", "`Async*` does not fit `Cell<Pet>`.")],
            "{arm}"
        );
    }
}

#[test]
fn a_variant_follows_the_unwraps_that_are_in_scope_where_it_stands() {
    let not_removed = || vec![error("name", "Field `Cell<Pet>.name` is not defined.")];
    for (selections, errors) in [
        ("{ home { later: Cell* { when Inside { name } } } }", vec![]),
        ("{ maybe { later: Cell* { when Some { name } } } }", vec![]),
        (
            "Cell* { home { load: fn() => { when Inside { name } } } }",
            not_removed(),
        ),
        (
            "Cell* { maybe { load: fn() => { when Some { name } } } }",
            not_removed(),
        ),
        (
            "Cell(*cell) { *cell *_ maybe { load: fn() => { when Some { name } } } }",
            not_removed(),
        ),
    ] {
        let literal = format!("iso(`field Root.Page => {selections}`)");
        let db = db_with(&[
            (
                "src/types.ts",
                "iso(`struct Pet { name: String }`) \
                 iso(`enum Home { Inside(Cell<Pet>), Outside }`) \
                 iso(`field Root.home to Home`) \
                 iso(`field Root.maybe to Option<Cell<Pet>>`)",
            ),
            (FIXTURE, literal.as_str()),
        ]);
        assert_eq!(fixture_errors(db.reference()), errors, "{selections}");
    }
}

#[test]
fn an_unwrap_around_a_nested_fn_removes_no_layer_inside_it() {
    assert_eq!(
        errors_of_page("Cell* { load: fn() => match pet(id) { Pending => {}, Ready => {} } }"),
        [error("pet", MATCH_ON_A_CELL)]
    );
}

#[test]
fn an_unwrap_around_a_nested_fn_removes_no_layer_of_the_payload_of_a_when_inside_it() {
    assert_eq!(
        errors_of_page("Cell* Result* { pet(id) { load: fn() => when Ready { when Ok {} } } }"),
        []
    );
}
