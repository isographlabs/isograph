use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, LoadableText, SelectableName, SelectionName,
    VariableName, VariantName,
};
use indexmap::map::Entry;
use indexmap::{IndexMap, IndexSet};
use intern::Lookup;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::SelectableKey;
use crate::anonymous_field::anonymous_field;
use crate::field_declaration::{
    ArgumentValue, CapturedVariable, FieldSelf, LocalOrGlobal, ObjectArgumentValue, OutsideLayer,
    ParameterSource, PlanVariable, ReaderArm, ReaderBody, ReaderLayer, ReaderLoadable, ReaderMatch,
    ReaderSelection, ReaderSelectionItem, ReaderSelectionSet, ReaderVariant, SelectedTarget,
    VariantArgumentValue, WrapperArgumentValue, field_self, loaded_alias,
    selectable_reader_selection_set,
};
use crate::globals::{declared_globals, field_globals};
use crate::loadable_step::{LoadablePlanKey, LoadableStep};
use crate::plan_layers::PlanLayers;
use crate::record_plan_key::{Reader, RecordPlanKey};
use crate::selectable_definition::{field_argument_names, field_directive_set};
use crate::{
    ClientId, CompilationProfile, IsographDb, NestedSelectionSet, SelectableDeclarationDirectiveSet,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlan(pub Vec<PlanStep>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum PlanStep {
    Field(ExecutionPlanStep),
    Variant(VariantStep),
    Layer(LayerStep),
    /// Its value is the object of the selection set.
    SelectionSet(PlanSelectionSet),
    Loadable(LoadableStep),
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VariantStep {
    pub entity: EntityName,
    pub variant: VariantName,
    pub nested: RecordPlanKey,
}

/// The record of its plan is a cell or a list. `nested` is the plan of each
/// value in it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct LayerStep {
    pub layer: OutsideLayer,
    pub nested: RecordPlanKey,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    /// The key of the record that the function of `field` receives as `self`.
    /// `None` when it receives the record.
    pub self_key: Option<SelectableName>,
    /// One value for each parameter of `field` that is not a global, in order.
    pub arguments: Vec<ArgumentValue<LocalOrGlobal>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanData>,
    pub target: ExecutionPlanStepTarget,
}

/// What the function of a step receives as `data`, or what a reader returns.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlanData {
    pub selection_set: PlanSelectionSet,
    /// Where the unwraps remove layers in the object of `selection_set`.
    pub layers: Option<PlanLayers>,
}

impl PlanStep {
    /// The plan of the records of the step. A `fn` has no such plan.
    pub fn record_plan_key(&self) -> Option<&RecordPlanKey> {
        match self {
            Self::Field(step) => match step.target.reference() {
                ExecutionPlanStepTarget::Opaque => None,
                ExecutionPlanStepTarget::To(key) => key.wrap_some(),
            },
            Self::Variant(step) => step.nested.reference().wrap_some(),
            Self::Layer(step) => step.nested.reference().wrap_some(),
            Self::SelectionSet(_) | Self::Loadable(_) => None,
        }
    }

    /// The number of values that the step appends to the values of its plan.
    pub fn value_count(&self) -> usize {
        self.record_plan_key().map_or(1, |key| key.readers().len())
    }
}

type VariantKey = (EntityName, VariantName);

impl ReaderVariant<LocalOrGlobal, (), ()> {
    fn key(&self) -> VariantKey {
        (self.entity, self.variant)
    }
}

impl ReaderLayer<LocalOrGlobal, (), ()> {
    fn reader(&self) -> Option<Reader<'_>> {
        self.body.as_ref().as_ref().wrap_some()
    }
}

impl ReaderArm<LocalOrGlobal, (), ()> {
    fn reader(&self) -> Option<Reader<'_>> {
        match self {
            Self::WholePayload(()) => None,
            Self::Body(body) => body.as_ref().wrap_some(),
        }
    }
}

/// Variants and layers depend on no other step, so they precede every field
/// that could read them.
#[derive(Default)]
struct StepOrder<'db> {
    /// The values that the plan receives, which no step constructs.
    captured: Vec<FieldValue<'db>>,
    /// `None` is the reader of the whole payload.
    variants: BTreeMap<VariantKey, BTreeSet<Option<Reader<'db>>>>,
    layers: BTreeMap<OutsideLayer, BTreeSet<Option<Reader<'db>>>>,
    /// Each step once, after those that it reads.
    order: Vec<StepId>,
    opaque: IndexMap<FieldKey<'db>, StepField<'db>>,
    to: IndexMap<FieldKey<'db>, StepTo<'db>>,
    loadables: IndexMap<&'db ReaderLoadable<LocalOrGlobal, (), ()>, Captured<'db>>,
}

/// The position of a step in the map of its kind. A `RecordPlanKey` from before
/// an edit of a `to` clause can hold a selection with a target while a
/// declaration selects the same field without one. These are two steps.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum StepId {
    Opaque(usize),
    To(usize),
    Loadable(usize),
}

/// The values that a `fn` captures: each one in the plan of the step, and the
/// selection of the same value in the variables of the `fn`.
type Captured<'db> = BTreeMap<FieldValue<'db>, &'db ReaderSelection<LocalOrGlobal, (), ()>>;

struct StepTo<'db> {
    field: StepField<'db>,
    /// `None` is the reader of the whole record.
    readers: BTreeSet<Option<Reader<'db>>>,
}

pub(crate) type FieldKey<'db> = (SelectableKey, &'db [ArgumentValue<LocalOrGlobal>]);

/// The value that a selection of a field reads.
pub(crate) type FieldValue<'db> = (FieldKey<'db>, ValueTarget<'db>);

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(crate) enum ValueTarget<'db> {
    /// The type of the field is `_`.
    Opaque,
    /// `None` is the reader of the whole record.
    To(Option<Reader<'db>>),
}

