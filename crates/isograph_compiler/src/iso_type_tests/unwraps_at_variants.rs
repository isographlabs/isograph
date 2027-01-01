use prelude::Postfix;

use super::{FIXTURE, db_with, error, fixture_errors};

fn errors_of_page(selections: &str) -> Vec<(String, String)> {
    let literal = format!("iso(`field Root.Page => {selections}`)");
    let db = db_with(&[
        (
            "src/types.ts",
            "iso(`struct Pet { id: String }`) \
             iso(`enum Listed { Failed, Done(Array<Option<Pet>>) }`) \
             iso(`field Root.both to Async<Result<Pet>>`) \
             iso(`field Root.maybe to Option<Cell<Pet>>`) \
             iso(`field Root.listed to Listed`) \
             iso(`field<T> T.later to Cell<T>`)",
        ),
        (FIXTURE, literal.as_str()),
    ]);
    fixture_errors(db.reference())
}

#[test]
fn an_unwrap_between_a_name_and_the_when_that_it_is_for_changes_nothing() {
    assert_eq!(
        errors_of_page("Result(*r) { *r *_ both { Cell* when Ready { id } } }"),
        []
    );
}

#[test]
fn a_name_outside_of_a_nested_fn_is_for_no_layer_in_it() {
    assert_eq!(
        errors_of_page("Cell(*a) { *a *_ maybe { load: fn() => Cell(*b) { when Some { id } } } }"),
        [error("id", "Field `Cell<Pet>.id` is not defined.")]
    );
}

#[test]
fn the_arm_for_the_other_variants_is_on_a_payload_without_the_removed_layers() {
    assert_eq!(
        errors_of_page("Option* { match listed { Failed => {}, _ => { later } } }"),
        []
    );
}

#[test]
fn an_unwrap_in_a_nested_fn_removes_the_layers_at_a_when() {
    for selections in [
        "Result* { both { load: fn() => Result* { when Ready { id } } } }",
        "Result* { both { load: fn() => Result* when Ready { id } } }",
    ] {
        assert_eq!(errors_of_page(selections), [], "{selections}");
    }
}
