use std::collections::{BTreeSet, HashMap};

use common_lang_types::{
    DeserializationError, Diagnostic, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName, SelectionName,
};
use indexmap::IndexMap;
use isograph_parser::{IsoLiteralItem, Selection, SelectionSet};
use pico_macros::memo;
use prelude::Postfix;

use crate::directive_set::{FieldDirectiveSetError, directive_set_opt, field_directive_set};
use crate::schema::{LiteralContextOf, source_iso_literal_items};
use crate::validation::SelectableKey;
use crate::{
    ClientId, CompilationProfile, EmptyDirectiveSet, FieldDeclaration, IsographDb,
    SelectableDeclarationDirectiveSet, SelectableKind, field_declaration, selectable_named,
};

/// What a host language prints artifacts from: every `entity`, `field` and `entrypoint`
/// literal of the source files, in the order `source_iso_literal_items` yields them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SourceDeclarations<TLiteralContext> {
    pub entities: Vec<DeclaredEntity<TLiteralContext>>,
    pub fields: Vec<DeclaredField<TLiteralContext>>,
    /// One per entrypoint, sorted by `field`. Two literals of one entrypoint are one entry.
    pub entrypoints: Vec<DeclaredEntrypoint>,
}

/// An `entity` literal, with the file it is in and its literal's host-language context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredEntity<TLiteralContext> {
    pub name: EntityName,
    pub path: RelativePathToSourceFile,
    pub context: TLiteralContext,
}

/// A `field` literal, with the file it is in and its literal's host-language context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredField<TLiteralContext> {
    pub key: SelectableKey,
    pub path: RelativePathToSourceFile,
    pub context: TLiteralContext,
    pub target: DeclaredFieldTarget,
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces. `None`: the declaration has none.
    pub data: Option<ReaderSelectionSet>,
}

/// What a `field` literal points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredFieldTarget {
    /// The field is declared without `to`.
    Opaque,
    /// The first entity that the type after `to` names.
    To(EntityName),
}

/// An entrypoint and the plan that constructs its field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeclaredEntrypoint {
    pub field: SelectableKey,
    pub plan: ExecutionPlan,
}

/// A selection set as one reader wrote it, in written order, with each selection resolved to
/// the field it selects. Two readers wrote the same selection set when these are equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelectionSet(pub Vec<ReaderSelection>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelection {
    /// The reader alias, or the selection's name when it has none.
    pub alias: SelectionName,
    pub field: SelectableKey,
    pub kind: ReaderSelectionKind,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ReaderSelectionKind {
    /// The field is declared without `to`.
    Opaque,
    /// The field is declared with `to`, and the reader wrote no braces.
    WithoutSelectionSet,
    /// The field is declared with `to`, and the reader wrote these braces.
    WithSelectionSet(ReaderSelectionSet),
}

/// The steps that run in order on one record. It mirrors `ExecutionPlan` in
/// `libs/isograph-runtime/src/executionPlan.ts`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlan(pub Vec<ExecutionPlanStep>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces, as positions in this plan's values. `None`: it has none.
    pub data: Option<PlanSelectionSet>,
    pub kind: ExecutionPlanStepKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepKind {
    /// The field is declared without `to`. The step fills one position.
    Opaque,
    To(ToStep),
}

/// A step of a field declared with `to`. It fills one position when `without_selection_set`
/// is `Selected`, then one per entry of `nested.selection_sets`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToStep {
    pub without_selection_set: WithoutSelectionSet,
    /// `None`: no reader wrote braces under the field.
    pub nested: Option<NestedPlan>,
}

/// Whether some reader selected a field declared with `to` without braces.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum WithoutSelectionSet {
    Selected,
    NotSelected,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    /// The plan for each record the field leads to.
    pub steps: ExecutionPlan,
    /// The distinct braces readers wrote under the field, as positions in `steps`' values.
    pub selection_sets: Vec<PlanSelectionSet>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelectionSet(pub Vec<PlanSelection>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelection {
    pub alias: SelectionName,
    pub value_index: usize,
}

/// Why a `field` literal cannot be part of an execution plan.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DeclaredFieldError {
    #[error("{}", .0.0.message)]
    Lookup(Diagnostic),
    #[error("`{0}` declares variables, which execution plans do not support yet.")]
    Variables(SelectableKey),
    #[error("A selection of `{0}` passes arguments, which execution plans do not support yet.")]
    Arguments(SelectableKey),
    #[error("A selection of `{0}` has a selection set, and `{0}` is declared without `to`.")]
    SelectionSetOnFieldWithoutTarget(SelectableKey),
    #[error("The `to` type of `{0}` did not parse.")]
    UnparsedTarget(SelectableKey),
    #[error("{0}")]
    DirectiveSet(DeserializationError),
}