impl ReaderSelection<LocalOrGlobal, (), ()> {
    fn value(&self) -> FieldValue<'_> {
        let target = match self.target.reference() {
            SelectedTarget::Opaque => ValueTarget::Opaque,
            SelectedTarget::WholeRecord(()) => ValueTarget::To(None),
            SelectedTarget::Body(body) => ValueTarget::To(body.as_ref().wrap_some()),
        };
        ((self.name, self.arguments.as_slice()), target)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ExecutionPlanStepTarget {
    Opaque,
    To(RecordPlanKey),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanReader>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanReader {
    WholeRecord,
    Fields(PlanData),
    Match(MatchProjection),
    /// It returns the value at this position, which a `LayerStep` appends.
    Layer(ValueIndex),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MatchProjection {
    pub entity: EntityName,
    pub arms: BTreeMap<VariantName, ValueIndex>,
}

/// A map from the alias of each selection to the position of its value.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PlanSelectionSet(pub BTreeMap<SelectionName, ValueIndex>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ValueIndex(pub usize);

/// The key of the plan that a loadable runs on the value of `Root`. The one
/// reader of that plan reads the value of the selection.
#[memo]
pub fn loadable_record_plan_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<LoadablePlanKey> {
    let declared = anonymous_field(db, client, text).clone_err()?;
    let globals = declared_globals(db, client, text.lookup())
        .map(|(name, _)| global_value(name))
        .collect::<BTreeMap<_, _>>();
    let loadable = compose_loadable(globals.reference(), declared)
        .expect("a `fn` outside a field captures only the globals that the literal declares");
    loadable_plan(db, loadable.reference())
        .to::<LoadablePlanKey>()
        .wrap_ok()
}

pub fn global_value(name: VariableName) -> (VariableName, ArgumentValue<LocalOrGlobal>) {
    (name, ArgumentValue::Variable(LocalOrGlobal::Global(name)))
}

/// The selection set with each variable replaced by its received value.
#[memo]
pub fn composed_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    arguments: Vec<ArgumentValue<LocalOrGlobal>>,
) -> DiagnosticResult<Option<ReaderSelectionSet<LocalOrGlobal, (), ()>>> {
    let mut received = received_values(db, client, field, arguments.as_slice())?
        .into_iter()
        .collect::<BTreeMap<_, _>>();
    let globals = field_globals(db, client, field).iter();
    received.extend(globals.map(|(name, _)| global_value(name.dereference())));
    selectable_reader_selection_set(db, client, field)
        .clone_err()?
        .as_ref()
        .map(|selection_set| {
            compose_selection_set(received.reference(), selection_set)
                .expect("check_value accepts only declared variables and each has a received value")
        })
        .wrap_ok()
}

/// The value of each parameter of `field`, in the order of the declaration.
/// `arguments` are those of a selection, which has none for a global.
pub fn received_values<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    arguments: &[ArgumentValue<LocalOrGlobal>],
) -> DiagnosticResult<Vec<(VariableName, ArgumentValue<LocalOrGlobal>)>> {
    let parameters = field_argument_names(db, client, field).clone_err()?;
    let expected = parameters
        .iter()
        .filter(|(_, source)| matches!(source, ParameterSource::Caller))
        .count();
    if expected != arguments.len() {
        return Diagnostic::new(
            format!(
                "Wrong number of arguments for `{}`. Expected {expected}, got {}.",
                crate::written_field_name(db, client, field),
                arguments.len()
            ),
            None,
        )
        .wrap_err();
    }
    let mut arguments = arguments.iter().cloned();
    parameters
        .iter()
        .filter_map(|&(name, source)| match source {
            ParameterSource::Caller => (name, arguments.next()?).wrap_some(),
            ParameterSource::Global => global_value(name).wrap_some(),
        })
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// Replaces each variable by its value in `received`, as each `compose_*`
/// function does. The result is `None` only if a variable has no value there.
fn compose_selection_set<V: Copy + Ord, A, R>(
    received: &BTreeMap<V, ArgumentValue<LocalOrGlobal>>,
    selection_set: &ReaderSelectionSet<V, A, R>,
) -> Option<ReaderSelectionSet<LocalOrGlobal, (), ()>> {
    ReaderSelectionSet {
        layers: selection_set.layers.clone(),
        selections: selection_set
            .selections
            .iter()
            .map(|(alias, item)| (alias.dereference(), compose_item(received, item)?).wrap_some())
            .collect::<Option<_>>()?,
    }
    .wrap_some()
}

fn compose_item<V: Copy + Ord, A, R>(
    received: &BTreeMap<V, ArgumentValue<LocalOrGlobal>>,
    item: &ReaderSelectionItem<V, A, R>,
) -> Option<ReaderSelectionItem<LocalOrGlobal, (), ()>> {
    match item {
        ReaderSelectionItem::Field(field) => {
            compose_selection(received, field).map(ReaderSelectionItem::Field)
        }
        ReaderSelectionItem::Variant(variant) => ReaderSelectionItem::Variant(ReaderVariant {
            entity: variant.entity,
            variant: variant.variant,
            selection_set: compose_nested(received, variant.selection_set.reference())?,
        })
        .wrap_some(),
        ReaderSelectionItem::SelectionSet(set) => {
            compose_selection_set(received, set).map(ReaderSelectionItem::SelectionSet)
        }
        ReaderSelectionItem::Loadable(loadable) => {
            compose_loadable(received, loadable).map(ReaderSelectionItem::Loadable)
        }
    }
}

fn compose_nested<V: Copy + Ord, A, R>(
    received: &BTreeMap<V, ArgumentValue<LocalOrGlobal>>,
    set: &NestedSelectionSet<V, A, R>,
) -> Option<NestedSelectionSet<LocalOrGlobal, (), ()>> {
    match set {
        ReaderBody::Fields(fields) => {
            compose_selection_set(received, fields).map(ReaderBody::Fields)
        }
        ReaderBody::Match(matched) => ReaderBody::Match(ReaderMatch {
            entity: matched.entity,
            arms: matched
                .arms
                .iter()
                .map(|(variant, arm)| {
                    let arm = match arm {
                        ReaderArm::WholePayload(_) => ReaderArm::WholePayload(()),
                        ReaderArm::Body(body) => ReaderArm::Body(compose_nested(received, body)?),
                    };
                    (variant.dereference(), arm).wrap_some()
                })
                .collect::<Option<_>>()?,
        })
        .wrap_some(),
        ReaderBody::Layer(layer) => ReaderBody::Layer(ReaderLayer {
            layer: layer.layer,
            body: compose_nested(received, layer.body.reference())?.boxed(),
        })
        .wrap_some(),
    }
}

fn compose_selection<V: Copy + Ord, A, R>(
    received: &BTreeMap<V, ArgumentValue<LocalOrGlobal>>,
    selection: &ReaderSelection<V, A, R>,
) -> Option<ReaderSelection<LocalOrGlobal, (), ()>> {
    ReaderSelection {
        name: selection.name,
        type_arguments: (),
        arguments: selection
            .arguments
            .iter()
            .map(|argument| compose_value(received, argument))
            .collect::<Option<_>>()?,
        target: match selection.target.reference() {
            SelectedTarget::Opaque => SelectedTarget::Opaque,
            SelectedTarget::WholeRecord(_) => SelectedTarget::WholeRecord(()),
            SelectedTarget::Body(body) => SelectedTarget::Body(compose_nested(received, body)?),
        },
    }
    .wrap_some()
}

fn compose_value<V: Ord>(
    received: &BTreeMap<V, ArgumentValue<LocalOrGlobal>>,
    value: &ArgumentValue<V>,
) -> Option<ArgumentValue<LocalOrGlobal>> {
    replace_variables(value, &mut |variable| received.get(variable).cloned())
}

fn replace_variables<V>(
    value: &ArgumentValue<V>,
    replace: &mut impl FnMut(&V) -> Option<ArgumentValue<LocalOrGlobal>>,
) -> Option<ArgumentValue<LocalOrGlobal>> {
    match value {
        ArgumentValue::Variable(variable) => return replace(variable),
        ArgumentValue::String(string) => ArgumentValue::String(string.dereference()),
        ArgumentValue::Number(number) => ArgumentValue::Number(number.dereference()),
        ArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()),
        ArgumentValue::Object(record) => ArgumentValue::Object(ObjectArgumentValue {
            entity: record.entity,
            entries: record
                .entries
                .iter()
                .map(|(key, entry)| {
                    (key.dereference(), replace_variables(entry, replace)?).wrap_some()
                })
                .collect::<Option<_>>()?,
        }),
        ArgumentValue::List(items) => ArgumentValue::List(
            items
                .iter()
                .map(|item| replace_variables(item, replace))
                .collect::<Option<_>>()?,
        ),
        ArgumentValue::Wrapper(wrapper) => ArgumentValue::Wrapper(
            WrapperArgumentValue {
                entity: wrapper.entity,
                declared_payload: wrapper.declared_payload,
                payload: replace_variables(wrapper.payload.reference(), replace)?,
            }
            .boxed(),
        ),
        ArgumentValue::Variant(variant) => ArgumentValue::Variant(
            VariantArgumentValue {
                entity: variant.entity,
                variant: variant.variant,
                payload: match variant.payload.as_ref() {
                    Some(payload) => replace_variables(payload, replace)?.wrap_some(),
                    None => None,
                },
            }
            .boxed(),
        ),
    }
    .wrap_some()
}

fn local(index: usize) -> LocalOrGlobal {
    LocalOrGlobal::Local(PlanVariable(index))
}

/// Numbers the local variables of the function: those that it captures, then its
/// parameters.
fn compose_loadable<V: Copy + Ord, A, R>(
    received: &BTreeMap<V, ArgumentValue<LocalOrGlobal>>,
    loadable: &ReaderLoadable<V, A, R>,
) -> Option<ReaderLoadable<LocalOrGlobal, (), ()>> {
    let mut locals = IndexSet::new();
    let mut globals = BTreeSet::new();
    let mut inside = loadable
        .captured
        .iter()
        .map(|variable| {
            let received = received.get(variable.outside.reference())?;
            let value = replace_variables(received, &mut |outside| {
                let outside = outside.dereference();
                let inside = match outside {
                    LocalOrGlobal::Local(_) => local(locals.insert_full(outside).0),
                    LocalOrGlobal::Global(_) => {
                        globals.insert(outside);
                        outside
                    }
                };
                ArgumentValue::Variable(inside).wrap_some()
            })
            .expect("the closure has a value for every variable");
            (variable.inside, value).wrap_some()
        })
        .collect::<Option<BTreeMap<_, _>>>()?;
    let parameters = (locals.len()..)
        .map(local)
        .take(loadable.parameters.len())
        .collect::<Vec<_>>();
    inside.extend(
        loadable
            .parameters
            .iter()
            .copied()
            .zip(parameters.iter().copied().map(ArgumentValue::Variable)),
    );
    let selection = compose_item(inside.reference(), loadable.selection.reference())
        .expect("`captured` has every variable of the selection that is not a parameter");
    ReaderLoadable {
        type_parameters: Vec::new(),
        selection: selection.boxed(),
        layers: loadable.layers.clone(),
        parameters,
        parameter_types: (),
        captured: locals
            .into_iter()
            .enumerate()
            .map(|(index, outside)| (outside, local(index)))
            .chain(globals.into_iter().map(|global| (global, global)))
            .map(|(outside, inside)| CapturedVariable { outside, inside })
            .collect(),
    }
    .wrap_some()
}

/// Inserts the field of `selection` into `step_order` after the fields that its
/// declaration selection set selects, so that their steps run first. When
/// `step_order` already has the field with these arguments, adds this selection
/// to its entry. The recursion ends only in a project without errors, where no
/// field selects itself on the same record. A captured value needs no step.
fn insert_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut StepOrder<'db>,
    selection: &'db ReaderSelection<LocalOrGlobal, (), ()>,
) -> DiagnosticResult<()> {
    let value = selection.value();
    if step_order.captured.contains(value.reference()) {
        return ().wrap_ok();
    }
    let (key, target) = value;
    match target {
        ValueTarget::Opaque => {
            if step_order.opaque.contains_key(key.reference()) {
                return ().wrap_ok();
            }
        }
        ValueTarget::To(reader) => {
            if let Some(step) = step_order.to.get_mut(key.reference()) {
                step.readers.insert(reader);
                return ().wrap_ok();
            }
        }
    }
    let directive_set = field_directive_set(db, client, selection.name)
        .clone_err()?
        .dereference();
    let self_key = self_key(db, client, selection.name)?;
    let declaration_selection_set =
        composed_selection_set(db, client, selection.name, selection.arguments.clone())
            .clone_err()?
            .as_ref();
    if let Some(declaration_selection_set) = declaration_selection_set {
        insert_selection_set(db, client, step_order, declaration_selection_set)?;
    }
    let field = StepField {
        key,
        self_key,
        directive_set,
        declaration_selection_set,
    };
    let id = match target {
        ValueTarget::Opaque => StepId::Opaque(step_order.opaque.insert_full(key, field).0),
        ValueTarget::To(reader) => {
            let readers = BTreeSet::from([reader]);
            StepId::To(step_order.to.insert_full(key, StepTo { field, readers }).0)
        }
    };
    step_order.order.push(id);
    ().wrap_ok()
}

fn insert_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut StepOrder<'db>,
    selection_set: &'db ReaderSelectionSet<LocalOrGlobal, (), ()>,
) -> DiagnosticResult<()> {
    selection_set
        .selections
        .values()
        .try_for_each(|item| match item {
            ReaderSelectionItem::Field(field) => insert_selection(db, client, step_order, field),
            ReaderSelectionItem::Loadable(loadable) => {
                if let Entry::Vacant(entry) = step_order.loadables.entry(loadable) {
                    step_order.order.push(StepId::Loadable(entry.index()));
                    entry.insert(BTreeMap::new());
                }
                ().wrap_ok()
            }
            ReaderSelectionItem::Variant(variant) => {
                step_order
                    .variants
                    .entry(variant.key())
                    .or_default()
                    .insert(variant.selection_set.as_ref().wrap_some());
                ().wrap_ok()
            }
            ReaderSelectionItem::SelectionSet(set) => {
                insert_selection_set(db, client, step_order, set)
            }
        })
}

