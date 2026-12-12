# Step 4: the compiler derives the execution plan of an entrypoint and writes it as `execution_plan.ts`

[overview.md](overview.md) is the overview. Its decisions 5, 7, 8, 10, 11 and 14 apply to this step. [10-artifact-memos.md](10-artifact-memos.md) states the memos of this step and the rules they follow. This document links to the sections of that document by name and does not repeat them.

This step adds, in `crates/isograph_compiler`, the lookups and the planner that derive the execution plan of an `entrypoint` literal. It adds, in `crates/typescript_artifacts`, the memo that prints that plan as `<Entity>/<field>/execution_plan.ts`. After this step the compiler writes `iso.ts`, `tsconfig.json`, and one `execution_plan.ts` per entrypoint. The text of `iso.ts` and the text of `tsconfig.json` do not change in this step. Step 5 adds the other files.

Upstream has no execution plan. Upstream's nearest equivalent is the reader AST plus the merged selection map of an entrypoint (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs`), which this step does not use.

Every function of this step is a memo, or it is a plain function for a reason that doc 10 states next to the function. ["The memos"](10-artifact-memos.md#the-memos) lists each memo with its arguments, its result and what it reads. ["Rules this design follows"](10-artifact-memos.md#rules-this-design-follows) and ["pico facts this design relies on"](10-artifact-memos.md#pico-facts-this-design-relies-on) state the rules and the pico behaviour that the memos depend on.

## What is supported

Every function of this step returns `DiagnosticResult`. A function returns `Err` only for what the function itself needs, so a broken field that an entrypoint does not reach does not fail that entrypoint's plan. ["Each memo against the rule on failure"](10-artifact-memos.md#each-memo-against-the-rule-on-failure) states this for each memo.

The plan of an entrypoint is an error when the plan reaches one of these constructs. `X.y` in a message is the field.

- A selection of a field that is not defined, or that is defined more than once, returns the message of `selectable_named`: "Field `X.y` is not defined." or "Field `X.y` is defined more than once.".
- A `field` literal that declares variables returns "`X.y` declares variables, which execution plans do not support yet.".
- A selection that passes arguments returns "A selection of `X.y` passes arguments, which execution plans do not support yet.".
- Braces under a selection of a field that is declared without `to` return "Field `X.y` has no target to select into.", which is the message of `SelectionSetOnFieldWithoutTargetError`.
- A field whose type after `to` did not parse (`to [!]`) returns "The `to` type of `X.y` did not parse.".
- A field whose directive list is not a `SelectableDeclarationDirectiveSet` returns the message of the `DeserializationError`.
- A field whose own braces reach the field itself, through any chain of braces, returns "`X.y` selects itself, directly or through other fields.".

The `execution_plan.ts` of an entrypoint is also an error in two cases. A field that has a step and whose literal is not assigned to an exported const returns "The `field X.y` literal is not assigned to an exported const.". A config without `output_directory` returns "The config has no `output_directory`.".

When any artifact memo returns an error, the compiler logs the message, writes no file and deletes no file. Every error of this step is a `Diagnostic` without a location, and none is a diagnostic in the editor. That is later work (overview, "Later").

Every step is generated with `args: []`, because a plan with variables or arguments is an error.

## The directive set of a field: `field_directive_set`

`SelectableDeclarationDirectiveSet` is the directive set of a `field` declaration (step 2). This step adds `directive_set_opt`, which deserializes the directive list of a node that may have no list, and the memo `field_directive_set`, which answers "what is the directive set of this field". The parser does not change in this step.

```rust
// from crates/isograph_compiler/src/directive_set.rs
/// The directive set of a node whose directive list is `directives`. A node without a list
/// has the set that no directive deserializes to.
pub fn directive_set_opt<'de, T: Deserialize<'de>>(
    directives: Option<&'de WithSpan<IsographFieldDirectiveList>>,
) -> Result<T, DeserializationError> {
    from_directives(directives.into_iter().flat_map(|list| list.item.0.iter()))
}

/// The directive set of the `field` declaration of `field`. Caller: `declared_field`.
#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let declaration = field_declaration(db, client, field)
        .as_ref()
        .map_err(Clone::clone)?;
    directive_set_opt(declaration.declaration.directive_set.as_ref())
        .map_err(|error| Diagnostic::new(error.to_string(), None))
}
```

`directive_set_opt` has one caller, `field_directive_set`. A field declaration without a directive list has the set `SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {})`.

The diagnostic of a list that does not deserialize has no location. ["`declared_field`"](10-artifact-memos.md#declared_field) states the reason, and the reason `DeserializationError` stays an error type.

The planner does not read the directive list of a selection. Validation deserializes that list into `EmptyDirectiveSet` and reports a list that does not deserialize, and `compile` generates artifacts only when validation reports nothing.

## The types

The plan types are in `crates/isograph_compiler/src/execution_plan.rs`, and `crates/isograph_compiler/src/lib.rs` exports them.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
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
```

`WithoutSelectionSet` is an enum where the runtime has `selectedWithoutSelectionSet: boolean`. The runtime has four step kinds. Each is one combination of `directive_set` (`Disposable` or `None`) and `kind` here.

The facts of a field and the braces of a field are two values.

- `DeclaredField` holds the target, the directive set and the variables of a `field` literal. ["`declared_field`"](10-artifact-memos.md#declared_field) defines `DeclaredField` and `FieldVariables`. `DeclaredFieldTarget`, below, is `SelectableKind` without `Unparsed`.
- `ReaderSelectionSet` holds the braces of a field as written, without spans, and no selection in it has been looked up. ["The braces of a field"](10-artifact-memos.md#the-braces-of-a-field) defines `ReaderSelectionSet`, `ReaderSelection` and `SelectionArguments`, which are in `crates/isograph_compiler/src/field_declaration.rs`.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// What a `field` literal points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredFieldTarget {
    /// The field is declared without `to`.
    Opaque,
    /// The first entity that the type after `to` names.
    To(EntityName),
}
```

This step has no error type. `SelectionSetOnFieldWithoutTargetError` in `crates/isograph_compiler/src/validation.rs` holds the message for braces under a field declared without `to`. Validation, `selectable_target`, `selection_set_target` and the planner all build that message from it.

## The functions

`crates/isograph_compiler/src/schema.rs` gains three memos.

- `selectable_kind` is a memo that returns the `SelectableKind` of one selectable. Its result holds no span, so an edit that only moves a declaration does not re-invoke its readers.
- `selection_set_target` is a memo that returns the entity that braces under a selection of one selectable select on.
- `entrypoint_keys` is a memo that returns the key of every `entrypoint` literal, each once, in key order.

["Resolving a selection"](10-artifact-memos.md#resolving-a-selection) has `selectable_kind`, `selection_set_target`, `SelectableKind::target_entity` and the body of `selectable_target`. ["The three lists of keys"](10-artifact-memos.md#the-three-lists-of-keys) has `entrypoint_keys`. The other two lists of that section are added by step 5.

`crates/isograph_compiler/src/field_declaration.rs` gains one memo.

- `selectable_reader_selection_set` is a memo that returns the braces of one `field` literal as a `ReaderSelectionSet`. It looks up no selected field. ["The braces of a field"](10-artifact-memos.md#the-braces-of-a-field) has it.

`crates/isograph_compiler/src/execution_plan.rs` is new.

- `declared_field` is a memo that returns the `DeclaredField` of one `field` literal. It does not read the field's braces. ["`declared_field`"](10-artifact-memos.md#declared_field) has it.
- `entrypoint_execution_plan` is a plain function that returns the plan of one entrypoint, borrowed from the result of `record_plan`. It plans a selection set that has one selection, the entrypoint's field without braces, so the entrypoint's field is the last step. ["`entrypoint_execution_plan`"](10-artifact-memos.md#entrypoint_execution_plan) has it.
- `record_plan` is a memo that returns the plan for one record. Its key is the record's entity and the selection sets read on the record. ["`record_plan`"](10-artifact-memos.md#record_plan) has it.
- `fields_selected_by` and `field_does_not_select_itself` are the two memos of the cycle check. ["The cycle check"](10-artifact-memos.md#the-cycle-check) has them, and states why they keep `record_plan` from calling itself with its own key.

### The derivation

The derivation is decision 7 of the overview. The plan of a record is a function of the record's entity and of the selection sets read on that record. `record_plan` is that function. The plan of the records under a field is another call of `record_plan`, with the braces that readers wrote under the field. No value holds an index into another value.

- `step_fields` returns the fields that those selection sets select, in step order. A field comes after every field that its own braces select. `with_fields_of` looks up a selection where it reads it: it calls `declared_field` for the selected field's target, directive set and variables, and `selectable_reader_selection_set` for the selected field's own braces. It runs the cycle check before it enters those braces.
- `step_selections` groups the selections of one field. `ToSelections.written` is an `IndexSet`, which holds each distinct selection set once, in the order in which readers first wrote them.
- `Step::values` lists the values that a step constructs, in order. The values of every step, in step order, numbered from zero, are the positions. `step_kind` makes the `ExecutionPlanStepKind` from the same `StepSelections`, so a step's kind and its number of positions cannot disagree.
- `ValuePositions::selection_set` turns a selection set into positions.

["The helpers inside `record_plan`"](10-artifact-memos.md#the-helpers-inside-record_plan) has `SelectedValue`, `StepField`, `ToSelections`, `step_fields`, `with_fields_of`, `without_arguments`, `without_variables`, `step_selections`, `nested_plan` and `ValuePositions::selection_set` in full, and states why each helper is a plain function. The other helpers are below.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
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
            .chain(to.written.iter().map(|selection_set| SelectedValue {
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

fn step_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selections: &StepSelections<'_>,
) -> DiagnosticResult<ExecutionPlanStepKind> {
    match selections {
        StepSelections::Opaque => ExecutionPlanStepKind::Opaque.wrap_ok(),
        StepSelections::To(to) => ExecutionPlanStepKind::To(ToStep {
            without_selection_set: to.without_selection_set,
            nested: nested_plan(db, client, to)?,
        })
        .wrap_ok(),
    }
}

/// The position of each value of one record's plan in the plan's values.
struct ValuePositions<'a>(HashMap<SelectedValue<'a>, usize>);
```

`ValuePositions::selection_set` indexes the `HashMap`, and that index is the one place in this module that can panic. ["The helpers inside `record_plan`"](10-artifact-memos.md#the-helpers-inside-record_plan) states the invariant.

### The result on the construction demo

The literals of `demos/construction/src/HomePage.tsx` and `entrypoint Query.HomePage` give this plan.

- The root plan has three steps: `Query.user` (positions 0 and 1, `NotSelected`, two selection sets), `Query.Header` (position 2, `data` is `user` at 0), `Query.HomePage` (position 3, `data` is `Header` at 2 and `user` at 1).
- `Query.user`'s nested plan has five steps, in this order: `User.email` (position 0), `User.name` (positions 1 and 2, `Selected`, one selection set), `User.bestFriendId` (position 3), `User.bestFriend` (position 4, `data` is `bestFriendId` at 3), `User.friends` (position 5).
- `Query.user`'s selection sets are Header's `[email at 0, name at 2]` and HomePage's `[name at 1, bestFriend at 4, friends at 5]`.
- `User.name`'s nested plan is `Name.asString` with a nested `String.uppercase`. The nested plans of `User.bestFriend` and `User.friends` are one `User.name` step each, `Selected`, with no nested plan.

Under `user`, the `email` step comes before the `name` step. The steps of a record follow the order in which its selections are first read, and `Header`, the first reader of the user's record, selects `email` first.

## `execution_plan.ts`

`crates/typescript_artifacts/src/execution_plan.rs` holds the memo `execution_plan_artifact`, which returns the path and the text of the `execution_plan.ts` of one entrypoint, and its builder `execution_plan_module`. ["The artifact memos"](10-artifact-memos.md#the-artifact-memos) has the memo and the builder's signature. The builder turns the entrypoint's `ExecutionPlan` into a `TypeScriptModule`: a type import from `@isograph/runtime`, one value import per source file, a `let` that holds the plan, and a default export that builds the plan on the first call and keeps it.

`demos/construction/src/__isograph/Query/HomePage/execution_plan.ts` is the file for `entrypoint Query.HomePage`. The file starts with these lines.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import {
  asString as Name__asString__resolver,
  Header as Query__Header__resolver,
  HomePage as Query__HomePage__resolver,
  user as Query__user__resolver,
  uppercase as String__uppercase__resolver,
  bestFriendId as User__bestFriendId__resolver,
  bestFriend as User__bestFriend__resolver,
  email as User__email__resolver,
  friends as User__friends__resolver,
  name as User__name__resolver,
} from '../../../HomePage';

let executionPlan: ExecutionPlan | null = null;
// on the Query record
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: {
      // on each record that `user` leads to
      steps: [
        {
          kind: 'ConstructField',
          field: User__email__resolver,
          args: [],
          data: null,
          // valueIndex 0. `email` without braces
          selectedWithoutSelectionSet: true,
          nested: null,
        },
```

The file ends with these lines. They are the two selection sets under `user`, the step of `Header` and the step of `HomePage`.

```ts
// generated by crates/typescript_artifacts/src/execution_plan.rs
      selectionSets: [
        // valueIndex 0. Braces under `user`
        [
          {
            alias: 'email' as SelectionName,
            valueIndex: 0,
          },
          {
            alias: 'name' as SelectionName,
            valueIndex: 2,
          },
        ],
        // valueIndex 1. Braces under `user`
        [
          {
            alias: 'name' as SelectionName,
            valueIndex: 1,
          },
          {
            alias: 'bestFriend' as SelectionName,
            valueIndex: 4,
          },
          {
            alias: 'friends' as SelectionName,
            valueIndex: 5,
          },
        ],
      ],
    },
  },
  // valueIndex 2
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
    // Header's braces: { user { email name { asString { uppercase } } } }
    data: [
      {
        alias: 'user' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
  {
    kind: 'ConstructOpaqueField',
    field: Query__HomePage__resolver,
    args: [],
    // HomePage's braces: { Header user { name bestFriend { name } friends { name } } }
    data: [
      {
        alias: 'Header' as SelectionName,
        valueIndex: 2,
      },
      {
        alias: 'user' as SelectionName,
        valueIndex: 1,
      },
    ],
  },
]);
```

- The module has one value import per source file, with one specifier per field that the plan has a step for, at any depth.
- The module imports `SelectionName` only when the plan has at least one selection.
- A step is an object with the properties in this order: `kind`, `field`, `args`, `data`, and for a `To` step `selectedWithoutSelectionSet` and `nested`.
- `kind` is `ConstructOpaqueField`, `ConstructDisposableOpaqueField`, `ConstructField` or `ConstructDisposableField`, from the step's `kind` and `directive_set`.
- `args` is `[]`.
- `data` is `null` or the array of `{ alias: '<alias>' as SelectionName, valueIndex: <n> }`.
- `nested` is `null` or `{ steps: [...], selectionSets: [[...], ...] }`.

### The comments in the plan

The index of a value in a plan's values is not written anywhere in the plan itself, so the module has comments that state it.

- `on the <Entity> record` is above the export. `<Entity>` is the entrypoint's entity.
- ``on each record that `<field>` leads to`` is above the `steps` of a nested plan.
- `valueIndex <n>` is above the step of a field declared without `to`. `<n>` is the index of the step's value in the plan's values.
- ``valueIndex <n>. `<field>` without braces`` is above `selectedWithoutSelectionSet` in the step of a field declared with `to` that some reader selects without braces.
- ``valueIndex <n>. Braces under `<field>` `` is above each selection set in `selectionSets`.
- `<field>'s braces: { ... }` is above `data` when the step's field has braces. The text in the braces is the field's own braces as `selectable_reader_selection_set` returns them: the alias of each selection, separated by spaces, with the braces under a selection after its alias.

A `valueIndex` comment is printed only for a value that a selection reads. A selection that reads a value of a plan is a selection in the own braces of a field of that plan, or a selection in one of the selection sets that readers wrote on the plan's record. No selection reads the value of the entrypoint's field, so the last step of the root plan has no `valueIndex` comment.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
/// The indices of a plan's values that a selection reads.
struct ReadIndices(BTreeSet<usize>);

impl ReadIndices {
    /// The indices that the own braces of `plan`'s fields and `selection_sets` read.
    fn of(plan: &ExecutionPlan, selection_sets: &[PlanSelectionSet]) -> Self {
        ReadIndices(
            plan.0
                .iter()
                .filter_map(|step| step.data.as_ref())
                .chain(selection_sets)
                .flat_map(|selection_set| selection_set.0.iter())
                .map(|selection| selection.value_index)
                .collect(),
        )
    }

    /// `valueIndex <index><description>` when a selection reads `index`.
    fn comment(&self, index: usize, description: &str) -> Option<String> {
        self.0
            .contains(index.reference())
            .then(|| format!("valueIndex {index}{description}"))
    }
}

/// How many values `step` appends to its plan's values. A field without `to` appends one. A
/// field with `to` appends one when it is selected without braces, then one for each selection
/// set under it.
fn value_count(step: &ExecutionPlanStep) -> usize {
    match step.kind.reference() {
        ExecutionPlanStepKind::Opaque => 1,
        ExecutionPlanStepKind::To(to) => {
            without_selection_set_count(to.without_selection_set)
                + nested_of(step).map_or(0, |nested| nested.selection_sets.len())
        }
    }
}

fn without_selection_set_count(without_selection_set: WithoutSelectionSet) -> usize {
    match without_selection_set {
        WithoutSelectionSet::Selected => 1,
        WithoutSelectionSet::NotSelected => 0,
    }
}
```

`plan_expression` gives each step the index of its first value, which is the sum of `value_count` of the steps before it, and asks `ReadIndices::comment` for each comment. `step_expression` and `to_properties` receive that index. Each of the three takes `db` and `client` because `step_expression` reads `selectable_reader_selection_set` for the comment above `data`. ["Plan comments"](10-artifact-memos.md#plan-comments) has that read, and `selection_text`, which prints one selection of the braces.

```rust
// from crates/typescript_artifacts/src/execution_plan.rs
/// The steps of `plan`. `selection_sets` are the braces readers wrote on the plan's record. A
/// comment gives the index of each of the plan's values that a selection reads: above the step
/// of a field without `to`, and inside the step of a field with `to`.
fn plan_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plan: &ExecutionPlan,
    selection_sets: &[PlanSelectionSet],
) -> DiagnosticResult<Expression>

/// `step`, which fills the positions from `first_value` on.
fn step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    step: &ExecutionPlanStep,
    first_value: usize,
    read: &ReadIndices,
) -> DiagnosticResult<Expression>

/// `selectedWithoutSelectionSet` and `nested` of the step `step`, whose kind is `to`. A comment
/// gives the index of each value the step appends that a selection reads.
fn to_properties<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    step: &ExecutionPlanStep,
    to: &ToStep,
    first_value: usize,
    read: &ReadIndices,
) -> DiagnosticResult<Vec<ObjectProperty>>
```

A comment is a field of the node that it is printed above: `ExportDefault.comment`, `ObjectProperty.comment` and `ArrayElement.comment`. swc prints a comment above the node whose span starts at the comment's position, so `crates/typescript_artifacts/src/swc.rs` gives each commented node a span that no other node has.

```rust
// from crates/typescript_artifacts/src/swc.rs
/// The line comments of a module, in the order the conversion reaches them. swc prints a
/// comment above the node whose span starts at the comment's position, so the comment at index
/// `i` is at position `i + 1`, and position 0 is the span of every node without a comment.
struct LineComments(Vec<String>);

impl LineComments {
    /// A span that no other node has, above which swc prints `// <comment>`.
    fn span_below(&mut self, comment: &str) -> Span {
        self.0.push(comment.to_owned());
        let position = BytePos(self.0.len() as u32);
        Span::new(position, position)
    }

    /// `span_below`, or the span of a node without a comment.
    fn span_below_opt(&mut self, comment: Option<&str>) -> Span {
        comment.map_or(DUMMY_SP, |comment| self.span_below(comment))
    }
}
```

`swc::print` adds the comment at index `i` as a leading line comment at position `i + 1`, and passes the comments to the emitter.

## The module model

`crates/typescript_artifacts/src/module.rs` gains what the plan module needs: imports on a module, `let <name>: <type> = null`, `export default`, union types, the `null` keyword, and expressions. This step renames `FunctionParam` to `TypedName`, because the `let` has the same pair of a name and a type. Every type in the file is `pub(crate)`.

```rust
// from crates/typescript_artifacts/src/module.rs
/// A TypeScript module: its path, its imports, and its items, in order.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypeScriptModule {
    pub path: ArtifactPath,
    pub imports: Vec<Import>,
    pub items: Vec<TypeScriptItem>,
}

/// `import { <specifier>, ... } from '<from>';`, with `type` after `import` for
/// `ImportKind::Type`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Import {
    pub kind: ImportKind,
    pub specifiers: Vec<ImportSpecifier>,
    pub from: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ImportKind {
    Type,
    Value,
}

/// `<imported> as <local>`, or `<imported>` when `local` is `None`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ImportSpecifier {
    pub imported: String,
    pub local: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptItem {
    /// `type <name><params> = <type>;`
    TypeAlias(TypeAlias),
    /// `export function <name>(<params>): <type> { throw new Error("<message>"); }`
    ExportedThrowingFunction(ThrowingFunction),
    /// `let <name>: <type> = null;`
    NullInitializedLet(TypedName),
    /// `export default <expression>;`
    ExportDefault(ExportDefault),
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ExportDefault {
    /// `// <comment>` on the line above the export.
    pub comment: Option<String>,
    pub expression: Expression,
}

/// A name and its type: a function parameter, or a `let`.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct TypedName {
    pub name: String,
    pub type_: TypeScriptType,
}

/// A TypeScript type.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum TypeScriptType {
    Keyword(TypeScriptKeyword),
    /// `Name<Args>`, or `Name` with no arguments.
    Reference(TypeReference),
    Function(Box<FunctionType>),
    /// `A | B`
    Union(Vec<TypeScriptType>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TypeScriptKeyword {
    String,
    Any,
    Null,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Expression {
    Identifier(String),
    String(String),
    Number(usize),
    Boolean(BooleanLiteral),
    Null,
    Array(Vec<ArrayElement>),
    Object(Vec<ObjectProperty>),
    /// `<expression> as <type>`
    As(Box<AsExpression>),
    /// `(<params>): <return_type> => <body>`
    Arrow(Box<ArrowFunction>),
    /// `(<target> ??= <value>)`
    NullishAssign(Box<NullishAssign>),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum BooleanLiteral {
    True,
    False,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ObjectProperty {
    /// `// <comment>` on the line above the property.
    pub comment: Option<String>,
    pub name: String,
    pub value: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrayElement {
    /// `// <comment>` on the line above the element.
    pub comment: Option<String>,
    pub value: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct AsExpression {
    pub expression: Expression,
    pub type_: TypeScriptType,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ArrowFunction {
    pub params: Vec<TypedName>,
    pub return_type: Option<TypeScriptType>,
    pub body: Expression,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct NullishAssign {
    pub target: String,
    pub value: Expression,
}
```

`BooleanLiteral` is an enum of the two literals `true` and `false` of TypeScript's syntax. A property name is always an identifier, because an alias is an identifier.

The constructors of an import sort what they are given.

```rust
// from crates/typescript_artifacts/src/module.rs
    /// One `import <kind> { <specifiers> } from '<from>';` for each distinct `from` of
    /// `specifiers`, which are pairs of a `from` and a specifier.
    pub(crate) fn named_by_module(
        kind: ImportKind,
        specifiers: impl IntoIterator<Item = (String, ImportSpecifier)>,
    ) -> Vec<Import>

    /// `import <kind> { <specifiers> } from '<from>';`, with `specifiers` sorted by local name.
    pub(crate) fn named(
        kind: ImportKind,
        mut specifiers: Vec<ImportSpecifier>,
        from: String,
    ) -> Self

/// `imports`, one group of a module's imports, sorted by specifier.
pub(crate) fn sorted_group(mut imports: Vec<Import>) -> Vec<Import>
```

`named_by_module` and `named` are associated functions of `Import`. `ImportSpecifier::plain(imported)` makes `<imported>`, and `ImportSpecifier::renamed(imported, local)` makes `<imported> as <local>`.

`crates/typescript_artifacts/src/swc.rs` stays the one module that names swc. It converts each model type to the `swc_ecma_ast` node of the same syntax, and `swc::print` prints `module.imports` before `module.items`.

- An `Import` becomes an `ImportDecl` whose `type_only` is true for `ImportKind::Type`. Each specifier becomes an `ImportNamedSpecifier`, with `imported` set when `local` is `Some`.
- `NullInitializedLet` becomes a `VarDecl` with `kind: Let` and a `Lit::Null` initializer.
- `ExportDefault` becomes an `ExportDefaultExpr`.
- `Union` becomes a `TsUnionType`.
- `Array` becomes an `ArrayLit`, and `Object` becomes an `ObjectLit` of `KeyValueProp`.
- `As` becomes a `TsAsExpr`.
- `Arrow` becomes an `ArrowExpr` with an expression body.
- `NullishAssign` becomes a `ParenExpr` of an `AssignExpr` with `AssignOp::NullishAssign`.

## Names and import paths

One module, `crates/typescript_artifacts/src/names.rs`, holds every name that two artifacts must agree on.

```rust
// from crates/typescript_artifacts/src/names.rs
pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const RUNTIME: &str = "@isograph/runtime";

pub(crate) const EXECUTION_PLAN_FILE: &str = "execution_plan";

/// `User__bestFriend__resolver`
pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    format!("{}__{}__resolver", key.entity, key.selectable)
}

/// `User/bestFriend`
pub(crate) fn field_folder(key: SelectableKey) -> String {
    format!("{}/{}", key.entity, key.selectable)
}

/// The path of the artifact `<stem>.ts` of `key`, relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}.ts", field_folder(key))
}

/// The specifier, from a file in a field's folder, of the source file whose specifier from
/// `iso.ts` is `from_artifact_folder`.
pub(crate) fn source_from_field_folder(from_artifact_folder: &str) -> String {
    format!("../../{from_artifact_folder}")
}
```

Import specifiers have no file extension.

- `source_from_artifact_folder` is a memo in `crates/typescript_artifacts/src/project.rs` that returns the specifier of a source file from `iso.ts`. ["The artifact folder is a source"](10-artifact-memos.md#the-artifact-folder-is-a-source) has it. For `src/HomePage.tsx` and the artifact folder `src/__isograph` the specifier is `../HomePage`.
- `source_from_field_folder` returns the specifier of the same file from a file in `<Entity>/<field>/`. For the same file it is `../../../HomePage`.
- `field_export` is a memo in `project.rs` that returns the exported const name and the source file of one `field` literal, as a `SourceExport`. ["`project.rs`"](10-artifact-memos.md#projectrs) has `SourceExport` and `field_export`. The plan module imports each field as `<export name> as <Entity>__<field>__resolver`.

The type import from the runtime comes first. The value imports follow, one per source file, sorted by specifier. The specifiers of one import are sorted by local name, in byte order. In byte order `I` comes before `_`, so `User__bestFriendId__resolver` comes before `User__bestFriend__resolver`.

The formatter keeps the order of the specifiers. dprint sorts named imports case-insensitively by imported name unless told otherwise, so `configuration()` sets it to keep the order it is given, as it already does for import declarations.

```rust
// from crates/typescript_artifacts/src/format.rs, before
        .module_sort_import_declarations(SortOrder::Maintain)
        .module_blank_lines_after_imports(1)
```

```rust
// from crates/typescript_artifacts/src/format.rs, after
        .module_sort_import_declarations(SortOrder::Maintain)
        .import_declaration_sort_named_imports(SortOrder::Maintain)
        .module_blank_lines_after_imports(1)
```

## The compile path

`HostLanguage::generate_artifacts` takes the database and the client, and returns each artifact borrowed from the result of the memo that made it. ["`HostLanguage::generate_artifacts`"](10-artifact-memos.md#hostlanguagegenerate_artifacts) has the trait method, the TypeScript host's implementation, and what the test hosts return.

`TypeScriptHostLanguage::generate_artifacts` calls `typescript_artifacts::generate_artifacts`, which in this step returns `iso.ts`, the execution plan of each entrypoint, and `tsconfig.json`.

```rust
// from crates/typescript_artifacts/src/lib.rs
/// The path and text of every artifact: `iso.ts`, then the execution plan of each
/// entrypoint, then `tsconfig.json`, each borrowed from the result of the memo that made it.
/// `Err` when any one artifact cannot be made. Caller:
/// `TypeScriptHostLanguage::generate_artifacts`.
pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let entrypoints = entrypoint_keys(db, client)
        .iter()
        .map(|key| execution_plan::execution_plan_artifact(db, client, key.entity, key.selectable));
    std::iter::once(iso::iso_artifact(db))
        .chain(entrypoints)
        .map(|artifact| artifact.as_ref().map_err(Clone::clone))
        .chain(std::iter::once(tsconfig_artifact(db).wrap_ok()))
        .collect()
}
```

`iso.ts` is a constant module in this step, so its memo takes only the database.

```rust
// from crates/typescript_artifacts/src/iso.rs
/// `iso.ts`. Caller: `generate_artifacts`.
#[memo]
pub(crate) fn iso_artifact<TProfile: CompilationProfile>(
    _db: &IsographDb<TProfile>,
) -> DiagnosticResult<(ArtifactPath, String)> {
    printed(iso_module())
}
```

- ["`generate_artifacts`"](10-artifact-memos.md#generate_artifacts) has `tsconfig_artifact`, and states why `generate_artifacts` is a plain function.
- ["Printing"](10-artifact-memos.md#printing) has `printed` and `formatted`, which return `DiagnosticResult`.
- ["Which crate holds the memos"](10-artifact-memos.md#which-crate-holds-the-memos) has `TypeScriptLiteralContext`, `IsoCall` and `AssociatedJsFunction`, which live in `typescript_artifacts` because `field_export` reads `const_export_name`. `isograph_extract_typescript` re-exports them.
- ["The artifact folder is a source"](10-artifact-memos.md#the-artifact-folder-is-a-source) has the singleton `RelativePathToArtifactFolder`, `intern_artifact_folder`, and the place where the daemon sets the singleton.

`compile` calls `generate_artifacts` of `crates/isograph_cli/src/compile.rs` only when `project_errors` is empty.

```rust
// from crates/isograph_cli/src/compile.rs
/// The write of every artifact whose text differs from the artifact folder's. No effects when
/// the config has no `output_directory`, when an artifact cannot be made, or when nothing
/// changed.
fn generate_artifacts<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let Some(folder) = state.artifact_folder.clone() else {
        return no_effects();
    };
    let client = state.compile_input().client;
    let Some(files) = TProfile::HostLanguage::generate_artifacts(state.db.reference(), client)
        .map_err(|error| tracing::error!(error = %error.0.message, "artifacts not written"))
        .ok()
    else {
        return no_effects();
    };
    state
        .artifact_files
        .replace(files.as_slice())
        .map(|changes| {
            IsographEffect::WriteArtifacts(WriteArtifactsEffect { folder, changes }.boxed())
        })
        .into_iter()
        .collect()
}
```

["`compile`"](10-artifact-memos.md#compile) has `ArtifactFiles::replace`, which copies a text only when it differs from the text it holds for that path.

`typescript_artifacts` gains the dependencies `common_lang_types`, `intern`, `pathdiff`, `pico`, `pico_macros` and `tracing`, and the dev-dependency `isograph_extract_typescript`. It loses `thiserror`. `isograph_compiler` gains `indexmap`.

## The demo

`demos/construction/src/__isograph/Query/HomePage/execution_plan.ts` is the compiler's output. Every other file in the demo's `__isograph/` folder is written by hand in this step, and step 5 generates those.

The demo has no `isograph.config.json` in this step. The compiler deletes every file in the artifact folder that it did not generate, so a run of this step's compiler on the demo deletes the hand-written files. To regenerate the plan at this step, run the compiler with a temporary config and keep only `execution_plan.ts`.

The comment at the top of `demos/construction/src/HomePage.tsx` says that the compiler generates `execution_plan.ts`. The comment does not write the word `iso` directly before a backtick, because the extractor reads the text from such a backtick to the next backtick as an iso literal.

The demo typechecks and builds with the generated file.

## Tests

Tests assert the message of a `Diagnostic` and facts about the returned value. No test matches an error variant, and no test compares against a printed plan. ["Tests"](10-artifact-memos.md#tests) states the layout: where each test lives, why the generation tests of `typescript_artifacts` are the integration test `tests/generate_artifacts.rs`, and its helpers.

`crates/isograph_compiler/src/test_profile.rs` holds `DEMO`, the iso literals of `demos/construction/src/HomePage.tsx`, and `DEMO_ENTRYPOINT`, the iso literal of `demos/construction/src/App.tsx`.

The `tests` module of `crates/isograph_compiler/src/execution_plan.rs` asserts these facts.

- The plan of the demo's literals equals every fact of "The result on the construction demo".
- One field selected on two records (`name` under `bestFriend` and under `friends`) has a step in each nested plan.
- A field without braces has the braces `Ok(None)`.
- A field with empty braces `{}` has an empty selection set, and its plan has one step whose `data` is an empty selection set.
- Two fields whose braces have the same text at different positions return equal `ReaderSelectionSet` values.
- `declared_field` of a field whose braces select a field that is not defined is `Ok`.
- A field declared with `to` that is selected only without braces has `nested: None` and fills one position.
- Two readers that wrote equal braces under one field share one selection set, and both readers have the same `value_index`.
- Two readers that wrote the same selections in a different order get two selection sets.
- A selection with an alias has the alias in its `PlanSelection`.
- `field User.Card { bestFriend { Card } }` with an entrypoint that reaches it returns the cycle message for `User.Card`.
- A cycle that the entrypoint reaches through other fields names the first field in step order that selects itself.
- A field with variable definitions and a selection with arguments return their two messages. A second selection of one field that passes arguments returns the arguments message.
- The plan of an entrypoint is `Ok` when another field, which the entrypoint does not reach, has an unknown directive, declares variables, or selects a field that is not defined.
- Braces under a field declared without `to` return "Field `Query.name` has no target to select into.".
- `field_directive_set` is `Disposable` for a field declared with `@disposable` and `None` without. For `@updatable` its message starts with "Error when deserializing.". For a field that no literal declares its message is "Field `Query.missing` is not defined.".
- `entrypoint Query.user`, where `user` is declared with `to`, has one step, `Selected`, with no nested plan. An entrypoint on a field declared without `to` has one `Opaque` step. An entrypoint on a field that is not defined returns "Field `Query.nope` is not defined.".

The `tests` module of `crates/isograph_compiler/src/schema.rs` asserts these facts.

- `entrypoint_keys` on the demo's literals is `[Query.HomePage]`.
- The `entrypoint` literal written in two files is one key.
- An empty project has no keys.

The `tests` module of `crates/isograph_compiler/src/directive_set.rs` asserts one fact.

- `directive_set_opt` of a field declaration without a directive list is `SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {})`, and of a selection without one is `EmptyDirectiveSet {}`.

The tests of `crates/typescript_artifacts/tests/generate_artifacts.rs` assert with `contains`, or with the position of one substring before another in the generated text.

- `tsconfig.json` has upstream's text with a trailing newline.
- The four combinations of a target and `@disposable` print the four `kind` strings in `execution_plan.ts`.
- The comments of "The comments in the plan" are present for a value that a selection reads, and absent for a value that no selection reads.
- A plan with no selection does not import `SelectionName`.
- The specifier of `User.bestFriendId` is before the specifier of `User.bestFriend`.
- A `field` literal that is not exported, a database without `RelativePathToArtifactFolder`, and a field that selects a field that is not defined return their messages.

The module `generation_tests` of `crates/isograph_cli/src/compile.rs` changes as follows.

- The fixture `HOME_ROUTE` is an exported `entity Query`, an exported `field Query.HomeRoute` and `entrypoint Query.HomeRoute`. `ARTIFACT_FILES` is `Query/HomeRoute/execution_plan.ts`, `iso.ts` and `tsconfig.json`, in path order.
- The helper `state_of` calls `intern_artifact_folder(&mut state.db, "src/__isograph")` when the state has an artifact folder.
- A project whose field selects itself has no project errors and writes nothing.
- Removing the `entrypoint` literal deletes `Query/HomeRoute/execution_plan.ts` and writes nothing.
- The other tests of the module keep what they assert about writes, deletes and unchanged files.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

As a PR this step is one commit: ``Derive the execution plan of an entrypoint and write it as `execution_plan.ts` ``.