/// Why a project has no `SourceDeclarations`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum ExecutionPlanError {
    #[error("{0}")]
    Field(DeclaredFieldError),
    #[error("{}", .0.0.message)]
    #[from(skip)]
    Lookup(Diagnostic),
    #[error("`{0}` selects itself, directly or through other fields.")]
    #[from(skip)]
    Cycle(SelectableKey),
}

/// Every `entity`, `field` and `entrypoint` literal of the source files `client` reads.
/// Caller: `isograph_cli::compile::generate_artifacts` (step 5).
pub fn source_declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<SourceDeclarations<LiteralContextOf<TProfile>>, ExecutionPlanError> {
    let entities = source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => DeclaredEntity {
                name: declaration.name.item.0,
                path: source_item.path,
                context: source_item.context.clone(),
            }
            .wrap_some(),
            IsoLiteralItem::Selectable(_) | IsoLiteralItem::Entrypoint(_) => None,
        })
        .collect();
    let fields = source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => declared_field(
                db,
                client,
                declaration.parent_type.item.0,
                declaration.name.item.0,
            )
            .clone()
            .wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        })
        .collect::<Result<Vec<_>, _>>()?;
    let entrypoints = source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entrypoint(declaration) => SelectableKey {
                entity: declaration.parent_type.item.0,
                selectable: declaration.name.item.0,
            }
            .wrap_some(),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect::<BTreeSet<_>>()
        .into_iter()
        .map(|field| {
            entrypoint_execution_plan(db, client, field.entity, field.selectable)
                .clone()
                .map(|plan| DeclaredEntrypoint { field, plan })
        })
        .collect::<Result<Vec<_>, _>>()?;
    SourceDeclarations {
        entities,
        fields,
        entrypoints,
    }
    .wrap_ok()
}

/// The `field entity.selectable` literal, with its own braces resolved.
/// Callers: `source_declarations`, `with_fields_of`.
#[memo]
pub fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<DeclaredField<LiteralContextOf<TProfile>>, DeclaredFieldError> {
    let key = SelectableKey { entity, selectable };
    let FieldDeclaration {
        path,
        context,
        declaration,
    } = field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: entity,
            selectable_name: selectable,
        },
    )
    .as_ref()
    .map_err(|diagnostic| DeclaredFieldError::Lookup(diagnostic.clone()))?;
    if declaration.variable_definitions.is_some() {
        return DeclaredFieldError::Variables(key).wrap_err();
    }
    let target = match selectable_named(db, client, entity, selectable)
        .as_ref()
        .map_err(|diagnostic| DeclaredFieldError::Lookup(diagnostic.clone()))?
        .kind
    {
        SelectableKind::Opaque => DeclaredFieldTarget::Opaque,
        SelectableKind::To(target) => DeclaredFieldTarget::To(target),
        SelectableKind::Unparsed => return DeclaredFieldError::UnparsedTarget(key).wrap_err(),
    };
    let data = declaration
        .selection_set
        .as_ref()
        .map(|selection_set| {
            resolve_selection_set(db, client, entity, selection_set.item.reference())
        })
        .transpose()?;
    let directive_set = field_directive_set(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: entity,
            selectable_name: selectable,
        },
    )
    .clone()
    .map_err(|error| match error {
        FieldDirectiveSetError::Lookup(diagnostic) => DeclaredFieldError::Lookup(diagnostic),
        FieldDirectiveSetError::Deserialization(error) => DeclaredFieldError::DirectiveSet(error),
    })?;
    DeclaredField {
        key,
        path: path.dereference(),
        context: context.clone(),
        target,
        directive_set,
        data,
    }
    .wrap_ok()
}

/// `selection_set`, a selection set on `parent`, with each selection resolved.
fn resolve_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection_set: &SelectionSet,
) -> Result<ReaderSelectionSet, DeclaredFieldError> {
    selection_set
        .0
        .iter()
        .filter_map(|slot| slot.item.item.as_ref())
        .map(|selection| resolve_selection(db, client, parent, selection.item.reference()))
        .collect::<Result<Vec<_>, _>>()
        .map(ReaderSelectionSet)
}

