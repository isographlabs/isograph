use std::collections::BTreeMap;

use common_lang_types::{
    Diagnostic, RelativePathToSourceFile, SelectionName, ValueKeyName, VariantName,
};
use isograph_parser::{
    ArmPattern, ConstructorPayload, NonConstantValue, SelectableDeclaration, Selection,
    SelectionBody, SelectionItem, SelectionSet, WrappedValue, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithGenericLocation, WithSpan};

use crate::execution_plan::{GrowingArgumentError, SelfSelectionError, plan_errors};
use crate::schema::source_selectable_definitions;
use crate::validation::{ArgumentCountError, SelectableKey};
use crate::{
    ClientId, CompilationProfile, IsographDb, LiteralId, LiteralSpan, WithFileSpan,
    WithLiteralSpan, iso_literal_start,
};

/// An error of a plan memo.
#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error, derive_more::From)]
pub enum PlanError {
    /// An error that only the planner finds. It is shown at its address.
    #[error("{}", .0.item)]
    #[from(skip)]
    Addressed(Box<WithAddress<AddressedPlanError>>),
    /// A declaration that the planner reads has an error, which the
    /// declaration's parse or validation reports at its own span.
    #[error("{0}")]
    InvalidDeclaration(InvalidDeclarationError),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum AddressedPlanError {
    #[error("{0}")]
    SelfSelection(SelfSelectionError),
    #[error("{0}")]
    GrowingArgument(Box<GrowingArgumentError>),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
pub enum InvalidDeclarationError {
    #[error("{0}")]
    ArgumentCount(ArgumentCountError),
    #[error("{}", .0.message)]
    Lookup(Diagnostic),
}

pub type WithAddress<T> = WithGenericLocation<T, PlanErrorAddress>;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlanErrorAddress {
    Selection(SelectionAddress),
    Argument(ArgumentAddress),
}

/// A selection in the declaration selection set of `field`, at any depth.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SelectionAddress {
    pub field: SelectableKey,
    pub parents: Vec<SelectionStep>,
    pub alias: SelectionName,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SelectionStep {
    Alias(SelectionName),
    Arm(VariantName),
}

/// A value in an argument of a selection.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ArgumentAddress {
    pub selection: SelectionAddress,
    /// The position of the argument in the arguments of the selection.
    pub position: usize,
    /// The steps from the argument to the value, outermost first. Empty when
    /// the value is the argument.
    pub steps: Vec<ValueStep>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ValueStep {
    /// The value of the entry with this key of an object.
    Entry(ValueKeyName),
    /// The item at this position of a list.
    Item(usize),
    Payload,
}

impl PlanErrorAddress {
    pub fn field(&self) -> SelectableKey {
        match self {
            PlanErrorAddress::Selection(selection) => selection.field,
            PlanErrorAddress::Argument(argument) => argument.selection.field,
        }
    }
}

impl From<PlanError> for Diagnostic {
    fn from(error: PlanError) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

/// Returns each error of `plan_errors` whose address is in the declaration of
/// a field in `path`, with the span of the address, in the order of
/// `plan_errors`.
#[memo]
pub fn plan_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<WithFileSpan<AddressedPlanError>> {
    plan_errors_by_file(db, client)
        .get(path.reference())
        .into_iter()
        .flatten()
        .filter_map(|(literal, error)| {
            let start = iso_literal_start(db, literal.dereference())?;
            error
                .clone()
                .map_location(|span| span.in_file(start))
                .wrap_some()
        })
        .collect()
}

type PlanErrorInLiteral = (LiteralId, WithLiteralSpan<AddressedPlanError>);

/// The errors of `plan_errors` that have an address, each under the file of
/// its address, in the order of `plan_errors`.
#[memo]
fn plan_errors_by_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<RelativePathToSourceFile, Vec<PlanErrorInLiteral>> {
    let mut files = BTreeMap::<_, Vec<_>>::new();
    plan_errors(db, client)
        .iter()
        .filter_map(|error| match error {
            PlanError::Addressed(addressed) => literal_of_error(db, client, addressed),
            PlanError::InvalidDeclaration(_) => None,
        })
        .for_each(|(literal, error)| {
            files
                .entry(literal.path)
                .or_default()
                .push((literal, error));
        });
    files
}

fn literal_of_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    error: &WithAddress<AddressedPlanError>,
) -> Option<PlanErrorInLiteral> {
    let (literal, source) =
        source_selectable_definitions(db, client, error.location.field()).next()?;
    let span = address_span(source.item, error.location.reference())?;
    (literal, WithLiteralSpan::new(error.item.clone(), span)).wrap_some()
}

fn address_span(
    declaration: &SelectableDeclaration,
    address: &PlanErrorAddress,
) -> Option<LiteralSpan> {
    match address {
        PlanErrorAddress::Selection(selection) => {
            LiteralSpan(parsed_selection(declaration, selection)?.name.location).wrap_some()
        }
        PlanErrorAddress::Argument(argument) => argument_value_span(declaration, argument),
    }
}

fn parsed_selection<'a>(
    declaration: &'a SelectableDeclaration,
    address: &SelectionAddress,
) -> Option<&'a Selection> {
    let mut selection_set = declaration.selection_set.as_ref()?.item.reference();
    let mut parents = address.parents.iter();
    while let Some(step) = parents.next() {
        let SelectionStep::Alias(alias) = step else {
            return None;
        };
        let item = selection_with_alias(selection_set, alias.dereference())?;
        selection_set = fields_in_item(item, &mut parents)?;
    }
    selection_with_alias(selection_set, address.alias)?.selected_field()
}

