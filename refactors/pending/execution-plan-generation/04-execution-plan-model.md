# Step 4: the compiler derives the fields, entities and execution plans of a project

Overview: [overview.md](overview.md), decisions 5, 7, 8, 10, 11 and 14.

This step adds, in `crates/isograph_compiler`, the data a host language prints artifacts from: every `entity` literal, every `field` literal with its own braces resolved, and the execution plan of every `entrypoint` literal. It adds nothing that prints. Step 5 is the first reader outside this crate's tests.

Upstream has no execution plan. Upstream's nearest equivalent is the reader AST plus the merged selection map of an entrypoint (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs`), which this step does not use.

Read `docs-website/docs/design-docs/pico.md`, section "Structuring functions and memos", before writing the two memos. If that section conflicts with a signature below, the step stops and asks.

## What is supported

A project is supported when every `field` literal and every `entrypoint` literal in it is. Otherwise `source_declarations` returns the first error, and step 5 writes no artifact for the project. No error of this step is a diagnostic in the editor. That is later work (overview, "Later").

| Construct | Result |
| --- | --- |
| a `field` literal with variable definitions | `DeclaredFieldError::Variables` |
| a selection with arguments | `DeclaredFieldError::Arguments` |
| a selection with `@loadable` | `DeclaredFieldError::Loadable` |
| a selection of a selectable the protocol defines | `DeclaredFieldError::ProtocolSelectable` |
| a `to` type that did not parse (`to [!]`) | `DeclaredFieldError::UnparsedTarget` |
| an entrypoint on an entity the protocol defines | `ExecutionPlanError::ProtocolEntrypoint` |
| a field whose own braces reach the field itself, through any chain of selections | `ExecutionPlanError::Cycle` |

A project that selects GraphQL fields therefore gets no artifact after step 5. Today it gets `iso.ts` with one untyped signature.

## The directive set of a field: `field_directive_set`

Step 2 added `SelectableDeclarationDirectiveSet`. This step adds the memo that answers "what is the directive set of this field", and its reader `declared_field`. The parser does not change in this step.

```rust
// hypothetical crates/isograph_compiler/src/directive_set.rs
/// Why a field has no directive set.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FieldDirectiveSetError {
    #[error("{}", .0.0.message)]
    Lookup(Diagnostic),
    #[error("{0}")]
    Deserialization(DeserializationError),
}

/// The directive set of the `field` declaration of `field`. Caller: `declared_field`.
#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Result<SelectableDeclarationDirectiveSet, FieldDirectiveSetError> {
    let declaration = field_declaration(db, client, field)
        .as_ref()
        .map_err(|diagnostic| FieldDirectiveSetError::Lookup(diagnostic.clone()))?;
    directive_set_opt(declaration.declaration.directive_set.as_ref())
        .map_err(FieldDirectiveSetError::Deserialization)
}
```

`directive_set_opt` is added to `directive_set.rs` in this step, as step 1a writes it, with its two callers: `field_directive_set` and `resolve_selection`. Its test: a selection without a directive list is `SelectionDirectiveSet::None(EmptyDirectiveSet {})`, and a field declaration without one is `SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {})`.

Validation (step 1a) reports an invalid directive list before generation runs, because artifacts are written only for a project without errors. The error arms below exist because the types allow them.

## The types, in `crates/isograph_compiler/src/execution_plan.rs`

All are exported from `crates/isograph_compiler/src/lib.rs`. All derive `Clone, Debug, PartialEq, Eq`.

```rust
// hypothetical crates/isograph_compiler/src/execution_plan.rs
/// What a host language prints artifacts from: every `entity`, `field` and `entrypoint`
/// literal of the source files, in the order `source_iso_literal_items` yields them.
pub struct SourceDeclarations<TLiteralContext> {
    pub entities: Vec<DeclaredEntity<TLiteralContext>>,
    pub fields: Vec<DeclaredField<TLiteralContext>>,
    /// One per entrypoint, sorted by `field`. Two literals of one entrypoint are one entry.
    pub entrypoints: Vec<DeclaredEntrypoint>,
}

/// An `entity` literal, with the file it is in and its literal's host-language context.
pub struct DeclaredEntity<TLiteralContext> {
    pub name: EntityName,
    pub path: RelativePathToSourceFile,
    pub context: TLiteralContext,
}

/// A `field` literal, with the file it is in and its literal's host-language context.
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
pub struct DeclaredEntrypoint {
    pub field: SelectableKey,
    pub plan: ExecutionPlan,
}

/// A selection set as one reader wrote it, in written order, with each selection resolved to
/// the field it selects. Two readers wrote the same selection set when these are equal.
pub struct ReaderSelectionSet(pub Vec<ReaderSelection>);

pub struct ReaderSelection {
    /// The reader alias, or the selection's name when it has none.
    pub alias: SelectionName,
    pub field: SelectableKey,
    pub kind: ReaderSelectionKind,
}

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
pub struct ExecutionPlan(pub Vec<ExecutionPlanStep>);

pub struct ExecutionPlanStep {
    pub field: SelectableKey,
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces, as positions in this plan's values. `None`: it has none.
    pub data: Option<PlanSelectionSet>,
    pub kind: ExecutionPlanStepKind,
}

pub enum ExecutionPlanStepKind {
    /// The field is declared without `to`. The step fills one position.
    Opaque,
    To(ToStep),
}

/// A step of a field declared with `to`. It fills one position when `without_selection_set`
/// is `Selected`, then one per entry of `nested.selection_sets`.
pub struct ToStep {
    pub without_selection_set: WithoutSelectionSet,
    /// `None`: no reader wrote braces under the field.
    pub nested: Option<NestedPlan>,
}

/// Whether some reader selected a field declared with `to` without braces.
#[derive(Copy)]
pub enum WithoutSelectionSet {
    Selected,
    NotSelected,
}

pub struct NestedPlan {
    /// The plan for each record the field leads to.
    pub steps: ExecutionPlan,
    /// The distinct braces readers wrote under the field, as positions in `steps`' values.
    pub selection_sets: Vec<PlanSelectionSet>,
}

pub struct PlanSelectionSet(pub Vec<PlanSelection>);

pub struct PlanSelection {
    pub alias: SelectionName,
    pub value_index: usize,
}
```