fn resolve_selection<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
    selection: &Selection,
) -> Result<ReaderSelection, DeclaredFieldError> {
    let key = SelectableKey {
        entity: parent,
        selectable: selection.name.item.0.unchecked_conversion(),
    };
    if selection.arguments.is_some() {
        return DeclaredFieldError::Arguments(key).wrap_err();
    }
    let EmptyDirectiveSet {} =
        directive_set_opt::<EmptyDirectiveSet>(selection.directive_set.as_ref())
            .map_err(DeclaredFieldError::DirectiveSet)?;
    let selectable = selectable_named(db, client, key.entity, key.selectable)
        .as_ref()
        .map_err(|diagnostic| DeclaredFieldError::Lookup(diagnostic.clone()))?;
    let kind = match (selectable.kind, selection.selection_set.as_ref()) {
        (SelectableKind::Opaque, None) => ReaderSelectionKind::Opaque,
        (SelectableKind::Opaque, Some(_)) => {
            return DeclaredFieldError::SelectionSetOnFieldWithoutTarget(key).wrap_err();
        }
        (SelectableKind::To(_) | SelectableKind::Unparsed, None) => {
            ReaderSelectionKind::WithoutSelectionSet
        }
        (SelectableKind::Unparsed, Some(_)) => {
            return DeclaredFieldError::UnparsedTarget(key).wrap_err();
        }
        (SelectableKind::To(target), Some(nested)) => ReaderSelectionKind::WithSelectionSet(
            resolve_selection_set(db, client, target, nested.item.reference())?,
        ),
    };
    ReaderSelection {
        alias: selection
            .reader_alias
            .as_ref()
            .map_or(selection.name.item.0, |alias| alias.item.0),
        field: key,
        kind,
    }
    .wrap_ok()
}

/// The plan that constructs `entrypoint entity.selectable`. Its last step is the entrypoint's
/// field, which the entrypoint selects without braces. Caller: `source_declarations`.
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<ExecutionPlan, ExecutionPlanError> {
    let root_field = selectable_named(db, client, entity, selectable)
        .as_ref()
        .map_err(|diagnostic| ExecutionPlanError::Lookup(diagnostic.clone()))?;
    let entrypoint = ReaderSelectionSet(
        ReaderSelection {
            alias: selectable.unchecked_conversion(),
            field: SelectableKey { entity, selectable },
            kind: match root_field.kind {
                SelectableKind::Opaque => ReaderSelectionKind::Opaque,
                SelectableKind::To(_) | SelectableKind::Unparsed => {
                    ReaderSelectionKind::WithoutSelectionSet
                }
            },
        }
        .wrap_vec(),
    );
    let in_progress = InProgress::default();
    let reader = Reader {
        selection_set: entrypoint.reference(),
        in_progress: in_progress.reference(),
    };
    let (plan, _) = record_plan(db, client, reader.wrap_vec().as_slice())?;
    plan.wrap_ok()
}

/// The plan for one record, and each of `readers`, the selection sets read on the record, as
/// positions in the plan's values.
fn record_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    readers: &[Reader<'_>],
) -> Result<(ExecutionPlan, Vec<PlanSelectionSet>), ExecutionPlanError> {
    let fields = step_fields(db, client, readers)?;
    let selections: Vec<Selected<'_>> = readers
        .iter()
        .copied()
        .chain(fields.values().filter_map(StepField::data))
        .flat_map(Reader::selections)
        .collect();
    let steps: Vec<Step<'_>> = fields
        .iter()
        .map(|(key, field)| Step {
            key: key.dereference(),
            field,
            selections: step_selections(key.dereference(), field.target, selections.as_slice()),
        })
        .collect();
    let positions = ValuePositions(steps.iter().flat_map(Step::values).zip(0..).collect());
    let plan = steps
        .iter()
        .map(|step| {
            ExecutionPlanStep {
                field: step.key,
                directive_set: step.field.directive_set,
                data: step.field.data.map(|data| positions.selection_set(data)),
                kind: step_kind(db, client, step.selections.reference())?,
            }
            .wrap_ok()
        })
        .collect::<Result<Vec<_>, ExecutionPlanError>>()?;
    (
        ExecutionPlan(plan),
        readers
            .iter()
            .map(|reader| positions.selection_set(reader.selection_set))
            .collect(),
    )
        .wrap_ok()
}

/// The fields whose own braces contain a selection set, outermost first. A field is in it at
/// most once.
#[derive(Clone, Debug, Default)]
struct InProgress(Vec<SelectableKey>);

impl InProgress {
    /// `self`, then `key`. A cycle when `self` already has `key`.
    fn with(&self, key: SelectableKey) -> Result<InProgress, ExecutionPlanError> {
        if self.0.contains(key.reference()) {
            return ExecutionPlanError::Cycle(key).wrap_err();
        }
        InProgress(self.0.iter().copied().chain(std::iter::once(key)).collect()).wrap_ok()
    }
}

