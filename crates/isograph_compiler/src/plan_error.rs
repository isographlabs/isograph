use common_lang_types::{
    Diagnostic, EntityNameAndSelectableName, RelativePathToSourceFile, SelectionName, ValueKeyName,
};
use isograph_parser::{
    ConstructorPayload, NonConstantValue, SelectableDeclaration, Selection, SelectionSet, Slot,
    UnparsedChunkItems, WrappedValue, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithGenericLocation, WithSpan};

use crate::execution_plan::{GrowingArgumentError, SelfSelectionError, plan_errors};
use crate::validation::{ArgumentCountError, SelectableKey};
use crate::{
    ClientId, CompilationProfile, IsographDb, LiteralSpan, WithFileSpan, field_declaration,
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
    #[error("{}", .0.0.message)]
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
    /// The alias of each selection that holds the selection, outermost first.
    pub parents: Vec<SelectionName>,
    pub alias: SelectionName,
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
    /// The value of the first entry with this key of a record.
    Entry(ValueKeyName),
    /// The item at this position of a list.
    Item(usize),
    /// The payload of a wrapper or of a variant.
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
    plan_errors(db, client)
        .iter()
        .filter_map(|error| match error {
            PlanError::Addressed(addressed) => addressed_error_in_file(db, client, path, addressed),
            PlanError::InvalidDeclaration(_) => None,
        })
        .collect()
}

fn addressed_error_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    error: &WithAddress<AddressedPlanError>,
) -> Option<WithFileSpan<AddressedPlanError>> {
    let field = error.location.field();
    let declaration = field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    )
    .as_ref()?;
    if declaration.path != path {
        return None;
    }
    let span = address_span(
        declaration.declaration.reference(),
        error.location.reference(),
    )?;
    WithFileSpan::new(error.item.clone(), span.in_file(declaration.literal_start)).wrap_some()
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
    let selection_set = address.parents.iter().try_fold(
        declaration.selection_set.as_ref()?.item.reference(),
        |selection_set, parent| {
            selection_with_alias(selection_set, parent.dereference())?
                .selection_set
                .as_ref()
                .map(|nested| nested.item.reference())
        },
    )?;
    selection_with_alias(selection_set, address.alias)
}

/// The alias is the one that `reader_selection_set` gives the selection.
fn selection_with_alias(selection_set: &SelectionSet, alias: SelectionName) -> Option<&Selection> {
    items_that_parsed(selection_set.0.reference())
        .map(|selection| selection.item.reference())
        .find(|selection| {
            selection
                .reader_alias
                .as_ref()
                .unwrap_or(selection.name.reference())
                .item
                .0
                == alias
        })
}

