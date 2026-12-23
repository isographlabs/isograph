use std::cmp::Ordering;
use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use common_lang_types::{
    DiagnosticResult, EntityName, LoadableText, SelectionName, VariableName, VariantName,
};
use indexmap::{IndexMap, IndexSet};
use iso_types::root_type;
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::anonymous_field::anonymous_field;
use crate::directive_set::field_directive_set;
use crate::field_declaration::{
    ArgumentValue, NestedFields, ObjectArgumentValue, PlanVariable, ReaderBody, ReaderLoadable,
    ReaderMatch, ReaderSelection, ReaderSelectionItem, ReaderSelectionSet, ReaderVariant,
    VariantArgumentValue, WrapperArgumentValue, field_argument_names, field_target,
    for_each_selection, for_each_variable, loaded_alias, selectable_reader_selection_set,
};
use crate::plan_error::{
    AddressedPlanError, ArgumentAddress, InvalidDeclarationError, PlanError, PlanErrorAddress,
    SelectionAddress, SelectionStep, WithAddress,
};
use crate::schema::{declared_field_keys, loadable_literals};
use crate::validation::{ArgumentCountError, SelectableKey};
use crate::{
    ClientId, CompilationProfile, IsographDb, NestedSelectionSet, SelectableDeclarationDirectiveSet,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclaredField {
    pub target: DeclaredFieldTarget,
    pub directive_set: SelectableDeclarationDirectiveSet,
}

/// What a `field` literal points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredFieldTarget {
    /// The field is declared without `to`.
    Opaque,
    To,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlan(pub Vec<PlanStep>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    /// Its value is the object of the selection set.
    SelectionSet(PlanSelectionSet),
    Loadable(LoadableStep),
}

/// A step whose value is a function that runs `plan` on the record of this
/// step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadableStep {
    /// It has one selection set with one item.
    pub plan: RecordPlanKey,
    /// The first variables of `plan`. The parameters follow them.
    pub captured: Vec<PlanVariable>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantStep {
    pub entity: EntityName,
    pub variant: VariantName,
    pub nested: RecordPlanKey,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    /// One value for each argument definition of `field`, in order.
    pub arguments: Vec<ArgumentValue<PlanVariable>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}

type VariantKey = (EntityName, VariantName);

impl ReaderVariant<PlanVariable, ()> {
    fn key(&self) -> VariantKey {
        (self.entity, self.variant)
    }
}

/// Variants and loadables depend on no other step, so they precede every
/// field that could read them.
#[derive(Default)]
struct StepOrder<'db> {
    variants: BTreeMap<VariantKey, BTreeSet<NestedSelections<'db>>>,
    loadables: BTreeSet<&'db ReaderLoadable<PlanVariable, ()>>,
    fields: IndexMap<StepKey<'db>, StepField<'db>>,
}

/// The identity of a step in the plan of one record. The arguments are
/// borrowed from the composed selection set that selects the field.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct StepKey<'db> {
    field: SelectableKey,
    arguments: &'db [ArgumentValue<PlanVariable>],
}