/// A selection set read on one record.
#[derive(Clone, Copy)]
struct Reader<'a> {
    selection_set: &'a ReaderSelectionSet,
    /// The fields whose own braces `selection_set` is inside.
    in_progress: &'a InProgress,
}

impl<'a> Reader<'a> {
    fn selections(self) -> impl Iterator<Item = Selected<'a>> {
        self.selection_set.0.iter().map(move |selection| Selected {
            value: SelectedValue::of(selection),
            in_progress: self.in_progress,
        })
    }
}

/// One selection of a reader.
#[derive(Clone, Copy)]
struct Selected<'a> {
    value: SelectedValue<'a>,
    /// The fields whose own braces the selection is inside.
    in_progress: &'a InProgress,
}

/// What a selection reads: the value of `field`, as the field's step constructs it or through
/// braces a reader wrote under the field. A plan has one position for each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SelectedValue<'a> {
    field: SelectableKey,
    /// `None`: the selection has no braces.
    selection_set: Option<&'a ReaderSelectionSet>,
}

impl<'a> SelectedValue<'a> {
    fn of(selection: &'a ReaderSelection) -> Self {
        SelectedValue {
            field: selection.field,
            selection_set: match selection.kind.reference() {
                ReaderSelectionKind::Opaque | ReaderSelectionKind::WithoutSelectionSet => None,
                ReaderSelectionKind::WithSelectionSet(selection_set) => selection_set.wrap_some(),
            },
        }
    }
}

/// A field that one record's plan has a step for.
struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    target: DeclaredFieldTarget,
    /// The field's own braces. `None`: the declaration has none.
    data: Option<&'db ReaderSelectionSet>,
    /// The fields whose own braces the first selection of the field is inside, then the field.
    in_progress: InProgress,
}

impl StepField<'_> {
    /// The field's own braces, which are read on the field's record.
    fn data(&self) -> Option<Reader<'_>> {
        self.data.map(|selection_set| Reader {
            selection_set,
            in_progress: self.in_progress.reference(),
        })
    }
}

/// The fields `readers` select and the fields the own braces of those fields select, in step
/// order: a field is after every field its own braces select.
fn step_fields<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    readers: &[Reader<'_>],
) -> Result<IndexMap<SelectableKey, StepField<'db>>, ExecutionPlanError> {
    readers.iter().try_fold(IndexMap::new(), |fields, reader| {
        with_fields_of(db, client, fields, reader.dereference())
    })
}

/// `fields`, then the fields `reader` selects that `fields` does not have, each after the
/// fields its own braces select.
fn with_fields_of<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    fields: IndexMap<SelectableKey, StepField<'db>>,
    reader: Reader<'_>,
) -> Result<IndexMap<SelectableKey, StepField<'db>>, ExecutionPlanError> {
    reader
        .selection_set
        .0
        .iter()
        .try_fold(fields, |fields, selection| {
            let key = selection.field;
            if fields.contains_key(key.reference()) {
                return fields.wrap_ok();
            }
            let in_progress = reader.in_progress.with(key)?;
            let declared = declared_field(db, client, key.entity, key.selectable)
                .as_ref()
                .map_err(|error| ExecutionPlanError::Field(error.clone()))?;
            let field = StepField {
                directive_set: declared.directive_set,
                target: declared.target,
                data: declared.data.as_ref(),
                in_progress,
            };
            let mut fields = match field.data() {
                Some(data) => with_fields_of(db, client, fields, data)?,
                None => fields,
            };
            fields.insert(key, field);
            fields.wrap_ok()
        })
}

/// One step of a record's plan, before the plans nested under it are made.
struct Step<'a> {
    key: SelectableKey,
    field: &'a StepField<'a>,
    selections: StepSelections<'a>,
}

impl<'a> Step<'a> {
    /// The values the step constructs, in the order of their positions.
    fn values(&self) -> Vec<SelectedValue<'a>> {
        let without_braces = SelectedValue {
            field: self.key,
            selection_set: None,
        };
        match self.selections.reference() {
            StepSelections::Opaque => without_braces.wrap_vec(),
            StepSelections::To(to) => match to.without_selection_set {
                WithoutSelectionSet::Selected => without_braces.wrap_some(),
                WithoutSelectionSet::NotSelected => None,
            }
            .into_iter()
            .chain(to.written.keys().map(|selection_set| SelectedValue {
                field: self.key,
                selection_set: selection_set.dereference().wrap_some(),
            }))
            .collect(),
        }
    }
}

/// How the selection sets read on one record select one field.
enum StepSelections<'a> {
    /// The field is declared without `to`.
    Opaque,
    To(ToSelections<'a>),
}