`WithoutSelectionSet` is an enum where the runtime has `selectedWithoutSelectionSet: boolean`. The four step kinds of the runtime are `directive_set` (`Disposable` or `None`) times `kind` here.

The errors:

```rust
// hypothetical crates/isograph_compiler/src/execution_plan.rs
/// Why a `field` literal cannot be part of an execution plan.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum DeclaredFieldError {
    #[error("{}", .0.0.message)]
    Lookup(Diagnostic),
    #[error("`{0}` declares variables, which execution plans do not support yet.")]
    Variables(SelectableKey),
    #[error("A selection of `{0}` passes arguments, which execution plans do not support yet.")]
    Arguments(SelectableKey),
    #[error("A selection of `{0}` is `@loadable`, which execution plans do not support yet.")]
    Loadable(SelectableKey),
    #[error("`{0}` comes from the schema, and execution plans cannot select it yet.")]
    ProtocolSelectable(SelectableKey),
    #[error("A selection of `{0}` has a selection set, and `{0}` is declared without `to`.")]
    SelectionSetOnFieldWithoutTarget(SelectableKey),
    #[error("The `to` type of `{0}` did not parse.")]
    UnparsedTarget(SelectableKey),
    #[error("{0}")]
    DirectiveSet(DeserializationError),
}

/// Why a project has no `SourceDeclarations`.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error, derive_more::From)]
pub enum ExecutionPlanError<TNotFetchable: std::fmt::Display> {
    #[error("{0}")]
    Field(DeclaredFieldError),
    #[error("{}", .0.0.message)]
    #[from(skip)]
    Lookup(Diagnostic),
    #[error("{0}")]
    #[from(skip)]
    EntrypointNotFetchable(EntrypointNotFetchableError<TNotFetchable>),
    #[error("`{0}` is an entrypoint on an entity from the schema, which execution plans do not support yet.")]
    #[from(skip)]
    ProtocolEntrypoint(SelectableKey),
    #[error("`{0}` selects itself, directly or through other fields.")]
    #[from(skip)]
    Cycle(SelectableKey),
}

pub type ProfileExecutionPlanError<TProfile> = ExecutionPlanError<
    <<TProfile as CompilationProfile>::NetworkProtocol as NetworkProtocol>::NotFetchable,
>;
```

`SelectionSetOnFieldWithoutTarget` is a validation error first (`validation.rs`), and generation runs only when validation has none. The variant exists so that `resolve_selection` is total without a panic.

## The functions

```rust
// hypothetical crates/isograph_compiler/src/execution_plan.rs
/// Every `entity`, `field` and `entrypoint` literal of the source files `client` reads.
/// Caller: `isograph_cli::compile::generate_artifacts` (step 5).
pub fn source_declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<SourceDeclarations<LiteralContextOf<TProfile>>, ProfileExecutionPlanError<TProfile>>;

/// The `field entity.selectable` literal, with its own braces resolved.
/// Callers: `source_declarations`, `with_fields_of`.
#[memo]
pub fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<DeclaredField<LiteralContextOf<TProfile>>, DeclaredFieldError>;

/// The plan that constructs `entrypoint entity.selectable`. Its last step is the entrypoint's
/// field. Caller: `source_declarations`.
#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<ExecutionPlan, ProfileExecutionPlanError<TProfile>>;
```

`source_declarations` is a plain function. It is called once per compile, and its two inputs per literal are memos.

### `source_declarations`

```rust
// hypothetical crates/isograph_compiler/src/execution_plan.rs
pub fn source_declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Result<SourceDeclarations<LiteralContextOf<TProfile>>, ProfileExecutionPlanError<TProfile>> {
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
```