impl<'db> StepKey<'db> {
    fn of(selection: &'db ReaderSelection<PlanVariable, ()>) -> Self {
        Self {
            field: selection.name,
            arguments: selection.arguments.as_slice(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepTarget {
    Opaque,
    To(ToStep),
}

/// The planner never builds a `ToStep` whose `selected_without_selection_set`
/// is `false` and whose `nested` is `None`. It makes a step for a field only
/// when some selection reads the field. If such a step were built, the runtime
/// would call the field's function and append no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToStep {
    pub selected_without_selection_set: bool,
    pub nested: Option<RecordPlanKey>,
}

/// Steps with the same target entity and nested selections share one plan.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordPlanKey {
    /// The one known outer entity, if all concrete targets agree.
    pub entity: Option<EntityName>,
    /// Each once, in reader order with resolved targets breaking ties.
    pub nested_selection_sets: Vec<RecordPlanReader>,
}

pub type RecordPlanReader = ReaderBody<
    MemoRef<ReaderSelectionSet<PlanVariable, ()>>,
    MemoRef<ReaderMatch<PlanVariable, ()>>,
>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanReader>,
}

pub type PlanReader = ReaderBody<PlanSelectionSet, MatchProjection>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchProjection {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, ArmProjection>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmProjection {
    Unit(ValueIndex),
    Selected(ValueIndex),
}

/// A map from the alias of each selection to the position of its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelectionSet(pub BTreeMap<SelectionName, ValueIndex>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ValueIndex(pub usize);

/// The last value of the plan is the value of the selection.
#[memo]
pub fn loadable_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> Result<ExecutionPlan, PlanError> {
    let declared = anonymous_field(db, client, text)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?;
    let loadable = compose_loadable(BTreeMap::new().reference(), declared);
    let step = loadable_step(db, root_type().entity_name(), loadable.reference());
    nested_record_plan(db, client, step.plan)
        .clone_err()?
        .steps
        .clone()
        .wrap_ok()
}

/// The selection set with each variable replaced by its received value.
#[memo]
pub fn composed_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    arguments: Vec<ArgumentValue<PlanVariable>>,
) -> Result<Option<ReaderSelectionSet<PlanVariable, ()>>, PlanError> {
    let names = field_argument_names(db, client, field)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?;
    if names.len() != arguments.len() {
        return InvalidDeclarationError::ArgumentCount(ArgumentCountError {
            field,
            declared: names.len(),
            passed: arguments.len(),
        })
        .to::<PlanError>()
        .wrap_err();
    }
    selectable_reader_selection_set(db, client, field)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?
        .as_ref()
        .map(|selection_set| {
            let received = names
                .iter()
                .copied()
                .zip(arguments.iter())
                .collect::<BTreeMap<_, _>>();
            compose_selection_set(received.reference(), selection_set)
        })
        .wrap_ok()
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{field}` selects itself on the same record: `{field}`{}.",
    self_selection_route_text(.route)
)]
pub struct SelfSelectionError {
    pub field: SelectableKey,
    /// The fields after `field` on the way back to `field`, which is the last
    /// one.
    pub route: Vec<SelectableKey>,
}

fn self_selection_route_text(route: &[SelectableKey]) -> impl std::fmt::Display {
    std::fmt::from_fn(move |formatter| {
        std::iter::once(" selects")
            .chain(std::iter::repeat(", which selects"))
            .zip(route)
            .try_for_each(|(verb, selected)| write!(formatter, "{verb} `{selected}`"))
    })
}

fn compose_selection_set(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    selection_set: &ReaderSelectionSet<VariableName>,
) -> ReaderSelectionSet<PlanVariable, ()> {
    ReaderSelectionSet(
        selection_set
            .0
            .iter()
            .map(|(alias, item)| (alias.dereference(), compose_item(received, item)))
            .collect(),
    )
}

fn compose_item(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    item: &ReaderSelectionItem<VariableName>,
) -> ReaderSelectionItem<PlanVariable, ()> {
    match item {
        ReaderSelectionItem::Field(field) => {
            ReaderSelectionItem::Field(compose_selection(received, field))
        }
        ReaderSelectionItem::Variant(variant) => ReaderSelectionItem::Variant(ReaderVariant {
            entity: variant.entity,
            variant: variant.variant,
            selection_set: compose_fields(received, variant.selection_set.reference()),
        }),
        ReaderSelectionItem::SelectionSet(set) => {
            ReaderSelectionItem::SelectionSet(compose_selection_set(received, set))
        }
        ReaderSelectionItem::Loadable(loadable) => {
            ReaderSelectionItem::Loadable(compose_loadable(received, loadable))
        }
    }
}

impl<TVariable, TTypeArguments> ReaderSelection<TVariable, TTypeArguments> {
    fn nested_for_plan(&self) -> Option<&NestedSelectionSet<TVariable, TTypeArguments>> {
        self.selection_set
            .as_ref()
            .and_then(|nested| nested.as_ref().ok())
    }
}

fn compose_fields(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    set: &NestedFields<VariableName>,
) -> NestedFields<PlanVariable, ()> {
    NestedFields {
        selections: compose_selection_set(received, set.selections.reference()),
        entity: set.entity,
    }
}

fn compose_nested(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    set: &NestedSelectionSet<VariableName>,
) -> NestedSelectionSet<PlanVariable, ()> {
    match set {
        ReaderBody::Fields(fields) => ReaderBody::Fields(compose_fields(received, fields)),
        ReaderBody::Match(matched) => ReaderBody::Match(ReaderMatch {
            entity: matched.entity,
            arms: matched
                .arms
                .iter()
                .map(|(variant, payload)| {
                    (
                        variant.dereference(),
                        payload.as_ref().map(|set| compose_nested(received, set)),
                    )
                })
                .collect(),
        }),
    }
}

fn compose_selection(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    selection: &ReaderSelection<VariableName>,
) -> ReaderSelection<PlanVariable, ()> {
    ReaderSelection {
        name: selection.name,
        type_arguments: (),
        arguments: selection
            .arguments
            .iter()
            .map(|argument| compose_value(received, argument))
            .collect(),
        selection_set: selection.selection_set.as_ref().map(|nested| {
            nested
                .as_ref()
                .map(|set| compose_nested(received, set))
                .map_err(Postfix::dereference)
        }),
    }
}

fn compose_value(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    value: &ArgumentValue<VariableName>,
) -> ArgumentValue<PlanVariable> {
    replace_variables(value, &mut |name| {
        received_value(received, name.dereference()).clone()
    })
}

fn received_value<'a>(
    received: &BTreeMap<VariableName, &'a ArgumentValue<PlanVariable>>,
    name: VariableName,
) -> &'a ArgumentValue<PlanVariable> {
    received
        .get(name.reference())
        .expect("check_value accepts only declared variables and each has a received value")
}

fn replace_variables<TVariable>(
    value: &ArgumentValue<TVariable>,
    replace: &mut impl FnMut(&TVariable) -> ArgumentValue<PlanVariable>,
) -> ArgumentValue<PlanVariable> {
    match value {
        ArgumentValue::Variable(variable) => replace(variable),
        ArgumentValue::String(string) => ArgumentValue::String(string.dereference()),
        ArgumentValue::Number(number) => ArgumentValue::Number(number.dereference()),
        ArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()),
        ArgumentValue::Object(record) => ArgumentValue::Object(ObjectArgumentValue {
            entity: record.entity,
            entries: record
                .entries
                .iter()
                .map(|(key, entry)| (key.dereference(), replace_variables(entry, replace)))
                .collect(),
        }),
        ArgumentValue::List(items) => ArgumentValue::List(
            items
                .iter()
                .map(|item| replace_variables(item, replace))
                .collect(),
        ),
        ArgumentValue::Wrapper(wrapper) => ArgumentValue::Wrapper(
            WrapperArgumentValue {
                entity: wrapper.entity,
                declared_payload: wrapper.declared_payload.clone(),
                payload: replace_variables(wrapper.payload.reference(), replace),
            }
            .boxed(),
        ),
        ArgumentValue::Variant(variant) => ArgumentValue::Variant(
            VariantArgumentValue {
                entity: variant.entity,
                variant: variant.variant,
                payload: variant
                    .payload
                    .as_ref()
                    .map(|payload| replace_variables(payload, replace)),
            }
            .boxed(),
        ),
    }
}

/// Numbers the variables of the function: `captured`, then its parameters.
/// `captured` of the result holds the variables of the enclosing plan.
fn compose_loadable(
    received: &BTreeMap<VariableName, &ArgumentValue<PlanVariable>>,
    loadable: &ReaderLoadable<VariableName>,
) -> ReaderLoadable<PlanVariable, ()> {
    let mut captured = IndexSet::new();
    let mut values = loadable
        .captured
        .iter()
        .copied()
        .map(|name| {
            let value = replace_variables(received_value(received, name), &mut |variable| {
                let (index, _) = captured.insert_full(variable.dereference());
                ArgumentValue::Variable(PlanVariable(index))
            });
            (name, value)
        })
        .collect::<Vec<_>>();
    let parameters = (captured.len()..)
        .map(PlanVariable)
        .take(loadable.parameters.len())
        .collect::<Vec<_>>();
    values.extend(
        loadable
            .parameters
            .iter()
            .copied()
            .zip(parameters.iter().copied().map(ArgumentValue::Variable)),
    );
    let inside = values
        .iter()
        .map(|(name, value)| (name.dereference(), value))
        .collect::<BTreeMap<_, _>>();
    ReaderLoadable {
        type_parameters: Vec::new(),
        selection: compose_item(inside.reference(), loadable.selection.reference()).boxed(),
        parameters,
        parameter_types: (),
        captured: captured.into_iter().collect(),
    }
}

/// Inserts `key` into `step_order` after the fields that its declaration
/// selection set selects, so that their steps run first. When `step_order`
/// already has `key`, adds this selection to its entry.
///
/// `entered` holds the fields whose declaration selection sets the walk of
/// this record is inside of, outermost first. Each of them selects the next
/// one on the same record.
fn insert_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut StepOrder<'db>,
    entered: &mut Vec<SelectableKey>,
    key: StepKey<'db>,
    nested_selection_set: Option<NestedSelections<'db>>,
) -> Result<(), PlanError> {
    if let Some(field) = step_order.fields.get_mut(key.reference()) {
        field.selected.add_selection(nested_selection_set);
        return ().wrap_ok();
    }
    let field = key.field;
    let declared = declared_field(db, client, field)
        .clone_err()
        .map_err(InvalidDeclarationError::Lookup)?
        .dereference();
    let declaration_selection_set =
        composed_selection_set(db, client, field, key.arguments.to_vec())
            .clone_err()?
            .as_ref();
    if let Some(declaration_selection_set) = declaration_selection_set {
        entered.push(field);
        insert_selection_set(
            db,
            client,
            step_order,
            entered,
            &mut Vec::new(),
            declaration_selection_set,
        )?;
        entered.pop();
    }
    step_order.fields.insert(
        key,
        StepField {
            directive_set: declared.directive_set,
            declaration_selection_set,
            selected: Selected::first_selection(declared.target, nested_selection_set),
        },
    );
    ().wrap_ok()
}

/// Returns the target and directive set of `field entity.selectable`. `Err`
/// when the field is not defined, when the type after `to` is invalid, or
/// when the directive list is not a directive set.
#[memo]
pub fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<DeclaredField> {
    let target = match field_target(db, client, field).clone_err()? {
        None => DeclaredFieldTarget::Opaque,
        Some(_) => DeclaredFieldTarget::To,
    };
    let directive_set = field_directive_set(db, client, field)
        .clone_err()?
        .dereference();
    DeclaredField {
        target,
        directive_set,
    }
    .wrap_ok()
}

/// Selecting a field already in `entered` creates a cycle on one record.
fn insert_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut StepOrder<'db>,
    entered: &mut Vec<SelectableKey>,
    parents: &mut Vec<SelectionStep>,
    selection_set: &'db ReaderSelectionSet<PlanVariable, ()>,
) -> Result<(), PlanError> {
    selection_set.0.iter().try_for_each(|(alias, item)| {
        let selection = match item {
            ReaderSelectionItem::Field(field) => field,
            ReaderSelectionItem::Variant(variant) => {
                step_order
                    .variants
                    .entry(variant.key())
                    .or_default()
                    .insert(NestedSelections(ReaderBody::Fields(
                        variant.selection_set.reference(),
                    )));
                return ().wrap_ok();
            }
            ReaderSelectionItem::SelectionSet(set) => {
                parents.push(SelectionStep::Alias(alias.dereference()));
                insert_selection_set(db, client, step_order, entered, parents, set)?;
                parents.pop();
                return ().wrap_ok();
            }
            ReaderSelectionItem::Loadable(loadable) => {
                step_order.loadables.insert(loadable);
                return ().wrap_ok();
            }
        };
        let step_key = StepKey::of(selection);
        if !step_order.fields.contains_key(step_key.reference())
            && let Some(error) =
                self_selection(entered, parents, selection.name, alias.dereference())
        {
            return PlanError::Addressed(error.boxed()).wrap_err();
        }
        insert_selection(
            db,
            client,
            step_order,
            entered,
            step_key,
            selection
                .nested_for_plan()
                .map(|nested| NestedSelections(nested.as_ref())),
        )
    })
}

/// `Some` when `field` is one of `entered`. The error is placed on the
/// selection with `alias` in the declaration selection set of the last field
/// of `entered`.
fn self_selection(
    entered: &[SelectableKey],
    parents: &[SelectionStep],
    field: SelectableKey,
    alias: SelectionName,
) -> Option<WithAddress<AddressedPlanError>> {
    let position = entered.iter().position(|entered| *entered == field)?;
    let selecting = entered.last()?.dereference();
    WithAddress::new(
        AddressedPlanError::SelfSelection(SelfSelectionError {
            field,
            route: entered
                .iter()
                .skip(position + 1)
                .copied()
                .chain(std::iter::once(field))
                .collect(),
        }),
        PlanErrorAddress::Selection(SelectionAddress {
            field: selecting,
            parents: parents.to_vec(),
            alias,
        }),
    )
    .wrap_some()
}

/// `entity` is the entity of the record that the plan runs on.
fn steps<'db, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    entity: Option<EntityName>,
    step_order: StepOrder<'db>,
) -> (ExecutionPlan, ValuePositions<'db>) {
    let mut positions = ValuePositions::default();
    let mut steps = Vec::with_capacity(
        step_order.variants.len() + step_order.loadables.len() + step_order.fields.len(),
    );
    steps.extend(step_order.variants.into_iter().map(|(key, sets)| {
        distinct_readers(sets.iter().map(|set| set.reader()))
            .for_each(|reader| positions.push(ReaderItem::Variant((key, reader))));
        let (entity, variant) = key;
        PlanStep::Variant(VariantStep {
            entity,
            variant,
            nested: record_plan_key(db, sets),
        })
    }));
    steps.extend(step_order.loadables.into_iter().map(|loadable| {
        positions.push(ReaderItem::Loadable(loadable));
        PlanStep::Loadable(loadable_step(db, entity, loadable))
    }));
    step_order.fields.into_iter().for_each(|(key, field)| {
        let data = field
            .declaration_selection_set
            .map(|set| positions.plan_selection_set(set, &mut steps));
        steps.push(PlanStep::Field(ExecutionPlanStep {
            field: key.field,
            arguments: key.arguments.to_vec(),
            directive_set: field.directive_set,
            data,
            target: step_target(db, key, field.selected, &mut positions),
        }));
    });
    (ExecutionPlan(steps), positions)
}

fn loadable_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    entity: Option<EntityName>,
    loadable: &ReaderLoadable<PlanVariable, ()>,
) -> LoadableStep {
    let selection_set = ReaderSelectionSet(BTreeMap::from([(
        loaded_alias(),
        loadable.selection.as_ref().clone(),
    )]));
    LoadableStep {
        plan: RecordPlanKey {
            entity,
            nested_selection_sets: RecordPlanReader::Fields(pico::intern_ref(
                db,
                selection_set.reference(),
            ))
            .wrap_vec(),
        },
        captured: loadable.captured.clone(),
    }
}

fn step_target<'db, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: StepKey<'db>,
    selected: Selected<'db>,
    positions: &mut ValuePositions<'db>,
) -> ExecutionPlanStepTarget {
    match selected {
        Selected::Opaque => {
            positions.push(ReaderItem::Field((key, None)));
            ExecutionPlanStepTarget::Opaque
        }
        Selected::To(to) => {
            to.values()
                .for_each(|reader| positions.push(ReaderItem::Field((key, reader))));
            ExecutionPlanStepTarget::To(to_step(db, to))
        }
    }
}

fn to_step<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, to: ToSelected<'_>) -> ToStep {
    let nested = if to.nested_selection_sets.is_empty() {
        None
    } else {
        record_plan_key(db, to.nested_selection_sets).wrap_some()
    };
    ToStep {
        selected_without_selection_set: to.selected_without_selection_set,
        nested,
    }
}

/// A resolved target must never change the order of sibling fields.
#[derive(Clone, Copy, PartialEq, Eq)]
struct NestedSelections<'db>(
    ReaderBody<&'db NestedFields<PlanVariable, ()>, &'db ReaderMatch<PlanVariable, ()>>,
);

impl<'db> NestedSelections<'db> {
    fn reader(self) -> Reader<'db> {
        Reader(match self.0 {
            ReaderBody::Fields(fields) => ReaderBody::Fields(fields.selections.reference()),
            ReaderBody::Match(matched) => ReaderBody::Match(matched),
        })
    }

    fn entity(self) -> Option<EntityName> {
        match self.0 {
            ReaderBody::Fields(fields) => fields.entity,
            ReaderBody::Match(matched) => matched.entity.wrap_some(),
        }
    }
}

impl Ord for NestedSelections<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.reader(), self.0).cmp((other.reader(), other.0).reference())
    }
}

impl PartialOrd for NestedSelections<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn record_plan_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    sets: BTreeSet<NestedSelections<'_>>,
) -> RecordPlanKey {
    let mut targets = sets.iter().filter_map(|set| set.entity());
    let entity = targets
        .next()
        .filter(|first| targets.all(|name| name == first.dereference()));
    let mut nested_selection_sets = sets
        .into_iter()
        .map(|set| match set.reader().0 {
            ReaderBody::Fields(fields) => RecordPlanReader::Fields(pico::intern_ref(db, fields)),
            ReaderBody::Match(matched) => RecordPlanReader::Match(pico::intern_ref(db, matched)),
        })
        .collect::<Vec<_>>();
    // Readers with different outer targets can have the same selections.
    nested_selection_sets.dedup();
    RecordPlanKey {
        entity,
        nested_selection_sets,
    }
}

const UNIT_FIELDS: &NestedFields<PlanVariable, ()> = &NestedFields {
    entity: None,
    selections: ReaderSelectionSet(BTreeMap::new()),
};

/// Each distinct runtime reader gets one projection into the values computed
/// for this record, even if several resolved targets share that reader.
#[memo]
pub fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: RecordPlanKey,
) -> Result<NestedPlan, PlanError> {
    let readers = key
        .nested_selection_sets
        .iter()
        .map(|entry| {
            Reader(match entry {
                RecordPlanReader::Fields(fields) => ReaderBody::Fields(fields.lookup(db)),
                RecordPlanReader::Match(matched) => ReaderBody::Match(matched.lookup(db)),
            })
        })
        .collect::<Vec<_>>();
    let mut step_order = StepOrder::default();
    let mut entered = Vec::new();
    readers.iter().try_for_each(|reader| match reader.0 {
        ReaderBody::Fields(fields) => insert_selection_set(
            db,
            client,
            &mut step_order,
            &mut entered,
            &mut Vec::new(),
            fields,
        ),
        ReaderBody::Match(matched) => {
            matched.arms.iter().for_each(|(variant, payload)| {
                let nested = payload
                    .as_ref()
                    .map_or(ReaderBody::Fields(UNIT_FIELDS), ReaderBody::as_ref);
                step_order
                    .variants
                    .entry((matched.entity, variant.dereference()))
                    .or_default()
                    .insert(NestedSelections(nested));
            });
            ().wrap_ok()
        }
    })?;
    let (mut steps, mut positions) = steps(db, key.entity, step_order);
    let selection_sets = distinct_readers(readers.into_iter())
        .map(|reader| match reader.0 {
            ReaderBody::Fields(fields) => {
                PlanReader::Fields(positions.plan_selection_set(fields, &mut steps.0))
            }
            ReaderBody::Match(matched) => PlanReader::Match(positions.match_projection(matched)),
        })
        .collect();
    NestedPlan {
        steps,
        selection_sets,
    }
    .wrap_ok()
}

/// Returns the key of each record plan that the plan of a loadable of
/// `client` reaches, through any number of record plans. The keys have no
/// duplicates and are in the order in which they are first reached. Returns
/// the first error of `walk_plans` when it has one.
#[memo]
pub fn record_plan_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<Vec<RecordPlanKey>, PlanError> {
    let walked = walk_plans(db, client);
    match walked.errors.into_iter().next() {
        Some(error) => error.wrap_err(),
        None => walked.keys.into_iter().collect::<Vec<_>>().wrap_ok(),
    }
}

/// Returns the error of each plan that `walk_plans` reaches, each once, in the
/// order in which the walk reaches them.
#[memo]
pub fn plan_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<PlanError> {
    walk_plans(db, client).errors.into_iter().collect()
}

struct WalkedPlans {
    keys: IndexSet<RecordPlanKey>,
    errors: IndexSet<PlanError>,
}

/// Walks the plan of each loadable of `client` without an error in order, then
/// each record plan that an `Ok` plan reaches, in the order in which it is
/// first reached.
/// The record plans are not walked when `growing_argument_check` is `Err`,
/// because their keys would not end.
fn walk_plans<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> WalkedPlans {
    let mut walked = WalkedPlans {
        keys: IndexSet::new(),
        errors: IndexSet::new(),
    };
    let growing = growing_argument_check(db, client).as_ref();
    if let Err(error) = growing {
        walked.errors.insert(PlanError::Addressed(
            WithAddress::new(
                AddressedPlanError::GrowingArgument(error.item.clone()),
                error.location.clone(),
            )
            .boxed(),
        ));
    }
    loadable_literals(db, client)
        .iter()
        .copied()
        .filter(|text| anonymous_field(db, client, text.dereference()).is_ok())
        .map(|text| loadable_execution_plan(db, client, text))
        .for_each(|plan| match plan {
            Ok(plan) => walked.keys.extend(plan.nested_keys().cloned()),
            Err(error) => {
                walked.errors.insert(error.clone());
            }
        });
    if growing.is_ok() {
        let mut planned = 0;
        while let Some(key) = walked.keys.get_index(planned).cloned() {
            match nested_record_plan(db, client, key) {
                Ok(record_plan) => walked.keys.extend(record_plan.steps.nested_keys().cloned()),
                Err(error) => {
                    walked.errors.insert(error.clone());
                }
            }
            planned += 1;
        }
    }
    walked
}

#[derive(Clone, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error(
    "`{field}` reaches itself with a larger argument: `{field}` selects `{selected}` with `{variable}` inside a list, a record or a payload{}.",
    route_text(.route)
)]
pub struct GrowingArgumentError {
    pub field: SelectableKey,
    pub selected: SelectableKey,
    pub variable: VariableName,
    /// The fields after `selected` on the way that passes the argument back to
    /// `variable`. The last one is `field`. The route is empty when `selected`
    /// receives the argument as `variable`.
    pub route: Vec<SelectableKey>,
}

fn route_text(route: &[SelectableKey]) -> impl std::fmt::Display {
    std::fmt::from_fn(move |formatter| {
        route
            .iter()
            .try_for_each(|field| write!(formatter, ", which selects `{field}`"))
    })
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct FieldParameter {
    field: SelectableKey,
    name: VariableName,
}

/// An argument that contains a variable of the field that passes it.
struct PassedVariable {
    receiver: FieldParameter,
    /// The place of the variable when it is only a part of the argument, so
    /// that `receiver` gets a larger value than the variable has.
    inside: Option<ArgumentAddress>,
}

/// A variable that comes back to itself as a part of a larger argument would
/// create an unbounded number of record plans.
#[memo]
pub fn growing_argument_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<(), WithAddress<Box<GrowingArgumentError>>> {
    let mut passed = BTreeMap::new();
    declared_field_keys(db, client)
        .keys
        .iter()
        .for_each(|field| push_passed_variables(db, client, field.dereference(), &mut passed));
    let growing = passed
        .iter()
        .flat_map(|(variable, uses)| uses.iter().map(move |used| (variable, used)))
        .find_map(|(variable, used)| {
            let address = used.inside.as_ref()?;
            WithAddress::new(
                GrowingArgumentError {
                    field: variable.field,
                    selected: used.receiver.field,
                    variable: variable.name,
                    route: route(passed.reference(), used.receiver, variable.dereference())?,
                }
                .boxed(),
                PlanErrorAddress::Argument(address.clone()),
            )
            .wrap_some()
        });
    match growing {
        Some(error) => error.wrap_err(),
        None => ().wrap_ok(),
    }
}

fn push_passed_variables<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    passed: &mut BTreeMap<FieldParameter, Vec<PassedVariable>>,
) {
    let Ok(Some(selection_set)) = selectable_reader_selection_set(db, client, field) else {
        return;
    };
    for_each_selection(
        selection_set,
        &mut Vec::new(),
        &mut Vec::new(),
        &mut |selection, alias, parents, parameters| {
            let Ok(names) = field_argument_names(db, client, selection.name) else {
                return;
            };
            let arguments = selection.arguments.iter().zip(names).enumerate();
            arguments.for_each(|(position, (argument, name))| {
                for_each_variable(argument, &mut Vec::new(), &mut |variable, steps| {
                    if parameters.contains(variable) {
                        return;
                    }
                    let inside = if steps.is_empty() {
                        None
                    } else {
                        ArgumentAddress {
                            selection: SelectionAddress {
                                field,
                                parents: parents.to_vec(),
                                alias,
                            },
                            position,
                            steps: steps.to_vec(),
                        }
                        .wrap_some()
                    };
                    let variable = FieldParameter {
                        field,
                        name: variable.dereference(),
                    };
                    let receiver = FieldParameter {
                        field: selection.name,
                        name: name.dereference(),
                    };
                    passed
                        .entry(variable)
                        .or_default()
                        .push(PassedVariable { receiver, inside });
                });
            });
        },
    );
}

/// The fields after `from` on a shortest way that passes the value of `from`
/// to `to`. The list is empty when `from` is `to`. `None` when `to` never
/// receives the value.
fn route(
    passed: &BTreeMap<FieldParameter, Vec<PassedVariable>>,
    from: FieldParameter,
    to: FieldParameter,
) -> Option<Vec<SelectableKey>> {
    // Each parameter that the search reached, with the one that passed its
    // value. `from` has no entry.
    let mut reached_from = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    while let Some(parameter) = queue.pop_front() {
        if parameter == to {
            let mut route = std::iter::successors(parameter.wrap_some(), |parameter| {
                reached_from.get(parameter).copied()
            })
            .take_while(|parameter| parameter != from.reference())
            .map(|parameter| parameter.field)
            .collect::<Vec<_>>();
            route.reverse();
            return route.wrap_some();
        }
        passed
            .get(parameter.reference())
            .into_iter()
            .flatten()
            .map(|used| used.receiver)
            .filter(|receiver| receiver != from.reference())
            .for_each(|receiver| {
                if let Entry::Vacant(vacant) = reached_from.entry(receiver) {
                    vacant.insert(parameter);
                    queue.push_back(receiver);
                }
            });
    }
    None
}

impl ExecutionPlan {
    /// The key of the record plan that each step holds, in step order.
    fn nested_keys(&self) -> impl Iterator<Item = &RecordPlanKey> {
        self.0.iter().filter_map(|step| match step {
            PlanStep::Variant(variant) => variant.nested.reference().wrap_some(),
            PlanStep::Loadable(loadable) => loadable.plan.reference().wrap_some(),
            PlanStep::SelectionSet(_) => None,
            PlanStep::Field(field) => match field.target.reference() {
                ExecutionPlanStepTarget::Opaque => None,
                ExecutionPlanStepTarget::To(to) => to.nested.as_ref(),
            },
        })
    }
}

struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    declaration_selection_set: Option<&'db ReaderSelectionSet<PlanVariable, ()>>,
    selected: Selected<'db>,
}

enum Selected<'db> {
    Opaque,
    To(ToSelected<'db>),
}

struct ToSelected<'db> {
    selected_without_selection_set: bool,
    nested_selection_sets: BTreeSet<NestedSelections<'db>>,
}

impl<'db> Selected<'db> {
    /// A selection set written under a field declared without `to` is not read.
    /// Such a selection reads the one value of the field.
    fn first_selection(
        target: DeclaredFieldTarget,
        nested_selection_set: Option<NestedSelections<'db>>,
    ) -> Self {
        match target {
            DeclaredFieldTarget::Opaque => Selected::Opaque,
            DeclaredFieldTarget::To => Selected::To(ToSelected {
                selected_without_selection_set: nested_selection_set.is_none(),
                nested_selection_sets: nested_selection_set.into_iter().collect(),
            }),
        }
    }

    fn add_selection(&mut self, nested_selection_set: Option<NestedSelections<'db>>) {
        match self {
            Selected::Opaque => {}
            Selected::To(to) => to.add_selection(nested_selection_set),
        }
    }
}

impl<'db> ToSelected<'db> {
    fn add_selection(&mut self, nested_selection_set: Option<NestedSelections<'db>>) {
        match nested_selection_set {
            None => self.selected_without_selection_set = true,
            Some(nested_selection_set) => {
                self.nested_selection_sets.insert(nested_selection_set);
            }
        }
    }

    /// Returns one item for each value that running the field's step appends,
    /// in order. `None` stands for the value of the field without a selection
    /// set, and `Some` stands for the value read through that nested selection
    /// set.
    fn values(&self) -> impl Iterator<Item = Option<Reader<'db>>> + '_ {
        let without_selection_set = if self.selected_without_selection_set {
            None.wrap_some()
        } else {
            None
        };
        without_selection_set.into_iter().chain(
            distinct_readers(self.nested_selection_sets.iter().map(|set| set.reader())).map(Some),
        )
    }
}

/// A reader depends on aliases and runtime calls. Two readers can agree
/// at every depth even if their calls point to different plan directories.
#[derive(Clone, Copy)]
struct Reader<'db>(
    ReaderBody<&'db ReaderSelectionSet<PlanVariable, ()>, &'db ReaderMatch<PlanVariable, ()>>,
);

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum ReaderItem<'db> {
    Field((StepKey<'db>, Option<Reader<'db>>)),
    Variant((VariantKey, Reader<'db>)),
    SelectionSet(Reader<'db>),
    Loadable(&'db ReaderLoadable<PlanVariable, ()>),
}

impl<'db> ReaderItem<'db> {
    fn selection_set(set: &'db ReaderSelectionSet<PlanVariable, ()>) -> Self {
        Self::SelectionSet(Reader(ReaderBody::Fields(set)))
    }
}

impl NestedSelectionSet<PlanVariable, ()> {
    fn reader(&self) -> Reader<'_> {
        NestedSelections(self.as_ref()).reader()
    }
}

fn reader_fields(
    set: &ReaderSelectionSet<PlanVariable, ()>,
) -> impl Iterator<Item = (SelectionName, ReaderItem<'_>)> {
    set.0.iter().map(|(alias, item)| {
        let reader = match item {
            ReaderSelectionItem::Field(field) => ReaderItem::Field((
                StepKey::of(field),
                field.nested_for_plan().map(NestedSelectionSet::reader),
            )),
            ReaderSelectionItem::Variant(variant) => ReaderItem::Variant((
                variant.key(),
                Reader(ReaderBody::Fields(
                    variant.selection_set.selections.reference(),
                )),
            )),
            ReaderSelectionItem::SelectionSet(set) => ReaderItem::selection_set(set),
            ReaderSelectionItem::Loadable(loadable) => ReaderItem::Loadable(loadable),
        };
        (alias.dereference(), reader)
    })
}

fn reader_arms(
    matched: &ReaderMatch<PlanVariable, ()>,
) -> impl Iterator<Item = (VariantName, Option<Reader<'_>>)> {
    matched.arms.iter().map(|(name, payload)| {
        (
            name.dereference(),
            payload.as_ref().map(NestedSelectionSet::reader),
        )
    })
}

impl Ord for Reader<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.0, other.0) {
            (ReaderBody::Fields(left), ReaderBody::Fields(right)) => {
                reader_fields(left).cmp(reader_fields(right))
            }
            (ReaderBody::Fields(_), ReaderBody::Match(_)) => Ordering::Less,
            (ReaderBody::Match(_), ReaderBody::Fields(_)) => Ordering::Greater,
            (ReaderBody::Match(left), ReaderBody::Match(right)) => left
                .entity
                .cmp(right.entity.reference())
                .then_with(|| reader_arms(left).cmp(reader_arms(right))),
        }
    }
}

impl PartialOrd for Reader<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Reader<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for Reader<'_> {}

fn distinct_readers<'db>(
    readers: impl Iterator<Item = Reader<'db>>,
) -> impl Iterator<Item = Reader<'db>> {
    let mut previous = None;
    readers.filter(move |&reader| previous.replace(reader) != reader.wrap_some())
}

#[derive(Default)]
struct ValuePositions<'db>(BTreeMap<ReaderItem<'db>, ValueIndex>);

impl<'db> ValuePositions<'db> {
    fn push(&mut self, item: ReaderItem<'db>) {
        self.0.insert(item, ValueIndex(self.0.len()));
    }

    fn position(&self, item: &ReaderItem<'db>) -> ValueIndex {
        match item {
            // A record plan key can outlive the `to` clause on a nested field.
            ReaderItem::Field((key, Some(_))) => self.0.get(item).copied().unwrap_or_else(|| {
                self.0[ReaderItem::Field((key.dereference(), None)).reference()]
            }),
            ReaderItem::Field((_, None))
            | ReaderItem::Variant(_)
            | ReaderItem::SelectionSet(_)
            | ReaderItem::Loadable(_) => self.0[item],
        }
    }

    fn match_projection(&self, matched: &'db ReaderMatch<PlanVariable, ()>) -> MatchProjection {
        let arms = reader_arms(matched)
            .map(|(name, payload)| {
                let key = (matched.entity, name);
                let reader = payload.unwrap_or(Reader(ReaderBody::Fields(
                    UNIT_FIELDS.selections.reference(),
                )));
                let index = self.position(ReaderItem::Variant((key, reader)).reference());
                let projection = match payload {
                    None => ArmProjection::Unit(index),
                    Some(_) => ArmProjection::Selected(index),
                };
                (name, projection)
            })
            .collect();
        MatchProjection {
            entity: matched.entity,
            arms,
        }
    }

    /// Appends the step of each selection set inside `selection_set` that has
    /// no position yet. `steps` already holds the steps of the fields.
    fn plan_selection_set(
        &mut self,
        selection_set: &'db ReaderSelectionSet<PlanVariable, ()>,
        steps: &mut Vec<PlanStep>,
    ) -> PlanSelectionSet {
        selection_set.0.values().for_each(|item| {
            if let ReaderSelectionItem::SelectionSet(set) = item
                && let item = ReaderItem::selection_set(set)
                && !self.0.contains_key(item.reference())
            {
                let data = self.plan_selection_set(set, steps);
                steps.push(PlanStep::SelectionSet(data));
                self.push(item);
            }
        });
        PlanSelectionSet(
            reader_fields(selection_set)
                .map(|(alias, item)| (alias, self.position(item.reference())))
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{EntityName, SelectionName};
    use intern::string_key::Intern;
    use prelude::{ErrClone, Postfix};

    use super::{
        DeclaredField, DeclaredFieldTarget, ExecutionPlan, ExecutionPlanStep,
        ExecutionPlanStepTarget, LoadableStep, NestedPlan, PlanReader, PlanSelectionSet, PlanStep,
        RecordPlanKey, ToStep, ValueIndex, composed_selection_set, declared_field,
        growing_argument_check, loadable_execution_plan, nested_record_plan, plan_errors,
        record_plan_keys,
    };
    use crate::field_declaration::{
        ArgumentValue, NestedFields, PlanVariable, ReaderSelectionItem, ReaderSelectionSet,
        ReaderVariant,
    };
    use crate::plan_error::{
        ArgumentAddress, InvalidDeclarationError, PlanError, PlanErrorAddress, SelectionAddress,
        SelectionStep, ValueStep,
    };
    use crate::schema::loadable_text;
    use crate::test_profile::{DEMO, DEMO_LOADABLE, TestProfile, key};
    use crate::validation::SelectableKey;
    use crate::{
        ClientId, DisposableDirectiveParameters, DisposableDirectiveSet, EmptyDirectiveSet,
        IsographDb, SelectableDeclarationDirectiveSet,
    };

    const CLIENT: ClientId = ClientId(1);

    const NO_DIRECTIVE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {});

    const DISPOSABLE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet {
            disposable: DisposableDirectiveParameters {},
        });

    const PAGE: &str = "loadable Page";

    /// The database has `files` and a file with the literal [`PAGE`].
    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file("src/loadable.ts".intern().to(), format!("iso(`{PAGE}`)"));
        for (path, contents) in files {
            db.insert_disk_file(path.intern().to(), contents.dereference().to_owned());
        }
        db
    }

    fn plan_of(db: &IsographDb<TestProfile>, literal: &str) -> Result<ExecutionPlan, String> {
        loadable_execution_plan(db, CLIENT, loadable_text(literal))
            .clone()
            .map_err(|error| error.to_string())
    }

    fn page_plan_error(sources: &str) -> PlanError {
        let db = page_db(sources);
        loadable_execution_plan(db.reference(), CLIENT, loadable_text(PAGE))
            .clone()
            .expect_err("the fixture's plan fails")
    }

    fn address(error: PlanError) -> PlanErrorAddress {
        match error {
            PlanError::Addressed(addressed) => addressed.location,
            PlanError::InvalidDeclaration(error) => {
                panic!("the fixture's error is found by the planner, not {error}")
            }
        }
    }

    fn selection_name(name: &str) -> SelectionName {
        name.intern().to()
    }

    fn page_db(sources: &str) -> IsographDb<TestProfile> {
        db_with(&[("src/a.ts", sources)])
    }

    fn page_plan(sources: &str) -> Result<ExecutionPlan, String> {
        plan_of(page_db(sources).reference(), PAGE)
    }

    fn page_plan_in(db: &IsographDb<TestProfile>) -> ExecutionPlan {
        plan_of(db, PAGE).expect("the fixture's plan derives")
    }

    fn message(message: &str) -> String {
        message.to_owned()
    }

    fn select(alias: &str, value_index: usize) -> (SelectionName, ValueIndex) {
        (
            alias.intern().to::<SelectionName>(),
            ValueIndex(value_index),
        )
    }

    fn selections(selections: Vec<(SelectionName, ValueIndex)>) -> PlanSelectionSet {
        PlanSelectionSet(selections.into_iter().collect())
    }

    fn field_reader(fields: Vec<(SelectionName, ValueIndex)>) -> PlanReader {
        PlanReader::Fields(selections(fields))
    }

    fn opaque(
        field: SelectableKey,
        directive_set: SelectableDeclarationDirectiveSet,
        data: Option<PlanSelectionSet>,
    ) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field,
            arguments: Vec::new(),
            directive_set,
            data,
            target: ExecutionPlanStepTarget::Opaque,
        }
    }

    fn to(
        field: SelectableKey,
        directive_set: SelectableDeclarationDirectiveSet,
        data: Option<PlanSelectionSet>,
        to: ToStep,
    ) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field,
            arguments: Vec::new(),
            directive_set,
            data,
            target: ExecutionPlanStepTarget::To(to),
        }
    }

    fn nested(steps: Vec<ExecutionPlanStep>, selection_sets: Vec<PlanReader>) -> NestedPlan {
        NestedPlan {
            steps: ExecutionPlan(steps.into_iter().map(PlanStep::Field).collect()),
            selection_sets,
        }
    }

    fn without_selection_set() -> ToStep {
        ToStep {
            selected_without_selection_set: true,
            nested: None,
        }
    }

    fn field_step(step: &PlanStep) -> Option<&ExecutionPlanStep> {
        match step {
            PlanStep::Field(field) => field.wrap_some(),
            PlanStep::Variant(_) | PlanStep::SelectionSet(_) | PlanStep::Loadable(_) => None,
        }
    }

    fn step(plan: &ExecutionPlan, field: SelectableKey) -> &ExecutionPlanStep {
        plan.0
            .iter()
            .filter_map(field_step)
            .find(|step| step.field == field)
            .expect("the fixture's plan has a step for the field")
    }

    fn fields(plan: &ExecutionPlan) -> impl Iterator<Item = SelectableKey> {
        plan.0.iter().filter_map(field_step).map(|step| step.field)
    }

    fn to_target(step: &ExecutionPlanStep) -> &ToStep {
        match step.target.reference() {
            ExecutionPlanStepTarget::To(to) => to,
            ExecutionPlanStepTarget::Opaque => {
                panic!("the fixture declares {} with `to`", step.field)
            }
        }
    }

    fn nested_key(step: &ExecutionPlanStep) -> &RecordPlanKey {
        to_target(step).nested.as_ref().unwrap_or_else(|| {
            panic!(
                "the fixture selects {} with a nested selection set",
                step.field
            )
        })
    }

    fn nested_under<'db>(
        db: &'db IsographDb<TestProfile>,
        step: &ExecutionPlanStep,
    ) -> &'db NestedPlan {
        nested_record_plan(db, CLIENT, nested_key(step).clone())
            .clone_err()
            .expect("the fixture's record plan derives")
    }

    fn record_plan_key(
        db: &IsographDb<TestProfile>,
        entity: &str,
        nested_selection_sets: &[&ReaderSelectionSet<PlanVariable, ()>],
    ) -> RecordPlanKey {
        RecordPlanKey {
            entity: entity.intern().to::<EntityName>().wrap_some(),
            nested_selection_sets: nested_selection_sets
                .iter()
                .map(|nested_selection_set| {
                    super::RecordPlanReader::Fields(pico::intern_ref(
                        db,
                        nested_selection_set.dereference(),
                    ))
                })
                .collect(),
        }
    }

    #[test]
    fn two_aliases_of_one_tag_share_a_reader_even_with_a_generic_payload() {
        let db = db_with(&[]);
        let some = |entity| {
            ReaderSelectionItem::Variant(ReaderVariant {
                entity: "Option".intern().to(),
                variant: "Some".intern().to(),
                selection_set: NestedFields {
                    entity,
                    selections: ReaderSelectionSet(Default::default()),
                },
            })
        };
        let number = "Number".intern().to::<EntityName>();
        let set = ReaderSelectionSet(
            [
                (selection_name("generic"), some(None)),
                (selection_name("concrete"), some(number.wrap_some())),
            ]
            .into_iter()
            .collect(),
        );
        let key = record_plan_key(db.reference(), "Option", &[set.reference()]);
        let plan = nested_record_plan(db.reference(), CLIENT, key)
            .clone_err()
            .expect("the payload selections are empty");
        let [PlanStep::Variant(step)] = plan.steps.0.as_slice() else {
            panic!("the option must dispatch once");
        };
        assert_eq!(step.nested.entity, number.wrap_some());
        assert_eq!(
            plan.selection_sets,
            [field_reader(vec![
                select("generic", 0),
                select("concrete", 0)
            ])]
        );
    }

    #[test]
    fn an_as_selection_and_a_match_share_the_active_variant_slot() {
        let db = page_db(
            "iso(`enum Choice { Item(String) }`) iso(`field Choice.page { card: as Item {} }`)",
        );
        let fields = declaration_selection_set_of(db.reference(), key("Choice", "page"));
        let mut key = record_plan_key(db.reference(), "Choice", &[fields]);
        let entity = "Choice".intern().to();
        let variant = "Item".intern().to();
        let payload = super::ReaderBody::Fields(NestedFields {
            entity: "String".intern().to::<EntityName>().wrap_some(),
            selections: ReaderSelectionSet(Default::default()),
        });
        let matched = super::ReaderMatch {
            entity,
            arms: [(variant, payload.wrap_some())].into_iter().collect(),
        };
        key.nested_selection_sets
            .push(super::RecordPlanReader::Match(pico::intern_ref(
                db.reference(),
                matched.reference(),
            )));
        let plan = nested_record_plan(db.reference(), CLIENT, key)
            .clone_err()
            .expect("the payload selections are empty");
        assert_eq!(plan.steps.0.len(), 1);
        assert_eq!(
            plan.selection_sets,
            [
                field_reader(vec![select("card", 0)]),
                PlanReader::Match(super::MatchProjection {
                    entity,
                    arms: [(variant, super::ArmProjection::Selected(ValueIndex(0)))]
                        .into_iter()
                        .collect(),
                }),
            ]
        );
    }

    fn demo_db() -> IsographDb<TestProfile> {
        db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_LOADABLE)])
    }

    fn demo_plan(db: &IsographDb<TestProfile>) -> ExecutionPlan {
        plan_of(db, "loadable HomePage").expect("the demo's plan derives")
    }

    #[test]
    fn the_steps_of_a_record_are_in_the_order_in_which_its_fields_are_first_read() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        assert_eq!(
            fields(plan.reference()).collect::<Vec<_>>(),
            [
                key("Root", "featuredPresident"),
                key("Root", "Header"),
                key("Root", "HomePage"),
            ]
        );
        let president = nested_under(
            db.reference(),
            step(plan.reference(), key("Root", "featuredPresident")),
        );
        assert_eq!(
            fields(president.steps.reference()).collect::<Vec<_>>(),
            [
                key("President", "name"),
                key("President", "othersOnMountRushmore"),
                key("President", "number"),
                key("President", "predecessor"),
                key("President", "yearsInOffice"),
            ]
        );
    }

    #[test]
    fn a_selection_reads_the_position_that_its_fields_step_fills() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        let president = nested_under(
            db.reference(),
            step(plan.reference(), key("Root", "featuredPresident")),
        );
        assert_eq!(
            president.selection_sets,
            vec![
                field_reader(vec![
                    select("name", 0),
                    select("othersOnMountRushmore", 2),
                    select("predecessor", 4),
                ]),
                field_reader(vec![select("name", 1), select("yearsInOffice", 5)]),
            ]
        );
        assert_eq!(
            step(president.steps.reference(), key("President", "predecessor")).data,
            selections(vec![select("number", 3)]).wrap_some()
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Header")).data,
            selections(vec![select("featuredPresident", 1)]).wrap_some()
        );
        assert_eq!(
            step(plan.reference(), key("Root", "HomePage")).data,
            selections(vec![select("Header", 2), select("featuredPresident", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_nested_selection_set_inside_a_nested_selection_set_has_a_record_plan_at_each_depth() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        let president = nested_under(
            db.reference(),
            step(plan.reference(), key("Root", "featuredPresident")),
        );
        let name = step(president.steps.reference(), key("President", "name"));
        assert!(to_target(name).selected_without_selection_set);
        let name_record = nested_under(db.reference(), name);
        assert_eq!(
            fields(name_record.steps.reference()).collect::<Vec<_>>(),
            [key("Name", "asString")]
        );
        assert_eq!(
            name_record.selection_sets,
            field_reader(vec![select("asString", 0)]).wrap_vec()
        );
        let as_string = step(name_record.steps.reference(), key("Name", "asString"));
        assert!(!to_target(as_string).selected_without_selection_set);
        assert_eq!(
            nested_under(db.reference(), as_string),
            nested(
                vec![to(
                    key("String", "uppercase"),
                    NO_DIRECTIVE,
                    None,
                    without_selection_set(),
                )],
                field_reader(vec![select("uppercase", 0)]).wrap_vec(),
            )
            .reference()
        );
    }

    #[test]
    fn a_step_has_the_directive_set_of_its_field() {
        let plan = demo_plan(demo_db().reference());
        assert_eq!(
            step(plan.reference(), key("Root", "featuredPresident")).directive_set,
            DISPOSABLE
        );
        assert_eq!(
            step(plan.reference(), key("Root", "HomePage")).directive_set,
            NO_DIRECTIVE
        );
    }

    #[test]
    fn two_steps_under_which_equal_selection_sets_are_read_on_one_entity_hold_equal_keys() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        let president = nested_under(
            db.reference(),
            step(plan.reference(), key("Root", "featuredPresident")),
        );
        let predecessor = step(president.steps.reference(), key("President", "predecessor"));
        let others_on_mount_rushmore = step(
            president.steps.reference(),
            key("President", "othersOnMountRushmore"),
        );
        assert_eq!(
            nested_key(predecessor),
            nested_key(others_on_mount_rushmore)
        );
        assert_eq!(
            fields(nested_under(db.reference(), predecessor).steps.reference()).collect::<Vec<_>>(),
            [key("President", "name")]
        );
    }

    #[test]
    fn different_projections_of_one_tag_share_the_payload_and_forward_arguments() {
        let db = page_db(
            "iso(`field Root.choice to Option<String>`) \
             iso(`field String.at(i: Number)`) iso(`field String.size`) \
             iso(`field Option<String>.Badge(i: Number) { as Some { at(i) } }`) \
             iso(`field Root.Page(i: Number) { choice { Badge(i), as Some { at(i) }, card: as Some { at(i), size } } }`) \
             iso(`loadable(i: Number) Page(i)`)",
        );
        let page = plan_of(db.reference(), "loadable(i: Number) Page(i)")
            .expect("the fixture's plan derives");
        let option = nested_under(
            db.reference(),
            step(page.reference(), key("Root", "choice")),
        );
        let [PlanStep::Variant(some), PlanStep::Field(badge)] = option.steps.0.as_slice() else {
            panic!("the shared variant precedes Badge");
        };
        assert_eq!(badge.data, selections(vec![select("Some", 0)]).wrap_some());
        assert_eq!(
            some.nested.entity,
            "String".intern().to::<EntityName>().wrap_some()
        );
        let payload = nested_record_plan(db.reference(), CLIENT, some.nested.clone())
            .clone_err()
            .expect("both fields are declared on String");
        assert_eq!(
            fields(payload.steps.reference()).collect::<Vec<_>>(),
            [key("String", "at"), key("String", "size")]
        );
        assert_eq!(
            step(payload.steps.reference(), key("String", "at")).arguments,
            [ArgumentValue::Variable(PlanVariable(0))]
        );
        assert_eq!(
            payload.selection_sets,
            [
                field_reader(vec![select("at", 0)]),
                field_reader(vec![select("at", 0), select("size", 1)])
            ]
        );
        assert_eq!(
            option.selection_sets,
            [field_reader(vec![
                select("Some", 0),
                select("card", 1),
                select("Badge", 2)
            ])]
        );
    }

    #[test]
    fn matches_with_different_aliases_share_one_payload_call() {
        let db = page_db(
            "iso(`field Root.choice to Option<String>`) \
             iso(`field String.at(i: Number)`) \
             iso(`field Root.Page(i: Number) { \
                a: match choice { None => {}, Some => { x: at(i) } }, \
                b: match choice { Some => { y: at(i) }, None => {} } \
             }`) \
             iso(`loadable(i: Number) Page(i)`)",
        );
        let page = plan_of(db.reference(), "loadable(i: Number) Page(i)")
            .expect("the fixture's plan derives");
        let option = nested_under(
            db.reference(),
            step(page.reference(), key("Root", "choice")),
        );
        let [PlanStep::Variant(_), PlanStep::Variant(some)] = option.steps.0.as_slice() else {
            panic!("the option has two variants");
        };
        let payload = nested_record_plan(db.reference(), CLIENT, some.nested.clone())
            .clone_err()
            .expect("String.at is declared");
        assert_eq!(payload.steps.0.len(), 1);
        assert_eq!(
            step(payload.steps.reference(), key("String", "at")).arguments,
            [ArgumentValue::Variable(PlanVariable(0))]
        );
        assert_eq!(
            payload.selection_sets,
            [
                field_reader(vec![select("x", 0)]),
                field_reader(vec![select("y", 0)]),
            ]
        );
        let indices = option
            .selection_sets
            .iter()
            .map(|reader| {
                let PlanReader::Match(projection) = reader else {
                    panic!("both readers match the option");
                };
                projection.arms[some.variant.reference()]
            })
            .collect::<Vec<_>>();
        assert_eq!(
            indices,
            [
                super::ArmProjection::Selected(ValueIndex(1)),
                super::ArmProjection::Selected(ValueIndex(2))
            ]
        );
    }

    #[test]
    fn a_generic_payload_and_a_concrete_payload_share_one_parent_reader() {
        let db = page_db(
            "iso(`field Root.choice<T> to Option<T>`) \
             iso(`field Root.Page<U>(x: U) { a: choice<U> { as Some {} }, b: choice<Number> { as Some {} } }`) \
             iso(`loadable Page<String>(\"x\")`)",
        );
        let page = plan_of(db.reference(), r#"loadable Page<String>("x")"#)
            .expect("the fixture's plan derives");
        let option = nested_under(
            db.reference(),
            step(page.reference(), key("Root", "choice")),
        );
        assert_eq!(option.selection_sets.len(), 1);
        let [PlanStep::Variant(some)] = option.steps.0.as_slice() else {
            panic!("the shared option must dispatch once");
        };
        assert_eq!(
            some.nested.entity,
            "Number".intern().to::<EntityName>().wrap_some()
        );
    }

    #[test]
    fn a_box_value_uses_its_resolved_type_even_with_only_a_universal_child() {
        let db = page_db(
            "iso(`struct Box<T>(T)`) iso(`field<T> Box<T>.value to T`) \
             iso(`field<T> T.label`) iso(`field Root.box to Box<String>`) \
             iso(`field Root.Page { box { value { label } } }`) iso(`loadable Page`)",
        );
        let keys = keys_of(db.reference()).expect("the box has a value");
        assert!(
            keys.iter()
                .map(|key| key.entity)
                .eq(["Box", "String"].map(|name| name.intern().to::<EntityName>().wrap_some()))
        );
    }

    #[test]
    fn recursive_type_arguments_do_not_grow_the_plan() {
        let db = page_db(
            "iso(`struct Box<T>(T)`) iso(`field<T> Box<T>.next to Box<Option<T>>`) \
             iso(`field<T> Box<T>.List { next { List } }`) iso(`field Root.box to Box<String>`) \
             iso(`field Root.Page { box { List } }`) iso(`loadable Page`)",
        );
        let keys = keys_of(db.reference()).expect("the list recurses on a new box");
        assert_eq!(keys.len(), 1);
        assert_eq!(
            keys[0].entity,
            "Box".intern().to::<EntityName>().wrap_some()
        );
    }

    #[test]
    fn an_empty_reader_keeps_the_outer_entity_and_erases_its_arguments() {
        let plan = page_plan(
            "iso(`field Root.source<T> to T`) \
             iso(`field Root.Page { a: source<Option<String>> {}, b: source<Option<Number>> {} }`)",
        )
        .expect("the page selects two instantiations of source");
        let nested = nested_key(step(plan.reference(), key("Root", "source")));
        assert_eq!(
            nested.entity,
            "Option".intern().to::<EntityName>().wrap_some()
        );
        assert_eq!(nested.nested_selection_sets.len(), 1);
    }

    #[test]
    fn a_parameter_does_not_hide_the_concrete_target_of_a_shared_step() {
        let db = page_db(
            "iso(`field Root.source<T> to T`) \
             iso(`field Root.Page<U>(x: U) { a: source<U> {}, b: source<Number> {} }`) \
             iso(`loadable Page<String>(\"x\")`)",
        );
        let plan = plan_of(db.reference(), r#"loadable Page<String>("x")"#)
            .expect("the generic page selects an unresolved and a concrete target");
        let nested = nested_key(step(plan.reference(), key("Root", "source")));
        assert_eq!(
            nested.entity,
            "Number".intern().to::<EntityName>().wrap_some()
        );
        assert_eq!(nested.nested_selection_sets.len(), 1);
    }

    #[test]
    fn conflicting_targets_share_one_step_and_one_reader_at_each_depth() {
        let db = page_db(
            "iso(`field Root.parent to String`) \
             iso(`field String.source<T> to T`) \
             iso(`field Root.Page { a: parent { source<Number> {} }, b: parent { source<String> {} } }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("a", 0), select("b", 0)]).wrap_some()
        );
        let parent = nested_under(
            db.reference(),
            step(plan.reference(), key("Root", "parent")),
        );
        assert_eq!(parent.selection_sets.len(), 1);
        assert_eq!(parent.steps.0.len(), 1);
        let nested = nested_key(step(parent.steps.reference(), key("String", "source")));
        assert_eq!(nested.entity, None);
        assert_eq!(nested.nested_selection_sets.len(), 1);
    }

    #[test]
    fn resolved_targets_do_not_reorder_readers_or_steps() {
        let db = page_db(
            "iso(`field Root.parent to String`) \
             iso(`field String.source<T> to T`) iso(`field String.title`) iso(`field String.year`) \
             iso(`field Root.Page { a: parent { source<Number> {}, year }, b: parent { source<String> {}, title } }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("a", 1), select("b", 0)]).wrap_some()
        );
        let parent = nested_under(
            db.reference(),
            step(plan.reference(), key("Root", "parent")),
        );
        assert_eq!(
            fields(parent.steps.reference()).collect::<Vec<_>>(),
            [
                key("String", "source"),
                key("String", "title"),
                key("String", "year"),
            ]
        );
    }

    #[test]
    fn a_field_with_an_empty_declaration_selection_set_has_an_empty_plan_selection_set() {
        let plan = page_plan("iso(`field Root.Page {}`)").expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![]).wrap_some()
        );
    }