/// How the selection sets read on one record select one field declared with `to`.
struct ToSelections<'a> {
    without_selection_set: WithoutSelectionSet,
    /// The distinct braces readers wrote under the field, in the order they first wrote them,
    /// each with the fields whose own braces its first reader is inside.
    written: IndexMap<&'a ReaderSelectionSet, &'a InProgress>,
}

/// How `selections`, every selection read on one record, select the field `key`.
fn step_selections<'a>(
    key: SelectableKey,
    target: DeclaredFieldTarget,
    selections: &[Selected<'a>],
) -> StepSelections<'a> {
    match target {
        DeclaredFieldTarget::Opaque => StepSelections::Opaque,
        DeclaredFieldTarget::To(_) => {
            let of_field = || {
                selections
                    .iter()
                    .filter(move |selected| selected.value.field == key)
            };
            StepSelections::To(ToSelections {
                without_selection_set: if of_field()
                    .any(|selected| selected.value.selection_set.is_none())
                {
                    WithoutSelectionSet::Selected
                } else {
                    WithoutSelectionSet::NotSelected
                },
                written: of_field()
                    .filter_map(|selected| {
                        selected
                            .value
                            .selection_set
                            .map(|selection_set| (selection_set, selected.in_progress))
                    })
                    .fold(
                        IndexMap::new(),
                        |mut written, (selection_set, in_progress)| {
                            written.entry(selection_set).or_insert(in_progress);
                            written
                        },
                    ),
            })
        }
    }
}

fn step_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selections: &StepSelections<'_>,
) -> Result<ExecutionPlanStepKind, ExecutionPlanError> {
    match selections {
        StepSelections::Opaque => ExecutionPlanStepKind::Opaque.wrap_ok(),
        StepSelections::To(to) => ExecutionPlanStepKind::To(ToStep {
            without_selection_set: to.without_selection_set,
            nested: nested_plan(db, client, to.written.reference())?,
        })
        .wrap_ok(),
    }
}

/// The plan for the records a field leads to, with one selection set for each of `written`.
/// `None`: `written` is empty.
fn nested_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    written: &IndexMap<&ReaderSelectionSet, &InProgress>,
) -> Result<Option<NestedPlan>, ExecutionPlanError> {
    if written.is_empty() {
        return None.wrap_ok();
    }
    let readers: Vec<Reader<'_>> = written
        .iter()
        .map(|(selection_set, in_progress)| Reader {
            selection_set,
            in_progress,
        })
        .collect();
    let (steps, selection_sets) = record_plan(db, client, readers.as_slice())?;
    NestedPlan {
        steps,
        selection_sets,
    }
    .wrap_some()
    .wrap_ok()
}

/// The position of each value of one record's plan in the plan's values.
struct ValuePositions<'a>(HashMap<SelectedValue<'a>, usize>);

