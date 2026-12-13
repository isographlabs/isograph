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
    ReaderSelection, ReaderSelectionSet, selectable_reader_selection_set,
};
use crate::schema::{selectable_kind, selection_set_target};
use crate::validation::{SelectableKey, SelectionSetOnFieldWithoutTargetError};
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
    pub nested: Option<NestedPlan>,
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
    let fields = with_selection(
        db,
        client,
        IndexMap::new(),
        SelectableKey { entity, selectable },
        None,
    )?;
    let positions = ValuePositions::of(fields.reference());
    execution_plan(db, client, fields, positions.reference())
}

/// Returns `fields` with `key` inserted after the fields that its own selection set selects,
/// so that their steps run before the step of `key`. `fields` does not contain `key`.
fn with_selection<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    mut fields: IndexMap<SelectableKey, StepField<'db>>,
    key: SelectableKey,
    braces: Option<&'db ReaderSelectionSet>,
) -> DiagnosticResult<IndexMap<SelectableKey, StepField<'db>>> {
    let declared = plannable_field(db, client, key)?;
    let data = selectable_reader_selection_set(db, client, key.entity, key.selectable)
        .clone_err()?
        .as_ref();
    field_does_not_select_itself(db, client, key.entity, key.selectable).clone_err()?;
    if let Some(data) = data {
        fields = with_selection_set(db, client, key.entity, fields, data)?;
    }
    fields.insert(
        key,
        StepField {
            directive_set: declared.directive_set,
            data,
            selected: Selected::by_one_selection(key, declared.target, braces)?,
        },
    );
    fields.wrap_ok()
}

/// Returns the declaration of `key`, or `Err` when the field declares variables, which
/// execution plans do not support yet.
fn plannable_field<TProfile: CompilationProfile>(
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
        .clone_err()?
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
/// This check is temporary. `refactors/pending/pico-cycle-recovery.md` replaces it: the walk in
/// `with_selection` reports a field that selects itself on the same record, and pico reports a
/// cycle that goes through `record_plan`. This memo, `fields_selected_by` and
/// `push_selected_fields` are then deleted.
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
/// sets nested in it, without duplicates.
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
        match selection.selection_set.as_ref() {
            None => ().wrap_ok(),
            Some(nested) => push_selected_fields(
                db,
                client,
                selection_set_target(db, client, parent, selection.name)
                    .clone_err()?
                    .dereference(),
                nested,
                selected,
            ),
        }
    })
}

/// Returns `fields` with each selection of `selection_set`, a selection set on `entity`, added
/// in order.
fn with_selection_set<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    fields: IndexMap<SelectableKey, StepField<'db>>,
    selection_set: &'db ReaderSelectionSet,
) -> DiagnosticResult<IndexMap<SelectableKey, StepField<'db>>> {
    selection_set
        .0
        .iter()
        .try_fold(fields, |mut fields, selection| {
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
            let braces = selection.selection_set.as_ref();
            if let Some(field) = fields.get_mut(key.reference()) {
                field.selected.select(key, braces)?;
                return fields.wrap_ok();
            }
            with_selection(db, client, fields, key, braces)
        })
}

fn execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    fields: IndexMap<SelectableKey, StepField<'_>>,
    positions: &ValuePositions<'_>,
) -> DiagnosticResult<ExecutionPlan> {
    fields
        .into_iter()
        .map(|(key, field)| {
            ExecutionPlanStep {
                field: key,
                directive_set: field.directive_set,
                data: field
                    .data
                    .map(|data| positions.selection_set(key.entity, data)),
                target: step_target(db, client, field.selected)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()
        .map(ExecutionPlan)
}

fn step_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selected: Selected<'_>,
) -> DiagnosticResult<ExecutionPlanStepTarget> {
    match selected {
        Selected::Opaque => ExecutionPlanStepTarget::Opaque.wrap_ok(),
        Selected::To(to) => to_step(db, client, to).map(ExecutionPlanStepTarget::To),
    }
}

fn to_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    to: ToSelected<'_>,
) -> DiagnosticResult<ToStep> {
    let nested = if to.braces.written.is_empty() {
        None
    } else {
        record_plan(
            db,
            client,
            to.target,
            to.braces
                .written
                .iter()
                .map(|braces| pico::intern_ref(db, braces.dereference()))
                .collect(),
        )
        .clone_err()?
        .clone()
        .wrap_some()
    };
    ToStep {
        selected_without_selection_set: to.braces.selected_without_selection_set,
        nested,
    }
    .wrap_ok()
}

/// Returns the plan for one record of `entity`, and each selection set of `readers` with its
/// selections converted to indices into the values of that plan.
#[memo]
fn record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    readers: Vec<MemoRef<ReaderSelectionSet>>,
) -> DiagnosticResult<NestedPlan> {
    let readers = readers
        .iter()
        .map(|reader| reader.lookup(db))
        .collect::<Vec<_>>();
    let fields = readers
        .iter()
        .copied()
        .try_fold(IndexMap::new(), |fields, reader| {
            with_selection_set(db, client, entity, fields, reader)
        })?;
    let positions = ValuePositions::of(fields.reference());
    NestedPlan {
        steps: execution_plan(db, client, fields, positions.reference())?,
        selection_sets: readers
            .iter()
            .map(|reader| positions.selection_set(entity, reader))
            .collect(),
    }
    .wrap_ok()
}

struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    data: Option<&'db ReaderSelectionSet>,
    selected: Selected<'db>,
}

enum Selected<'db> {
    Opaque,
    To(ToSelected<'db>),
}

struct ToSelected<'db> {
    target: EntityName,
    braces: SelectedBraces<'db>,
}

struct SelectedBraces<'db> {
    selected_without_selection_set: bool,
    written: Vec<&'db ReaderSelectionSet>,
}

impl<'db> Selected<'db> {
    fn by_one_selection(
        key: SelectableKey,
        target: DeclaredFieldTarget,
        braces: Option<&'db ReaderSelectionSet>,
    ) -> DiagnosticResult<Self> {
        match target {
            DeclaredFieldTarget::Opaque => without_braces(key, braces).map(|()| Selected::Opaque),
            DeclaredFieldTarget::To(target) => Selected::To(ToSelected {
                target,
                braces: SelectedBraces::by_one_selection(braces),
            })
            .wrap_ok(),
        }
    }

    fn select(
        &mut self,
        key: SelectableKey,
        braces: Option<&'db ReaderSelectionSet>,
    ) -> DiagnosticResult<()> {
        match self {
            Selected::Opaque => without_braces(key, braces),
            Selected::To(to) => {
                to.braces.select(braces);
                ().wrap_ok()
            }
        }
    }

    /// Returns one item for each value that running the field's step appends, in order. `None`
    /// stands for the value of the field without braces, and `Some` stands for the value read
    /// through that selection set.
    fn values(&self) -> impl Iterator<Item = Option<&'db ReaderSelectionSet>> + '_ {
        let (without_braces, written) = match self {
            Selected::Opaque => (None.wrap_some(), [].as_slice()),
            Selected::To(to) => (
                if to.braces.selected_without_selection_set {
                    None.wrap_some()
                } else {
                    None
                },
                to.braces.written.as_slice(),
            ),
        };
        without_braces.into_iter().chain(
            written
                .iter()
                .map(|braces| braces.dereference().wrap_some()),
        )
    }
}

impl<'db> SelectedBraces<'db> {
    fn by_one_selection(braces: Option<&'db ReaderSelectionSet>) -> Self {
        SelectedBraces {
            selected_without_selection_set: braces.is_none(),
            written: braces.into_iter().collect(),
        }
    }

    fn select(&mut self, braces: Option<&'db ReaderSelectionSet>) {
        match braces {
            None => self.selected_without_selection_set = true,
            Some(braces) => {
                if !self.written.contains(&braces) {
                    self.written.push(braces);
                }
            }
        }
    }
}