    #[test]
    fn a_field_whose_declaration_selection_set_selects_a_field_that_is_not_defined_is_declared() {
        let db = db_with(&[("src/a.ts", "iso(`field Root.Page @disposable { nope }`)")]);
        let page = key("Root", "Page");
        assert_eq!(
            declared_field(db.reference(), CLIENT, page)
                .clone_err()
                .copied(),
            DeclaredField {
                target: DeclaredFieldTarget::Opaque,
                directive_set: DISPOSABLE,
            }
            .wrap_ok()
        );
    }

    #[test]
    fn a_field_with_to_selected_only_without_a_selection_set_fills_one_position() {
        let plan = page_plan(
            "iso(`entity User`) iso(`field Root.user to User`) iso(`field Root.other`) iso(`field Root.Page { user, other }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), key("Root", "user")).target,
            ExecutionPlanStepTarget::To(without_selection_set())
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("other", 0), select("user", 1)]).wrap_some()
        );
    }

    fn db_with_user(page: &str) -> IsographDb<TestProfile> {
        page_db(
            [
                "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name`)",
                page,
            ]
            .join(" ")
            .as_str(),
        )
    }

    fn opaque_user_name() -> NestedPlan {
        nested(
            vec![opaque(key("User", "name"), NO_DIRECTIVE, None)],
            field_reader(vec![select("name", 0)]).wrap_vec(),
        )
    }

    #[test]
    fn a_field_with_to_selected_only_with_selection_sets_fills_one_position_per_selection_set() {
        let db = db_with_user("iso(`field Root.Page { user { name } }`)");
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Root", "user"));
        assert!(!to_target(user).selected_without_selection_set);
        assert_eq!(
            nested_under(db.reference(), user),
            opaque_user_name().reference()
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("user", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_field_selected_with_and_without_a_selection_set_fills_the_position_without_one_first() {
        let db = db_with_user("iso(`field Root.Page { me: user { name }, user }`)");
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Root", "user"));
        assert!(to_target(user).selected_without_selection_set);
        assert_eq!(
            nested_under(db.reference(), user),
            opaque_user_name().reference()
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("me", 1), select("user", 0)]).wrap_some()
        );
    }

    const USER_WITH_CARD_AND_BEST_FRIEND: &str = "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name`) iso(`field User.email`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { email } }`)";

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> &ReaderSelectionSet<PlanVariable, ()> {
        composed_selection_set(db, CLIENT, field, Vec::new())
            .clone_err()
            .expect("the fixture defines the field once")
            .as_ref()
            .expect("the fixture's field has a selection set")
    }

    fn selection_sets_under_best_friend(reader: &str) -> Vec<PlanReader> {
        let db = db_with(&[(
            "src/a.ts",
            [USER_WITH_CARD_AND_BEST_FRIEND, reader].join(" ").as_str(),
        )]);
        let record = nested_record_plan(
            db.reference(),
            CLIENT,
            record_plan_key(
                db.reference(),
                "User",
                &[declaration_selection_set_of(
                    db.reference(),
                    key("User", "Reader"),
                )],
            ),
        )
        .clone_err()
        .expect("the fixture's plan derives");
        nested_under(
            db.reference(),
            step(record.steps.reference(), key("User", "bestFriend")),
        )
        .selection_sets
        .clone()
    }

    #[test]
    fn the_selection_sets_under_one_field_are_sorted_when_the_walk_meets_them_in_another_order() {
        assert_eq!(
            selection_sets_under_best_friend(
                "iso(`field User.Reader { A: bestFriend { name }, Card }`)"
            ),
            vec![
                field_reader(vec![select("email", 0)]),
                field_reader(vec![select("name", 1)]),
            ]
        );
    }

    #[test]
    fn a_record_plan_has_one_selection_set_for_each_reader() {
        let db = db_with(&[(
            "src/a.ts",
            [
                USER_WITH_CARD_AND_BEST_FRIEND,
                "iso(`field User.First { name, email }`) iso(`field User.Second { email }`)",
            ]
            .join(" ")
            .as_str(),
        )]);
        let record = nested_record_plan(
            db.reference(),
            CLIENT,
            record_plan_key(
                db.reference(),
                "User",
                &[
                    declaration_selection_set_of(db.reference(), key("User", "Second")),
                    declaration_selection_set_of(db.reference(), key("User", "First")),
                ],
            ),
        )
        .clone_err()
        .expect("the fixture's plan derives");
        assert_eq!(
            record.selection_sets,
            vec![
                field_reader(vec![select("email", 0)]),
                field_reader(vec![select("email", 0), select("name", 1)]),
            ]
        );
    }

    const USER_WITH_NAME_AND_EMAIL: &str = "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name`) iso(`field User.email`)";

    fn db_with_readers(readers: &str) -> IsographDb<TestProfile> {
        page_db([USER_WITH_NAME_AND_EMAIL, readers].join(" ").as_str())
    }

    fn selection_sets_under_user<'db>(
        db: &'db IsographDb<TestProfile>,
        plan: &ExecutionPlan,
    ) -> &'db Vec<PlanReader> {
        nested_under(db, step(plan, key("Root", "user")))
            .selection_sets
            .reference()
    }

    #[test]
    fn two_readers_with_equal_nested_selection_sets_share_one_selection_set() {
        let db = db_with_readers(
            "iso(`field Root.A { user { name } }`) iso(`field Root.B { user { name } }`) iso(`field Root.Page { A, B }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            selection_sets_under_user(db.reference(), plan.reference()),
            field_reader(vec![select("name", 0)]).wrap_vec().reference()
        );
        for reader in ["A", "B"] {
            assert_eq!(
                step(plan.reference(), key("Root", reader)).data,
                selections(vec![select("user", 0)]).wrap_some(),
                "{reader}"
            );
        }
    }

    #[test]
    fn two_readers_with_the_same_selections_in_another_order_share_one_selection_set() {
        let db = db_with_readers(
            "iso(`field Root.A { user { name, email } }`) iso(`field Root.B { user { email, name } }`) iso(`field Root.Page { A, B }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            selection_sets_under_user(db.reference(), plan.reference()),
            field_reader(vec![select("email", 0), select("name", 1)])
                .wrap_vec()
                .reference()
        );
        for reader in ["A", "B"] {
            assert_eq!(
                step(plan.reference(), key("Root", reader)).data,
                selections(vec![select("user", 0)]).wrap_some(),
                "{reader}"
            );
        }
    }

    #[test]
    fn a_selection_with_an_alias_reads_under_the_alias() {
        let db = db_with_readers("iso(`field Root.Page { me: user { fullName: name } }`)");
        let plan = page_plan_in(db.reference());
        assert_eq!(
            selection_sets_under_user(db.reference(), plan.reference()),
            field_reader(vec![select("fullName", 0)])
                .wrap_vec()
                .reference()
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("me", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_selection_set_on_the_same_record_adds_one_step_after_the_fields_it_reads() {
        let plan = page_plan(
            "iso(`field Root.user`) iso(`field Root.Page { user, a: { user }, b: { me: user, inner: { user } }, c: { user }, empty: {} }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            plan.0,
            vec![
                PlanStep::Field(opaque(key("Root", "user"), NO_DIRECTIVE, None)),
                PlanStep::SelectionSet(selections(vec![select("user", 0)])),
                PlanStep::SelectionSet(selections(vec![select("inner", 1), select("me", 0)])),
                PlanStep::SelectionSet(selections(vec![])),
                PlanStep::Field(opaque(
                    key("Root", "Page"),
                    NO_DIRECTIVE,
                    selections(vec![
                        select("a", 1),
                        select("b", 2),
                        select("c", 1),
                        select("empty", 3),
                        select("user", 0),
                    ])
                    .wrap_some()
                )),
            ]
        );
    }

    fn loadable_step(plan: &ExecutionPlan) -> &LoadableStep {
        plan.0
            .iter()
            .find_map(|step| match step {
                PlanStep::Loadable(loadable) => loadable.wrap_some(),
                PlanStep::Field(_) | PlanStep::Variant(_) | PlanStep::SelectionSet(_) => None,
            })
            .expect("the fixture's plan has a loadable")
    }

    #[test]
    fn two_loadables_that_differ_in_the_names_of_their_parameters_share_a_step() {
        let plan = page_plan(
            "iso(`field Root.user(id: Number)`) iso(`field Root.Page { a: loadable(x: Number) user(x), b: loadable(y: Number) user(y) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(plan.0.len(), 2);
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("a", 0), select("b", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_field_and_a_loadable_of_the_field_have_a_step_each() {
        let plan = page_plan(
            "iso(`field Root.user`) iso(`field Root.Page { user, later: loadable user }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields(plan.reference()).collect::<Vec<_>>(),
            [key("Root", "user"), key("Root", "Page")]
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("later", 0), select("user", 1)]).wrap_some()
        );
    }

    #[test]
    fn the_plan_of_a_loadable_numbers_what_it_captures_and_then_its_parameters() {
        let page = "loadable(other: Number, size: Number) Page(other, size)";
        let number = |text: &str| ArgumentValue::Number(text.intern().to());
        for (literal, captured, after, page_size) in [
            (
                page,
                PlanVariable(1).wrap_vec(),
                PlanVariable(1),
                ArgumentValue::Variable(PlanVariable(0)),
            ),
            (
                "loadable Constant",
                Vec::new(),
                PlanVariable(0),
                number("20"),
            ),
        ] {
            let db = page_db(
                format!(
                    "iso(`field Root.termsAfter(after: Number, count: Number)`) \
                     iso(`field Root.Page(other: Number, pageSize: Number) {{ firstPage: loadable(after: Number) termsAfter(after, pageSize) }}`) \
                     iso(`field Root.Constant {{ Page(1, 20) }}`) iso(`{page}`)"
                )
                .as_str(),
            );
            let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
            let loadable = loadable_step(plan.reference());
            assert_eq!(loadable.captured, captured);
            assert_eq!(
                loadable.plan.entity,
                "Root".intern().to::<EntityName>().wrap_some()
            );
            let record_plan = nested_record_plan(db.reference(), CLIENT, loadable.plan.clone())
                .clone_err()
                .expect("the fixture's record plan derives");
            assert_eq!(
                fields_and_arguments(record_plan.steps.reference()),
                (
                    key("Root", "termsAfter"),
                    vec![ArgumentValue::Variable(after), page_size]
                )
                    .wrap_vec()
            );
        }
    }

    #[test]
    fn a_loadable_captures_the_variables_in_its_braces() {
        let literal = "loadable(size: Number) Page(size)";
        let db = page_db(
            format!(
                "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.posts(after: Number, size: Number)`) \
                 iso(`field Root.Page(size: Number) {{ later: loadable(after: Number) user {{ posts(after, size), more: loadable(next: Number) posts(next, size) }} }}`) \
                 iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        let later = loadable_step(plan.reference());
        assert_eq!(later.captured, PlanVariable(0).wrap_vec());
        let user = nested_record_plan(db.reference(), CLIENT, later.plan.clone())
            .clone_err()
            .expect("the fixture's record plan derives");
        let set = nested_under(
            db.reference(),
            step(user.steps.reference(), key("Root", "user")),
        );
        assert_eq!(
            fields_and_arguments(set.steps.reference()),
            (
                key("User", "posts"),
                [1, 0]
                    .map(|index| ArgumentValue::Variable(PlanVariable(index)))
                    .to_vec()
            )
                .wrap_vec()
        );
        assert_eq!(
            loadable_step(set.steps.reference()).captured,
            PlanVariable(0).wrap_vec()
        );
    }

    #[test]
    fn a_loadable_captures_the_variables_in_the_arms_of_its_match() {
        let literal = "loadable(size: Number) Page(size)";
        let db = page_db(
            format!(
                "iso(`entity User`) iso(`field Root.user to Option<User>`) iso(`field User.posts(size: Number)`) \
                 iso(`field Root.Page(size: Number) {{ loadable match user {{ Some => {{ posts(size) }}, None => {{}} }} }}`) \
                 iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        assert_eq!(
            loadable_step(plan.reference()).captured,
            PlanVariable(0).wrap_vec()
        );
    }

    #[test]
    fn a_loaded_set_captures_the_variables_in_it() {
        let literal = "loadable(size: Number) Page(size)";
        let db = page_db(
            format!(
                "iso(`field Root.terms(after: Number, size: Number)`) \
                 iso(`field Root.Page(size: Number) {{ later: loadable(after: Number) {{ terms(after, size) }} }}`) \
                 iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        assert_eq!(
            loadable_step(plan.reference()).captured,
            PlanVariable(0).wrap_vec()
        );
    }

    #[test]
    fn a_field_that_loads_itself_has_one_record_plan_key() {
        for source in [
            "iso(`field Root.Results(after: Number) { nextPage: loadable(next: Number) Results(next) }`) iso(`loadable(after: Number) Results(after)`)",
            "iso(`field Root.Results(all: Array<Number>, after: Number) { nextPage: loadable(next: Number) Results([next], after) }`) iso(`loadable(after: Number) Results([], after)`)",
        ] {
            assert_eq!(
                keys_of(page_db(source).reference()).map(|keys| keys.len()),
                Ok(1),
                "{source}"
            );
        }
    }

    #[test]
    fn a_selection_set_compares_the_arguments_that_the_enclosing_field_received() {
        let plan = page_plan(
            "iso(`field Root.user(id: Number)`) iso(`field Root.Card(id: Number) { a: { user(id) }, b: { user(1) } }`) iso(`field Root.Page { one: Card(1), two: Card(2) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            plan.0
                .iter()
                .filter(|step| matches!(step, PlanStep::SelectionSet(_)))
                .count(),
            2
        );
    }

    #[test]
    fn two_readers_of_a_record_share_the_step_of_an_equal_selection_set() {
        let db = page_db(
            "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name`) iso(`field Root.Page { x: user { a: { name } }, y: user { b: { name } } }`)",
        );
        let plan = page_plan_in(db.reference());
        let record_plan = nested_under(db.reference(), step(plan.reference(), key("Root", "user")));
        assert_eq!(
            record_plan.steps.0,
            vec![
                PlanStep::Field(opaque(key("User", "name"), NO_DIRECTIVE, None)),
                PlanStep::SelectionSet(selections(vec![select("name", 0)])),
            ]
        );
        assert_eq!(
            record_plan.selection_sets,
            vec![
                field_reader(vec![select("a", 1)]),
                field_reader(vec![select("b", 1)]),
            ]
        );
    }

    #[test]
    fn the_record_plan_of_a_field_that_selects_itself_through_a_field_with_to_holds_its_own_key() {
        let db = page_db(
            "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { Card } }`) iso(`field Root.Page { user { Card } }`)",
        );
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Root", "user"));
        let best_friend = step(
            nested_under(db.reference(), user).steps.reference(),
            key("User", "bestFriend"),
        );
        assert_eq!(nested_key(best_friend), nested_key(user));
    }

    #[test]
    fn a_cycle_on_one_record_names_the_field_that_the_walk_reaches_again() {
        assert_eq!(
            page_plan(
                "iso(`field Root.Page { First }`) iso(`field Root.First { Second }`) iso(`field Root.Second { Second }`)",
            ),
            message(
                "`Root.Second` selects itself on the same record: `Root.Second` selects `Root.Second`."
            )
            .wrap_err()
        );
        assert_eq!(
            page_plan(
                "iso(`field Root.Page { A }`) iso(`field Root.A { B, C }`) iso(`field Root.B { D }`) iso(`field Root.D { E }`) iso(`field Root.E { B }`) iso(`field Root.C { A }`)",
            ),
            message(
                "`Root.B` selects itself on the same record: `Root.B` selects `Root.D`, which selects `Root.E`, which selects `Root.B`."
            )
            .wrap_err()
        );
    }

    fn fields_and_arguments(
        plan: &ExecutionPlan,
    ) -> Vec<(SelectableKey, Vec<ArgumentValue<PlanVariable>>)> {
        plan.0
            .iter()
            .filter_map(field_step)
            .map(|step| (step.field, step.arguments.clone()))
            .collect::<Vec<_>>()
    }

    #[test]
    fn selections_of_one_field_are_one_step_for_each_distinct_list_of_arguments() {
        let plan = page_plan(
            "iso(`entity User`) iso(`field Root.user(id: Number) to User`) iso(`field Root.Page { a: user(1), b: user(1), c: user(2) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            vec![
                (
                    key("Root", "user"),
                    ArgumentValue::Number("1".intern().to()).wrap_vec()
                ),
                (
                    key("Root", "user"),
                    ArgumentValue::Number("2".intern().to()).wrap_vec()
                ),
                (key("Root", "Page"), vec![]),
            ]
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("a", 0), select("b", 0), select("c", 1)]).wrap_some()
        );
    }

    #[test]
    fn an_argument_that_is_a_variable_is_the_value_that_the_enclosing_field_received() {
        let plan = page_plan(
            "iso(`field Root.leaf(c: Number)`) iso(`field Root.Inner(b: Number) { leaf(b) }`) iso(`field Root.Outer(a: Number) { Inner(a) }`) iso(`field Root.Page { Outer(7) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            vec![
                (
                    key("Root", "leaf"),
                    ArgumentValue::Number("7".intern().to()).wrap_vec()
                ),
                (
                    key("Root", "Inner"),
                    ArgumentValue::Number("7".intern().to()).wrap_vec()
                ),
                (
                    key("Root", "Outer"),
                    ArgumentValue::Number("7".intern().to()).wrap_vec()
                ),
                (key("Root", "Page"), vec![]),
            ]
        );
    }

    #[test]
    fn the_field_of_a_loadable_receives_the_arguments_that_the_literal_writes() {
        let literal = "loadable(x: Number, y: Number) Page(y, x, x, 7)";
        let field = "iso(`field Root.Page(a: Number, b: Number, c: Number, d: Number)`)";
        let db = page_db(format!("{field} iso(`{literal}`)").as_str());
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            (
                key("Root", "Page"),
                vec![
                    ArgumentValue::Variable(PlanVariable(1)),
                    ArgumentValue::Variable(PlanVariable(0)),
                    ArgumentValue::Variable(PlanVariable(0)),
                    ArgumentValue::Number("7".intern().to()),
                ]
            )
                .wrap_vec()
        );
    }

    #[test]
    fn the_last_step_of_a_loaded_set_is_the_object_of_the_set() {
        let literal = "loadable { b, a, details: { a } }";
        let db =
            page_db(format!("iso(`field Root.a`) iso(`field Root.b`) iso(`{literal}`)").as_str());
        assert_eq!(
            plan_of(db.reference(), literal),
            ExecutionPlan(vec![
                PlanStep::Field(opaque(key("Root", "a"), NO_DIRECTIVE, None)),
                PlanStep::Field(opaque(key("Root", "b"), NO_DIRECTIVE, None)),
                PlanStep::SelectionSet(selections(vec![select("a", 0)])),
                PlanStep::SelectionSet(selections(vec![
                    select("a", 0),
                    select("b", 1),
                    select("details", 2),
                ])),
            ])
            .wrap_ok()
        );
    }

    #[test]
    fn the_plan_of_an_empty_loaded_set_is_one_empty_object() {
        let literal = "loadable {}";
        let db = page_db(format!("iso(`{literal}`)").as_str());
        assert_eq!(
            plan_of(db.reference(), literal),
            ExecutionPlan(PlanStep::SelectionSet(selections(vec![])).wrap_vec()).wrap_ok()
        );
    }

    #[test]
    fn a_selection_in_the_braces_of_a_loadable_receives_its_parameters() {
        let literal = "loadable(n: Number) user { friend(n) }";
        let db = page_db(
            format!(
                "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.friend(n: Number)`) iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        let [user] = plan.nested_keys().collect::<Vec<_>>()[..] else {
            panic!("the fixture selects one field with a selection set");
        };
        let nested = nested_record_plan(db.reference(), CLIENT, user.clone())
            .as_ref()
            .expect("the fixture's record plan derives");
        assert_eq!(
            fields_and_arguments(nested.steps.reference()),
            (
                key("User", "friend"),
                ArgumentValue::Variable(PlanVariable(0)).wrap_vec()
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_variable_that_the_field_does_not_declare_is_an_error() {
        assert_eq!(
            page_plan(
                "iso(`entity User`) iso(`field Root.user(id: Number) to User`) iso(`field Root.Page { user(missing) }`)",
            ),
            message(
                "A selection in the declaration of `Root.Page` passes arguments that have an error."
            )
            .wrap_err()
        );
    }

    #[test]
    fn an_argument_definition_that_did_not_parse_is_an_error_of_a_selection_of_the_field() {
        assert_eq!(
            page_plan(
                "iso(`entity User`) iso(`field Root.user(42: Number) to User`) iso(`field Root.Page { user(1) }`)",
            ),
            message("The header of field `Root.user` has an error.").wrap_err()
        );
        assert!(matches!(
            page_plan_error(
                "iso(`entity User`) iso(`field Root.user(42: Number) to User`) iso(`field Root.Page { user(1) }`)",
            ),
            PlanError::InvalidDeclaration(InvalidDeclarationError::Lookup(_))
        ));
    }

    const TREE: &str = "iso(`entity Node`) iso(`field Root.root to Node`) iso(`field Node.children to Node`) iso(`field Root.Page { root { Tree([], 1) } }`) iso(`loadable Page`)";

    fn tree_keys(fields: &str) -> Result<usize, String> {
        keys_of(page_db([TREE, fields].join(" ").as_str()).reference()).map(|keys| keys.len())
    }

    #[test]
    fn a_field_that_selects_itself_with_its_own_argument_has_one_record_plan_key() {
        assert_eq!(
            tree_keys(
                "iso(`field Node.Tree(paths: Array<Number>, path: Number) { children { Tree(paths, path) } }`)"
            ),
            Ok(1)
        );
    }

    #[test]
    fn an_argument_does_not_grow_when_the_variable_inside_it_is_another_parameter() {
        assert_eq!(
            tree_keys(
                "iso(`field Node.Tree(paths: Array<Number>, path: Number) { children { Tree([path], path) } }`)"
            ),
            Ok(2)
        );
    }

    #[test]
    fn a_field_that_selects_itself_with_its_argument_inside_a_list_is_an_error() {
        assert_eq!(
            keys_of(
                page_db(
                    "iso(`field Root.root to Root`) iso(`field Root.Tree<T>(value: T) { root { Tree<Array<T>>([value]) } }`) iso(`field Root.Page { root { Tree<Number>(1) } }`) iso(`loadable Page`)"
                )
                .reference()
            ),
            message(
                "`Root.Tree` reaches itself with a larger argument: `Root.Tree` selects `Root.Tree` with `value` inside a list, a record or a payload."
            )
            .wrap_err()
        );
    }

    #[test]
    fn a_broken_field_the_loadable_does_not_reach_does_not_fail_the_plan() {
        let unreached = [
            "iso(`field Root.Other @updatable`)",
            "iso(`field Root.Other { nope }`)",
        ];
        for other in unreached {
            assert_eq!(
                page_plan(["iso(`field Root.Page`)", other].join(" ").as_str(),)
                    .map(|plan| fields(plan.reference()).collect::<Vec<_>>()),
                key("Root", "Page").wrap_vec().wrap_ok(),
                "{other}"
            );
        }
    }

    #[test]
    fn a_later_reader_can_shift_the_positions_of_earlier_selections() {
        let db = db_with_readers(
            "iso(`field Root.other`) \
             iso(`field Root.Page { a: user { name }, b: other, c: user { email } }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("a", 1), select("b", 2), select("c", 0)]).wrap_some()
        );
    }

    #[test]
    fn an_existing_record_plan_key_still_reads_a_field_after_it_loses_its_target() {
        let mut db = db_with(&[
            ("src/user.ts", "iso(`field User.name to String`)"),
            (
                "src/page.ts",
                "iso(`entity User`) \
                iso(`field Root.user to User`) iso(`field Root.Page { user { name {} } }`)",
            ),
        ]);
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Root", "user"));
        db.insert_disk_file(
            "src/user.ts".intern().to(),
            "iso(`field User.name`)".to_owned(),
        );
        assert_eq!(
            nested_under(db.reference(), user),
            opaque_user_name().reference()
        );
    }

    #[test]
    fn a_selection_set_under_a_field_without_to_does_not_change_the_plan() {
        assert_eq!(
            page_plan("iso(`field Root.name`) iso(`field Root.Page { name { length } }`)",),
            page_plan("iso(`field Root.name`) iso(`field Root.Page { name }`)")
        );
    }

    #[test]
    fn a_loadable_on_a_field_declared_with_to_selects_it_without_a_selection_set() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity User`) iso(`field Root.user to User`) iso(`loadable user`)",
        )]);
        let user = key("Root", "user");
        let plan = plan_of(db.reference(), "loadable user").expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), user).target,
            ExecutionPlanStepTarget::To(without_selection_set())
        );
    }

    #[test]
    fn a_loadable_on_a_field_declared_without_to_has_an_opaque_last_step() {
        let plan = page_plan("iso(`field Root.Page`)").expect("the fixture's plan derives");
        assert_eq!(
            plan.0
                .last()
                .and_then(field_step)
                .map(|step| (step.field, step.target.clone())),
            (key("Root", "Page"), ExecutionPlanStepTarget::Opaque).wrap_some()
        );
    }

    #[test]
    fn a_loadable_on_a_field_that_is_not_defined_is_a_lookup_error() {
        assert_eq!(
            page_plan(""),
            message("Field `Root.Page` is not defined.").wrap_err()
        );
        assert!(matches!(
            page_plan_error(""),
            PlanError::InvalidDeclaration(InvalidDeclarationError::Lookup(_))
        ));
    }

    fn keys_of(db: &IsographDb<TestProfile>) -> Result<Vec<RecordPlanKey>, String> {
        record_plan_keys(db, CLIENT)
            .clone()
            .map_err(|error| error.to_string())
    }

    #[test]
    fn a_key_that_two_loadables_reach_is_listed_once() {
        let db = db_with_readers(
            "iso(`field Root.A { user { name } }`) iso(`field Root.B { user { name } }`) iso(`loadable A`) iso(`loadable B`)",
        );
        let plan = plan_of(db.reference(), "loadable A").expect("the fixture's plan derives");
        assert_eq!(
            keys_of(db.reference()),
            nested_key(step(plan.reference(), key("Root", "user")))
                .clone()
                .wrap_vec()
                .wrap_ok()
        );
    }

    #[test]
    fn no_key_is_listed_when_no_selection_has_a_nested_selection_set() {
        let db = page_db("iso(`field Root.Page`) iso(`loadable Page`)");
        assert_eq!(keys_of(db.reference()), vec![].wrap_ok());
    }

    #[test]
    fn the_error_of_a_record_plan_two_levels_below_a_loadable_is_the_error_of_the_keys() {
        let db = page_db(
            "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.bestFriend to User`) iso(`field User.name`) iso(`field Root.Page { user { bestFriend { name(1) } } }`) iso(`loadable Page`)",
        );
        assert_eq!(
            keys_of(db.reference()),
            message(
                "A selection in the declaration of `Root.Page` passes arguments that have an error."
            )
            .wrap_err()
        );
        assert!(matches!(
            record_plan_keys(db.reference(), CLIENT),
            Err(PlanError::InvalidDeclaration(
                InvalidDeclarationError::Lookup(_)
            ))
        ));
    }

    #[test]
    fn a_self_selection_is_placed_on_the_selection_in_the_field_that_the_walk_was_in() {
        assert_eq!(
            address(page_plan_error(
                "iso(`field Root.Page { First }`) iso(`field Root.First { Second }`) iso(`field Root.Second { Second }`)",
            )),
            PlanErrorAddress::Selection(SelectionAddress {
                field: key("Root", "Second"),
                parents: Vec::new(),
                alias: selection_name("Second"),
            })
        );
    }

    #[test]
    fn a_recursive_argument_under_a_variant_keeps_the_alias_in_its_address() {
        let db = page_db(
            "iso(`field String.next to Option<String>`) \
             iso(`field String.walk<T>(value: T) { next { child: as Some { walk<Array<T>>([value]) } } }`)",
        );
        let error = growing_argument_check(db.reference(), CLIENT)
            .as_ref()
            .expect_err("walk passes value back in a list");
        let PlanErrorAddress::Argument(argument) = error.location.reference() else {
            panic!("the wrapped variable occurs in an argument");
        };
        assert_eq!(
            argument.selection.parents,
            [selection_name("next"), selection_name("child")].map(SelectionStep::Alias)
        );
    }

    #[test]
    fn a_growing_argument_inside_a_selection_set_keeps_the_aliases_in_its_address() {
        let db = page_db(
            "iso(`field String.next to String`) \
             iso(`field String.walk<T>(value: T) { x: { next { y: { walk<Array<T>>([value]) } } } }`)",
        );
        let error = growing_argument_check(db.reference(), CLIENT)
            .as_ref()
            .expect_err("walk passes value back in a list");
        let PlanErrorAddress::Argument(argument) = error.location.reference() else {
            panic!("the wrapped variable occurs in an argument");
        };
        assert_eq!(
            argument.selection.parents,
            [
                selection_name("x"),
                selection_name("next"),
                selection_name("y")
            ]
            .map(SelectionStep::Alias)
        );
    }

    #[test]
    fn a_growing_argument_is_placed_at_the_variable_inside_the_list() {
        let db = page_db(
            "iso(`field Root.root to Root`) iso(`field Root.Tree<T>(value: T) { root { Tree<Array<T>>([value]) } }`)",
        );
        assert_eq!(
            growing_argument_check(db.reference(), CLIENT)
                .clone()
                .expect_err("the fixture's argument grows")
                .location,
            PlanErrorAddress::Argument(ArgumentAddress {
                selection: SelectionAddress {
                    field: key("Root", "Tree"),
                    parents: SelectionStep::Alias(selection_name("root")).wrap_vec(),
                    alias: selection_name("Tree"),
                },
                position: 0,
                steps: ValueStep::Item(0).wrap_vec(),
            })
        );
    }

    #[test]
    fn an_argument_does_not_grow_when_it_contains_a_parameter_of_the_loadable() {
        let db = page_db(
            "iso(`field Root.Results(after: Option<Number>, size: Number) { nextPage: loadable(cursor: Number) NextPage(cursor, size) }`) \
             iso(`field Root.NextPage(cursor: Number, size: Number) { results: Results(Option<Number>.Some(cursor), size) }`) \
             iso(`loadable Results(Option<Number>.None, 10)`)",
        );
        assert_eq!(plan_errors(db.reference(), CLIENT).as_slice(), []);
    }

    #[test]
    fn an_argument_grows_through_two_fields() {
        let db = page_db(
            "iso(`struct Chain { next: Option<Chain> }`) iso(`field Root.root to Root`) \
             iso(`field Root.First(chain: Chain) { root { Second(chain) } }`) \
             iso(`field Root.Second(chain: Chain) { root { First(Chain { next: Option<Chain>.Some(chain) }) } }`)",
        );
        let error = growing_argument_check(db.reference(), CLIENT)
            .as_ref()
            .expect_err("Second wraps the chain that First passes to it");
        assert_eq!(error.item.selected, key("Root", "First"));
        assert_eq!(error.item.route, key("Root", "Second").wrap_vec());
    }

    #[test]
    fn plan_errors_holds_the_error_of_each_failing_loadable() {
        let db = page_db(
            "iso(`entity User`) iso(`field Root.user(id: Number) to User`) iso(`field Root.A { user(x) }`) iso(`field Root.B { user(y) }`) iso(`loadable A`) iso(`loadable B`)",
        );
        assert_eq!(
            plan_errors(db.reference(), CLIENT)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>(),
            vec![
                message(
                    "A selection in the declaration of `Root.A` passes arguments that have an error."
                ),
                message(
                    "A selection in the declaration of `Root.B` passes arguments that have an error."
                ),
            ]
        );
        assert_eq!(
            keys_of(db.reference()),
            message(
                "A selection in the declaration of `Root.A` passes arguments that have an error."
            )
            .wrap_err()
        );
    }
}