fn argument_value_span(
    declaration: &SelectableDeclaration,
    address: &ArgumentAddress,
) -> Option<LiteralSpan> {
    let argument = parsed_selection(declaration, address.selection.reference())?
        .arguments
        .as_ref()?
        .item
        .slots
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

pub(crate) fn value_at_step(
    value: &WithSpan<NonConstantValue>,
    step: ValueStep,
) -> Option<&WithSpan<NonConstantValue>> {
    match (value.item.reference(), step) {
        (NonConstantValue::List(list), ValueStep::Item(index)) => {
            parsed_slot(list.items.item.slots.get(index)?).map(|item| item.item.value.reference())
        }
        (NonConstantValue::Entity(entity), ValueStep::Entry(key)) => {
            match entity.payload.item.reference() {
                ConstructorPayload::Record(record) => items_that_parsed(record.slots.reference())
                    .find(|entry| entry.item.name.item.0 == key)
                    .map(|entry| entry.item.value.reference()),
                ConstructorPayload::Wrapped(_) => None,
            }
        }
        (NonConstantValue::Entity(entity), ValueStep::Payload) => {
            match entity.payload.item.reference() {
                ConstructorPayload::Wrapped(wrapped) => wrapped_payload(wrapped),
                ConstructorPayload::Record(_) => None,
            }
        }
        (NonConstantValue::Variant(variant), ValueStep::Payload) => {
            wrapped_payload(variant.payload.as_ref()?.item.reference())
        }
        (NonConstantValue::List(_), ValueStep::Entry(_) | ValueStep::Payload)
        | (NonConstantValue::Entity(_), ValueStep::Item(_))
        | (NonConstantValue::Variant(_), ValueStep::Item(_) | ValueStep::Entry(_))
        | (
            NonConstantValue::Variable(_)
            | NonConstantValue::String(_)
            | NonConstantValue::Integer(_)
            | NonConstantValue::Float(_)
            | NonConstantValue::Boolean(_),
            _,
        ) => None,
    }
}

fn wrapped_payload(wrapped: &WrappedValue) -> Option<&WithSpan<NonConstantValue>> {
    parsed_slot(wrapped.item.reference()).map(|payload| payload.item.0.reference())
}

/// The item of a slot that parsed.
fn parsed_slot<T>(
    slot: &WithSpan<Result<Slot<T, UnparsedChunkItems>, UnparsedChunkItems>>,
) -> Option<&WithSpan<T>> {
    slot.item
        .as_ref()
        .ok()
        .map(|parsed| parsed.item.reference())
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use intern::string_key::Intern;
    use prelude::Postfix;
    use span::Span;

    use iso_types::ArgumentListError;

    use super::{InvalidDeclarationError, PlanError, plan_errors_in_file};
    use crate::test_profile::{CLIENT, TestProfile, db_with};
    use crate::{
        CompilerError, FileSpan, IsoTypeError, IsographDb, compiler_errors_in_file, plan_errors,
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

    const SCHEMA: &str = "iso(`entity Query`) iso(`entity User`) iso(`entity ID`) iso(`field Query.user(id: ID) to User`) iso(`entrypoint Query.Page`)";

    #[test]
    fn a_plan_error_is_in_the_file_of_the_field_whose_selection_has_it() {
        let second = "iso(`field Query.Second { Second }`)";
        let page = "iso(`field Query.Page { Second }`)";
        let db = db_with(&[
            ("src/a.ts", SCHEMA),
            ("src/b.ts", page),
            ("src/c.ts", second),
        ]);
        assert_eq!(
            spans_in(db.reference(), "src/c.ts"),
            span_of(second, "Second", 1).wrap_vec()
        );
        assert_eq!(spans_in(db.reference(), "src/b.ts"), Vec::new());
    }

    #[test]
    fn a_self_selection_is_at_the_name_of_the_selection() {
        let contents = "iso(`entity Query`) iso(`field Query.Page { Second }`) iso(`field Query.Second { Second }`) iso(`entrypoint Query.Page`)";
        let db = db_with(&[("src/a.ts", contents)]);
        assert_eq!(
            spans_in(db.reference(), "src/a.ts"),
            span_of(contents, "Second", 2).wrap_vec()
        );
    }

    #[test]
    fn a_variable_inside_a_list_inside_a_record_is_at_the_variable() {
        let schema = "iso(`entity Query`) iso(`entity User`) iso(`struct Filter { ids: Array<Number> }`) iso(`field Query.user(filter: Filter) to User`)";
        let page = "iso(`field Query.Page { user(Filter { ids: Array[1, missing] }) }`)";
        let db = db_with(&[("src/a.ts", schema), ("src/b.ts", page)]);
        assert_eq!(
            compiler_errors_in_file(db.reference(), CLIENT, path("src/b.ts"))
                .as_ref()
                .expect("the fixture's file has text")
                .iter()
                .map(|error| (error.item.to_string(), error.location))
                .collect::<Vec<_>>(),
            (
                "No variable `missing` is in scope.".to_owned(),
                span_of(page, "missing", 0)
            )
                .wrap_vec()
        );
    }

    #[test]
    fn an_argument_count_error_is_not_placed() {
        let contents = "iso(`entity Query`) iso(`field Query.name`) iso(`field Query.Page { name(1) }`) iso(`entrypoint Query.Page`)";
        let db = db_with(&[("src/a.ts", contents)]);
        assert!(matches!(
            plan_errors(db.reference(), CLIENT).as_slice(),
            [PlanError::InvalidDeclaration(
                InvalidDeclarationError::ArgumentCount(_)
            )]
        ));
        assert_eq!(spans_in(db.reference(), "src/a.ts"), Vec::new());
        assert!(matches!(
            compiler_errors_in_file(db.reference(), CLIENT, path("src/a.ts"))
                .as_ref()
                .expect("the fixture's file has text")
                .iter()
                .map(|error| error.item.reference())
                .collect::<Vec<_>>()
                .as_slice(),
            [CompilerError::IsoType(IsoTypeError::Argument(
                ArgumentListError::ArgumentCount(_)
            ))]
        ));
    }
}