### `declared_field` and the resolution of braces

```rust
// hypothetical crates/isograph_compiler/src/execution_plan.rs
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
    match directive_set_opt::<SelectionDirectiveSet>(selection.directive_set.as_ref())
        .map_err(DeclaredFieldError::DirectiveSet)?
    {
        SelectionDirectiveSet::Loadable(_) => return DeclaredFieldError::Loadable(key).wrap_err(),
        SelectionDirectiveSet::None(EmptyDirectiveSet {}) => {}
    }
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
```

The match in `resolve_selection` is on two levels in every arm, which the "match levels" nit allows.

### `entrypoint_execution_plan` and the derivation

The derivation is decision 7 of the overview. The plan of a record is a function of the selection sets read on that record. No function takes a `&mut` parameter, and no value holds an index into another value.

- `step_fields` returns the fields those selection sets select, in step order. A field is after every field its own braces select. `InProgress::with` returns the list with one more field, or the cycle error, so no caller pairs a push with a pop.
- `step_selections` groups the selections of one field. `ToSelections.written` is an `IndexMap`, which holds each distinct selection set once, in the order readers first wrote them.
- `Step::values` lists the values a step constructs, in order. The values of every step, in step order, numbered from zero, are the positions. `ExecutionPlanStepKind` is made from the same `StepSelections`, so a step's kind and its number of positions cannot disagree.
- `ValuePositions::selection_set` turns a selection set into positions.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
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
```

`self.0[SelectedValue::of(selection).reference()]` in `ValuePositions::selection_set` indexes a `HashMap`, and is the one place this module can panic. The invariant is that every selection of a selection set read on a record reads a value that some step of the record's plan constructs. `step_fields` adds a field for every selection of every reader, and `step_selections` makes a value for every selection of that field. The type system does not express that a key built from one of those selections is in a map built from all of them. The alternative is an `Option` every caller unwraps.

### The result on the construction demo

For the literals of `demos/construction/src/HomePage.tsx` and `entrypoint Query.HomePage`:

- The root plan has three steps: `Query.user` (positions 0 and 1, `NotSelected`, two selection sets), `Query.Header` (position 2, `data` is `user` at 0), `Query.HomePage` (position 3, `data` is `Header` at 2 and `user` at 1).
- `Query.user`'s nested plan has five steps, in this order: `User.email` (position 0), `User.name` (positions 1 and 2, `Selected`, one selection set), `User.bestFriendId` (position 3), `User.bestFriend` (position 4, `data` is `bestFriendId` at 3), `User.friends` (position 5).
- `Query.user`'s selection sets are Header's `[email at 0, name at 2]` and HomePage's `[name at 1, bestFriend at 4, friends at 5]`.
- `User.name`'s nested plan is `Name.asString` with a nested `String.uppercase`. The nested plans of `User.bestFriend` and `User.friends` are one `User.name` step each, `Selected`, with no nested plan.

The hand-written plan at `demos/construction/src/__isograph/Query/HomePage/execution_plan.ts` has `name` before `email` under `user`. The derivation walks Header's braces first, and Header selects `email` first.

## Tests

In a `tests` module of `execution_plan.rs`, with `TestProfile` and `db.insert_disk_file` as `crates/isograph_compiler/src/entrypoint.rs` uses them. Fixtures are source text in the test. Each test asserts facts about the returned value with `assert_eq!` on the parts named. No test compares against a printed plan.

- The construction demo's literals: every fact of "The result on the construction demo".
- A field without braces: `data` is `None`.
- A field with empty braces `{}`: `data` is `Some` of an empty selection set, and the plan has one step.
- A field declared with `to` selected only without braces: `nested` is `None` and it fills one position.
- Two readers that wrote equal braces under one field: one selection set, and both readers have the same `value_index`.
- Two readers that wrote the same selections in a different order: two selection sets.
- A selection with an alias: the `PlanSelection`'s alias is the alias.
- One field selected on two records (`name` under `bestFriend` and under `friends`): each nested plan has its own step.
- `field User.Card { bestFriend { Card } }` with an entrypoint that reaches it: `Cycle`.
- A field with variable definitions: `Variables`. A selection with arguments: `Arguments`. A selection with `@loadable`: `Loadable`.
- `entrypoint Query.user` where `user` is declared with `to`: `EntrypointNotFetchable(ClientPointer)`.
- `source_declarations` on the demo's literals: four entities, ten fields, one entrypoint. With the `entrypoint` literal written in two files: one entrypoint.
- `field_directive_set`: `Disposable` for a field declared with `@disposable`, `None` without, `Deserialization` for `@updatable`, `Lookup` for a field no literal declares.
- A selection with `@updatable`: `DirectiveSet`.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

Clippy reports dead code for what only step 5 calls. `source_declarations` and the types are `pub` and exported, so they are not dead. If clippy still reports an item, the step stops and reports it. It does not add `#[expect(dead_code)]`.

As a PR this step is one commit: `Derive the declarations and execution plans of a project`.