impl<'db> StepOrder<'db> {
    /// The value in the plan that is equal to `value`, unless a step in
    /// `excluded` constructs it.
    fn value(&self, value: FieldValue<'_>, excluded: &HashSet<StepId>) -> Option<FieldValue<'db>> {
        let captured = self.captured.iter().find(|captured| **captured == value);
        if let Some(captured) = captured {
            return captured.dereference().wrap_some();
        }
        let id = self.id_of_value(value)?;
        if excluded.contains(id.reference()) {
            return None;
        }
        match value {
            (key, ValueTarget::Opaque) => {
                let index = self.opaque.get_index_of(key.reference())?;
                (self.opaque[index].key, ValueTarget::Opaque).wrap_some()
            }
            (key, ValueTarget::To(reader)) => {
                let step = self.to[self.to.get_index_of(key.reference())?].reference();
                let reader = step.readers.iter().find(|in_plan| **in_plan == reader)?;
                (step.field.key, ValueTarget::To(reader.dereference())).wrap_some()
            }
        }
    }

    /// The step of the field of `value`. It can have other readers only.
    fn id_of_value(&self, (key, target): FieldValue<'_>) -> Option<StepId> {
        match target {
            ValueTarget::Opaque => self
                .opaque
                .get_index_of(key.reference())
                .map(StepId::Opaque),
            ValueTarget::To(_) => self.to.get_index_of(key.reference()).map(StepId::To),
        }
    }

    /// `loadable`, and each step that reads a step in the result. The steps are
    /// in an order in which each one follows those that it reads.
    fn readers_of(&self, loadable: StepId) -> HashSet<StepId> {
        let mut readers = HashSet::from([loadable]);
        self.order.iter().copied().for_each(|id| {
            let reads = match id {
                StepId::Opaque(index) => {
                    self.field_reads(self.opaque[index].reference(), readers.reference())
                }
                StepId::To(index) => {
                    self.field_reads(self.to[index].field.reference(), readers.reference())
                }
                StepId::Loadable(index) => self.loadables[index].keys().any(|value| {
                    self.id_of_value(value.dereference())
                        .is_some_and(|id| readers.contains(id.reference()))
                }),
            };
            if reads {
                readers.insert(id);
            }
        });
        readers
    }

    fn field_reads(&self, field: &StepField<'db>, steps: &HashSet<StepId>) -> bool {
        field
            .declaration_selection_set
            .is_some_and(|set| self.selects_any(set, steps))
    }

    /// Whether `set` selects a step in `steps` on the record of `set`.
    fn selects_any(
        &self,
        set: &ReaderSelectionSet<LocalOrGlobal, (), ()>,
        steps: &HashSet<StepId>,
    ) -> bool {
        set.selections.values().any(|item| {
            let id = match item {
                ReaderSelectionItem::Field(field) => self.id_of_value(field.value()),
                ReaderSelectionItem::Loadable(loadable) => {
                    self.loadables.get_index_of(loadable).map(StepId::Loadable)
                }
                ReaderSelectionItem::SelectionSet(set) => return self.selects_any(set, steps),
                ReaderSelectionItem::Variant(_) => None,
            };
            id.is_some_and(|id| steps.contains(id.reference()))
        })
    }
}

/// Decides which values each `fn` in `step_order` captures, one `fn` after the
/// other. If it captures any, its step moves behind each step that does not
/// read it, so that the captured values precede it. A step reads the `fn`
/// directly, or through a field that it selects or a value that an earlier `fn`
/// captured.
fn capture_values(step_order: &mut StepOrder<'_>) {
    let loadables = step_order
        .loadables
        .keys()
        .copied()
        .enumerate()
        .collect::<Vec<_>>();
    for (index, loadable) in loadables {
        let readers = step_order.readers_of(StepId::Loadable(index));
        let captured = captured_values(step_order, readers.reference(), loadable);
        if captured.is_empty() {
            continue;
        }
        step_order.loadables[index] = captured;
        // The sort is stable, so each step still follows those that it reads.
        step_order.order.sort_by_key(|id| readers.contains(id));
    }
}

/// The values of `parent` that `loadable` captures: those of the fields that it
/// selects. `readers` are the steps that read `loadable`.
fn captured_values<'db>(
    parent: &StepOrder<'db>,
    readers: &HashSet<StepId>,
    loadable: &'db ReaderLoadable<LocalOrGlobal, (), ()>,
) -> Captured<'db> {
    let mut captured = BTreeMap::new();
    let mut needed = VecDeque::from([loadable.selection.as_ref()]);
    while let Some(item) = needed.pop_front() {
        match item {
            ReaderSelectionItem::Field(selection) => {
                let value = renumbered(selection, loadable.captured.as_slice())
                    .and_then(|outside| parent.value(outside.value(), readers));
                if let Some(value) = value {
                    captured.insert(value, selection);
                }
            }
            ReaderSelectionItem::SelectionSet(set) => needed.extend(set.selections.values()),
            // The selections of a variant are on another record. If a `fn`
            // captured what a `fn` inside it needs, the number of plans would
            // grow exponentially.
            ReaderSelectionItem::Loadable(_) | ReaderSelectionItem::Variant(_) => {}
        }
    }
    captured
}

/// `selection` with each variable of a `fn` replaced by the variable of the
/// enclosing plan that it captures. `None` if `selection` uses a parameter of
/// the `fn`.
fn renumbered(
    selection: &ReaderSelection<LocalOrGlobal, (), ()>,
    variables: &[CapturedVariable<LocalOrGlobal>],
) -> Option<ReaderSelection<LocalOrGlobal, (), ()>> {
    let received = variables
        .iter()
        .map(|variable| (variable.inside, ArgumentValue::Variable(variable.outside)))
        .collect::<BTreeMap<_, _>>();
    compose_selection(received.reference(), selection)
}

fn steps<'db, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step_order: StepOrder<'db>,
) -> (ExecutionPlan, ValuePositions<'db>) {
    let mut positions = ValuePositions::default();
    step_order
        .captured
        .into_iter()
        .for_each(|value| positions.push(ReaderItem::Field(value)));
    let mut steps = Vec::new();
    steps.extend(step_order.variants.into_iter().map(|(key, readers)| {
        readers
            .iter()
            .copied()
            .for_each(|reader| positions.push(ReaderItem::Variant((key, reader))));
        let (entity, variant) = key;
        PlanStep::Variant(VariantStep {
            entity,
            variant,
            nested: RecordPlanKey::new(db, readers),
        })
    }));
    steps.extend(step_order.layers.into_iter().map(|(layer, readers)| {
        readers
            .iter()
            .copied()
            .for_each(|reader| positions.push(ReaderItem::Layer((layer, reader))));
        PlanStep::Layer(LayerStep {
            layer,
            nested: RecordPlanKey::new(db, readers),
        })
    }));
    let (opaque, to, loadables) = (step_order.opaque, step_order.to, step_order.loadables);
    let loadables = loadables.into_iter().collect::<Vec<_>>();
    step_order.order.into_iter().for_each(|id| {
        let step = match id {
            StepId::Opaque(index) => {
                let field = opaque[index].reference();
                let step = field.step(&mut positions, &mut steps, ExecutionPlanStepTarget::Opaque);
                positions.push(ReaderItem::Field((field.key, ValueTarget::Opaque)));
                step
            }
            StepId::To(index) => {
                let StepTo { field, readers } = to[index].reference();
                let nested = ExecutionPlanStepTarget::To(RecordPlanKey::new(db, readers.clone()));
                let step = field.step(&mut positions, &mut steps, nested);
                readers.iter().copied().for_each(|reader| {
                    positions.push(ReaderItem::Field((field.key, ValueTarget::To(reader))));
                });
                step
            }
            StepId::Loadable(index) => {
                let (loadable, captured) = loadables[index].reference();
                let loadable = loadable.dereference();
                let captured_variables = loadable
                    .captured
                    .iter()
                    .filter_map(|variable| match variable.outside {
                        LocalOrGlobal::Local(outside) => outside.wrap_some(),
                        LocalOrGlobal::Global(_) => None,
                    })
                    .collect();
                let captured_values = captured
                    .iter()
                    .map(|(in_parent, inside)| {
                        let item = ReaderItem::Field(in_parent.dereference());
                        (inside.value(), positions.position(item.reference()))
                    })
                    .collect();
                positions.push(ReaderItem::Loadable(loadable));
                PlanStep::Loadable(LoadableStep::new(
                    db,
                    loadable_plan(db, loadable),
                    captured_variables,
                    captured_values,
                ))
            }
        };
        steps.push(step);
    });
    (ExecutionPlan(steps), positions)
}

fn loadable_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    loadable: &ReaderLoadable<LocalOrGlobal, (), ()>,
) -> RecordPlanKey {
    let layers = BTreeMap::from([(loaded_alias(), loadable.layers.clone())]);
    let selection_set = ReaderSelectionSet {
        layers: PlanLayers::object(layers),
        selections: BTreeMap::from([(loaded_alias(), loadable.selection.as_ref().clone())]),
    };
    RecordPlanKey::new(
        db,
        BTreeSet::from([ReaderBody::Fields(selection_set.reference()).wrap_some()]),
    )
}

/// The index of a plan in the `reached_plans` of a `fn`. The plan of the `fn` has
/// the index 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlanIndex(pub usize);

/// The index of a step in a plan, without the steps of any plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct StepIndex(pub usize);

/// A plan that a `fn` reaches.
#[derive(Debug, PartialEq, Eq)]
pub struct ReachedPlan {
    pub key: LoadablePlanKey,
    /// For each step, the plan of its records. A plan can reach itself.
    pub nested: Vec<Option<PlanIndex>>,
}

impl ReachedPlan {
    /// Each step with its item of `nested`.
    pub fn steps<'db, TProfile: CompilationProfile>(
        &self,
        db: &'db IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<impl Iterator<Item = (&'db PlanStep, Option<PlanIndex>)>> {
        let plan = nested_record_plan(db, client, self.key.clone()).clone_err()?;
        let nested = self.nested.iter().copied();
        plan.steps.0.iter().zip(nested).wrap_ok()
    }
}

