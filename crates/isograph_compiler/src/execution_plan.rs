use std::collections::HashMap;

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName, SelectableName,
    SelectionName,
};
use indexmap::{IndexMap, IndexSet};
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::directive_set::field_directive_set;
use crate::field_declaration::{
    ReaderSelectionSet, field_declaration_diagnostic, selectable_reader_selection_set,
};
use crate::schema::{entrypoint_keys, selectable_kind};
use crate::validation::SelectableKey;
use crate::{
    ClientId, CompilationProfile, IsographDb, SelectableDeclarationDirectiveSet, SelectableKind,
    field_declaration,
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
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub data: Option<PlanSelectionSet>,
    pub target: ExecutionPlanStepTarget,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepTarget {
    Opaque,
    To(ToStep),
}

/// The planner never builds a `ToStep` whose `selected_without_selection_set` is `false` and
/// whose `nested` is `None`. It makes a step for a field only when some selection reads the
/// field. If such a step were built, the runtime would call the field's function and append
/// no value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToStep {
    pub selected_without_selection_set: bool,
    pub nested: Option<RecordPlanKey>,
}

/// The entity of a record and each distinct selection set that is read on the record. Two
/// steps with equal keys have the same record plan.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RecordPlanKey {
    pub entity: EntityName,
    /// Each once, in the order in which the walk first meets them under the field.
    pub nested_selection_sets: Vec<MemoRef<ReaderSelectionSet>>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    pub steps: ExecutionPlan,
    pub selection_sets: Vec<PlanSelectionSet>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelectionSet(pub Vec<PlanSelection>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelection {
    pub alias: SelectionName,
    pub value_index: ValueIndex,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ValueIndex(pub usize);

/// Returns the plan of `entrypoint entity.selectable`. The last value of the plan is the value
/// of the entrypoint's field.
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<ExecutionPlan> {
    let mut step_order = IndexMap::new();
    insert_selection(
        db,
        client,
        &mut step_order,
        SelectableKey { entity, selectable },
        None,
    )?;
    let positions = ValuePositions::of(step_order.reference());
    steps(db, step_order, positions.reference()).wrap_ok()
}

/// Inserts `key` into `step_order` after the fields that its declaration selection set selects,
/// so that their steps run first. When `step_order` already has `key`, adds this selection to
/// its entry.
fn insert_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
    key: SelectableKey,
    nested_selection_set: Option<&'db ReaderSelectionSet>,
) -> DiagnosticResult<()> {
    if let Some(field) = step_order.get_mut(key.reference()) {
        field.selected.add_selection(nested_selection_set);
        return ().wrap_ok();
    }
    let declared = declared_field_without_variables(db, client, key)?;
    let declaration_selection_set =
        selectable_reader_selection_set(db, client, key.entity, key.selectable)
            .clone_err()?
            .as_ref();
    field_does_not_select_itself(db, client, key.entity, key.selectable).clone_err()?;
    if let Some(declaration_selection_set) = declaration_selection_set {
        insert_selection_set(
            db,
            client,
            step_order,
            key.entity,
            declaration_selection_set,
        )?;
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

/// Returns the declaration of `key`, or `Err` when the field declares variables, which
/// execution plans do not support yet.
fn declared_field_without_variables<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<DeclaredField> {
    let declared = declared_field(db, client, key.entity, key.selectable)
        .clone_err()?
        .dereference();
    let field = EntityNameAndSelectableName {
        parent_entity_name: key.entity,
        selectable_name: key.selectable,
    };
    match field_declaration(db, client, field)
        .as_ref()
        .map_err(|error| field_declaration_diagnostic(field, error.dereference()))?
        .declaration
        .variable_definitions
    {
        None => declared.wrap_ok(),
        Some(_) => Diagnostic::new(
            format!("`{key}` declares variables, which execution plans do not support yet."),
            None,
        )
        .wrap_err(),
    }
}

/// Returns the target and directive set of `field entity.selectable`. `Err` when the field is
/// not defined exactly once, when the type after `to` did not parse, or when the directive
/// list is not a directive set.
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

/// Returns `Err` when the selection set of `field entity.selectable` selects that field,
/// directly or through the selection sets of the fields that it selects.
///
/// This check is temporary. The plan in `refactors/pending/recursive-record-plans.md` replaces
/// it. The walk keeps the set of fields it has entered and reports a field that selects itself
/// on the same record. A step holds the key of the record plan below it, so a selection
/// through a field with `to` may reach the same field. `field_does_not_select_itself`,
/// `fields_selected_by` and `push_selected_fields` are then deleted.
#[memo]
fn field_does_not_select_itself<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<()> {
    let field = SelectableKey { entity, selectable };
    let mut reached = fields_selected_by(db, client, entity, selectable)
        .clone_err()?
        .iter()
        .copied()
        .collect::<IndexSet<_>>();
    let mut visited = 0;
    while let Some(next) = reached.get_index(visited).copied() {
        if next == field {
            return Diagnostic::new(
                format!("`{field}` selects itself, directly or through other fields."),
                None,
            )
            .wrap_err();
        }
        reached.extend(
            fields_selected_by(db, client, next.entity, next.selectable)
                .clone_err()?
                .iter()
                .copied(),
        );
        visited += 1;
    }
    ().wrap_ok()
}

/// Returns each field in the selection set of `field entity.selectable` and in the selection
/// sets nested in it under a field declared with `to`, without duplicates.
#[memo]
fn fields_selected_by<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Vec<SelectableKey>> {
    let mut selected = IndexSet::new();
    selectable_reader_selection_set(db, client, entity, selectable)
        .clone_err()?
        .iter()
        .try_for_each(|selection_set| {
            push_selected_fields(db, client, entity, selection_set, &mut selected)
        })?;
    selected.into_iter().collect::<Vec<_>>().wrap_ok()
}

fn push_selected_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &ReaderSelectionSet,
    selected: &mut IndexSet<SelectableKey>,
) -> DiagnosticResult<()> {
    selection_set.0.iter().try_for_each(|selection| {
        selected.insert(SelectableKey {
            entity: parent,
            selectable: selection.name,
        });
        let Some(nested) = selection.selection_set.as_ref() else {
            return ().wrap_ok();
        };
        let Some(target) = selectable_kind(db, client, parent, selection.name)
            .clone_err()?
            .target_entity()
        else {
            return ().wrap_ok();
        };
        push_selected_fields(
            db,
            client,
            target.map_err(|error| Diagnostic::new(error.to_string(), None))?,
            nested,
            selected,
        )
    })
}

/// Inserts each selection of `selection_set`, a selection set on `entity`, into `step_order` in
/// order.
fn insert_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    step_order: &mut IndexMap<SelectableKey, StepField<'db>>,
    entity: EntityName,
    selection_set: &'db ReaderSelectionSet,
) -> DiagnosticResult<()> {
    selection_set.0.iter().try_for_each(|selection| {
        let key = SelectableKey {
            entity,
            selectable: selection.name,
        };
        if !selection.arguments.is_empty() {
            return Diagnostic::new(
                format!(
                    "A selection of `{key}` passes arguments, which execution plans do not support yet."
                ),
                None,
            )
            .wrap_err();
        }
        insert_selection(db, client, step_order, key, selection.selection_set.as_ref())
    })
}

fn steps<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step_order: IndexMap<SelectableKey, StepField<'_>>,
    positions: &ValuePositions<'_>,
) -> ExecutionPlan {
    ExecutionPlan(
        step_order
            .into_iter()
            .map(|(key, field)| ExecutionPlanStep {
                field: key,
                directive_set: field.directive_set,
                data: field
                    .declaration_selection_set
                    .map(|declaration_selection_set| {
                        positions.plan_selection_set(key.entity, declaration_selection_set)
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

/// Returns the plan for one record of the entity of `key`, and each selection set of `key`
/// with its selections converted to indices into the values of that plan.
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
    nested_selection_sets
        .iter()
        .copied()
        .try_for_each(|nested_selection_set| {
            insert_selection_set(
                db,
                client,
                &mut step_order,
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

/// Returns the key of each record plan that the plan of an entrypoint of `client` reaches,
/// through any number of record plans. The keys have no duplicates and are in the order in
/// which they are first reached. Returns `Err` when the plan of an entrypoint or a reached
/// record plan is `Err`.
#[memo]
pub fn record_plan_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<RecordPlanKey>> {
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

impl ExecutionPlan {
    /// The key that each step of a field with a nested selection set holds, in step order.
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
    declaration_selection_set: Option<&'db ReaderSelectionSet>,
    selected: Selected<'db>,
}

enum Selected<'db> {
    Opaque,
    To(ToSelected<'db>),
}

struct ToSelected<'db> {
    target: EntityName,
    selected_without_selection_set: bool,
    nested_selection_sets: Vec<&'db ReaderSelectionSet>,
}

impl<'db> Selected<'db> {
    /// A selection set written under a field declared without `to` is not read. Such a
    /// selection reads the one value of the field.
    fn first_selection(
        target: DeclaredFieldTarget,
        nested_selection_set: Option<&'db ReaderSelectionSet>,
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

    fn add_selection(&mut self, nested_selection_set: Option<&'db ReaderSelectionSet>) {
        match self {
            Selected::Opaque => {}
            Selected::To(to) => to.add_selection(nested_selection_set),
        }
    }
}

impl<'db> ToSelected<'db> {
    fn add_selection(&mut self, nested_selection_set: Option<&'db ReaderSelectionSet>) {
        match nested_selection_set {
            None => self.selected_without_selection_set = true,
            Some(nested_selection_set) => {
                if !self.nested_selection_sets.contains(&nested_selection_set) {
                    self.nested_selection_sets.push(nested_selection_set);
                }
            }
        }
    }

    /// Returns one item for each value that running the field's step appends, in order. `None`
    /// stands for the value of the field without a selection set, and `Some` stands for the
    /// value read through that nested selection set.
    fn values(&self) -> impl Iterator<Item = Option<&'db ReaderSelectionSet>> + '_ {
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
    To(HashMap<Option<&'db ReaderSelectionSet>, ValueIndex>),
}

struct ValuePositions<'db>(HashMap<SelectableKey, FieldPositions<'db>>);

impl<'db> ValuePositions<'db> {
    fn of(step_order: &IndexMap<SelectableKey, StepField<'db>>) -> Self {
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
                                .collect::<HashMap<_, _>>();
                            *next += positions.len();
                            FieldPositions::To(positions)
                        }
                    };
                    (key.dereference(), positions).wrap_some()
                })
                .collect(),
        )
    }

    /// Converts `selection_set` to value indices. `selection_set` must be a selection set on
    /// `entity` that the plan was built from.
    fn plan_selection_set(
        &self,
        entity: EntityName,
        selection_set: &ReaderSelectionSet,
    ) -> PlanSelectionSet {
        PlanSelectionSet(
            selection_set
                .0
                .iter()
                .map(|selection| {
                    let field = SelectableKey {
                        entity,
                        selectable: selection.name,
                    };
                    PlanSelection {
                        alias: selection.alias,
                        value_index: match self.0[field.reference()].reference() {
                            FieldPositions::Opaque(value_index) => value_index.dereference(),
                            FieldPositions::To(positions) => {
                                positions[selection.selection_set.as_ref().reference()]
                            }
                        },
                    }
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
        ExecutionPlanStepTarget, NestedPlan, PlanSelection, PlanSelectionSet, RecordPlanKey,
        ToStep, ValueIndex, declared_field, entrypoint_execution_plan, nested_record_plan,
        record_plan_keys,
    };
    use crate::field_declaration::{ReaderSelectionSet, selectable_reader_selection_set};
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

    fn select(alias: &str, value_index: usize) -> PlanSelection {
        PlanSelection {
            alias: alias.intern().to::<SelectionName>(),
            value_index: ValueIndex(value_index),
        }
    }

    fn selections(selections: Vec<PlanSelection>) -> PlanSelectionSet {
        PlanSelectionSet(selections)
    }

    fn opaque(
        field: SelectableKey,
        directive_set: SelectableDeclarationDirectiveSet,
        data: Option<PlanSelectionSet>,
    ) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field,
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
        nested_selection_sets: &[&ReaderSelectionSet],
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
                key("Query", "user"),
                key("Query", "Header"),
                key("Query", "HomePage"),
            ]
        );
        let user = nested_under(db.reference(), step(plan.reference(), key("Query", "user")));
        assert_eq!(
            fields(user.steps.reference()).collect::<Vec<_>>(),
            [
                key("User", "email"),
                key("User", "name"),
                key("User", "bestFriendId"),
                key("User", "bestFriend"),
                key("User", "friends"),
            ]
        );
    }

    #[test]
    fn a_selection_reads_the_position_that_its_fields_step_fills() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        let user = nested_under(db.reference(), step(plan.reference(), key("Query", "user")));
        assert_eq!(
            user.selection_sets,
            vec![
                selections(vec![select("email", 0), select("name", 2)]),
                selections(vec![
                    select("name", 1),
                    select("bestFriend", 4),
                    select("friends", 5),
                ]),
            ]
        );
        assert_eq!(
            step(user.steps.reference(), key("User", "bestFriend")).data,
            selections(vec![select("bestFriendId", 3)]).wrap_some()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "Header")).data,
            selections(vec![select("user", 0)]).wrap_some()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "HomePage")).data,
            selections(vec![select("Header", 2), select("user", 1)]).wrap_some()
        );
    }

    #[test]
    fn a_nested_selection_set_inside_a_nested_selection_set_has_a_record_plan_at_each_depth() {
        let db = demo_db();
        let plan = demo_plan(db.reference());
        let user = nested_under(db.reference(), step(plan.reference(), key("Query", "user")));
        let name = step(user.steps.reference(), key("User", "name"));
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
            step(plan.reference(), key("Query", "user")).directive_set,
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
        let user = nested_under(db.reference(), step(plan.reference(), key("Query", "user")));
        let best_friend = step(user.steps.reference(), key("User", "bestFriend"));
        let friends = step(user.steps.reference(), key("User", "friends"));
        assert_eq!(nested_key(best_friend), nested_key(friends));
        assert_eq!(
            fields(nested_under(db.reference(), best_friend).steps.reference()).collect::<Vec<_>>(),
            [key("User", "name")]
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
            selections(vec![select("user", 0), select("other", 1)]).wrap_some()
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
        let cases = [
            (
                "iso(`field Query.Page { user, me: user { name } }`)",
                selections(vec![select("user", 0), select("me", 1)]),
            ),
            (
                "iso(`field Query.Page { me: user { name }, user }`)",
                selections(vec![select("me", 1), select("user", 0)]),
            ),
        ];
        for (page, data) in cases {
            let db = db_with_user(page);
            let plan = page_plan_in(db.reference());
            let user = step(plan.reference(), key("Query", "user"));
            assert!(to_target(user).selected_without_selection_set, "{page}");
            assert_eq!(
                nested_under(db.reference(), user),
                opaque_user_name().reference(),
                "{page}"
            );
            assert_eq!(
                step(plan.reference(), key("Query", "Page")).data,
                data.wrap_some(),
                "{page}"
            );
        }
    }

    const USER_WITH_CARD_AND_BEST_FRIEND: &str = "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.name`) iso(`field User.email`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { email } }`)";

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> &ReaderSelectionSet {
        selectable_reader_selection_set(db, CLIENT, field.entity, field.selectable)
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
    fn selection_sets_of_a_reader_and_of_a_field_under_one_field_are_in_the_order_the_walk_meets() {
        assert_eq!(
            selection_sets_under_best_friend(
                "iso(`field Query.Reader { Card, bestFriend { name } }`)"
            ),
            vec![
                selections(vec![select("email", 0)]),
                selections(vec![select("name", 1)]),
            ]
        );
        assert_eq!(
            selection_sets_under_best_friend(
                "iso(`field Query.Reader { bestFriend { name }, Card }`)"
            ),
            vec![
                selections(vec![select("name", 0)]),
                selections(vec![select("email", 1)]),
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
                    declaration_selection_set_of(db.reference(), key("Query", "First")),
                    declaration_selection_set_of(db.reference(), key("Query", "Second")),
                ],
            ),
        )
        .clone_err()
        .expect("the fixture's plan derives");
        assert_eq!(
            record.selection_sets,
            vec![
                selections(vec![select("name", 0), select("email", 1)]),
                selections(vec![select("email", 1)]),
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
    fn two_readers_with_the_same_selections_in_another_order_get_two_selection_sets() {
        let db = db_with_readers(
            "iso(`field Query.A { user { name, email } }`) iso(`field Query.B { user { email, name } }`) iso(`field Query.Page { A, B }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            selection_sets_under_user(db.reference(), plan.reference()),
            vec![
                selections(vec![select("name", 0), select("email", 1)]),
                selections(vec![select("email", 1), select("name", 0)]),
            ]
            .reference()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "A")).data,
            selections(vec![select("user", 0)]).wrap_some()
        );
        assert_eq!(
            step(plan.reference(), key("Query", "B")).data,
            selections(vec![select("user", 1)]).wrap_some()
        );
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
    fn a_field_that_reaches_itself_is_a_cycle() {
        let db = page_db(
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { Card } }`) iso(`field Query.Page { user { Card } }`)",
        );
        let plan = page_plan_in(db.reference());
        assert_eq!(
            nested_record_plan(
                db.reference(),
                CLIENT,
                nested_key(step(plan.reference(), key("Query", "user"))).clone(),
            )
            .clone_err()
            .cloned(),
            message("`User.Card` selects itself, directly or through other fields.").wrap_err()
        );
    }

    #[test]
    fn a_cycle_names_the_first_field_in_step_order_that_selects_itself() {
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`field Query.Page { First }`) iso(`field Query.First { Second }`) iso(`field Query.Second { Second }`)",
            ),
            message("`Query.Second` selects itself, directly or through other fields.").wrap_err()
        );
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`field Query.Page { A }`) iso(`field Query.A { B, C }`) iso(`field Query.B { D }`) iso(`field Query.D { B }`) iso(`field Query.C { A }`)",
            ),
            message("`Query.A` selects itself, directly or through other fields.").wrap_err()
        );
    }

    #[test]
    fn unsupported_constructs_are_field_errors() {
        let cases = [
            (
                "iso(`field Query.Page($id: ID!) { user }`)",
                "`Query.Page` declares variables, which execution plans do not support yet.",
            ),
            (
                "iso(`field Query.Page { user(id: 1) }`)",
                "A selection of `Query.user` passes arguments, which execution plans do not support yet.",
            ),
        ];
        for (page, error) in cases {
            assert_eq!(
                page_plan(
                    [
                        "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`)",
                        page,
                    ]
                    .join(" ")
                    .as_str(),
                ),
                message(error).wrap_err(),
                "{page}"
            );
        }
    }

    #[test]
    fn a_second_selection_of_a_field_that_passes_arguments_is_an_error() {
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field Query.Page { user, again: user(id: 1) }`)",
            ),
            message(
                "A selection of `Query.user` passes arguments, which execution plans do not support yet."
            )
            .wrap_err()
        );
    }

    #[test]
    fn a_broken_field_the_entrypoint_does_not_reach_does_not_fail_the_plan() {
        let unreached = [
            "iso(`field Query.Other @updatable`)",
            "iso(`field Query.Other($id: ID!)`)",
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
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.bestFriend to User`) iso(`field User.name`) iso(`field Query.Page { user { bestFriend { name(id: 1) } } }`) iso(`entrypoint Query.Page`)",
        );
        assert_eq!(
            keys_of(db.reference()),
            message(
                "A selection of `User.name` passes arguments, which execution plans do not support yet."
            )
            .wrap_err()
        );
    }
}
