use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName, SelectableName,
    SelectionName, VariableName,
};
use indexmap::{IndexMap, IndexSet};
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::directive_set::field_directive_set;
use crate::field_declaration::{
    ArgumentDefinition, ArgumentValue, PlanVariable, ReaderSelection, ReaderSelectionSet,
    field_argument_definitions, selectable_reader_selection_set,
};
use crate::schema::{declared_field_keys, entrypoint_keys, selectable_kind, selection_set_target};
use crate::validation::{ArgumentCountError, SelectableKey};
use crate::variable_type::{
    NonNullVariableType, VariableType, print_variable_type, variable_type_satisfies,
};
use crate::{
    ClientId, CompilationProfile, IsographDb, SelectableDeclarationDirectiveSet, SelectableKind,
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
    /// The first entity that the type after `to` names.
    To(EntityName),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlan(pub Vec<ExecutionPlanStep>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    /// One value for each argument definition of `field`, in order.
    pub arguments: Vec<ArgumentValue<PlanVariable>>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}

/// The identity of a step in the plan of one record. The arguments are
/// borrowed from the composed selection set that selects the field.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct StepKey<'db> {
    field: SelectableKey,
    arguments: &'db [ArgumentValue<PlanVariable>],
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

/// The entity of a record and each distinct selection set that is read on the
/// record. Two steps with equal keys have the same record plan.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordPlanKey {
    pub entity: EntityName,
    /// Each once, in the order of `ReaderSelectionSet`'s `Ord`.
    pub nested_selection_sets: Vec<MemoRef<ReaderSelectionSet<PlanVariable>>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanSelectionSet>,
}

/// A map from the alias of each selection to the position of its value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelectionSet(pub BTreeMap<SelectionName, ValueIndex>);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ValueIndex(pub usize);

/// Returns the plan of `entrypoint entity.selectable`. The last value of the
/// plan is the value of the entrypoint's field.
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<ExecutionPlan> {
    let mut step_order = IndexMap::new();
    let arguments = entrypoint_arguments(db, client, entity, selectable).clone_err()?;
    insert_selection(
        db,
        client,
        &mut step_order,
        &mut Vec::new(),
        StepKey {
            field: SelectableKey { entity, selectable },
            arguments: arguments.as_slice(),
        },
        None,
    )?;
    let positions = ValuePositions::of(step_order.reference());
    steps(db, step_order, positions.reference()).wrap_ok()
}