/// The plan `root` of a `fn` and each plan that it reaches through its steps,
/// in the order in which they are reached. The plans of the records of equal
/// steps are one entry. The plan of a `fn` in a selection set is a root of its
/// own, so it is not included. The steps of plugins are not included either.
#[memo]
pub fn reached_plans<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: LoadablePlanKey,
) -> DiagnosticResult<Vec<ReachedPlan>> {
    let reached = |key: LoadablePlanKey| ReachedPlan {
        key,
        nested: Vec::new(),
    };
    let mut plans = reached(root.clone()).wrap_vec();
    let mut index_of_step = HashMap::new();
    let mut walked = 0;
    while let Some(plan) = plans.get(walked) {
        let plan = nested_record_plan(db, client, plan.key.clone()).clone_err()?;
        let mut nested = Vec::with_capacity(plan.steps.0.len());
        for step in &plan.steps.0 {
            nested.push(step.record_plan_key().map(|key| {
                *index_of_step.entry(step).or_insert_with(|| {
                    plans.push(reached(key.clone().to()));
                    PlanIndex(plans.len() - 1)
                })
            }));
        }
        plans[walked].nested = nested;
        walked += 1;
    }
    plans.wrap_ok()
}

/// The plan of each of `literals` and of each nested `fn` that they reach,
/// once. The plans can have no end if `loadable_has_errors`.
pub fn plans_of_fns<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literals: impl Iterator<Item = LoadableText>,
) -> DiagnosticResult<IndexSet<LoadablePlanKey>> {
    let mut of_fns = literals
        .map(|text| loadable_record_plan_key(db, client, text).clone())
        .collect::<DiagnosticResult<IndexSet<_>>>()?;
    let mut plans = of_fns.clone();
    let mut walked = 0;
    while let Some(plan) = plans.get_index(walked) {
        let plan = nested_record_plan(db, client, plan.clone()).clone_err()?;
        let steps = plan.steps.0.iter();
        let of_records = steps.clone().filter_map(PlanStep::record_plan_key);
        plans.extend(of_records.map(|key| key.clone().to()));
        for step in steps {
            if let PlanStep::Loadable(step) = step {
                plans.insert(step.plan_key());
                of_fns.insert(step.plan_key());
            }
        }
        walked += 1;
    }
    of_fns.wrap_ok()
}

/// The key of the record that the function of `field` receives as `self`.
fn self_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<SelectableName>> {
    match field_self(db, client, field)? {
        FieldSelf::Id(id) => id.member.selectable.wrap_some(),
        FieldSelf::Record(_) | FieldSelf::UnknownRecord => None,
    }
    .wrap_ok()
}

/// Each reader of `key` gets one projection into the values computed for this
/// record.
#[memo]
pub fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: LoadablePlanKey,
) -> DiagnosticResult<NestedPlan> {
    let readers = key
        .selection
        .readers()
        .iter()
        .map(|reader| reader.lookup(db))
        .collect::<Vec<_>>();
    let mut step_order = StepOrder {
        captured: key
            .captured_values()
            .iter()
            .map(|value| value.lookup(db))
            .collect(),
        ..StepOrder::default()
    };
    readers
        .iter()
        .flatten()
        .try_for_each(|&reader| match reader {
            ReaderBody::Fields(fields) => insert_selection_set(db, client, &mut step_order, fields),
            ReaderBody::Match(matched) => {
                matched.arms.iter().for_each(|(variant, arm)| {
                    step_order
                        .variants
                        .entry((matched.entity, variant.dereference()))
                        .or_default()
                        .insert(arm.reader());
                });
                ().wrap_ok()
            }
            ReaderBody::Layer(layer) => {
                step_order
                    .layers
                    .entry(layer.layer)
                    .or_default()
                    .insert(layer.reader());
                ().wrap_ok()
            }
        })?;
    capture_values(&mut step_order);
    let (mut steps, mut positions) = steps(db, step_order);
    let selection_sets = readers
        .into_iter()
        .map(|reader| match reader {
            None => PlanReader::WholeRecord,
            Some(ReaderBody::Fields(fields)) => {
                PlanReader::Fields(positions.plan_data(fields, &mut steps.0))
            }
            Some(ReaderBody::Match(matched)) => {
                PlanReader::Match(positions.match_projection(matched))
            }
            Some(ReaderBody::Layer(layer)) => {
                let item = ReaderItem::Layer((layer.layer, layer.reader()));
                PlanReader::Layer(positions.position(item.reference()))
            }
        })
        .collect();
    NestedPlan {
        steps,
        selection_sets,
    }
    .wrap_ok()
}

struct StepField<'db> {
    key: FieldKey<'db>,
    self_key: Option<SelectableName>,
    directive_set: SelectableDeclarationDirectiveSet,
    declaration_selection_set: Option<&'db ReaderSelectionSet<LocalOrGlobal, (), ()>>,
}

impl<'db> StepField<'db> {
    fn step(
        &self,
        positions: &mut ValuePositions<'db>,
        steps: &mut Vec<PlanStep>,
        target: ExecutionPlanStepTarget,
    ) -> PlanStep {
        let (field, arguments) = self.key;
        PlanStep::Field(ExecutionPlanStep {
            field,
            self_key: self.self_key,
            arguments: arguments.to_vec(),
            directive_set: self.directive_set,
            data: self
                .declaration_selection_set
                .map(|set| positions.plan_data(set, steps)),
            target,
        })
    }
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum ReaderItem<'db> {
    Field(FieldValue<'db>),
    Loadable(&'db ReaderLoadable<LocalOrGlobal, (), ()>),
    Variant((VariantKey, Option<Reader<'db>>)),
    Layer((OutsideLayer, Option<Reader<'db>>)),
    SelectionSet(&'db ReaderSelectionSet<LocalOrGlobal, (), ()>),
}

#[derive(Default)]
struct ValuePositions<'db>(BTreeMap<ReaderItem<'db>, ValueIndex>);

impl<'db> ValuePositions<'db> {
    fn push(&mut self, item: ReaderItem<'db>) {
        let previous = self.0.insert(item, ValueIndex(self.0.len()));
        assert!(
            previous.is_none(),
            "each step is in the order once, and none constructs a received value"
        );
    }

    fn position(&self, item: &ReaderItem<'db>) -> ValueIndex {
        self.0
            .get(item)
            .copied()
            .expect("a selection set is planned after the steps of everything that it selects")
    }

    fn match_projection(
        &self,
        matched: &'db ReaderMatch<LocalOrGlobal, (), ()>,
    ) -> MatchProjection {
        let arms = matched
            .arms
            .iter()
            .map(|(name, arm)| {
                let key = (matched.entity, name.dereference());
                let item = ReaderItem::Variant((key, arm.reader()));
                (name.dereference(), self.position(item.reference()))
            })
            .collect();
        MatchProjection {
            entity: matched.entity,
            arms,
        }
    }

    fn plan_data(
        &mut self,
        selection_set: &'db ReaderSelectionSet<LocalOrGlobal, (), ()>,
        steps: &mut Vec<PlanStep>,
    ) -> PlanData {
        PlanData {
            selection_set: self.plan_selection_set(selection_set, steps),
            layers: selection_set.layers.clone(),
        }
    }

    /// Appends the step of each selection set inside `selection_set` that has
    /// no position yet. `steps` already holds the steps of the fields.
    fn plan_selection_set(
        &mut self,
        selection_set: &'db ReaderSelectionSet<LocalOrGlobal, (), ()>,
        steps: &mut Vec<PlanStep>,
    ) -> PlanSelectionSet {
        selection_set.selections.values().for_each(|item| {
            if let ReaderSelectionItem::SelectionSet(set) = item
                && let item = ReaderItem::SelectionSet(set)
                && !self.0.contains_key(item.reference())
            {
                let set = self.plan_selection_set(set, steps);
                steps.push(PlanStep::SelectionSet(set));
                self.push(item);
            }
        });
        let positions = selection_set.selections.iter().map(|(alias, item)| {
            let item = match item {
                ReaderSelectionItem::Field(field) => ReaderItem::Field(field.value()),
                ReaderSelectionItem::Variant(variant) => {
                    ReaderItem::Variant((variant.key(), variant.selection_set.as_ref().wrap_some()))
                }
                ReaderSelectionItem::SelectionSet(set) => ReaderItem::SelectionSet(set),
                ReaderSelectionItem::Loadable(loadable) => ReaderItem::Loadable(loadable),
            };
            (alias.dereference(), self.position(item.reference()))
        });
        PlanSelectionSet(positions.collect())
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};

    use common_lang_types::{SelectionName, VariantName};
    use intern::string_key::Intern;
    use prelude::{ErrClone, Postfix};

    use super::{
        ExecutionPlan, ExecutionPlanStep, ExecutionPlanStepTarget, NestedPlan, PlanData, PlanIndex,
        PlanReader, PlanSelectionSet, PlanStep, ValueIndex, composed_selection_set,
        loadable_record_plan_key, nested_record_plan, reached_plans,
    };
    use crate::SelectableKey;
    use crate::field_declaration::{
        ArgumentValue, LocalOrGlobal, PlanVariable, ReaderArm, ReaderBody, ReaderMatch,
        ReaderSelectionSet,
    };
    use crate::loadable_step::LoadableStep;
    use crate::plan_layers::{
        EnumLayerType, LayerType, PlanLayers, RemovedLayer, UnwrapPosition, UnwrappedLayers,
    };
    use crate::record_plan_key::RecordPlanKey;
    use crate::schema::loadable_text;
    use crate::test_profile::{
        self, CLIENT, DEMO, DEMO_LOADABLE, TestProfile, key, number, source_path,
    };
    use crate::{IsographDb, SelectableDeclarationDirectiveSet};

    const NO_DIRECTIVE: SelectableDeclarationDirectiveSet = SelectableDeclarationDirectiveSet::None;

    const DISPOSABLE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::Disposable;

    const PAGE: &str = "fn() => Page";

    /// The database has `files` and a file with the literal [`PAGE`].
    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = test_profile::db_with(&[]);
        db.insert_disk_file(source_path("src/loadable.ts"), format!("iso(`{PAGE}`)"));
        for (path, contents) in files {
            db.insert_disk_file(source_path(path), contents.dereference().to_owned());
        }
        db
    }

    fn plan_of(db: &IsographDb<TestProfile>, literal: &str) -> Result<ExecutionPlan, String> {
        loadable_record_plan_key(db, CLIENT, loadable_text(literal))
            .clone()
            .and_then(|key| nested_record_plan(db, CLIENT, key).clone())
            .map(|plan| plan.steps)
            .map_err(|error| error.message.to_string())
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

    fn positions(selections: Vec<(SelectionName, ValueIndex)>) -> PlanSelectionSet {
        PlanSelectionSet(selections.into_iter().collect())
    }

    fn selections(selections: Vec<(SelectionName, ValueIndex)>) -> PlanData {
        PlanData {
            selection_set: positions(selections),
            layers: None,
        }
    }

    fn field_reader(fields: Vec<(SelectionName, ValueIndex)>) -> PlanReader {
        PlanReader::Fields(selections(fields))
    }

    fn opaque(
        field: SelectableKey,
        directive_set: SelectableDeclarationDirectiveSet,
        data: Option<PlanData>,
    ) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field,
            self_key: None,
            arguments: Vec::new(),
            directive_set,
            data,
            target: ExecutionPlanStepTarget::Opaque,
        }
    }

    fn to(
        field: SelectableKey,
        directive_set: SelectableDeclarationDirectiveSet,
        data: Option<PlanData>,
        nested: RecordPlanKey,
    ) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field,
            self_key: None,
            arguments: Vec::new(),
            directive_set,
            data,
            target: ExecutionPlanStepTarget::To(nested),
        }
    }

    fn nested(steps: Vec<ExecutionPlanStep>, selection_sets: Vec<PlanReader>) -> NestedPlan {
        NestedPlan {
            steps: ExecutionPlan(steps.into_iter().map(PlanStep::Field).collect()),
            selection_sets,
        }
    }

    fn whole_record() -> RecordPlanKey {
        let db = test_profile::db_with(&[]);
        RecordPlanKey::new(db.reference(), BTreeSet::from([None]))
    }

    fn field_step(step: &PlanStep) -> Option<(SelectableKey, &ExecutionPlanStep)> {
        match step {
            PlanStep::Field(step) => (step.field, step).wrap_some(),
            PlanStep::Variant(_)
            | PlanStep::Layer(_)
            | PlanStep::SelectionSet(_)
            | PlanStep::Loadable(_) => None,
        }
    }

    fn step(plan: &ExecutionPlan, field: SelectableKey) -> &ExecutionPlanStep {
        plan.0
            .iter()
            .filter_map(field_step)
            .find(|(key, _)| key == field.reference())
            .expect("the fixture's plan has a step for the field")
            .1
    }

    fn fields(plan: &ExecutionPlan) -> impl Iterator<Item = SelectableKey> {
        plan.0.iter().filter_map(field_step).map(|(field, _)| field)
    }

    fn nested_key(step: &ExecutionPlanStep) -> &RecordPlanKey {
        match step.target.reference() {
            ExecutionPlanStepTarget::To(key) => key,
            ExecutionPlanStepTarget::Opaque => {
                panic!("the fixture declares the field with `to`")
            }
        }
    }

    fn nested_under<'db>(
        db: &'db IsographDb<TestProfile>,
        step: &ExecutionPlanStep,
    ) -> &'db NestedPlan {
        nested_record_plan(db, CLIENT, nested_key(step).clone().to())
            .clone_err()
            .expect("the fixture's record plan derives")
    }