fn without_braces(
    field: SelectableKey,
    braces: Option<&ReaderSelectionSet>,
) -> DiagnosticResult<()> {
    match braces {
        None => ().wrap_ok(),
        Some(_) => Diagnostic::new(
            SelectionSetOnFieldWithoutTargetError(field).to_string(),
            None,
        )
        .wrap_err(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SelectedValue<'a> {
    field: SelectableKey,
    selection_set: Option<&'a ReaderSelectionSet>,
}

impl<'a> SelectedValue<'a> {
    fn of(entity: EntityName, selection: &'a ReaderSelection) -> Self {
        SelectedValue {
            field: SelectableKey {
                entity,
                selectable: selection.name,
            },
            selection_set: selection.selection_set.as_ref(),
        }
    }
}

struct ValuePositions<'db>(HashMap<SelectedValue<'db>, ValueIndex>);

impl<'db> ValuePositions<'db> {
    fn of(fields: &IndexMap<SelectableKey, StepField<'db>>) -> Self {
        ValuePositions(
            fields
                .iter()
                .flat_map(|(key, field)| {
                    let field_key = key.dereference();
                    field
                        .selected
                        .values()
                        .map(move |selection_set| SelectedValue {
                            field: field_key,
                            selection_set,
                        })
                })
                .enumerate()
                .map(|(position, value)| (value, ValueIndex(position)))
                .collect(),
        )
    }

    /// Converts `selection_set` to value indices. `selection_set` must be a selection set on
    /// `entity` that the plan was built from.
    fn selection_set(
        &self,
        entity: EntityName,
        selection_set: &ReaderSelectionSet,
    ) -> PlanSelectionSet {
        PlanSelectionSet(
            selection_set
                .0
                .iter()
                .map(|selection| PlanSelection {
                    alias: selection.alias,
                    value_index: self.0[SelectedValue::of(entity, selection).reference()],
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
        ExecutionPlanStepTarget, NestedPlan, PlanSelection, PlanSelectionSet, ToStep, ValueIndex,
        declared_field, entrypoint_execution_plan, record_plan,
    };
    use crate::field_declaration::{ReaderSelectionSet, selectable_reader_selection_set};
    use crate::test_profile::{DEMO, DEMO_ENTRYPOINT, TestProfile};
    use crate::validation::{SelectableKey, SelectionSetOnFieldWithoutTargetError};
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

    fn page_plan(sources: &str) -> DiagnosticResult<ExecutionPlan> {
        let db = db_with(&[("src/a.ts", sources)]);
        plan_of(db.reference(), key("Query", "Page"))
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

    fn with_selection_sets(nested: NestedPlan) -> ToStep {
        ToStep {
            selected_without_selection_set: false,
            nested: nested.wrap_some(),
        }
    }

    fn with_and_without_selection_sets(nested: NestedPlan) -> ToStep {
        ToStep {
            selected_without_selection_set: true,
            nested: nested.wrap_some(),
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

    fn nested_under(step: &ExecutionPlanStep) -> &NestedPlan {
        match step.target.reference() {
            ExecutionPlanStepTarget::To(ToStep {
                nested: Some(nested),
                ..
            }) => nested,
            ExecutionPlanStepTarget::Opaque
            | ExecutionPlanStepTarget::To(ToStep { nested: None, .. }) => {
                panic!("the fixture selects {} with braces", step.field)
            }
        }
    }

    fn demo_plan() -> ExecutionPlan {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        plan_of(db.reference(), key("Query", "HomePage")).expect("the demo's plan derives")
    }

    #[test]
    fn the_steps_of_a_record_are_in_the_order_in_which_its_fields_are_first_read() {
        let plan = demo_plan();
        assert_eq!(
            fields(plan.reference()).collect::<Vec<_>>(),
            [
                key("Query", "user"),
                key("Query", "Header"),
                key("Query", "HomePage"),
            ]
        );
        let user = nested_under(step(plan.reference(), key("Query", "user")));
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
        let plan = demo_plan();
        let user = nested_under(step(plan.reference(), key("Query", "user")));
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
    fn braces_inside_braces_have_a_nested_plan_at_each_depth() {
        let plan = demo_plan();
        let user = nested_under(step(plan.reference(), key("Query", "user")));
        assert_eq!(
            step(user.steps.reference(), key("User", "name")).target,
            ExecutionPlanStepTarget::To(with_and_without_selection_sets(nested(
                vec![to(
                    key("Name", "asString"),
                    NO_DIRECTIVE,
                    None,
                    with_selection_sets(nested(
                        vec![to(
                            key("String", "uppercase"),
                            NO_DIRECTIVE,
                            None,
                            without_selection_set(),
                        )],
                        selections(vec![select("uppercase", 0)]).wrap_vec(),
                    )),
                )],
                selections(vec![select("asString", 0)]).wrap_vec(),
            )))
        );
    }

    #[test]
    fn a_step_has_the_directive_set_of_its_field() {
        let plan = demo_plan();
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
    fn one_field_selected_on_two_records_has_a_step_in_each_nested_plan() {
        let plan = demo_plan();
        let user = nested_under(step(plan.reference(), key("Query", "user")));
        for field in [key("User", "bestFriend"), key("User", "friends")] {
            let nested = nested_under(step(user.steps.reference(), field));
            assert_eq!(
                fields(nested.steps.reference()).collect::<Vec<_>>(),
                [key("User", "name")],
                "{field}"
            );
        }
    }

    #[test]
    fn a_field_with_empty_braces_has_an_empty_selection_set() {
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
    fn a_field_whose_braces_select_a_field_that_is_not_defined_is_declared() {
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
    fn a_field_with_to_selected_only_without_braces_fills_one_position() {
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

    fn page_plan_with_user(page: &str) -> ExecutionPlan {
        page_plan(
            [
                "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.name`)",
                page,
            ]
            .join(" ")
            .as_str(),
        )
        .expect("the fixture's plan derives")
    }

    fn opaque_user_name() -> NestedPlan {
        nested(
            vec![opaque(key("User", "name"), NO_DIRECTIVE, None)],
            selections(vec![select("name", 0)]).wrap_vec(),
        )
    }

    #[test]
    fn a_field_with_to_selected_only_with_braces_fills_one_position_per_selection_set() {
        let plan = page_plan_with_user("iso(`field Query.Page { user { name } }`)");
        assert_eq!(
            step(plan.reference(), key("Query", "user")).target,
            ExecutionPlanStepTarget::To(with_selection_sets(opaque_user_name()))
        );
        assert_eq!(
            step(plan.reference(), key("Query", "Page")).data,
            selections(vec![select("user", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_field_with_to_selected_with_and_without_braces_fills_the_position_without_braces_first() {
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
            let plan = page_plan_with_user(page);
            assert_eq!(
                step(plan.reference(), key("Query", "user")).target,
                ExecutionPlanStepTarget::To(with_and_without_selection_sets(opaque_user_name())),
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

    fn braces_of(db: &IsographDb<TestProfile>, field: SelectableKey) -> &ReaderSelectionSet {
        selectable_reader_selection_set(db, CLIENT, field.entity, field.selectable)
            .clone_err()
            .expect("the fixture defines the field once")
            .as_ref()
            .expect("the fixture's field has braces")
    }

    fn selection_sets_under_best_friend(reader: &str) -> Vec<PlanSelectionSet> {
        let db = db_with(&[(
            "src/a.ts",
            [USER_WITH_CARD_AND_BEST_FRIEND, reader].join(" ").as_str(),
        )]);
        let readers = pico::intern_ref(
            db.reference(),
            braces_of(db.reference(), key("Query", "Reader")),
        )
        .wrap_vec();
        let record = record_plan(db.reference(), CLIENT, "User".intern().to(), readers)
            .clone_err()
            .expect("the fixture's plan derives");
        nested_under(step(record.steps.reference(), key("User", "bestFriend")))
            .selection_sets
            .clone()
    }

    #[test]
    fn braces_of_a_reader_and_of_a_field_under_one_field_are_in_the_order_the_walk_meets_them() {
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
        let reader = |name: &str| {
            pico::intern_ref(
                db.reference(),
                braces_of(db.reference(), key("Query", name)),
            )
        };
        let record = record_plan(
            db.reference(),
            CLIENT,
            "User".intern().to(),
            vec![reader("First"), reader("Second")],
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

    fn page_plan_with_readers(readers: &str) -> ExecutionPlan {
        page_plan([USER_WITH_NAME_AND_EMAIL, readers].join(" ").as_str())
            .expect("the fixture's plan derives")
    }

    fn selection_sets_under_user(plan: &ExecutionPlan) -> &Vec<PlanSelectionSet> {
        nested_under(step(plan, key("Query", "user")))
            .selection_sets
            .reference()
    }

    #[test]
    fn two_readers_with_equal_braces_share_one_selection_set() {
        let plan = page_plan_with_readers(
            "iso(`field Query.A { user { name } }`) iso(`field Query.B { user { name } }`) iso(`field Query.Page { A, B }`)",
        );
        assert_eq!(
            selection_sets_under_user(plan.reference()),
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
        let plan = page_plan_with_readers(
            "iso(`field Query.A { user { name, email } }`) iso(`field Query.B { user { email, name } }`) iso(`field Query.Page { A, B }`)",
        );
        assert_eq!(
            selection_sets_under_user(plan.reference()),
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
        let plan =
            page_plan_with_readers("iso(`field Query.Page { me: user { fullName: name } }`)");
        assert_eq!(
            selection_sets_under_user(plan.reference()),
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
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { Card } }`) iso(`field Query.Page { user { Card } }`)",
            ),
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
    fn braces_under_a_field_without_to_are_an_error() {
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`field Query.name`) iso(`field Query.Page { name { length } }`)",
            ),
            message(
                SelectionSetOnFieldWithoutTargetError(key("Query", "name"))
                    .to_string()
                    .as_str()
            )
            .wrap_err()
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
}
