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
    /// The entity named in the field's `to` clause. `None`: the field is declared without `to`.
    pub target: Option<EntityName>,
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces. `None`: the declaration has none.
    pub data: Option<ReaderSelectionSet>,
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
/// Callers: `source_declarations`, `ensure_step`.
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
    let target = declaration
        .target_type
        .as_ref()
        .map(|target_type| {
            wrapper_of_type_annotation(target_type.item.reference())
                .and_then(|wrapper| wrapper.inner_values().next().copied())
                .ok_or(DeclaredFieldError::UnparsedTarget(key))
        })
        .transpose()?;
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
    let kind = match (selectable.kind.reference(), selection.selection_set.as_ref()) {
        (SelectableKind::Server(_), _) => {
            return DeclaredFieldError::ProtocolSelectable(key).wrap_err();
        }
        (SelectableKind::ClientField, None) => ReaderSelectionKind::Opaque,
        (SelectableKind::ClientField, Some(_)) => {
            return DeclaredFieldError::SelectionSetOnFieldWithoutTarget(key).wrap_err();
        }
        (SelectableKind::ClientPointer(_), None) => ReaderSelectionKind::WithoutSelectionSet,
        (SelectableKind::ClientPointer(target), Some(nested)) => {
            let target = target
                .target_entity()
                .ok_or(DeclaredFieldError::UnparsedTarget(key))?;
            ReaderSelectionKind::WithSelectionSet(resolve_selection_set(
                db,
                client,
                target,
                nested.item.reference(),
            )?)
        }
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

The derivation is decision 7 of the overview. The walk appends to arrays and hands out indexes into them, so it is a state machine and uses mutable builders. The builders are private to the module.

```rust
// hypothetical crates/isograph_compiler/src/execution_plan.rs
/// The steps on one record, while readers are still being walked.
#[derive(Default)]
struct StepsBuilder(Vec<StepBuilder>);

struct StepBuilder {
    field: SelectableKey,
    directive_set: SelectableDeclarationDirectiveSet,
    data: Option<Vec<SelectionRef>>,
    /// `Some` once a reader selected the field as a field declared with `to`.
    to: Option<ToStepBuilder>,
}

struct ToStepBuilder {
    without_selection_set: WithoutSelectionSet,
    nested: Option<NestedBuilder>,
}

#[derive(Default)]
struct NestedBuilder {
    steps: StepsBuilder,
    selection_sets: Vec<WalkedSelectionSet>,
}

/// One reader's braces under a field: as written, for comparing with the next reader's, and
/// as references into the nested steps.
struct WalkedSelectionSet {
    written: ReaderSelectionSet,
    selections: Vec<SelectionRef>,
}

/// A selection, as the step that constructs the selected field and which of that step's
/// positions the reader gets. Steps and selection sets are only appended, so both stay valid.
struct SelectionRef {
    alias: SelectionName,
    step: usize,
    slot: Slot,
}

enum Slot {
    /// The step's first position: an opaque field's value, or `noSelectionSet`'s.
    First,
    /// The position of the selection set at this index of `nested.selection_sets`.
    SelectionSet(usize),
}

impl Default for ToStepBuilder {
    fn default() -> Self {
        Self {
            without_selection_set: WithoutSelectionSet::NotSelected,
            nested: None,
        }
    }
}

#[memo]
pub fn entrypoint_execution_plan<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> Result<ExecutionPlan, ProfileExecutionPlanError<TProfile>> {
    let key = SelectableKey { entity, selectable };
    let entity_value = entity_named(db, client, entity)
        .as_ref()
        .map_err(|diagnostic| ExecutionPlanError::Lookup(diagnostic.clone()))?;
    let selectable_value = selectable_named(db, client, entity, selectable)
        .as_ref()
        .map_err(|diagnostic| ExecutionPlanError::Lookup(diagnostic.clone()))?;
    match entrypoint_root(db, client, entity_value, selectable_value)
        .map_err(ExecutionPlanError::EntrypointNotFetchable)?
    {
        EntrypointRoot::Source => {}
        EntrypointRoot::Protocol(_) => {
            return ExecutionPlanError::ProtocolEntrypoint(key).wrap_err();
        }
    }
    let mut steps = StepsBuilder::default();
    ensure_step(db, client, &mut steps, key, &mut Vec::new())?;
    let (plan, _) = finish(steps, Vec::new());
    plan.wrap_ok()
}

/// The index in `steps` of the step that constructs `key`, added now if `steps` has none.
/// The steps of the field's own braces are added before it. `in_progress` holds the fields
/// whose own braces are being walked.
fn ensure_step<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    steps: &mut StepsBuilder,
    key: SelectableKey,
    in_progress: &mut Vec<SelectableKey>,
) -> Result<usize, ProfileExecutionPlanError<TProfile>> {
    if let Some(index) = steps.0.iter().position(|step| step.field == key) {
        return index.wrap_ok();
    }
    if in_progress.contains(key.reference()) {
        return ExecutionPlanError::Cycle(key).wrap_err();
    }
    let field = declared_field(db, client, key.entity, key.selectable)
        .as_ref()
        .map_err(|error| ExecutionPlanError::Field(error.clone()))?;
    in_progress.push(key);
    let data = field
        .data
        .as_ref()
        .map(|data| walk_selection_set(db, client, steps, data, in_progress))
        .transpose()?;
    in_progress.pop();
    steps.0.push(StepBuilder {
        field: key,
        directive_set: field.directive_set,
        data,
        to: None,
    });
    (steps.0.len() - 1).wrap_ok()
}

/// Adds to `steps` a step for each field `selection_set` selects, registers each selection
/// with its step, and returns the selections as references into `steps`.
fn walk_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    steps: &mut StepsBuilder,
    selection_set: &ReaderSelectionSet,
    in_progress: &mut Vec<SelectableKey>,
) -> Result<Vec<SelectionRef>, ProfileExecutionPlanError<TProfile>> {
    selection_set
        .0
        .iter()
        .map(|selection| {
            let step = ensure_step(db, client, steps, selection.field, in_progress)?;
            let slot = match selection.kind.reference() {
                ReaderSelectionKind::Opaque => Slot::First,
                ReaderSelectionKind::WithoutSelectionSet => {
                    steps.0[step]
                        .to
                        .get_or_insert_with(ToStepBuilder::default)
                        .without_selection_set = WithoutSelectionSet::Selected;
                    Slot::First
                }
                ReaderSelectionKind::WithSelectionSet(written) => {
                    let nested = steps.0[step]
                        .to
                        .get_or_insert_with(ToStepBuilder::default)
                        .nested
                        .get_or_insert_with(NestedBuilder::default);
                    let existing = nested
                        .selection_sets
                        .iter()
                        .position(|walked| walked.written == *written);
                    match existing {
                        Some(index) => Slot::SelectionSet(index),
                        None => {
                            let selections = walk_selection_set(
                                db,
                                client,
                                &mut nested.steps,
                                written,
                                in_progress,
                            )?;
                            nested.selection_sets.push(WalkedSelectionSet {
                                written: written.clone(),
                                selections,
                            });
                            Slot::SelectionSet(nested.selection_sets.len() - 1)
                        }
                    }
                }
            };
            SelectionRef {
                alias: selection.alias,
                step,
                slot,
            }
            .wrap_ok()
        })
        .collect()
}

/// `steps` as a plan, and `readers`, the selection sets that read `steps`' values, as
/// positions in them. A step's positions follow the previous step's.
fn finish(
    steps: StepsBuilder,
    readers: Vec<Vec<SelectionRef>>,
) -> (ExecutionPlan, Vec<PlanSelectionSet>) {
    let positions: Vec<StepPositions> = steps
        .0
        .iter()
        .scan(0, |next, step| {
            let without_selection_set = match step.to.as_ref().map(|to| to.without_selection_set)
            {
                Some(WithoutSelectionSet::Selected) => 1,
                Some(WithoutSelectionSet::NotSelected) | None => 0,
            };
            let positions = StepPositions {
                first: *next,
                without_selection_set,
            };
            *next += match step.to.as_ref() {
                None => 1,
                Some(to) => {
                    without_selection_set
                        + to.nested
                            .as_ref()
                            .map_or(0, |nested| nested.selection_sets.len())
                }
            };
            positions.wrap_some()
        })
        .collect();
    let resolve = |selections: Vec<SelectionRef>| {
        PlanSelectionSet(
            selections
                .into_iter()
                .map(|selection| {
                    let step = positions[selection.step].reference();
                    PlanSelection {
                        alias: selection.alias,
                        value_index: step.first
                            + match selection.slot {
                                Slot::First => 0,
                                Slot::SelectionSet(index) => step.without_selection_set + index,
                            },
                    }
                })
                .collect(),
        )
    };
    let plan = ExecutionPlan(
        steps
            .0
            .into_iter()
            .map(|step| ExecutionPlanStep {
                field: step.field,
                directive_set: step.directive_set,
                data: step.data.map(&resolve),
                kind: match step.to {
                    None => ExecutionPlanStepKind::Opaque,
                    Some(to) => ExecutionPlanStepKind::To(ToStep {
                        without_selection_set: to.without_selection_set,
                        nested: to.nested.map(|nested| {
                            let (steps, selection_sets) = finish(
                                nested.steps,
                                nested
                                    .selection_sets
                                    .into_iter()
                                    .map(|walked| walked.selections)
                                    .collect(),
                            );
                            NestedPlan {
                                steps,
                                selection_sets,
                            }
                        }),
                    }),
                },
            })
            .collect(),
    );
    (plan, readers.into_iter().map(resolve).collect())
}

/// Where one step's positions are in its plan's values.
struct StepPositions {
    first: usize,
    /// 1 when the step has a position for readers without braces, else 0.
    without_selection_set: usize,
}
```

The code above is the design. Where it does not compile as written (a borrow, a missing `Copy`, a method name), the fix keeps the types, the signatures and the order of steps and positions. A fix that needs a different type, an `Rc`, a `RefCell` or a clone of a builder stops the step and goes to the main chat.

`steps.0[step]` and `positions[selection.step]` index with a `usize` the builder itself handed out. They are the two places this module can panic. The alternative is an `Option` every caller unwraps.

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