fn fields_in_item<'a>(
    item: &'a SelectionItem,
    parents: &mut std::slice::Iter<'_, SelectionStep>,
) -> Option<&'a SelectionSet> {
    match item {
        SelectionItem::Variant(variant) => variant
            .selection_set
            .as_ref()
            .ok()?
            .item
            .reference()
            .wrap_some(),
        SelectionItem::SelectionSet(set) => set.wrap_some(),
        SelectionItem::Loadable(loadable) => {
            fields_in_item(loadable.selection.as_ref().ok()?.item.reference(), parents)
        }
        SelectionItem::Field(field) => {
            let body = field.selection_set.as_ref()?.as_ref().ok()?;
            fields_in_body(body.item.reference(), parents)
        }
    }
}

fn fields_in_body<'a>(
    body: &'a SelectionBody,
    parents: &mut std::slice::Iter<'_, SelectionStep>,
) -> Option<&'a SelectionSet> {
    match body {
        SelectionBody::Fields(fields) => fields.wrap_some(),
        SelectionBody::Match(arms) => {
            let SelectionStep::Arm(variant) = parents.next()? else {
                return None;
            };
            let arm = items_that_parsed(arms.0.reference()).find(|arm| {
                match arm.item.pattern.item.reference() {
                    ArmPattern::Variant(name) => name.0 == variant.dereference(),
                    ArmPattern::Wildcard(_) => true,
                }
            })?;
            fields_in_body(arm.item.body.as_ref().ok()?.item.reference(), parents)
        }
    }
}

fn selection_with_alias(
    selection_set: &SelectionSet,
    alias: SelectionName,
) -> Option<&SelectionItem> {
    items_that_parsed(selection_set.0.reference())
        .find(|selection| {
            selection
                .item
                .response_name()
                .is_some_and(|name| name.item.0 == alias)
        })
        .map(|selection| selection.item.item.item.reference())
}

fn argument_value_span(
    declaration: &SelectableDeclaration,
    address: &ArgumentAddress,
) -> Option<LiteralSpan> {
    let argument = parsed_selection(declaration, address.selection.reference())?
        .arguments
        .as_ref()?
        .item
        .0
        .get(address.position)?
        .item
        .as_ref()
        .ok()?;
    let value = address
        .steps
        .iter()
        .try_fold(argument.item.item.0.reference(), |value, step| {
            value_at_step(value, step.dereference())
        })?;
    LiteralSpan(value.location).wrap_some()
}