impl ValuePositions<'_> {
    /// `selection_set`, one of the selection sets the plan was made for, as positions.
    fn selection_set(&self, selection_set: &ReaderSelectionSet) -> PlanSelectionSet {
        PlanSelectionSet(
            selection_set
                .0
                .iter()
                .map(|selection| PlanSelection {
                    alias: selection.alias,
                    value_index: self.0[SelectedValue::of(selection).reference()],
                })
                .collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{
        EntityName, EntityNameAndSelectableName, SelectableName, SelectionName,
    };
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::{
        DeclaredFieldError, ExecutionPlan, ExecutionPlanError, ExecutionPlanStep,
        ExecutionPlanStepKind, NestedPlan, PlanSelection, PlanSelectionSet, ToStep,
        WithoutSelectionSet, declared_field, entrypoint_execution_plan, source_declarations,
    };
    use crate::directive_set::{FieldDirectiveSetError, field_directive_set};
    use crate::test_profile::TestProfile;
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

    /// The iso literals of `demos/construction/src/HomePage.tsx`.
    const DEMO: &str = "
        iso(`entity Query`) iso(`entity User`) iso(`entity String`) iso(`entity Name`)
        iso(`field Query.user to User @disposable`)
        iso(`field User.name to Name`)
        iso(`field Name.asString to String`)
        iso(`field String.uppercase to String`)
        iso(`field User.email to String`)
        iso(`field User.bestFriendId to String`)
        iso(`field User.bestFriend to User @disposable { bestFriendId }`)
        iso(`field User.friends to User @disposable`)
        iso(`field Query.Header @disposable { user { email, name { asString { uppercase } } } }`)
        iso(`field Query.HomePage { Header, user { name, bestFriend { name }, friends { name } } }`)
    ";

    const DEMO_ENTRYPOINT: &str = "iso(`entrypoint Query.HomePage`)";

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
    ) -> Result<ExecutionPlan, ExecutionPlanError> {
        entrypoint_execution_plan(db, CLIENT, entrypoint.entity, entrypoint.selectable).clone()
    }

    fn page_plan(sources: &str) -> Result<ExecutionPlan, ExecutionPlanError> {
        let db = db_with(&[("src/a.ts", sources)]);
        plan_of(db.reference(), key("Query", "Page"))
    }

    fn select(alias: &str, value_index: usize) -> PlanSelection {
        PlanSelection {
            alias: alias.intern().to::<SelectionName>(),
            value_index,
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
            kind: ExecutionPlanStepKind::Opaque,
        }
    }

    fn to(
        field: SelectableKey,
        directive_set: SelectableDeclarationDirectiveSet,
        data: Option<PlanSelectionSet>,
        without_selection_set: WithoutSelectionSet,
        nested: Option<NestedPlan>,
    ) -> ExecutionPlanStep {
        ExecutionPlanStep {
            field,
            directive_set,
            data,
            kind: ExecutionPlanStepKind::To(ToStep {
                without_selection_set,
                nested,
            }),
        }
    }

    fn nested(steps: Vec<ExecutionPlanStep>, selection_sets: Vec<PlanSelectionSet>) -> NestedPlan {
        NestedPlan {
            steps: ExecutionPlan(steps),
            selection_sets,
        }
    }

    /// `User.name` selected without braces, with nothing under it.
    fn bare_user_name() -> NestedPlan {
        nested(
            vec![to(
                key("User", "name"),
                NO_DIRECTIVE,
                None,
                WithoutSelectionSet::Selected,
                None,
            )],
            vec![selections(vec![select("name", 0)])],
        )
    }

    fn demo_plan() -> ExecutionPlan {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        plan_of(db.reference(), key("Query", "HomePage")).expect("the demo's plan derives")
    }

    #[test]
    fn the_construction_demo_plan() {
        use WithoutSelectionSet::{NotSelected, Selected};
        let name_under_user = to(
            key("User", "name"),
            NO_DIRECTIVE,
            None,
            Selected,
            nested(
                vec![to(
                    key("Name", "asString"),
                    NO_DIRECTIVE,
                    None,
                    NotSelected,
                    nested(
                        vec![to(
                            key("String", "uppercase"),
                            NO_DIRECTIVE,
                            None,
                            Selected,
                            None,
                        )],
                        vec![selections(vec![select("uppercase", 0)])],
                    )
                    .wrap_some(),
                )],
                vec![selections(vec![select("asString", 0)])],
            )
            .wrap_some(),
        );
        let user = to(
            key("Query", "user"),
            DISPOSABLE,
            None,
            NotSelected,
            nested(
                vec![
                    to(key("User", "email"), NO_DIRECTIVE, None, Selected, None),
                    name_under_user,
                    to(
                        key("User", "bestFriendId"),
                        NO_DIRECTIVE,
                        None,
                        Selected,
                        None,
                    ),
                    to(
                        key("User", "bestFriend"),
                        DISPOSABLE,
                        selections(vec![select("bestFriendId", 3)]).wrap_some(),
                        NotSelected,
                        bare_user_name().wrap_some(),
                    ),
                    to(
                        key("User", "friends"),
                        DISPOSABLE,
                        None,
                        NotSelected,
                        bare_user_name().wrap_some(),
                    ),
                ],
                vec![
                    selections(vec![select("email", 0), select("name", 2)]),
                    selections(vec![
                        select("name", 1),
                        select("bestFriend", 4),
                        select("friends", 5),
                    ]),
                ],
            )
            .wrap_some(),
        );
        assert_eq!(
            demo_plan(),
            ExecutionPlan(vec![
                user,
                opaque(
                    key("Query", "Header"),
                    DISPOSABLE,
                    selections(vec![select("user", 0)]).wrap_some(),
                ),
                opaque(
                    key("Query", "HomePage"),
                    NO_DIRECTIVE,
                    selections(vec![select("Header", 2), select("user", 1)]).wrap_some(),
                ),
            ])
        );
    }

    #[test]
    fn one_field_selected_on_two_records_has_a_step_in_each_nested_plan() {
        let plan = demo_plan();
        let ExecutionPlanStepKind::To(ToStep {
            nested: Some(user), ..
        }) = &plan.0[0].kind
        else {
            panic!("the demo's first step is user, with braces under it");
        };
        let nested_of = |index: usize| match &user.steps.0[index].kind {
            ExecutionPlanStepKind::To(ToStep {
                nested: Some(nested),
                ..
            }) => nested.clone(),
            kind => panic!("the demo selects braces under this step, got {kind:?}"),
        };
        assert_eq!(user.steps.0[3].field, key("User", "bestFriend"));
        assert_eq!(user.steps.0[4].field, key("User", "friends"));
        assert_eq!(nested_of(3), bare_user_name());
        assert_eq!(nested_of(4), bare_user_name());
    }

    #[test]
    fn a_field_without_braces_has_no_data() {
        let db = db_with(&[("src/HomePage.tsx", DEMO)]);
        let user = key("User", "name");
        assert_eq!(
            declared_field(db.reference(), CLIENT, user.entity, user.selectable)
                .as_ref()
                .map(|field| field.data.clone()),
            Ok(None)
        );
    }

    #[test]
    fn a_field_with_empty_braces_has_an_empty_selection_set() {
        let sources = "iso(`entity Query`) iso(`field Query.Page {}`) iso(`entrypoint Query.Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        let page = key("Query", "Page");
        assert_eq!(
            declared_field(db.reference(), CLIENT, page.entity, page.selectable)
                .as_ref()
                .map(|field| field.data.clone().map(|data| data.0.len())),
            Ok(Some(0))
        );
        assert_eq!(
            plan_of(db.reference(), page),
            ExecutionPlan(vec![opaque(
                page,
                NO_DIRECTIVE,
                selections(vec![]).wrap_some(),
            )])
            .wrap_ok()
        );
    }

    #[test]
    fn a_field_with_to_selected_only_without_braces_fills_one_position() {
        let plan = page_plan(
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field Query.other`) iso(`field Query.Page { user, other }`)",
        );
        assert_eq!(
            plan,
            ExecutionPlan(vec![
                to(
                    key("Query", "user"),
                    NO_DIRECTIVE,
                    None,
                    WithoutSelectionSet::Selected,
                    None,
                ),
                opaque(key("Query", "other"), NO_DIRECTIVE, None),
                opaque(
                    key("Query", "Page"),
                    NO_DIRECTIVE,
                    selections(vec![select("user", 0), select("other", 1)]).wrap_some(),
                ),
            ])
            .wrap_ok()
        );
    }

    const USER_WITH_NAME_AND_EMAIL: &str = "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.name`) iso(`field User.email`)";

    /// The selection sets under the plan's first step, which is `Query.user`.
    fn selection_sets_under_user(plan: &ExecutionPlan) -> Vec<PlanSelectionSet> {
        match &plan.0[0].kind {
            ExecutionPlanStepKind::To(ToStep {
                nested: Some(nested),
                ..
            }) => nested.selection_sets.clone(),
            kind => panic!("the fixture selects braces under user, got {kind:?}"),
        }
    }

    #[test]
    fn two_readers_with_equal_braces_share_one_selection_set() {
        let plan = page_plan(
            [
                USER_WITH_NAME_AND_EMAIL,
                "iso(`field Query.A { user { name } }`) iso(`field Query.B { user { name } }`) iso(`field Query.Page { A, B }`)",
            ]
            .join(" ")
            .as_str(),
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            selection_sets_under_user(plan.reference()),
            vec![selections(vec![select("name", 0)])]
        );
        assert_eq!(
            plan.0[1].data,
            selections(vec![select("user", 0)]).wrap_some()
        );
        assert_eq!(
            plan.0[2].data,
            selections(vec![select("user", 0)]).wrap_some()
        );
    }

    #[test]
    fn two_readers_with_the_same_selections_in_another_order_get_two_selection_sets() {
        let plan = page_plan(
            [
                USER_WITH_NAME_AND_EMAIL,
                "iso(`field Query.A { user { name, email } }`) iso(`field Query.B { user { email, name } }`) iso(`field Query.Page { A, B }`)",
            ]
            .join(" ")
            .as_str(),
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            selection_sets_under_user(plan.reference()),
            vec![
                selections(vec![select("name", 0), select("email", 1)]),
                selections(vec![select("email", 1), select("name", 0)]),
            ]
        );
        assert_eq!(
            plan.0[1].data,
            selections(vec![select("user", 0)]).wrap_some()
        );
        assert_eq!(
            plan.0[2].data,
            selections(vec![select("user", 1)]).wrap_some()
        );
    }

    #[test]
    fn a_selection_with_an_alias_reads_under_the_alias() {
        let plan = page_plan(
            [
                USER_WITH_NAME_AND_EMAIL,
                "iso(`field Query.Page { me: user { fullName: name } }`)",
            ]
            .join(" ")
            .as_str(),
        )
        .expect("the fixture's plan derives");
        assert_eq!(
            selection_sets_under_user(plan.reference()),
            vec![selections(vec![select("fullName", 0)])]
        );
        assert_eq!(
            plan.0[1].data,
            selections(vec![select("me", 0)]).wrap_some()
        );
    }

    #[test]
    fn a_field_that_reaches_itself_is_a_cycle() {
        assert_eq!(
            page_plan(
                "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field User.bestFriend to User`) iso(`field User.Card { bestFriend { Card } }`) iso(`field Query.Page { user { Card } }`)",
            ),
            ExecutionPlanError::Cycle(key("User", "Card")).wrap_err()
        );
    }

    #[test]
    fn unsupported_constructs_are_field_errors() {
        let cases = [
            (
                "iso(`field Query.Page($id: ID!) { user }`)",
                DeclaredFieldError::Variables(key("Query", "Page")),
            ),
            (
                "iso(`field Query.Page { user(id: 1) }`)",
                DeclaredFieldError::Arguments(key("Query", "user")),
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
                ExecutionPlanError::Field(error).wrap_err(),
                "{page}"
            );
        }
    }

    #[test]
    fn an_unknown_directive_on_a_selection_is_a_directive_set_error() {
        let plan = page_plan(
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`field Query.Page { user @updatable }`)",
        );
        assert!(
            matches!(
                plan,
                Err(ExecutionPlanError::Field(DeclaredFieldError::DirectiveSet(
                    _
                )))
            ),
            "{plan:?}"
        );
    }

    #[test]
    fn field_directive_set_reads_the_field_declaration() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.disposable to User @disposable`) iso(`field Query.plain to User`) iso(`field Query.updatable to User @updatable`)",
        )]);
        let set_of = |selectable: &str| {
            field_directive_set(
                db.reference(),
                CLIENT,
                EntityNameAndSelectableName {
                    parent_entity_name: "Query".intern().to(),
                    selectable_name: selectable.intern().to(),
                },
            )
            .clone()
        };
        assert_eq!(set_of("disposable"), DISPOSABLE.wrap_ok());
        assert_eq!(set_of("plain"), NO_DIRECTIVE.wrap_ok());
        let updatable = set_of("updatable");
        assert!(
            matches!(updatable, Err(FieldDirectiveSetError::Deserialization(_))),
            "{updatable:?}"
        );
        let missing = set_of("missing");
        assert!(
            matches!(missing, Err(FieldDirectiveSetError::Lookup(_))),
            "{missing:?}"
        );
    }

    #[test]
    fn an_entrypoint_on_a_field_declared_with_to_selects_it_without_a_selection_set() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`entity User`) iso(`field Query.user to User`) iso(`entrypoint Query.user`)",
        )]);
        assert_eq!(
            plan_of(db.reference(), key("Query", "user")),
            ExecutionPlan(vec![to(
                key("Query", "user"),
                NO_DIRECTIVE,
                None,
                WithoutSelectionSet::Selected,
                None,
            )])
            .wrap_ok()
        );
    }

    #[test]
    fn an_entrypoint_on_a_field_declared_without_to_has_an_opaque_last_step() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`field Query.Page`) iso(`entrypoint Query.Page`)",
        )]);
        assert_eq!(
            plan_of(db.reference(), key("Query", "Page")),
            ExecutionPlan(vec![opaque(key("Query", "Page"), NO_DIRECTIVE, None)]).wrap_ok()
        );
    }

    #[test]
    fn an_entrypoint_on_a_field_that_is_not_defined_is_a_lookup_error() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`entrypoint Query.nope`)",
        )]);
        let plan = plan_of(db.reference(), key("Query", "nope"));
        assert!(
            matches!(plan, Err(ExecutionPlanError::Lookup(_))),
            "{plan:?}"
        );
    }

    #[test]
    fn source_declarations_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        let declarations =
            source_declarations(db.reference(), CLIENT).expect("the demo's declarations derive");
        assert_eq!(declarations.entities.len(), 4);
        assert_eq!(declarations.fields.len(), 10);
        assert_eq!(
            declarations
                .entrypoints
                .iter()
                .map(|entrypoint| entrypoint.field)
                .collect::<Vec<_>>(),
            vec![key("Query", "HomePage")]
        );
    }

    #[test]
    fn an_entrypoint_written_in_two_files_is_one_entrypoint() {
        let db = db_with(&[
            ("src/HomePage.tsx", DEMO),
            ("src/App.tsx", DEMO_ENTRYPOINT),
            ("src/Other.tsx", DEMO_ENTRYPOINT),
        ]);
        let declarations =
            source_declarations(db.reference(), CLIENT).expect("the demo's declarations derive");
        assert_eq!(declarations.entrypoints.len(), 1);
    }
}