    fn empty_reader() -> ReaderSelectionSet<LocalOrGlobal, (), ()> {
        ReaderSelectionSet {
            layers: None,
            selections: BTreeMap::new(),
        }
    }

    fn record_plan_key(
        db: &IsographDb<TestProfile>,
        nested_selection_sets: &[&ReaderSelectionSet<LocalOrGlobal, (), ()>],
    ) -> RecordPlanKey {
        RecordPlanKey::new(
            db,
            nested_selection_sets
                .iter()
                .copied()
                .map(|set| ReaderBody::Fields(set).wrap_some())
                .collect(),
        )
    }

    #[test]
    fn an_as_selection_and_a_match_share_the_active_variant_slot() {
        let db = page_db(
            "iso(`enum Choice { Item(String) }`) iso(`field Choice.page => { card: when Item {} }`)",
        );
        let fields = declaration_selection_set_of(db.reference(), key("Choice", "page"));
        let entity = "Choice".intern().to();
        let variant = "Item".intern().to();
        let payload = ReaderArm::Body(ReaderBody::Fields(empty_reader()));
        let matched = ReaderMatch {
            entity,
            arms: [(variant, payload)].into_iter().collect(),
        };
        let key = RecordPlanKey::new(
            db.reference(),
            BTreeSet::from([
                ReaderBody::Fields(fields).wrap_some(),
                ReaderBody::Match(matched.reference()).wrap_some(),
            ]),
        );
        let plan = nested_record_plan(db.reference(), CLIENT, key.to())
            .clone_err()
            .expect("the payload selections are empty");
        assert_eq!(plan.steps.0.len(), 1);
        assert_eq!(
            plan.selection_sets,
            [
                field_reader(vec![select("card", 0)]),
                PlanReader::Match(super::MatchProjection {
                    entity,
                    arms: [(variant, ValueIndex(0))].into_iter().collect(),
                }),
            ]
        );
    }