fn value_at_step(
    value: &WithSpan<NonConstantValue>,
    step: ValueStep,
) -> Option<&WithSpan<NonConstantValue>> {
    match (value.item.reference(), step) {
        (NonConstantValue::List(list), ValueStep::Item(index)) => list
            .0
            .get(index)?
            .item
            .as_ref()
            .ok()
            .map(|slot| slot.item.item.value.reference()),
        (NonConstantValue::Entity(entity), ValueStep::Payload) => {
            let ConstructorPayload::Wrapped(wrapped) =
                entity.payload.as_ref().ok()?.item.reference()
            else {
                return None;
            };
            wrapped_payload(wrapped)
        }
        (NonConstantValue::Entity(entity), ValueStep::Entry(key)) => {
            let ConstructorPayload::Record(record) = entity.payload.as_ref().ok()?.item.reference()
            else {
                return None;
            };
            items_that_parsed(record.0.reference())
                .find(|entry| entry.item.name.item.0 == key)
                .map(|entry| entry.item.value.reference())
        }
        (NonConstantValue::Variant(variant), ValueStep::Payload) => {
            wrapped_payload(variant.payload.as_ref()?.item.reference())
        }
        (NonConstantValue::Entity(_), ValueStep::Item(_))
        | (NonConstantValue::Variant(_), ValueStep::Entry(_) | ValueStep::Item(_))
        | (NonConstantValue::List(_), ValueStep::Entry(_) | ValueStep::Payload)
        | (
            NonConstantValue::Variable(_)
            | NonConstantValue::String(_)
            | NonConstantValue::Number(_)
            | NonConstantValue::Boolean(_),
            _,
        ) => None,
    }
}