/// Returns the arguments with which the plan of `entrypoint entity.selectable`
/// calls the entrypoint's field: the entrypoint's own arguments, in order.
#[memo]
pub fn entrypoint_arguments<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Vec<ArgumentValue<PlanVariable>>> {
    field_argument_definitions(db, client, entity, selectable)
        .clone_err()?
        .iter()
        .enumerate()
        .map(|(index, _)| ArgumentValue::Variable(PlanVariable(index)))
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// Returns the declaration selection set of `field entity.selectable` with
/// every variable, at any depth, replaced by the item of `arguments` at the
/// position of the variable's definition. `Err` when the declared type of a
/// variable does not fit the position that the variable fills in a
/// selection that the planner plans.
#[memo]
pub fn composed_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
    arguments: Vec<ArgumentValue<PlanVariable>>,
) -> DiagnosticResult<Option<ReaderSelectionSet<PlanVariable>>> {
    let field = SelectableKey { entity, selectable };
    let definitions = field_argument_definitions(db, client, entity, selectable).clone_err()?;
    let composition = Composition {
        db,
        client,
        field,
        received: definitions
            .iter()
            .zip(arguments.iter())
            .map(|(definition, value)| {
                (
                    definition.name,
                    Received {
                        type_: definition.type_.reference(),
                        value,
                    },
                )
            })
            .collect(),
    };
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()?
        .as_ref()
        .map(|selection_set| {
            compose_selection_set(
                composition.reference(),
                VariableCheck::On(entity),
                selection_set,
            )
        })
        .transpose()
        .map_err(|error| match error {
            ComposeError::UndeclaredVariable(variable) => Diagnostic::new(
                format!("`{field}` uses the variable `{variable}`, which it does not declare."),
                None,
            ),
            ComposeError::VariableTypeMismatch(mismatch) => {
                Diagnostic::new(mismatch.to_string(), None)
            }
            ComposeError::Lookup(diagnostic) => diagnostic,
        })
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` passes the variable `{variable}`, of type `{}`, to `{selected}` at a position of type `{}`.",
    print_variable_type(.variable_type),
    print_variable_type(.expected)
)]
struct VariableTypeMismatch {
    field: SelectableKey,
    variable: VariableName,
    variable_type: VariableType,
    selected: SelectableKey,
    expected: VariableType,
}

enum ComposeError {
    UndeclaredVariable(VariableName),
    VariableTypeMismatch(Box<VariableTypeMismatch>),
    /// The declaration of a selected field did not derive.
    Lookup(Diagnostic),
}

/// The field whose declaration selection set is composed, and the value and
/// declared type of each of its variables.
struct Composition<'a, TProfile: CompilationProfile> {
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    received: BTreeMap<VariableName, Received<'a>>,
}

struct Received<'a> {
    type_: &'a VariableType,
    value: &'a ArgumentValue<PlanVariable>,
}

/// Whether the variables that the selections of a selection set pass are
/// compared with the types of the positions that they fill.
#[derive(Clone, Copy)]
enum VariableCheck {
    /// The selection set is on this entity.
    On(EntityName),
    /// The selection set passes no variable, or it is under a field without
    /// `to` and the planner reads none of its selections.
    Skipped,
}

fn compose_selection_set<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    check: VariableCheck,
    selection_set: &ReaderSelectionSet<VariableName>,
) -> Result<ReaderSelectionSet<PlanVariable>, ComposeError> {
    selection_set
        .0
        .iter()
        .map(|(alias, selection)| {
            (
                alias.dereference(),
                compose_selection(composition, check, selection)?,
            )
                .wrap_ok()
        })
        .collect::<Result<BTreeMap<_, _>, _>>()
        .map(ReaderSelectionSet)
}

fn compose_selection<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    check: VariableCheck,
    selection: &ReaderSelection<VariableName>,
) -> Result<ReaderSelection<PlanVariable>, ComposeError> {
    let db = composition.db;
    let client = composition.client;
    let selected = match check {
        VariableCheck::On(entity) => SelectableKey {
            entity,
            selectable: selection.name,
        }
        .wrap_some(),
        VariableCheck::Skipped => None,
    };
    let callee = selected
        .filter(|_| {
            selection
                .arguments
                .iter()
                .find_map(first_variable)
                .is_some()
        })
        .map(|selected| {
            field_argument_definitions(db, client, selected.entity, selected.selectable)
                .clone_err()
                .map(|definitions| Callee {
                    selected,
                    definitions: definitions.as_slice(),
                })
        })
        .transpose()
        .map_err(ComposeError::Lookup)?;
    let nested_check = match (selected, selection.selection_set.as_ref()) {
        (Some(selected), Some(nested)) if selection_set_first_variable(nested).is_some() => {
            match declared_field(db, client, selected.entity, selected.selectable)
                .clone_err()
                .map_err(ComposeError::Lookup)?
                .target
            {
                DeclaredFieldTarget::Opaque => VariableCheck::Skipped,
                DeclaredFieldTarget::To(target) => VariableCheck::On(target),
            }
        }
        (Some(_) | None, Some(_) | None) => VariableCheck::Skipped,
    };
    ReaderSelection {
        name: selection.name,
        arguments: selection
            .arguments
            .iter()
            .enumerate()
            .map(|(position, argument)| {
                let expected = callee.and_then(|callee| callee.expected(position));
                compose_value(composition, argument, expected)
            })
            .collect::<Result<Vec<_>, _>>()?,
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| compose_selection_set(composition, nested_check, nested))
            .transpose()?,
    }
    .wrap_ok()
}

/// The first variable that a selection of `selection_set` passes, at any
/// depth.
fn selection_set_first_variable(
    selection_set: &ReaderSelectionSet<VariableName>,
) -> Option<VariableName> {
    selection_set.0.values().find_map(|selection| {
        selection
            .arguments
            .iter()
            .find_map(first_variable)
            .or_else(|| {
                selection
                    .selection_set
                    .as_ref()
                    .and_then(selection_set_first_variable)
            })
    })
}

/// A field that a selection passes a variable to, and its argument
/// definitions.
#[derive(Clone, Copy)]
struct Callee<'a> {
    selected: SelectableKey,
    definitions: &'a [ArgumentDefinition],
}

impl<'a> Callee<'a> {
    /// `None` when the field declares no argument at `position`.
    fn expected(self, position: usize) -> Option<Expected<'a>> {
        Expected {
            selected: self.selected,
            type_: self.definitions.get(position)?.type_.reference(),
        }
        .wrap_some()
    }
}

/// The type of the position that a value fills in the arguments of a
/// selection of `selected`.
#[derive(Clone, Copy)]
struct Expected<'a> {
    selected: SelectableKey,
    type_: &'a VariableType,
}

fn compose_value<TProfile: CompilationProfile>(
    composition: &Composition<'_, TProfile>,
    value: &ArgumentValue<VariableName>,
    expected: Option<Expected<'_>>,
) -> Result<ArgumentValue<PlanVariable>, ComposeError> {
    match value {
        ArgumentValue::Variable(name) => {
            let received = composition
                .received
                .get(name)
                .ok_or(ComposeError::UndeclaredVariable(name.dereference()))?;
            if let Some(expected) = expected
                && !variable_type_satisfies(received.type_, expected.type_)
            {
                return ComposeError::VariableTypeMismatch(
                    VariableTypeMismatch {
                        field: composition.field,
                        variable: name.dereference(),
                        variable_type: received.type_.clone(),
                        selected: expected.selected,
                        expected: expected.type_.clone(),
                    }
                    .boxed(),
                )
                .wrap_err();
            }
            ArgumentValue::clone(received.value)
        }
        ArgumentValue::String(string) => ArgumentValue::String(string.dereference()),
        ArgumentValue::Integer(integer) => ArgumentValue::Integer(integer.dereference()),
        ArgumentValue::Boolean(boolean) => ArgumentValue::Boolean(boolean.dereference()),
        ArgumentValue::Null => ArgumentValue::Null,
        ArgumentValue::Object(entries) => ArgumentValue::Object(
            entries
                .iter()
                .map(|(key, entry)| {
                    (key.dereference(), compose_value(composition, entry, None)?).wrap_ok()
                })
                .collect::<Result<BTreeMap<_, _>, _>>()?,
        ),
        ArgumentValue::List(items) => {
            let item_expected = expected.and_then(|expected| match expected.type_ {
                VariableType::NonNull(NonNullVariableType::List(item_type))
                | VariableType::Nullable(NonNullVariableType::List(item_type)) => Expected {
                    selected: expected.selected,
                    type_: item_type,
                }
                .wrap_some(),
                VariableType::NonNull(NonNullVariableType::Named(_))
                | VariableType::Nullable(NonNullVariableType::Named(_)) => None,
            });
            ArgumentValue::List(
                items
                    .iter()
                    .map(|item| compose_value(composition, item, item_expected))
                    .collect::<Result<Vec<_>, _>>()?,
            )
        }
    }
    .wrap_ok()
}

/// Inserts `key` into `step_order` after the fields that its declaration
/// selection set selects, so that their steps run first. When `step_order`
/// already has `key`, adds this selection to its entry.
///
/// `entered` holds the fields whose declaration selection sets the walk of
/// this record is inside of, outermost first. Each of them selects the next
/// one on the same record. A selection of a field that `entered` holds is
/// `Err`, because that field needs its own value on the same record.
fn insert_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<StepKey<'db>, StepField<'db>>,
    entered: &mut Vec<SelectableKey>,
    key: StepKey<'db>,
    nested_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
) -> DiagnosticResult<()> {
    if let Some(field) = step_order.get_mut(key.reference()) {
        field.selected.add_selection(nested_selection_set);
        return ().wrap_ok();
    }
    let field = key.field;
    if let Some(position) = entered
        .iter()
        .position(|entered| entered == field.reference())
    {
        let path = std::iter::once(" selects")
            .chain(std::iter::repeat(", which selects"))
            .zip(
                entered
                    .iter()
                    .skip(position + 1)
                    .chain(std::iter::once(field.reference())),
            )
            .map(|(verb, selected)| format!("{verb} `{selected}`"))
            .collect::<String>();
        return Diagnostic::new(
            format!("`{field}` selects itself on the same record: `{field}`{path}."),
            None,
        )
        .wrap_err();
    }
    let declared = declared_field(db, client, field.entity, field.selectable)
        .clone_err()?
        .dereference();
    let declaration_selection_set = composed_selection_set(
        db,
        client,
        field.entity,
        field.selectable,
        key.arguments.to_vec(),
    )
    .clone_err()?
    .as_ref();
    if let Some(declaration_selection_set) = declaration_selection_set {
        entered.push(field);
        insert_selection_set(
            db,
            client,
            step_order,
            entered,
            field.entity,
            declaration_selection_set,
        )?;
        entered.pop();
    }
    step_order.insert(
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
/// when the field is not defined exactly once, when the type after `to` did not
/// parse, or when the directive list is not a directive set.
#[memo]
pub fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<DeclaredField> {
    let field = EntityNameAndSelectableName {
        parent_entity_name: entity,
        selectable_name: selectable,
    };
    let target = match selectable_kind(db, client, entity, selectable)
        .clone_err()?
        .dereference()
    {
        SelectableKind::Opaque => DeclaredFieldTarget::Opaque,
        SelectableKind::To(target) => DeclaredFieldTarget::To(
            target.map_err(|error| Diagnostic::new(error.to_string(), None))?,
        ),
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

/// Inserts each selection of `selection_set`, a selection set on `entity`, into
/// `step_order` in order.
fn insert_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<StepKey<'db>, StepField<'db>>,
    entered: &mut Vec<SelectableKey>,
    entity: EntityName,
    selection_set: &'db ReaderSelectionSet<PlanVariable>,
) -> DiagnosticResult<()> {
    selection_set.0.values().try_for_each(|selection| {
        let key = SelectableKey {
            entity,
            selectable: selection.name,
        };
        let declared = field_argument_definitions(db, client, key.entity, key.selectable)
            .clone_err()?
            .len();
        let passed = selection.arguments.len();
        if passed != declared {
            return Diagnostic::new(
                ArgumentCountError {
                    field: key,
                    declared,
                    passed,
                }
                .to_string(),
                None,
            )
            .wrap_err();
        }
        insert_selection(
            db,
            client,
            step_order,
            entered,
            StepKey {
                field: key,
                arguments: selection.arguments.as_slice(),
            },
            selection.selection_set.as_ref(),
        )
    })
}

fn steps<'db, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step_order: IndexMap<StepKey<'db>, StepField<'db>>,
    positions: &ValuePositions<'db>,
) -> ExecutionPlan {
    ExecutionPlan(
        step_order
            .into_iter()
            .map(|(key, field)| ExecutionPlanStep {
                field: key.field,
                arguments: key.arguments.to_vec(),
                directive_set: field.directive_set,
                data: field
                    .declaration_selection_set
                    .map(|declaration_selection_set| {
                        positions.plan_selection_set(key.field.entity, declaration_selection_set)
                    }),
                target: step_target(db, field.selected),
            })
            .collect::<Vec<_>>(),
    )
}

fn step_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    selected: Selected<'_>,
) -> ExecutionPlanStepTarget {
    match selected {
        Selected::Opaque => ExecutionPlanStepTarget::Opaque,
        Selected::To(to) => ExecutionPlanStepTarget::To(to_step(db, to)),
    }
}

fn to_step<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, to: ToSelected<'_>) -> ToStep {
    let nested = if to.nested_selection_sets.is_empty() {
        None
    } else {
        RecordPlanKey {
            entity: to.target,
            nested_selection_sets: to
                .nested_selection_sets
                .iter()
                .map(|nested_selection_set| {
                    pico::intern_ref(db, nested_selection_set.dereference())
                })
                .collect::<Vec<_>>(),
        }
        .wrap_some()
    };
    ToStep {
        selected_without_selection_set: to.selected_without_selection_set,
        nested,
    }
}

/// Returns the plan for one record of the entity of `key`, and each selection
/// set of `key` with its selections converted to indices into the values of
/// that plan.
#[memo]
pub fn nested_record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: RecordPlanKey,
) -> DiagnosticResult<NestedPlan> {
    let nested_selection_sets = key
        .nested_selection_sets
        .iter()
        .map(|nested_selection_set| nested_selection_set.lookup(db))
        .collect::<Vec<_>>();
    let mut step_order = IndexMap::new();
    let mut entered = Vec::new();
    nested_selection_sets
        .iter()
        .copied()
        .try_for_each(|nested_selection_set| {
            insert_selection_set(
                db,
                client,
                &mut step_order,
                &mut entered,
                key.entity,
                nested_selection_set,
            )
        })?;
    let positions = ValuePositions::of(step_order.reference());
    NestedPlan {
        steps: steps(db, step_order, positions.reference()),
        selection_sets: nested_selection_sets
            .iter()
            .map(|nested_selection_set| {
                positions.plan_selection_set(key.entity, nested_selection_set)
            })
            .collect(),
    }
    .wrap_ok()
}

/// Returns the key of each record plan that the plan of an entrypoint of
/// `client` reaches, through any number of record plans. The keys have no
/// duplicates and are in the order in which they are first reached. Returns
/// `Err` when the plan of an entrypoint or a reached record plan is `Err`.
#[memo]
pub fn record_plan_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<RecordPlanKey>> {
    growing_argument_check(db, client)
        .as_ref()
        .map_err(|error| Diagnostic::new(error.to_string(), None))?;
    let mut keys = IndexSet::new();
    entrypoint_keys(db, client)
        .iter()
        .try_for_each(|entrypoint| {
            let plan =
                entrypoint_execution_plan(db, client, entrypoint.entity, entrypoint.selectable)
                    .clone_err()?;
            keys.extend(plan.nested_keys().cloned());
            ().wrap_ok::<Diagnostic>()
        })?;
    let mut planned = 0;
    while let Some(key) = keys.get_index(planned).cloned() {
        let record_plan = nested_record_plan(db, client, key).clone_err()?;
        keys.extend(record_plan.steps.nested_keys().cloned());
        planned += 1;
    }
    keys.into_iter().collect::<Vec<_>>().wrap_ok()
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "`{field}` reaches itself with a larger argument: `{field}` selects `{selected}` with `{variable}` inside a list or an object{}.",
    route_text(.route)
)]
pub struct GrowingArgumentError {
    pub field: SelectableKey,
    pub selected: SelectableKey,
    pub variable: VariableName,
    /// The fields after `selected` on the way back to `field`, which is the
    /// last one. The route is empty when `selected` is `field`.
    pub route: Vec<SelectableKey>,
}

fn route_text(route: &[SelectableKey]) -> String {
    route
        .iter()
        .map(|field| format!(", which selects `{field}`"))
        .collect::<String>()
}

/// A selection in the declaration of a field, at any depth.
struct FieldSelection {
    selected: SelectableKey,
    /// The first variable that an argument of the selection holds inside a
    /// list or an object.
    wrapped_variable: Option<VariableName>,
}

/// `Err` when the declaration of a field selects a field that reaches the
/// first field, with a variable inside a list or an object. Each level of
/// such a recursion passes a larger argument, so its record plans have no
/// end.
#[memo]
pub fn growing_argument_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<(), GrowingArgumentError> {
    let selections = declared_field_keys(db, client)
        .iter()
        .map(|field| {
            let mut selections = Vec::new();
            if let Ok(Some(selection_set)) =
                selectable_reader_selection_set(db, client, field.entity, field.selectable)
            {
                push_field_selections(db, client, field.entity, selection_set, &mut selections);
            }
            (field.dereference(), selections)
        })
        .collect::<BTreeMap<_, _>>();
    let growing = selections
        .iter()
        .flat_map(|(field, field_selections)| {
            field_selections
                .iter()
                .map(move |selection| (field, selection))
        })
        .find_map(|(field, selection)| {
            let variable = selection.wrapped_variable?;
            GrowingArgumentError {
                field: field.dereference(),
                selected: selection.selected,
                variable,
                route: route(
                    selections.reference(),
                    selection.selected,
                    field.dereference(),
                )?,
            }
            .wrap_some()
        });
    match growing {
        Some(error) => error.wrap_err(),
        None => ().wrap_ok(),
    }
}

/// Pushes one item for each selection of `selection_set`, a selection set on
/// `entity`, at any depth.
fn push_field_selections<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selection_set: &ReaderSelectionSet<VariableName>,
    selections: &mut Vec<FieldSelection>,
) {
    selection_set.0.values().for_each(|selection| {
        selections.push(FieldSelection {
            selected: SelectableKey {
                entity,
                selectable: selection.name,
            },
            wrapped_variable: wrapped_variable(selection.arguments.as_slice()),
        });
        if let Some(nested) = selection.selection_set.as_ref()
            && let Ok(target) = selection_set_target(db, client, entity, selection.name)
        {
            push_field_selections(db, client, target.dereference(), nested, selections);
        }
    });
}

/// The first variable that stands inside a list or an object of `arguments`.
/// A variable that is itself an argument is not inside one.
fn wrapped_variable(arguments: &[ArgumentValue<VariableName>]) -> Option<VariableName> {
    arguments.iter().find_map(|argument| match argument {
        ArgumentValue::Variable(_)
        | ArgumentValue::String(_)
        | ArgumentValue::Integer(_)
        | ArgumentValue::Boolean(_)
        | ArgumentValue::Null => None,
        ArgumentValue::Object(entries) => entries.values().find_map(first_variable),
        ArgumentValue::List(items) => items.iter().find_map(first_variable),
    })
}

/// The first variable of `value`, at any depth.
fn first_variable(value: &ArgumentValue<VariableName>) -> Option<VariableName> {
    match value {
        ArgumentValue::Variable(name) => name.dereference().wrap_some(),
        ArgumentValue::String(_)
        | ArgumentValue::Integer(_)
        | ArgumentValue::Boolean(_)
        | ArgumentValue::Null => None,
        ArgumentValue::Object(entries) => entries.values().find_map(first_variable),
        ArgumentValue::List(items) => items.iter().find_map(first_variable),
    }
}

/// The fields after `from` on a shortest chain of selections that leads from
/// `from` to `to`. The last one is `to`, and the list is empty when `from` is
/// `to`. `None` when no chain of selections leads to `to`.
fn route(
    selections: &BTreeMap<SelectableKey, Vec<FieldSelection>>,
    from: SelectableKey,
    to: SelectableKey,
) -> Option<Vec<SelectableKey>> {
    // Each field that the search reached, with the field whose declaration
    // selects it. `from` has no entry.
    let mut reached_from = BTreeMap::new();
    let mut queue = VecDeque::from([from]);
    while let Some(field) = queue.pop_front() {
        if field == to {
            let mut route =
                std::iter::successors(field.wrap_some(), |field| reached_from.get(field).copied())
                    .take_while(|field| field != from.reference())
                    .collect::<Vec<_>>();
            route.reverse();
            return route.wrap_some();
        }
        selections
            .get(field.reference())
            .into_iter()
            .flatten()
            .filter(|selection| selection.selected != from)
            .for_each(|selection| {
                if let Entry::Vacant(vacant) = reached_from.entry(selection.selected) {
                    vacant.insert(field);
                    queue.push_back(selection.selected);
                }
            });
    }
    None
}

impl ExecutionPlan {
    /// The key that each step of a field with a nested selection set holds, in
    /// step order.
    fn nested_keys(&self) -> impl Iterator<Item = &RecordPlanKey> {
        self.0
            .iter()
            .filter_map(|step| match step.target.reference() {
                ExecutionPlanStepTarget::Opaque => None,
                ExecutionPlanStepTarget::To(to) => to.nested.as_ref(),
            })
    }
}

struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    declaration_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    selected: Selected<'db>,
}

enum Selected<'db> {
    Opaque,
    To(ToSelected<'db>),
}

struct ToSelected<'db> {
    target: EntityName,
    selected_without_selection_set: bool,
    nested_selection_sets: BTreeSet<&'db ReaderSelectionSet<PlanVariable>>,
}

impl<'db> Selected<'db> {
    /// A selection set written under a field declared without `to` is not read.
    /// Such a selection reads the one value of the field.
    fn first_selection(
        target: DeclaredFieldTarget,
        nested_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    ) -> Self {
        match target {
            DeclaredFieldTarget::Opaque => Selected::Opaque,
            DeclaredFieldTarget::To(target) => Selected::To(ToSelected {
                target,
                selected_without_selection_set: nested_selection_set.is_none(),
                nested_selection_sets: nested_selection_set.into_iter().collect(),
            }),
        }
    }

    fn add_selection(
        &mut self,
        nested_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    ) {
        match self {
            Selected::Opaque => {}
            Selected::To(to) => to.add_selection(nested_selection_set),
        }
    }
}

impl<'db> ToSelected<'db> {
    fn add_selection(
        &mut self,
        nested_selection_set: Option<&'db ReaderSelectionSet<PlanVariable>>,
    ) {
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
    fn values(&self) -> impl Iterator<Item = Option<&'db ReaderSelectionSet<PlanVariable>>> + '_ {
        let without_selection_set = if self.selected_without_selection_set {
            None.wrap_some()
        } else {
            None
        };
        without_selection_set.into_iter().chain(
            self.nested_selection_sets
                .iter()
                .map(|nested_selection_set| nested_selection_set.dereference().wrap_some()),
        )
    }
}

/// The positions of the values that the step of one field appends.
enum FieldPositions<'db> {
    Opaque(ValueIndex),
    /// `None` is the key of the value of the field without a selection set.
    To(BTreeMap<Option<&'db ReaderSelectionSet<PlanVariable>>, ValueIndex>),
}

struct ValuePositions<'db>(BTreeMap<StepKey<'db>, FieldPositions<'db>>);

impl<'db> ValuePositions<'db> {
    fn of(step_order: &IndexMap<StepKey<'db>, StepField<'db>>) -> Self {
        ValuePositions(
            step_order
                .iter()
                .scan(0, |next, (key, field)| {
                    let first = next.dereference();
                    let positions = match field.selected.reference() {
                        Selected::Opaque => {
                            *next += 1;
                            FieldPositions::Opaque(ValueIndex(first))
                        }
                        Selected::To(to) => {
                            let positions = to
                                .values()
                                .enumerate()
                                .map(|(offset, nested_selection_set)| {
                                    (nested_selection_set, ValueIndex(first + offset))
                                })
                                .collect::<BTreeMap<_, _>>();
                            *next += positions.len();
                            FieldPositions::To(positions)
                        }
                    };
                    (key.dereference(), positions).wrap_some()
                })
                .collect(),
        )
    }

    /// Converts `selection_set` to value indices. `selection_set` must be a
    /// selection set on `entity` that the plan was built from.
    fn plan_selection_set(
        &self,
        entity: EntityName,
        selection_set: &'db ReaderSelectionSet<PlanVariable>,
    ) -> PlanSelectionSet {
        PlanSelectionSet(
            selection_set
                .0
                .iter()
                .map(|(alias, selection)| {
                    let key = StepKey {
                        field: SelectableKey {
                            entity,
                            selectable: selection.name,
                        },
                        arguments: selection.arguments.as_slice(),
                    };
                    let value_index = match self.0[key.reference()].reference() {
                        FieldPositions::Opaque(value_index) => value_index.dereference(),
                        FieldPositions::To(positions) => {
                            positions[selection.selection_set.as_ref().reference()]
                        }
                    };
                    (alias.dereference(), value_index)
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{
        Diagnostic, DiagnosticResult, EntityName, SelectableName, SelectionName,
    };
    use intern::string_key::Intern;
    use prelude::{ErrClone, Postfix};

    use super::{
        DeclaredField, DeclaredFieldTarget, ExecutionPlan, ExecutionPlanStep,
        ExecutionPlanStepTarget, NestedPlan, PlanSelectionSet, RecordPlanKey, ToStep, ValueIndex,
        composed_selection_set, declared_field, entrypoint_execution_plan, nested_record_plan,
        record_plan_keys,
    };
    use crate::field_declaration::{ArgumentValue, PlanVariable, ReaderSelectionSet};
    use crate::test_profile::{DEMO, DEMO_ENTRYPOINT, TestProfile};
    use crate::validation::SelectableKey;
    use crate::{
        ClientId, DisposableDirectiveParameters, DisposableDirectiveSet, EmptyDirectiveSet,
        FileMembership, IncludeFile, IsographDb, SelectableDeclarationDirectiveSet,
    };

    const CLIENT: ClientId = ClientId(1);

    const NO_DIRECTIVE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {});

    const DISPOSABLE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet {
            disposable: DisposableDirectiveParameters {},
        });

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (path, contents) in files {
            db.insert_disk_file(
                path.intern().to(),
                SOURCE_FILE,
                contents.dereference().to_owned(),
            );
        }
        db
    }

    fn key(entity: &str, selectable: &str) -> SelectableKey {
        SelectableKey {
            entity: entity.intern().to::<EntityName>(),
            selectable: selectable.intern().to::<SelectableName>(),
        }
    }

    fn plan_of(
        db: &IsographDb<TestProfile>,
        entrypoint: SelectableKey,
    ) -> DiagnosticResult<ExecutionPlan> {
        entrypoint_execution_plan(db, CLIENT, entrypoint.entity, entrypoint.selectable)
            .clone_err()
            .cloned()
    }

    fn page_db(sources: &str) -> IsographDb<TestProfile> {
        db_with(&[("src/a.ts", sources)])
    }

    fn page_plan(sources: &str) -> DiagnosticResult<ExecutionPlan> {
        plan_of(page_db(sources).reference(), key("Query", "Page"))
    }

    fn page_plan_in(db: &IsographDb<TestProfile>) -> ExecutionPlan {
        plan_of(db, key("Query", "Page")).expect("the fixture's plan derives")
    }

    fn message(message: &str) -> Diagnostic {
        Diagnostic::new(message.to_owned(), None)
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

    fn nested(steps: Vec<ExecutionPlanStep>, selection_sets: Vec<PlanSelectionSet>) -> NestedPlan {
        NestedPlan {
            steps: ExecutionPlan(steps),
            selection_sets,
        }
    }

    fn without_selection_set() -> ToStep {
        ToStep {
            selected_without_selection_set: true,
            nested: None,
        }
    }

    fn step(plan: &ExecutionPlan, field: SelectableKey) -> &ExecutionPlanStep {
        plan.0
            .iter()
            .find(|step| step.field == field)
            .expect("the fixture's plan has a step for the field")
    }

    fn fields(plan: &ExecutionPlan) -> impl Iterator<Item = SelectableKey> {
        plan.0.iter().map(|step| step.field)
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
        nested_selection_sets: &[&ReaderSelectionSet<PlanVariable>],
    ) -> RecordPlanKey {
        RecordPlanKey {
            entity: entity.intern().to(),
            nested_selection_sets: nested_selection_sets
                .iter()
                .map(|nested_selection_set| {
                    pico::intern_ref(db, nested_selection_set.dereference())
                })
                .collect(),
        }
    }

    fn demo_db() -> IsographDb<TestProfile> {
        db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)])
    }

    fn demo_plan(db: &IsographDb<TestProfile>) -> ExecutionPlan {
        plan_of(db, key("Query", "HomePage")).expect("the demo's plan derives")
    }

    #[test]
    fn the_steps_of_a_record_are_in_the_order_in_which_its_fields_are_first_read() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        assert_eq!(
            fields(plan.reference()).collect::<Vec<_>>(),
            [
                key("Query", "featuredPresident"),
                key("Query", "Header"),
                key("Query", "HomePage"),
            ]
        );
        let president = nested_under(
            db.reference(),
            step(plan.reference(), key("Query", "featuredPresident")),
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
            step(plan.reference(), key("Query", "featuredPresident")),
        );
        assert_eq!(
            president.selection_sets,
            vec![
                selections(vec![
                    select("name", 0),
                    select("othersOnMountRushmore", 2),
                    select("predecessor", 4),
                ]),
                selections(vec![select("name", 1), select("yearsInOffice", 5)]),
            ]
        );
        assert_eq!(
            step(president.steps.reference(), key("President", "predecessor")).data,
            selections(vec![select("number", 3)]).wrap_some()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "Header")).data,
            selections(vec![select("featuredPresident", 1)]).wrap_some()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "HomePage")).data,
            selections(vec![select("Header", 2), select("featuredPresident", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_nested_selection_set_inside_a_nested_selection_set_has_a_record_plan_at_each_depth() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        let president = nested_under(
            db.reference(),
            step(plan.reference(), key("Query", "featuredPresident")),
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
            selections(vec![select("asString", 0)]).wrap_vec()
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
                selections(vec![select("uppercase", 0)]).wrap_vec(),
            )
            .reference()
        );
    }

    #[test]
    fn a_step_has_the_directive_set_of_its_field() {
        let plan = demo_plan(demo_db().reference());
        assert_eq!(
            step(plan.reference(), key("Query", "featuredPresident")).directive_set,
            DISPOSABLE
        );
        assert_eq!(
            step(plan.reference(), key("Query", "HomePage")).directive_set,
            NO_DIRECTIVE
        );
    }

    #[test]
    fn two_steps_under_which_equal_selection_sets_are_read_on_one_entity_hold_equal_keys() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        let president = nested_under(
            db.reference(),
            step(plan.reference(), key("Query", "featuredPresident")),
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
    fn a_field_with_an_empty_declaration_selection_set_has_an_empty_plan_selection_set() {
        let sources = "iso(`entity Query`) iso(`field Query.Page {}`) iso(`entrypoint Query.Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        let page = key("Query", "Page");
        let plan = plan_of(db.reference(), page).expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), page).data,
            selections(vec![]).wrap_some()
        );
    }

    #[test]
    fn a_field_whose_declaration_selection_set_selects_a_field_that_is_not_defined_is_declared() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`field Query.Page @disposable { nope }`)",
        )]);
        let page = key("Query", "Page");
        assert_eq!(
            declared_field(db.reference(), CLIENT, page.entity, page.selectable)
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
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field Query.other`) iso(`field Query.Page { user, other }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), key("Query", "user")).target,
            ExecutionPlanStepTarget::To(without_selection_set())
        );
        assert_eq!(
            step(plan.reference(), key("Query", "Page")).data,
            selections(vec![select("other", 0), select("user", 1)]).wrap_some()
        );
    }

    fn db_with_user(page: &str) -> IsographDb<TestProfile> {
        page_db(
            [
                "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.name`)",
                page,
            ]
            .join(" ")
            .as_str(),
        )
    }

    fn opaque_user_name() -> NestedPlan {
        nested(
            vec![opaque(key("User", "name"), NO_DIRECTIVE, None)],
            selections(vec![select("name", 0)]).wrap_vec(),
        )
    }

    #[test]
    fn a_field_with_to_selected_only_with_selection_sets_fills_one_position_per_selection_set() {
        let db = db_with_user("iso(`field Query.Page { user { name } }`)");
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Query", "user"));
        assert!(!to_target(user).selected_without_selection_set);
        assert_eq!(
            nested_under(db.reference(), user),
            opaque_user_name().reference()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "Page")).data,
            selections(vec![select("user", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_field_selected_with_and_without_a_selection_set_fills_the_position_without_one_first() {
        let db = db_with_user("iso(`field Query.Page { me: user { name }, user }`)");
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Query", "user"));
        assert!(to_target(user).selected_without_selection_set);
        assert_eq!(
            nested_under(db.reference(), user),
            opaque_user_name().reference()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "Page")).data,
            selections(vec![select("me", 1), select("user", 0)]).wrap_some()
        );
    }

    const USER_WITH_CARD_AND_BEST_FRIEND: &str = "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.name`) iso(`field User.email`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { email } }`)";

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> &ReaderSelectionSet<PlanVariable> {
        composed_selection_set(db, CLIENT, field.entity, field.selectable, Vec::new())
            .clone_err()
            .expect("the fixture defines the field once")
            .as_ref()
            .expect("the fixture's field has a selection set")
    }

    fn selection_sets_under_best_friend(reader: &str) -> Vec<PlanSelectionSet> {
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
                    key("Query", "Reader"),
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
                "iso(`field Query.Reader { A: bestFriend { name }, Card }`)"
            ),
            vec![
                selections(vec![select("email", 0)]),
                selections(vec![select("name", 1)]),
            ]
        );
    }

    #[test]
    fn a_record_plan_has_one_selection_set_for_each_reader() {
        let db = db_with(&[(
            "src/a.ts",
            [
                USER_WITH_CARD_AND_BEST_FRIEND,
                "iso(`field Query.First { name, email }`) iso(`field Query.Second { email }`)",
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
                    declaration_selection_set_of(db.reference(), key("Query", "Second")),
                    declaration_selection_set_of(db.reference(), key("Query", "First")),
                ],
            ),
        )
        .clone_err()
        .expect("the fixture's plan derives");
        assert_eq!(
            record.selection_sets,
            vec![
                selections(vec![select("email", 0)]),
                selections(vec![select("email", 0), select("name", 1)]),
            ]
        );
    }

    const USER_WITH_NAME_AND_EMAIL: &str = "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.name`) iso(`field User.email`)";

    fn db_with_readers(readers: &str) -> IsographDb<TestProfile> {
        page_db([USER_WITH_NAME_AND_EMAIL, readers].join(" ").as_str())
    }

    fn selection_sets_under_user<'db>(
        db: &'db IsographDb<TestProfile>,
        plan: &ExecutionPlan,
    ) -> &'db Vec<PlanSelectionSet> {
        nested_under(db, step(plan, key("Query", "user")))
            .selection_sets
            .reference()
    }

    #[test]
    fn two_readers_with_equal_nested_selection_sets_share_one_selection_set() {
        let db = db_with_readers(
            "iso(`field Query.A { user { name } }`) iso(`field Query.B { user { name } }`) iso(`field Query.Page { A, B }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            selection_sets_under_user(db.reference(), plan.reference()),
            selections(vec![select("name", 0)]).wrap_vec().reference()
        );
        for reader in ["A", "B"] {
            assert_eq!(
                step(plan.reference(), key("Query", reader)).data,
                selections(vec![select("user", 0)]).wrap_some(),
                "{reader}"
            );
        }
    }

    #[test]
    fn two_readers_with_the_same_selections_in_another_order_share_one_selection_set() {
        let db = db_with_readers(
            "iso(`field Query.A { user { name, email } }`) iso(`field Query.B { user { email, name } }`) iso(`field Query.Page { A, B }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            selection_sets_under_user(db.reference(), plan.reference()),
            selections(vec![select("email", 0), select("name", 1)])
                .wrap_vec()
                .reference()
        );
        for reader in ["A", "B"] {
            assert_eq!(
                step(plan.reference(), key("Query", reader)).data,
                selections(vec![select("user", 0)]).wrap_some(),
                "{reader}"
            );
        }
    }

    #[test]
    fn a_selection_with_an_alias_reads_under_the_alias() {
        let db = db_with_readers("iso(`field Query.Page { me: user { fullName: name } }`)");
        let plan = page_plan_in(db.reference());
        assert_eq!(
            selection_sets_under_user(db.reference(), plan.reference()),
            selections(vec![select("fullName", 0)])
                .wrap_vec()
                .reference()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "Page")).data,
            selections(vec![select("me", 0)]).wrap_some()
        );
    }

    #[test]
    fn the_record_plan_of_a_field_that_selects_itself_through_a_field_with_to_holds_its_own_key() {
        let db = page_db(
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { Card } }`) iso(`field Query.Page { user { Card } }`)",
        );
        let plan = page_plan_in(db.reference());
        let user = step(plan.reference(), key("Query", "user"));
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
                "iso(`entity Query`) iso(`field Query.Page { First }`) iso(`field Query.First { Second }`) iso(`field Query.Second { Second }`)",
            ),
            message(
                "`Query.Second` selects itself on the same record: `Query.Second` selects `Query.Second`."
            )
            .wrap_err()
        );
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`field Query.Page { A }`) iso(`field Query.A { B, C }`) iso(`field Query.B { D }`) iso(`field Query.D { E }`) iso(`field Query.E { B }`) iso(`field Query.C { A }`)",
            ),
            message(
                "`Query.B` selects itself on the same record: `Query.B` selects `Query.D`, which selects `Query.E`, which selects `Query.B`."
            )
            .wrap_err()
        );
    }

    fn fields_and_arguments(
        plan: &ExecutionPlan,
    ) -> Vec<(SelectableKey, Vec<ArgumentValue<PlanVariable>>)> {
        plan.0
            .iter()
            .map(|step| (step.field, step.arguments.clone()))
            .collect::<Vec<_>>()
    }

    #[test]
    fn selections_of_one_field_are_one_step_for_each_distinct_list_of_arguments() {
        let plan = page_plan(
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user(id: ID!) to User`) iso(`field Query.Page { a: user(1), b: user(1), c: user(2) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            vec![
                (key("Query", "user"), ArgumentValue::Integer(1).wrap_vec()),
                (key("Query", "user"), ArgumentValue::Integer(2).wrap_vec()),
                (key("Query", "Page"), vec![]),
            ]
        );
    }

    #[test]
    fn an_argument_that_is_a_variable_is_the_value_that_the_enclosing_field_received() {
        let plan = page_plan(
            "iso(`entity Query`) iso(`field Query.leaf(c: Int!)`) iso(`field Query.Inner(b: Int!) { leaf(b) }`) iso(`field Query.Outer(a: Int!) { Inner(a) }`) iso(`field Query.Page { Outer(7) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            vec![
                (key("Query", "leaf"), ArgumentValue::Integer(7).wrap_vec()),
                (key("Query", "Inner"), ArgumentValue::Integer(7).wrap_vec()),
                (key("Query", "Outer"), ArgumentValue::Integer(7).wrap_vec()),
                (key("Query", "Page"), vec![]),
            ]
        );
    }

    #[test]
    fn the_field_of_an_entrypoint_receives_each_argument_of_the_entrypoint_at_its_position() {
        let plan = page_plan("iso(`entity Query`) iso(`field Query.Page(a: Int!, b: Int!)`)")
            .expect("the fixture's plan derives");
        assert_eq!(
            fields_and_arguments(plan.reference()),
            (
                key("Query", "Page"),
                vec![
                    ArgumentValue::Variable(PlanVariable(0)),
                    ArgumentValue::Variable(PlanVariable(1)),
                ]
            )
                .wrap_vec()
        );
    }

    #[test]
    fn two_objects_with_the_same_entries_in_another_order_are_one_step() {
        let plan = page_plan(
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user(filter: Filter!) to User`) iso(`field Query.Page { a: user({ x: 1, y: 2 }), b: user({ y: 2, x: 1 }) }`)",
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            fields(plan.reference()).collect::<Vec<_>>(),
            vec![key("Query", "user"), key("Query", "Page")]
        );
    }

    #[test]
    fn a_variable_that_the_field_does_not_declare_is_an_error() {
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`entity User`) iso(`field Query.user(id: ID!) to User`) iso(`field Query.Page { user(missing) }`)",
            ),
            message("`Query.Page` uses the variable `missing`, which it does not declare.")
                .wrap_err()
        );
    }

    fn plan_with_outer_argument(type_: &str) -> DiagnosticResult<ExecutionPlan> {
        page_plan(
            format!(
                "iso(`entity Query`) iso(`field Query.leaf(c: Int!)`) iso(`field Query.Outer(a: {type_}) {{ leaf(a) }}`) iso(`field Query.Page {{ Outer(7) }}`)"
            )
            .as_str(),
        )
    }

    #[test]
    fn a_variable_whose_type_does_not_fit_the_position_it_fills_is_an_error() {
        assert_eq!(
            plan_with_outer_argument("Int"),
            message(
                "`Query.Outer` passes the variable `a`, of type `Int`, to `Query.leaf` at a position of type `Int!`."
            )
            .wrap_err()
        );
        assert_eq!(
            plan_with_outer_argument("String!"),
            message(
                "`Query.Outer` passes the variable `a`, of type `String!`, to `Query.leaf` at a position of type `Int!`."
            )
            .wrap_err()
        );
        assert!(plan_with_outer_argument("Int!").is_ok());
    }

    #[test]
    fn an_argument_definition_that_did_not_parse_is_an_error_of_a_selection_of_the_field() {
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`entity User`) iso(`field Query.user(42: ID!) to User`) iso(`field Query.Page { user(1) }`)",
            ),
            message("An argument definition of `Query.user` did not parse.").wrap_err()
        );
    }

    const TREE: &str = "iso(`entity Query`) iso(`entity Node`) iso(`field Query.root to Node`) iso(`field Node.children to Node`) iso(`field Query.Page { root { Tree(1) } }`) iso(`entrypoint Query.Page`)";

    fn tree_keys(fields: &str) -> DiagnosticResult<usize> {
        keys_of(page_db([TREE, fields].join(" ").as_str()).reference()).map(|keys| keys.len())
    }

    #[test]
    fn a_field_that_selects_itself_with_its_own_argument_has_one_record_plan_key() {
        assert_eq!(
            tree_keys("iso(`field Node.Tree(path: Path!) { children { Tree(path) } }`)"),
            Ok(1)
        );
    }

    #[test]
    fn a_field_that_selects_itself_with_its_argument_inside_a_list_is_an_error() {
        assert_eq!(
            tree_keys("iso(`field Node.Tree(path: Path!) { children { Tree([path]) } }`)"),
            message(
                "`Node.Tree` reaches itself with a larger argument: `Node.Tree` selects `Node.Tree` with `path` inside a list or an object."
            )
            .wrap_err()
        );
    }

    #[test]
    fn a_field_that_reaches_itself_through_another_field_with_a_larger_argument_is_an_error() {
        assert_eq!(
            tree_keys(
                "iso(`field Node.Tree(path: Path!) { children { Branch({ parent: path }) } }`) iso(`field Node.Branch(path: Path!) { Tree(path) }`)"
            ),
            message(
                "`Node.Tree` reaches itself with a larger argument: `Node.Tree` selects `Node.Branch` with `path` inside a list or an object, which selects `Node.Tree`."
            )
            .wrap_err()
        );
    }

    #[test]
    fn a_broken_field_the_entrypoint_does_not_reach_does_not_fail_the_plan() {
        let unreached = [
            "iso(`field Query.Other @updatable`)",
            "iso(`field Query.Other { nope }`)",
        ];
        for other in unreached {
            assert_eq!(
                page_plan(
                    ["iso(`entity Query`) iso(`field Query.Page`)", other]
                        .join(" ")
                        .as_str(),
                )
                .map(|plan| fields(plan.reference()).collect::<Vec<_>>()),
                key("Query", "Page").wrap_vec().wrap_ok(),
                "{other}"
            );
        }
    }

    #[test]
    fn a_selection_set_under_a_field_without_to_does_not_change_the_plan() {
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`field Query.name`) iso(`field Query.Page { name { length } }`)",
            ),
            page_plan(
                "iso(`entity Query`) iso(`field Query.name`) iso(`field Query.Page { name }`)"
            )
        );
    }

    #[test]
    fn an_entrypoint_on_a_field_declared_with_to_selects_it_without_a_selection_set() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`entrypoint Query.user`)",
        )]);
        let user = key("Query", "user");
        let plan = plan_of(db.reference(), user).expect("the fixture's plan derives");
        assert_eq!(
            step(plan.reference(), user).target,
            ExecutionPlanStepTarget::To(without_selection_set())
        );
    }

    #[test]
    fn an_entrypoint_on_a_field_declared_without_to_has_an_opaque_last_step() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`field Query.Page`) iso(`entrypoint Query.Page`)",
        )]);
        let plan =
            plan_of(db.reference(), key("Query", "Page")).expect("the fixture's plan derives");
        assert_eq!(
            plan.0.last().map(|step| (step.field, step.target.clone())),
            (key("Query", "Page"), ExecutionPlanStepTarget::Opaque).wrap_some()
        );
    }

    #[test]
    fn an_entrypoint_on_a_field_that_is_not_defined_is_a_lookup_error() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`entrypoint Query.nope`)",
        )]);
        assert_eq!(
            plan_of(db.reference(), key("Query", "nope")),
            message("Field `Query.nope` is not defined.").wrap_err()
        );
    }

    fn keys_of(db: &IsographDb<TestProfile>) -> DiagnosticResult<Vec<RecordPlanKey>> {
        record_plan_keys(db, CLIENT).clone_err().cloned()
    }

    #[test]
    fn a_key_that_two_entrypoints_reach_is_listed_once() {
        let db = db_with_readers(
            "iso(`field Query.A { user { name } }`) iso(`field Query.B { user { name } }`) iso(`entrypoint Query.A`) iso(`entrypoint Query.B`)",
        );
        let plan = plan_of(db.reference(), key("Query", "A")).expect("the fixture's plan derives");
        assert_eq!(
            keys_of(db.reference()),
            nested_key(step(plan.reference(), key("Query", "user")))
                .clone()
                .wrap_vec()
                .wrap_ok()
        );
    }

    #[test]
    fn no_key_is_listed_when_no_selection_has_a_nested_selection_set() {
        let db =
            page_db("iso(`entity Query`) iso(`field Query.Page`) iso(`entrypoint Query.Page`)");
        assert_eq!(keys_of(db.reference()), vec![].wrap_ok());
    }

    #[test]
    fn the_error_of_a_record_plan_two_levels_below_an_entrypoint_is_the_error_of_the_keys() {
        let db = page_db(
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.bestFriend to User`) iso(`field User.name`) iso(`field Query.Page { user { bestFriend { name(1) } } }`) iso(`entrypoint Query.Page`)",
        );
        assert_eq!(
            keys_of(db.reference()),
            message("Wrong number of arguments: `User.name` takes 0, and a selection passes 1.")
                .wrap_err()
        );
    }
}