    fn demo_db() -> IsographDb<TestProfile> {
        db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_LOADABLE)])
    }

    fn demo_plan(db: &IsographDb<TestProfile>) -> ExecutionPlan {
        plan_of(db, "fn() => HomePage").expect("the demo's plan derives")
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
        let name_record = nested_under(db.reference(), name);
        assert_eq!(
            fields(name_record.steps.reference()).collect::<Vec<_>>(),
            [key("Name", "asString")]
        );
        assert_eq!(
            name_record.selection_sets,
            [
                PlanReader::WholeRecord,
                field_reader(vec![select("asString", 0)])
            ]
        );
        let as_string = step(name_record.steps.reference(), key("Name", "asString"));
        assert_eq!(
            nested_under(db.reference(), as_string),
            nested(
                vec![to(
                    key("String", "uppercase"),
                    NO_DIRECTIVE,
                    None,
                    whole_record(),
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
             iso(`field Option<String>.Badge(i: Number) => { when Some { at(i) } }`) \
             iso(`field Root.Page(i: Number) => { choice { Badge(i), when Some { at(i) }, card: when Some { at(i), size } } }`) \
             iso(`fn(i: Number) => Page(i)`)",
        );
        let page = plan_of(db.reference(), "fn(i: Number) => Page(i)")
            .expect("the fixture's plan derives");
        let option = nested_under(
            db.reference(),
            step(page.reference(), key("Root", "choice")),
        );
        let [PlanStep::Variant(some), PlanStep::Field(badge)] = option.steps.0.as_slice() else {
            panic!("the shared variant precedes Badge");
        };
        assert_eq!(badge.data, selections(vec![select("Some", 0)]).wrap_some());
        let payload = nested_record_plan(db.reference(), CLIENT, some.nested.clone().to())
            .clone_err()
            .expect("both fields are declared on String");
        assert_eq!(
            fields(payload.steps.reference()).collect::<Vec<_>>(),
            [key("String", "at"), key("String", "size")]
        );
        assert_eq!(
            step(payload.steps.reference(), key("String", "at")).arguments,
            [ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(
                0
            )))]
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
             iso(`field Root.Page(i: Number) => { \
                a: match choice { None => {}, Some => { x: at(i) } }, \
                b: match choice { Some => { y: at(i) }, None => {} } \
             }`) \
             iso(`fn(i: Number) => Page(i)`)",
        );
        let page = plan_of(db.reference(), "fn(i: Number) => Page(i)")
            .expect("the fixture's plan derives");
        let option = nested_under(
            db.reference(),
            step(page.reference(), key("Root", "choice")),
        );
        let [PlanStep::Variant(_), PlanStep::Variant(some)] = option.steps.0.as_slice() else {
            panic!("the option has two variants");
        };
        let payload = nested_record_plan(db.reference(), CLIENT, some.nested.clone().to())
            .clone_err()
            .expect("String.at is declared");
        assert_eq!(payload.steps.0.len(), 1);
        assert_eq!(
            step(payload.steps.reference(), key("String", "at")).arguments,
            [ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(
                0
            )))]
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
        assert_eq!(indices, [ValueIndex(1), ValueIndex(2)]);
    }

    #[test]
    fn a_generic_payload_and_a_concrete_payload_share_one_parent_reader() {
        let db = page_db(
            "iso(`field Root.choice<T> to Option<T>`) \
             iso(`field Root.Page<U>(x: U) => { a: choice<U> { when Some {} }, b: choice<Number> { when Some {} } }`) \
             iso(`fn() => Page<String>(\"x\")`)",
        );
        let page = plan_of(db.reference(), r#"fn() => Page<String>("x")"#)
            .expect("the fixture's plan derives");
        let option = nested_under(
            db.reference(),
            step(page.reference(), key("Root", "choice")),
        );
        assert_eq!(option.selection_sets.len(), 1);
        assert_eq!(option.steps.0.len(), 1);
    }

    #[test]
    fn conflicting_targets_share_one_step_and_one_reader_at_each_depth() {
        let db = page_db(
            "iso(`field Root.parent to String`) \
             iso(`field String.source<T> to T`) \
             iso(`field Root.Page => { a: parent { source<Number> {} }, b: parent { source<String> {} } }`)",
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
        assert_eq!(nested.readers().len(), 1);
    }

    #[test]
    fn resolved_targets_do_not_reorder_readers_or_steps() {
        let db = page_db(
            "iso(`field Root.parent to String`) \
             iso(`field String.source<T> to T`) iso(`field String.title`) iso(`field String.year`) \
             iso(`field Root.Page => { a: parent { source<Number> {}, year }, b: parent { source<String> {}, title } }`)",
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
        let plan = page_plan("iso(`field Root.Page => {}`)").expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![]).wrap_some()
        );
    }

    #[test]
    fn a_field_with_to_selected_only_without_a_selection_set_fills_one_position() {
        let plan = page_plan(
            "iso(`entity User`) iso(`field Root.user to User`) iso(`field Root.other`) iso(`field Root.Page => { user, other }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), key("Root", "user")).target,
            ExecutionPlanStepTarget::To(whole_record())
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

    #[test]
    fn a_field_selected_with_and_without_a_selection_set_fills_the_position_without_one_first() {
        let db = db_with_user("iso(`field Root.Page => { me: user { name }, user }`)");
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Root", "user"));
        assert_eq!(
            nested_under(db.reference(), user).selection_sets,
            [
                PlanReader::WholeRecord,
                field_reader(vec![select("name", 0)])
            ]
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("me", 1), select("user", 0)]).wrap_some()
        );
    }

    const USER_WITH_CARD_AND_BEST_FRIEND: &str = "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name`) iso(`field User.email`) iso(`field User.bestFriend to User`) iso(`field User.Card => { bestFriend { email } }`)";

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> &ReaderSelectionSet<LocalOrGlobal, (), ()> {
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
                &[declaration_selection_set_of(
                    db.reference(),
                    key("User", "Reader"),
                )],
            )
            .to(),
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
                "iso(`field User.Reader => { A: bestFriend { name }, Card }`)"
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
                "iso(`field User.First => { name, email }`) iso(`field User.Second => { email }`)",
            ]
            .join(" ")
            .as_str(),
        )]);
        let record = nested_record_plan(
            db.reference(),
            CLIENT,
            record_plan_key(
                db.reference(),
                &[
                    declaration_selection_set_of(db.reference(), key("User", "Second")),
                    declaration_selection_set_of(db.reference(), key("User", "First")),
                ],
            )
            .to(),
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
    fn two_readers_with_the_same_selections_in_another_order_share_one_selection_set() {
        let db = db_with_readers(
            "iso(`field Root.A => { user { name, email } }`) iso(`field Root.B => { user { email, name } }`) iso(`field Root.Page => { A, B }`)",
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
        let db = db_with_readers("iso(`field Root.Page => { me: user { fullName: name } }`)");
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
            "iso(`field Root.user`) iso(`field Root.Page => { user, a: { user }, b: { me: user, inner: { user } }, c: { user }, empty: {} }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            plan.0,
            vec![
                PlanStep::Field(opaque(key("Root", "user"), NO_DIRECTIVE, None)),
                PlanStep::SelectionSet(positions(vec![select("user", 0)])),
                PlanStep::SelectionSet(positions(vec![select("inner", 1), select("me", 0)])),
                PlanStep::SelectionSet(positions(vec![])),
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
                PlanStep::Loadable(step) => step.wrap_some(),
                PlanStep::Field(_)
                | PlanStep::Variant(_)
                | PlanStep::Layer(_)
                | PlanStep::SelectionSet(_) => None,
            })
            .expect("the fixture's plan has a loadable")
    }

    #[test]
    fn two_loadables_that_differ_in_the_names_of_their_parameters_share_a_step() {
        let plan = page_plan(
            "iso(`field Root.user(id: Number)`) iso(`field Root.Page => { a: fn(x: Number) => user(x), b: fn(y: Number) => user(y) }`)",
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
        let db = page_db(
            "iso(`field Root.user`) iso(`field Root.Page => { user, later: fn() => user }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            fields(plan.reference()).collect::<Vec<_>>(),
            [key("Root", "user"), key("Root", "Page")]
        );
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("later", 1), select("user", 0)]).wrap_some()
        );
        let later = loadable_step(plan.reference());
        assert_eq!(captured(later), [(key("Root", "user"), ValueIndex(0))]);
        assert_eq!(plan_of_fn(db.reference(), later).0, []);
    }

    #[test]
    fn the_plan_of_a_loadable_numbers_what_it_captures_and_then_its_parameters() {
        let page = "fn(other: Number, size: Number) => Page(other, size)";
        for (literal, captured, after, page_size) in [
            (
                page,
                PlanVariable(1).wrap_vec(),
                PlanVariable(1),
                ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(0))),
            ),
            (
                "fn() => Constant",
                Vec::new(),
                PlanVariable(0),
                number("20"),
            ),
        ] {
            let db = page_db(
                format!(
                    "iso(`field Root.termsAfter(after: Number, count: Number)`) \
                     iso(`field Root.Page(other: Number, pageSize: Number) => {{ firstPage: fn(after: Number) => termsAfter(after, pageSize) }}`) \
                     iso(`field Root.Constant => {{ Page(1, 20) }}`) iso(`{page}`)"
                )
                .as_str(),
            );
            let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
            let loadable = loadable_step(plan.reference());
            assert_eq!(loadable.captured_variables, captured);
            let record_plan = nested_record_plan(db.reference(), CLIENT, loadable.plan_key())
                .clone_err()
                .expect("the fixture's record plan derives");
            assert_eq!(
                fields_and_arguments(record_plan.steps.reference()),
                (
                    key("Root", "termsAfter"),
                    vec![
                        ArgumentValue::Variable(LocalOrGlobal::Local(after)),
                        page_size
                    ]
                )
                    .wrap_vec()
            );
        }
    }

    #[test]
    fn a_loadable_captures_the_variables_in_its_braces() {
        let literal = "fn(size: Number) => Page(size)";
        let db = page_db(
            format!(
                "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.posts(after: Number, size: Number)`) \
                 iso(`field Root.Page(size: Number) => {{ later: fn(after: Number) => user {{ posts(after, size), more: fn(next: Number) => posts(next, size) }} }}`) \
                 iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        let later = loadable_step(plan.reference());
        assert_eq!(later.captured_variables, [PlanVariable(0)]);
        let user = nested_record_plan(db.reference(), CLIENT, later.plan_key())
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
                    .map(|index| ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(index))))
                    .to_vec()
            )
                .wrap_vec()
        );
        assert_eq!(
            loadable_step(set.steps.reference()).captured_variables,
            [PlanVariable(0)]
        );
    }

    #[test]
    fn a_loadable_captures_the_variables_in_the_arms_of_its_match() {
        let literal = "fn(size: Number) => Page(size)";
        let db = page_db(
            format!(
                "iso(`entity User`) iso(`field Root.user to Option<User>`) iso(`field User.posts(size: Number)`) \
                 iso(`field Root.Page(size: Number) => {{ fn() => match user {{ Some => {{ posts(size) }}, None => {{}} }} }}`) \
                 iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        assert_eq!(
            loadable_step(plan.reference()).captured_variables,
            [PlanVariable(0)]
        );
    }

    #[test]
    fn a_loaded_set_captures_the_variables_in_it() {
        let literal = "fn(size: Number) => Page(size)";
        let db = page_db(
            format!(
                "iso(`field Root.terms(after: Number, size: Number)`) \
                 iso(`field Root.Page(size: Number) => {{ later: fn(after: Number) => {{ terms(after, size) }} }}`) \
                 iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        assert_eq!(
            loadable_step(plan.reference()).captured_variables,
            [PlanVariable(0)]
        );
    }

    /// Each value that `step` captures, and its position in the plan of `step`.
    fn captured(step: &LoadableStep) -> Vec<(SelectableKey, ValueIndex)> {
        step.captured_values()
            .iter()
            .map(|(value, index)| (value.field, index.dereference()))
            .collect()
    }

    fn plan_of_fn<'db>(
        db: &'db IsographDb<TestProfile>,
        step: &LoadableStep,
    ) -> &'db ExecutionPlan {
        nested_record_plan(db, CLIENT, step.plan_key())
            .clone_err()
            .expect("the plan of the fixture's `fn` derives")
            .steps
            .reference()
    }

    #[test]
    fn a_fn_captures_the_value_of_a_field_and_constructs_the_others() {
        let db = page_db(
            "iso(`field Root.name`) iso(`field Root.funFact`) \
             iso(`field Root.Page => { load: fn() => { name, funFact }, name }`)",
        );
        let plan = page_plan_in(db.reference());
        let load = loadable_step(plan.reference());
        assert_eq!(captured(load), [(key("Root", "name"), ValueIndex(0))]);
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("load", 1), select("name", 0)]).wrap_some()
        );
        assert_eq!(
            plan_of_fn(db.reference(), load).0,
            [
                PlanStep::Field(opaque(key("Root", "funFact"), NO_DIRECTIVE, None)),
                PlanStep::SelectionSet(positions(vec![select("funFact", 1), select("name", 0)])),
            ]
        );
    }

    #[test]
    fn the_step_of_a_fn_that_captures_nothing_does_not_move() {
        let plan = page_plan(
            "iso(`field Root.name`) iso(`field Root.funFact`) \
             iso(`field Root.Page => { load: fn() => funFact, name }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            plan.0[0],
            PlanStep::Loadable(loadable_step(plan.reference()).clone())
        );
    }

    #[test]
    fn a_fn_captures_a_value_only_with_equal_arguments() {
        let literal = "fn(a: Number, b: Number) => Page(a, b)";
        let db = page_db(
            format!(
                "iso(`field Root.at(i: Number)`) \
                 iso(`field Root.Page(a: Number, b: Number) => {{ \
                    a: at(a), b: at(b), one: at(1), \
                    load: fn(p: Number) => {{ b: at(b), one: at(1), p: at(p), two: at(2) }} \
                 }}`) iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        let load = loadable_step(plan.reference());
        assert_eq!(load.captured_variables, [PlanVariable(1)]);
        let at = key("Root", "at");
        assert_eq!(captured(load), [(at, ValueIndex(1)), (at, ValueIndex(2))]);
        assert_eq!(
            fields_and_arguments(plan_of_fn(db.reference(), load)),
            [
                (
                    at,
                    ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(1))).wrap_vec()
                ),
                (at, number("2").wrap_vec()),
            ]
        );
    }

    #[test]
    fn a_fn_captures_a_value_only_with_an_equal_selection_set() {
        let literal = "fn(a: Number, b: Number) => Page(a, b)";
        let db = page_db(
            format!(
                "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.at(i: Number)`) \
                 iso(`field Root.Page(a: Number, b: Number) => {{ \
                    a: user {{ at(a) }}, b: user {{ at(b) }}, \
                    load: fn(p: Number) => {{ b: user {{ at(b) }}, p: user {{ at(p) }}, user }} \
                 }}`) iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        let load = loadable_step(plan.reference());
        let user = key("Root", "user");
        assert_eq!(captured(load), [(user, ValueIndex(1))]);
        let inside = plan_of_fn(db.reference(), load);
        assert_eq!(
            nested_under(db.reference(), step(inside, user)).selection_sets,
            [PlanReader::WholeRecord, field_reader(vec![select("at", 0)])]
        );
        assert_eq!(
            inside.0.last(),
            PlanStep::SelectionSet(positions(vec![
                select("b", 0),
                select("p", 2),
                select("user", 1)
            ]))
            .reference()
            .wrap_some()
        );
    }

    #[test]
    fn a_fn_captures_the_value_of_a_field_from_which_an_unwrap_removes_layers() {
        let db = page_db(
            "iso(`entity Pet`) iso(`field Root.pet to Cell<Pet>`) iso(`field Pet.name to Cell<String>`) \
             iso(`field Root.Page => Cell* { pet { name }, load: fn() => Cell* { pet { name } } }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            captured(loadable_step(plan.reference())),
            [(key("Root", "pet"), ValueIndex(0))]
        );
    }

    #[test]
    fn a_fn_captures_a_field_with_an_unwrap_in_its_braces_whatever_is_around_it() {
        let around_page = "Cell* { pet { later: Async* { name } }, load: fn() => pet { later: Async* { name } } }";
        let around_fn = "{ pet { later: Async* { name } }, load: fn() => Cell* { pet { later: Async* { name } } } }";
        let around_both = "Async* Cell* { pet { later: Async* { name } }, load: fn() => Cell* { pet { later: Async* { name } } } }";
        let in_list = "{ home { pets { pet { later: Async* { name } }, load: fn() => pet { later: Async* { name } } } } }";
        for (target, pages) in [
            ("Pet", vec![around_page, around_fn, in_list]),
            ("Array<Pet>", vec![around_page, around_fn]),
            ("Cell<Pet>", vec![around_both, in_list]),
        ] {
            for page in pages {
                let sources = format!(
                    "iso(`entity Pet`) iso(`struct Home {{ pets: Array<Pet> }}`) \
                     iso(`field Root.home to Home`) iso(`field<T> T.pet to {target}`) \
                     iso(`field<T> T.name to Async<String>`) iso(`field Root.Page => {page}`)"
                );
                let db = page_db(sources.as_str());
                let db = db.reference();
                let root = loadable_record_plan_key(db, CLIENT, loadable_text(PAGE)).clone_err();
                let plans = root
                    .and_then(|root| reached_plans(db, CLIENT, root.clone()).clone_err())
                    .expect("the fixture's plans derive");
                let captured = plans
                    .iter()
                    .flat_map(|plan| plan.steps(db, CLIENT).expect("the plan derives"))
                    .filter_map(|(step, _)| match step {
                        PlanStep::Loadable(step) => captured(step).wrap_some(),
                        PlanStep::Field(_)
                        | PlanStep::Variant(_)
                        | PlanStep::Layer(_)
                        | PlanStep::SelectionSet(_) => None,
                    })
                    .flatten()
                    .map(|(field, _)| field.selectable)
                    .collect::<Vec<_>>();
                assert_eq!(captured, ["pet"], "{target}: {page}");
            }
        }
    }

    #[test]
    fn braces_on_a_cell_and_braces_on_the_value_in_it_share_the_step_of_the_field() {
        let db = page_db(
            "iso(`entity Pet`) iso(`field Root.pet to Cell<Pet>`) iso(`field Pet.name`) \
             iso(`field<T> T.copy to T`) \
             iso(`field Root.Page => { whole: pet, pet { copy }, inside: Cell* { pet { name } } }`)",
        );
        let plan = page_plan_in(db.reference());
        let pet = key("Root", "pet");
        assert_eq!(
            fields(plan.reference())
                .filter(|field| *field == pet)
                .count(),
            1
        );
        assert_eq!(
            nested_under(db.reference(), step(plan.reference(), pet)).selection_sets,
            [
                PlanReader::WholeRecord,
                field_reader(vec![select("copy", 1)]),
                PlanReader::Layer(ValueIndex(0)),
            ]
        );
    }

    #[test]
    fn a_declaration_has_what_the_selection_sets_inside_it_remove() {
        let plan = page_plan(
            "iso(`field Root.weight to Async<Number>`) \
             iso(`field Root.Page => { later: Async* { weight } }`)",
        )
        .expect("the fixture's plan derives");
        let weight = PlanLayers::Removed(RemovedLayer {
            removed_by: UnwrapPosition {
                unwrapped: 0,
                index: 0,
            },
            payload: None,
        });
        let object = PlanLayers::Object(BTreeMap::from([(
            "weight".intern().to(),
            weight.wrap_some(),
        )]));
        let later = PlanLayers::Unwrapped(UnwrappedLayers {
            unwraps: LayerType::Enum(EnumLayerType {
                entity: "Async".intern().to(),
                variant: "Ready".intern().to(),
                promise_variant: "Pending".intern().to::<VariantName>().wrap_some(),
            })
            .wrap_vec(),
            payload: object.boxed().wrap_some(),
        });
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            PlanData {
                layers: PlanLayers::Object(BTreeMap::from([(
                    "later".intern().to(),
                    later.wrap_some()
                )]))
                .wrap_some(),
                ..selections(vec![select("later", 1)])
            }
            .wrap_some()
        );
    }

    #[test]
    fn a_fn_in_a_fn_captures_only_what_the_outer_one_captured_or_constructed() {
        let db = page_db(
            "iso(`field Root.name`) iso(`field Root.email`) iso(`field Root.funFact`) \
             iso(`field Root.Page => { funFact, name, \
                outer: fn() => { email, inner: fn() => { email, name, funFact }, name } }`)",
        );
        let plan = page_plan_in(db.reference());
        let outer = loadable_step(plan.reference());
        assert_eq!(captured(outer), [(key("Root", "name"), ValueIndex(1))]);
        let inner = loadable_step(plan_of_fn(db.reference(), outer));
        assert_eq!(
            captured(inner),
            [
                (key("Root", "email"), ValueIndex(1)),
                (key("Root", "name"), ValueIndex(0))
            ]
        );
    }

    #[test]
    fn a_fn_does_not_capture_a_field_that_reads_it() {
        for (card, constructed) in [
            (
                "iso(`field Root.Card => { load: fn() => { Card, name }, name }`)",
                ["Card"].as_slice(),
            ),
            (
                "iso(`field Root.Card => { inner: { load: fn() => { Card, name } }, name }`)",
                &["Card"],
            ),
            (
                "iso(`field Root.Card => { Inner, name }`) \
                 iso(`field Root.Inner => { load: fn() => { Card, name } }`)",
                &["Inner", "Card"],
            ),
        ] {
            let db = page_db(
                format!("iso(`field Root.name`) {card} iso(`field Root.Page => {{ Card }}`)")
                    .as_str(),
            );
            let plan = page_plan_in(db.reference());
            let load = loadable_step(plan.reference());
            assert_eq!(captured(load), [(key("Root", "name"), ValueIndex(0))]);
            assert_eq!(plan.0[1], PlanStep::Loadable(load.clone()));
            let inside = plan_of_fn(db.reference(), load);
            assert_eq!(
                fields(inside).collect::<Vec<_>>(),
                constructed
                    .iter()
                    .map(|name| key("Root", name))
                    .collect::<Vec<_>>()
            );
            assert_eq!(
                loadable_step(inside).plan_key(),
                load.plan_key(),
                "the `fn` in the `fn` has the same plan"
            );
        }
    }

    #[test]
    fn only_the_first_of_two_fns_captures_the_field_that_reads_the_other_one() {
        let db = page_db(
            "iso(`field Root.A => { f: fn() => { B } }`) iso(`field Root.B => { g: fn() => { A } }`) \
             iso(`field Root.Page => { A, B }`)",
        );
        let plan = page_plan_in(db.reference());
        let [
            PlanStep::Loadable(g),
            PlanStep::Field(b),
            PlanStep::Loadable(f),
            PlanStep::Field(a),
            PlanStep::Field(_),
        ] = plan.0.as_slice()
        else {
            panic!("`f` captures `B`, and `B` reads `g`: {plan:?}");
        };
        assert_eq!((b.field, a.field), (key("Root", "B"), key("Root", "A")));
        assert_eq!(captured(f), [(key("Root", "B"), ValueIndex(1))]);
        assert_eq!(captured(g), []);
    }

    #[test]
    fn two_fns_share_a_plan_if_they_capture_the_same_at_different_positions() {
        let db = page_db(
            "iso(`entity User`) iso(`field User.email`) iso(`field User.name`) iso(`field User.zip`) \
             iso(`field Root.a to User`) iso(`field Root.b to User`) iso(`field Root.c to User`) \
             iso(`field Root.Page => { \
                a { name, x: fn() => { name, zip } }, \
                b { email, name, x: fn() => { name, zip } }, \
                c { x: fn() => { name, zip } } \
             }`)",
        );
        let plan = page_plan_in(db.reference());
        let [a, b, c] = ["a", "b", "c"].map(|field| {
            loadable_step(
                nested_under(db.reference(), step(plan.reference(), key("Root", field)))
                    .steps
                    .reference(),
            )
        });
        let name = key("User", "name");
        assert_eq!(captured(a), [(name, ValueIndex(0))]);
        assert_eq!(captured(b), [(name, ValueIndex(1))]);
        assert_eq!(a.plan_key(), b.plan_key());
        assert_eq!(a.selection, c.selection);
        assert_ne!(a.plan_key(), c.plan_key());
    }

    #[test]
    fn a_selection_set_compares_the_arguments_that_the_enclosing_field_received() {
        let plan = page_plan(
            "iso(`field Root.user(id: Number)`) iso(`field Root.Card(id: Number) => { a: { user(id) }, b: { user(1) } }`) iso(`field Root.Page => { one: Card(1), two: Card(2) }`)",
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
            "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.name`) iso(`field Root.Page => { x: user { a: { name } }, y: user { b: { name } } }`)",
        );
        let plan = page_plan_in(db.reference());
        let record_plan = nested_under(db.reference(), step(plan.reference(), key("Root", "user")));
        assert_eq!(
            record_plan.steps.0,
            vec![
                PlanStep::Field(opaque(key("User", "name"), NO_DIRECTIVE, None)),
                PlanStep::SelectionSet(positions(vec![select("name", 0)])),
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
            "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.bestFriend to User`) iso(`field User.Card => { bestFriend { Card } }`) iso(`field Root.Page => { user { Card } }`)",
        );
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Root", "user"));
        let best_friend = step(
            nested_under(db.reference(), user).steps.reference(),
            key("User", "bestFriend"),
        );
        assert_eq!(nested_key(best_friend), nested_key(user));
    }

    fn fields_and_arguments(
        plan: &ExecutionPlan,
    ) -> Vec<(SelectableKey, Vec<ArgumentValue<LocalOrGlobal>>)> {
        plan.0
            .iter()
            .filter_map(field_step)
            .map(|(field, step)| (field, step.arguments.clone()))
            .collect::<Vec<_>>()
    }

    #[test]
    fn selections_of_one_field_are_one_step_for_each_distinct_list_of_arguments() {
        let plan = page_plan(
            "iso(`entity User`) iso(`field Root.user(id: Number) to User`) iso(`field Root.Page => { a: user(1), b: user(1), c: user(2) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            vec![
                (key("Root", "user"), number("1").wrap_vec()),
                (key("Root", "user"), number("2").wrap_vec()),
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
            "iso(`field Root.leaf(c: Number)`) iso(`field Root.Inner(b: Number) => { leaf(b) }`) iso(`field Root.Outer(a: Number) => { Inner(a) }`) iso(`field Root.Page => { Outer(7) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            vec![
                (key("Root", "leaf"), number("7").wrap_vec()),
                (key("Root", "Inner"), number("7").wrap_vec()),
                (key("Root", "Outer"), number("7").wrap_vec()),
                (key("Root", "Page"), vec![]),
            ]
        );
    }

    #[test]
    fn the_field_of_a_loadable_receives_the_arguments_that_the_literal_writes() {
        let literal = "fn(x: Number, y: Number) => Page(y, x, x, 7)";
        let field = "iso(`field Root.Page(a: Number, b: Number, c: Number, d: Number)`)";
        let db = page_db(format!("{field} iso(`{literal}`)").as_str());
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            (
                key("Root", "Page"),
                vec![
                    ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(1))),
                    ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(0))),
                    ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(0))),
                    number("7"),
                ]
            )
                .wrap_vec()
        );
    }

    #[test]
    fn the_last_step_of_a_loaded_set_is_the_object_of_the_set() {
        let literal = "fn() => { b, a, details: { a } }";
        let db =
            page_db(format!("iso(`field Root.a`) iso(`field Root.b`) iso(`{literal}`)").as_str());
        assert_eq!(
            plan_of(db.reference(), literal),
            ExecutionPlan(vec![
                PlanStep::Field(opaque(key("Root", "a"), NO_DIRECTIVE, None)),
                PlanStep::Field(opaque(key("Root", "b"), NO_DIRECTIVE, None)),
                PlanStep::SelectionSet(positions(vec![select("a", 0)])),
                PlanStep::SelectionSet(positions(vec![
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
        let literal = "fn() => {}";
        let db = page_db(format!("iso(`{literal}`)").as_str());
        assert_eq!(
            plan_of(db.reference(), literal),
            ExecutionPlan(PlanStep::SelectionSet(positions(vec![])).wrap_vec()).wrap_ok()
        );
    }

    #[test]
    fn a_selection_in_the_braces_of_a_loadable_receives_its_parameters() {
        let literal = "fn(n: Number) => user { friend(n) }";
        let db = page_db(
            format!(
                "iso(`entity User`) iso(`field Root.user to User`) iso(`field User.friend(n: Number)`) iso(`{literal}`)"
            )
            .as_str(),
        );
        let plan = plan_of(db.reference(), literal).expect("the fixture's plan derives");
        let nested = nested_under(db.reference(), step(plan.reference(), key("Root", "user")));
        assert_eq!(
            fields_and_arguments(nested.steps.reference()),
            (
                key("User", "friend"),
                ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(0))).wrap_vec()
            )
                .wrap_vec()
        );
    }

    #[test]
    fn a_variable_that_the_field_does_not_declare_is_an_error() {
        assert_eq!(
            page_plan(
                "iso(`entity User`) iso(`field Root.user(id: Number) to User`) iso(`field Root.Page => { user(missing) }`)",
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
                "iso(`entity User`) iso(`field Root.user(42: Number) to User`) iso(`field Root.Page => { user(1) }`)",
            ),
            message(
                "A selection in the declaration of `Root.Page` passes arguments that have an error."
            )
            .wrap_err()
        );
    }

    #[test]
    fn a_broken_field_the_loadable_does_not_reach_does_not_fail_the_plan() {
        let unreached = [
            "iso(`field Root.Other @updatable`)",
            "iso(`field Root.Other => { nope }`)",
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
             iso(`field Root.Page => { a: user { name }, b: other, c: user { email } }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            step(plan.reference(), key("Root", "Page")).data,
            selections(vec![select("a", 1), select("b", 2), select("c", 0)]).wrap_some()
        );
    }

    fn plan_of_user_after_an_edit(before: &str, after: &str) -> Result<NestedPlan, String> {
        let mut db = db_with(&[
            ("src/user.ts", before),
            (
                "src/page.ts",
                "iso(`entity User`) iso(`field User.Card => { name }`) \
                iso(`field Root.user to User`) iso(`field Root.Page => { user { name, Card } }`)",
            ),
        ]);
        let plan = page_plan_in(db.reference());
        let user = nested_key(step(plan.reference(), key("Root", "user"))).clone();
        db.insert_disk_file(source_path("src/user.ts"), after.to_owned());
        nested_record_plan(db.reference(), CLIENT, user.to())
            .clone()
            .map_err(|error| error.message.to_string())
    }

    #[test]
    fn a_record_plan_key_from_before_a_field_gets_a_target_has_a_plan() {
        let name = key("User", "name");
        assert_eq!(
            plan_of_user_after_an_edit(
                "iso(`field User.name`)",
                "iso(`field User.name to String`)"
            ),
            nested(
                vec![
                    to(
                        name,
                        NO_DIRECTIVE,
                        None,
                        RecordPlanKey::new(
                            IsographDb::<TestProfile>::default().reference(),
                            BTreeSet::from([None]),
                        ),
                    ),
                    opaque(
                        key("User", "Card"),
                        NO_DIRECTIVE,
                        selections(vec![select("name", 0)]).wrap_some(),
                    ),
                    opaque(name, NO_DIRECTIVE, None),
                ],
                field_reader(vec![select("Card", 1), select("name", 2)]).wrap_vec(),
            )
            .wrap_ok()
        );
    }

    #[test]
    fn a_record_plan_key_from_before_a_field_is_removed_has_an_error() {
        assert_eq!(
            plan_of_user_after_an_edit("iso(`field User.name`)", ""),
            message("Field `User.name` is not defined.").wrap_err()
        );
    }

    #[test]
    fn a_record_plan_key_from_before_an_edit_keeps_the_targets_of_its_selections() {
        let mut db = db_with(&[
            ("src/user.ts", "iso(`field User.name to String`)"),
            (
                "src/page.ts",
                "iso(`entity User`) iso(`field User.Card => { name }`) \
                iso(`field Root.user to User`) iso(`field Root.Page => { user { name {}, Card } }`)",
            ),
        ]);
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Root", "user"));
        db.insert_disk_file(
            source_path("src/user.ts"),
            "iso(`field User.name`)".to_owned(),
        );
        let name = key("User", "name");
        let empty = record_plan_key(db.reference(), &[&empty_reader()]);
        assert_eq!(
            nested_under(db.reference(), user),
            nested(
                vec![
                    opaque(name, NO_DIRECTIVE, None),
                    opaque(
                        key("User", "Card"),
                        NO_DIRECTIVE,
                        selections(vec![select("name", 0)]).wrap_some(),
                    ),
                    to(name, NO_DIRECTIVE, None, empty),
                ],
                field_reader(vec![select("Card", 1), select("name", 2)]).wrap_vec(),
            )
            .reference()
        );
    }

    #[test]
    fn a_loadable_on_a_field_declared_with_to_selects_it_without_a_selection_set() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity User`) iso(`field Root.user to User`) iso(`fn() => user`)",
        )]);
        let user = key("Root", "user");
        let plan = plan_of(db.reference(), "fn() => user").expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), user).target,
            ExecutionPlanStepTarget::To(whole_record())
        );
    }

    #[test]
    fn a_loadable_on_a_field_declared_without_to_has_an_opaque_last_step() {
        let plan = page_plan("iso(`field Root.Page`)").expect("the fixture's plan derives");
        assert_eq!(
            plan.0
                .last()
                .and_then(field_step)
                .map(|(field, step)| (field, step.target.clone())),
            (key("Root", "Page"), ExecutionPlanStepTarget::Opaque).wrap_some()
        );
    }

    #[test]
    fn a_plan_that_reaches_itself_is_a_cycle_after_the_plan_of_the_fn() {
        let literal = "fn() => List";
        let db = db_with(&[(
            "src/a.ts",
            "iso(`field Root.friend to Root`) iso(`field Root.List => { friend { value: List } }`) iso(`fn() => List`)",
        )]);
        let nested = loadable_record_plan_key(db.reference(), CLIENT, loadable_text(literal))
            .clone()
            .and_then(|root| reached_plans(db.reference(), CLIENT, root).clone_err())
            .expect("the fixture's plans derive")
            .iter()
            .map(|plan| plan.nested.as_slice())
            .collect::<Vec<_>>();
        assert_eq!(nested, [[PlanIndex(1).wrap_some(), None]; 2]);
    }

    #[test]
    fn a_loadable_on_a_field_that_is_not_defined_is_a_lookup_error() {
        assert_eq!(
            page_plan(""),
            message("Field `Root.Page` is not defined.").wrap_err()
        );
    }
}