fn wrapped_payload(wrapped: &WrappedValue) -> Option<&WithSpan<NonConstantValue>> {
    let [only] = wrapped.0.as_slice() else {
        return None;
    };
    only.item
        .as_ref()
        .ok()
        .map(|slot| slot.item.item.0.reference())
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::Span;

    use super::{
        AddressedPlanError, InvalidDeclarationError, PlanError, PlanErrorAddress, SelectionAddress,
        SelectionStep, address_span, iso_literal_start, plan_errors_in_file,
        source_selectable_definitions,
    };
    use crate::test_profile::{CLIENT, TestProfile, db_with, key};
    use crate::{
        CompilerError, FileSpan, IsographDb, ValidationError, compiler_errors_in_file, plan_errors,
    };

    fn path(relative: &str) -> RelativePathToSourceFile {
        relative.intern().to()
    }

    /// The file span of the `occurrence`th `needle` in `contents`, counting
    /// from 0.
    fn span_of(contents: &str, needle: &str, occurrence: usize) -> FileSpan {
        let start = contents
            .match_indices(needle)
            .nth(occurrence)
            .expect("the fixture contains the needle")
            .0;
        FileSpan(Span::from_usize(start, start + needle.len()))
    }

    fn spans_in(db: &IsographDb<TestProfile>, file: &str) -> Vec<FileSpan> {
        plan_errors_in_file(db, CLIENT, path(file))
            .iter()
            .map(|error| error.location)
            .collect()
    }

    const SCHEMA: &str =
        "iso(`entity User`) iso(`field Root.user(id: Number) to User`) iso(`loadable Page`)";

    #[test]
    fn a_self_selection_inside_selection_sets_is_at_the_inner_selection() {
        let source = "iso(`field Root.Card { x: { y: { Card } } }`) iso(`loadable Card`)";
        let db = db_with(&[("src/a.ts", source)]);
        assert_eq!(
            spans_in(db.reference(), "src/a.ts"),
            span_of(source, "Card", 1).wrap_vec()
        );
    }

    #[test]
    fn a_self_selection_in_each_of_two_files_is_in_the_file_of_its_field() {
        let first = "iso(`field Root.First { First }`) iso(`loadable First`)";
        let second = "iso(`loadable Second`) iso(`field Root.Second { Second }`)";
        let db = db_with(&[("src/a.ts", first), ("src/b.ts", second)]);
        assert_eq!(
            [
                spans_in(db.reference(), "src/a.ts"),
                spans_in(db.reference(), "src/b.ts"),
            ],
            [
                span_of(first, "First", 1).wrap_vec(),
                span_of(second, "Second", 2).wrap_vec(),
            ]
        );
    }

    #[test]
    fn two_self_selections_in_one_file_are_both_errors_of_that_file() {
        let contents = "iso(`field Root.First { First }`) iso(`loadable First`) iso(`field Root.Second { Second }`) iso(`loadable Second`)";
        let db = db_with(&[("src/a.ts", contents)]);
        assert_eq!(
            spans_in(db.reference(), "src/a.ts"),
            [
                span_of(contents, "First", 1),
                span_of(contents, "Second", 1)
            ]
        );
    }

    #[test]
    fn an_undeclared_variable_is_in_the_file_of_the_field_that_uses_it() {
        let page = "iso(`field Root.Page { user(missing) }`)";
        let db = db_with(&[("src/a.ts", SCHEMA), ("src/b.ts", page)]);
        assert_eq!(
            compiler_errors_in_file(db.reference(), CLIENT, path("src/b.ts"))
                .as_ref()
                .expect("the fixture writes src/b.ts")
                .iter()
                .map(|error| (error.message.to_string(), error.location))
                .collect::<Vec<_>>(),
            (
                "Undeclared variable `missing` in `Root.Page`.".to_owned(),
                span_of(page, "missing", 0)
            )
                .wrap_vec()
        );
        assert!(
            compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
                .as_ref()
                .expect("the fixture writes src/a.ts")
                .is_empty()
        );
    }

    #[test]
    fn the_same_alias_in_different_match_arms_has_distinct_diagnostic_spans() {
        let contents = "iso(`field String.page { match choice { Some => match { Ok => { name }, _ => { name } }, None => {} } }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let field = key("String", "page");
        let (literal, declaration) = source_selectable_definitions(db.reference(), CLIENT, field)
            .next()
            .expect("the fixture declares String.page");
        for (variant, occurrence) in [("Ok", 0), ("Err", 1)] {
            let address = PlanErrorAddress::Selection(SelectionAddress {
                field,
                parents: vec![
                    SelectionStep::Alias("choice".intern().to()),
                    SelectionStep::Arm("Some".intern().to()),
                    SelectionStep::Arm(variant.intern().to()),
                ],
                alias: "name".intern().to(),
            });
            assert_eq!(
                address_span(declaration.item, address.reference()).map(|span| span.in_file(
                    iso_literal_start(db.reference(), literal).expect("the literal exists")
                )),
                span_of(contents, "name", occurrence).wrap_some(),
            );
        }
    }

    #[test]
    fn a_growing_argument_in_an_expanded_wildcard_points_to_its_source_variable() {
        let contents = "iso(`field<T> T.next to Option<T>`) iso(`field<T> T.walk<U>(value: U) { match next { None => {}, _ => { walk<Array<U>>([value]) } } }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        assert_eq!(
            spans_in(db.reference(), "src/a.ts"),
            span_of(contents, "value", 1).wrap_vec()
        );
    }

    #[test]
    fn a_growing_argument_under_a_loadable_is_at_the_variable_of_the_field() {
        for selection in [
            "walk<Array<T>>([next, value])",
            "root { walk<Array<T>>([next, value]) }",
        ] {
            let contents =
                format!("iso(`field Root.walk<T>(value: T) {{ loadable(next: T) {selection} }}`)");
            let db = db_with(&[
                ("src/a.ts", contents.as_str()),
                ("src/root.ts", "iso(`field Root.root to Root`)"),
            ]);
            assert_eq!(
                spans_in(db.reference(), "src/a.ts"),
                span_of(contents.as_str(), "value", 1).wrap_vec(),
                "{selection}"
            );
        }
    }

    #[test]
    fn a_self_selection_is_at_the_name_of_the_selection() {
        let contents = "iso(`field Root.Page { Second }`) iso(`field Root.Second { Second }`) iso(`loadable Page`)";
        let db = db_with(&[("src/a.ts", contents)]);
        assert_eq!(
            spans_in(db.reference(), "src/a.ts"),
            span_of(contents, "Second", 2).wrap_vec()
        );
    }

    #[test]
    fn a_duplicate_parameter_of_a_loadable_does_not_hide_a_self_selection() {
        let contents = "iso(`field Root.user(id: Number)`) iso(`field Root.Page { loadable(id: Number, id: Number) user(id), Second }`) iso(`field Root.Second { Second }`) iso(`loadable Page`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let errors = compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
            .as_ref()
            .expect("the fixture writes src/a.ts");
        assert!(
            matches!(
                errors.as_slice(),
                [duplicate, self_selection] if matches!(
                    duplicate.message,
                    CompilerError::Validation(ValidationError::DuplicateArgumentDefinition(_))
                ) && matches!(
                    self_selection.message,
                    CompilerError::Plan(AddressedPlanError::SelfSelection(_))
                )
            ),
            "{errors:?}"
        );
    }

    #[test]
    fn an_incomplete_directive_or_loadable_does_not_hide_a_self_selection() {
        for contents in [
            "iso(`field Root.page { page @ }`) iso(`loadable page`)",
            "iso(`field Root.page { page }`) iso(`loadable page @`)",
            "iso(`field Root.page { page, loadable(id: Number) }`) iso(`loadable page`)",
        ] {
            let db = db_with(&[("src/a.ts", contents)]);
            let errors = compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
                .as_ref()
                .expect("the fixture writes src/a.ts");
            assert!(
                matches!(
                    errors.as_slice(),
                    [parse, cycle] if matches!(parse.message, CompilerError::Parse(_))
                        && matches!(cycle.message, CompilerError::Plan(AddressedPlanError::SelfSelection(_)))
                        && cycle.location == span_of(contents, "page", 1)
                ),
                "{contents} produced {errors:?}"
            );
        }
    }

    #[test]
    fn a_mistake_in_a_type_does_not_hide_a_self_selection() {
        let contents = "iso(`struct A(Missing)`) iso(`field Root.page(a: A) { page(a) }`) iso(`loadable(a: A) page(a)`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let errors = compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
            .as_ref()
            .expect("the fixture writes src/a.ts");
        assert!(
            matches!(
                errors.as_slice(),
                [unknown, cycle] if matches!(
                    unknown.message,
                    CompilerError::Validation(ValidationError::UnknownEntity(_))
                ) && matches!(
                    cycle.message,
                    CompilerError::Plan(AddressedPlanError::SelfSelection(_))
                )
            ),
            "{errors:?}"
        );
    }

    #[test]
    fn a_mistake_in_a_header_does_not_hide_a_self_selection() {
        let contents = "iso(`field Root.outer<T> { inner }`) iso(`field Root.inner { inner }`) iso(`loadable outer<String>`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let errors = compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
            .as_ref()
            .expect("the fixture writes src/a.ts");
        assert!(
            matches!(
                errors.as_slice(),
                [unused, cycle] if matches!(
                    unused.message,
                    CompilerError::Validation(ValidationError::UnusedTypeParameter(_))
                ) && matches!(
                    cycle.message,
                    CompilerError::Plan(AddressedPlanError::SelfSelection(_))
                )
            ),
            "{errors:?}"
        );
    }

    #[test]
    fn a_mistake_in_a_match_does_not_hide_a_growing_argument() {
        let contents = "iso(`field String.next to Option<String>`) iso(`field String.opaque`) iso(`field String.walk<T>(value: T) { walk<Array<T>>([value]), match next { Some => { opaque { next } }, None => {} } }`)";
        let db = db_with(&[("src/a.ts", contents)]);
        let errors = compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
            .as_ref()
            .expect("the fixture writes src/a.ts");
        assert!(
            matches!(
                errors.as_slice(),
                [target, growing] if matches!(
                    target.message,
                    CompilerError::Validation(ValidationError::SelectionSetOnFieldWithoutTarget(_))
                ) && matches!(
                    growing.message,
                    CompilerError::Plan(AddressedPlanError::GrowingArgument(_))
                )
            ),
            "{errors:?}"
        );
    }

    #[test]
    fn an_argument_count_error_is_reported_once_by_validation() {
        let contents =
            "iso(`field Root.name`) iso(`field Root.Page { name(1) }`) iso(`loadable Page`)";
        let db = db_with(&[("src/a.ts", contents)]);
        assert!(matches!(
            plan_errors(db.reference(), CLIENT).as_slice(),
            [PlanError::InvalidDeclaration(
                InvalidDeclarationError::Lookup(_)
            )]
        ));
        assert!(matches!(
            compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
                .as_ref()
                .expect("the fixture's file has text")
                .iter()
                .map(|error| error.message.reference())
                .collect::<Vec<_>>()
                .as_slice(),
            [CompilerError::Validation(
                ValidationError::TooManyFieldArguments(_)
            )]
        ));
    }
}
