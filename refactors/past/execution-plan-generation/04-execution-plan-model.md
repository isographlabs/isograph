# Step 4: the compiler derives the execution plan of an entrypoint and writes it as `execution_plan.ts`

[overview.md](overview.md) is the overview. Its decisions 5, 7, 8, 10, 11 and 14 apply to this step. [10-artifact-memos.md](10-artifact-memos.md) states the memos of this step and the rules they follow. This document links to the sections of that document by name and does not repeat them.

This step adds, in `crates/isograph_compiler`, the lookups and the planner that derive the execution plan of an `entrypoint` literal. It adds, in `crates/typescript_artifacts`, the memo that prints that plan as `<Entity>/<field>/execution_plan.ts`. After this step the compiler writes `iso.ts`, `tsconfig.json`, and one `execution_plan.ts` per entrypoint. The text of `iso.ts` and the text of `tsconfig.json` do not change in this step. Step 5 adds the other files.

Upstream has no execution plan. Upstream's nearest equivalent is the reader AST plus the merged selection map of an entrypoint (`../isograph/crates/isograph_schema/src/create_merged_selection_set.rs`), which this step does not use.

This step is implemented by the commits `4e5be7b24`, `1fffc6697`, `d7a3405e3` and `4a51e24b1` of the stack whose top is `792a5c647`. The snippets are the code at `4a51e24b1`. Step 5 extends `imports.rs`, `module.rs`, `names.rs`, `iso.rs` and `generate_artifacts` in `typescript_artifacts`, and leaves every other snippet of this document as it is.

Every function of this step is a memo, or it is a plain function for a reason that doc 10 states next to the function. ["The memos"](10-artifact-memos.md#the-memos) lists each memo with its arguments, its result and what it reads. ["Rules this design follows"](10-artifact-memos.md#rules-this-design-follows) and ["pico facts this design relies on"](10-artifact-memos.md#pico-facts-this-design-relies-on) state the rules and the pico behaviour that the memos depend on.

## What is supported

Every function of this step returns `DiagnosticResult`. A function returns `Err` only for what the function itself needs, so a broken field that an entrypoint does not reach does not fail that entrypoint's plan. ["Each memo against the rule on failure"](10-artifact-memos.md#each-memo-against-the-rule-on-failure) states this for each memo.

The plan of an entrypoint is an error when the plan reaches one of these constructs. `X.y` in a message is the field.

- A selection of a field that is not defined, or that is defined more than once, returns the message of `selectable_named`: "Field `X.y` is not defined." or "Field `X.y` is defined more than once.".
- A `field` literal that declares variables returns "`X.y` declares variables, which execution plans do not support yet.".
- A selection that passes arguments returns "A selection of `X.y` passes arguments, which execution plans do not support yet.".
- Braces under a selection of a field that is declared without `to` return "Field `X.y` has no target to select into.", which is the message of `SelectionSetOnFieldWithoutTargetError`.
- A field whose type after `to` did not parse (`to [!]`) returns "The `to` type of `X.y` did not parse.".
- A field whose directive list is not a `SelectableDeclarationDirectiveSet` returns the message of the `DirectiveSetError`: the serde message, or "An argument of the directive `@d` did not parse.".
- A field with a selection in its braces that did not parse, at any depth, returns "A selection in the selection set of `X.y` did not parse.", which is the message of `UnparsedSelectionError`.
- A field whose own braces reach the field itself, through any chain of braces, returns "`X.y` selects itself, directly or through other fields.".

The `execution_plan.ts` of an entrypoint is also an error in these cases.

- A field that has a step and whose literal is not assigned to an exported const returns "The `field X.y` literal is not assigned to an exported const.".
- A database without a config returns "The database has no config.", and a config without `output_directory` returns "The config has no `output_directory`.".
- A source file that exports the function of a field with a step, and that no relative path leads to from the artifact folder, returns "The source file `<path>` has no relative path from the artifact folder `<folder>`.".

When any artifact memo returns an error, the compiler logs the message, writes no file and deletes no file. Every error of this step is a `Diagnostic` without a location, and none is a diagnostic in the editor. That is later work (overview, "Later").

Every step is generated with `args: []`, because a plan with variables or arguments is an error.

## The directive set of a field: `field_directive_set`

`SelectableDeclarationDirectiveSet` is the directive set of a `field` declaration (step 2). This step adds the memo `field_directive_set`, which answers "what is the directive set of this field". The parser does not change in this step.

```rust
// from crates/isograph_compiler/src/directive_set.rs
/// The directive set of the `field` declaration of `field`. A declaration without a directive
/// list has the set that no directive deserializes to.
#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let declaration = field_declaration(db, client, field).clone_err()?;
    from_directives(
        declaration
            .declaration
            .directive_set
            .iter()
            .flat_map(|list| list.item.0.iter()),
    )
    .map_err(|error| Diagnostic::new(error.to_string(), None))
}
```

A field declaration without a directive list has the set `SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {})`.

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
    pub target: ExecutionPlanStepTarget,
}

/// What the field of a step points at, as `DeclaredFieldTarget` says it, with how readers
/// select it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExecutionPlanStepTarget {
    /// The field is declared without `to`. The step fills one position.
    Opaque,
    To(ToStep),
}

/// How the selection sets read on the record select a field declared with `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ToStep {
    /// Only without braces. The step fills one position.
    WithoutSelectionSet,
    /// Only with braces. The step fills one position per selection set.
    WithSelectionSets(NestedPlan),
    /// Both. The step fills one position for the selection without braces, then one per
    /// selection set.
    WithAndWithoutSelectionSets(NestedPlan),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NestedPlan {
    /// The plan for each record the field leads to.
    pub steps: ExecutionPlan,
    /// The distinct braces readers wrote under the field, as positions in `steps`' values.
    pub selection_sets: NonEmpty<PlanSelectionSet>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelectionSet(pub Vec<PlanSelection>);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSelection {
    pub alias: SelectionName,
    pub value_index: usize,
}
```

`ToStep` is an enum where the runtime has the two properties `selectedWithoutSelectionSet: boolean` and `nested: NestedPlan | null`. `WithoutSelectionSet` is `true` and `null`. `WithSelectionSets` is `false` and the nested plan. `WithAndWithoutSelectionSets` is `true` and the nested plan. The runtime's types also admit `false` and `null`, which is a field declared with `to` that no selection selects, and the planner makes a step only for a field that a selection selects. `NestedPlan.selection_sets` is a `nonempty::NonEmpty`, because a nested plan exists only when braces are written under the field.

The runtime has four step kinds. Each is one combination of `directive_set` (`Disposable` or `None`) and `target` here.

The facts of a field and the braces of a field are two values.

- `DeclaredField` holds the target, the directive set and the variables of a `field` literal. ["`declared_field`"](10-artifact-memos.md#declared_field) defines `DeclaredField` and `FieldVariables`. `DeclaredFieldTarget`, below, is `SelectableKind` with the `Result` of `To` unwrapped: `declared_field` returns the error of a `to` type that did not parse.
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
- `entrypoint_execution_plan` is a memo that returns the plan of one entrypoint, as an owned `ExecutionPlan`. It plans one selection, of the entrypoint's field and without braces, so the entrypoint's field is the last step. It does not call `record_plan` for the record the entrypoint is on. ["`entrypoint_execution_plan`"](10-artifact-memos.md#entrypoint_execution_plan) has it.
- `record_plan` is a memo that returns the plan for one record that a field leads to. Its key is the record's entity and the selection sets read on the record, as a `NonEmpty<MemoRef<ReaderSelectionSet>>`. ["`record_plan`"](10-artifact-memos.md#record_plan) has it.
- `fields_selected_by` and `field_does_not_select_itself` are the two memos of the cycle check. ["The cycle check"](10-artifact-memos.md#the-cycle-check) has them, and states why they keep `record_plan` from calling itself with its own key.

### The derivation

The derivation is decision 7 of the overview. The plan of a record is a function of the record's entity and of the selections read on that record. `entrypoint_execution_plan` is that function for the record an entrypoint is on, where the one selection is the entrypoint's field without braces. `record_plan` is that function for a record under a field, where the selections are those of the braces written under the field. No value holds an index into another value.

- One walk of the selections collects the record's fields in step order, and how each field is selected. `with_selection_set` walks the selections of one selection set, and `with_selection` takes one selection.
- The first selection of a field that the walk meets adds the field. `with_selection` looks up the selection there: it calls `declared_field` for the selected field's target, directive set and variables, and `selectable_reader_selection_set` for the selected field's own braces. It runs the cycle check before it enters those braces, and it adds the field after the fields that those braces select.
- Each later selection of the field is added to how the field is selected. `SelectedBraces` holds each distinct braces once, in the order in which the walk first meets them.
- `Selected::values` returns the values that a step fills, in order, as an iterator. `ValuePositions::of` numbers the values of every step, in step order, from zero, and those numbers are the positions. `step_target` makes the `ExecutionPlanStepTarget` from the same `Selected`, so a step's target and its number of positions cannot disagree.
- `ValuePositions::selection_set` turns a selection set into positions.

["The walk"](10-artifact-memos.md#the-walk) and ["The steps"](10-artifact-memos.md#the-steps) have every function of the planner in full, and state why each of them is a plain function. The types that the walk fills are below.

```rust
// from crates/isograph_compiler/src/execution_plan.rs
/// A field that one record's plan has a step for.
struct StepField<'db> {
    directive_set: SelectableDeclarationDirectiveSet,
    /// The field's own braces. `None`: the declaration has none.
    data: Option<&'db ReaderSelectionSet>,
    selected: Selected<'db>,
}

/// How the selections read on one record select one field.
enum Selected<'db> {
    /// The field is declared without `to`.
    Opaque,
    To(ToSelected<'db>),
}

struct ToSelected<'db> {
    /// The entity of the records the field leads to.
    target: EntityName,
    braces: SelectedBraces<'db>,
}

/// The distinct braces written under a field, in the order the walk first meets them.
enum SelectedBraces<'db> {
    WithoutSelectionSet,
    WithSelectionSets(NonEmpty<&'db ReaderSelectionSet>),
    WithAndWithoutSelectionSets(NonEmpty<&'db ReaderSelectionSet>),
}

/// The position of each value of one record's plan in the plan's values.
struct ValuePositions<'db>(HashMap<SelectedValue<'db>, usize>);
```

An entry of the walk's map is made from the first selection of its field, so no `StepField` exists without a selection. `SelectedBraces` has the three cases of `ToStep`, and its two cases with braces hold a `NonEmpty`.

`ValuePositions::selection_set` indexes the `HashMap`, and that index is the one place in this module that can panic. ["The steps"](10-artifact-memos.md#the-steps) states the invariant.

### The result on the construction demo

The literals of `demos/construction/src/HomePage.tsx` and `entrypoint Query.HomePage` give this plan.

- The root plan has three steps: `Query.user` (positions 0 and 1, `WithSelectionSets`, two selection sets), `Query.Header` (position 2, `data` is `user` at 0), `Query.HomePage` (position 3, `data` is `Header` at 2 and `user` at 1).
- `Query.user`'s nested plan has five steps, in this order: `User.email` (position 0), `User.name` (positions 1 and 2, `WithAndWithoutSelectionSets`, one selection set), `User.bestFriendId` (position 3), `User.bestFriend` (position 4, `data` is `bestFriendId` at 3), `User.friends` (position 5).
- `Query.user`'s selection sets are Header's `[email at 0, name at 2]` and HomePage's `[name at 1, bestFriend at 4, friends at 5]`.
- `User.name`'s nested plan is `Name.asString` with a nested `String.uppercase`. The nested plans of `User.bestFriend` and `User.friends` are one `User.name` step each, `WithoutSelectionSet`.

Under `user`, the `email` step comes before the `name` step. The steps of a record follow the order in which its selections are first read, and `Header`, the first reader of the user's record, selects `email` first.

## `execution_plan.ts`

`crates/typescript_artifacts/src/generated_plan.rs` holds the memo `execution_plan_artifact`, which returns the path and the text of the `execution_plan.ts` of one entrypoint, and its builder `execution_plan_module`. ["The artifact memos"](10-artifact-memos.md#the-artifact-memos) has the memo and the builder's signature. The builder turns the entrypoint's `ExecutionPlan` into a `TypeScriptModule`: a type import from `@isograph/runtime`, one value import per source file, a `let` that holds the plan, and a default export that builds the plan on the first call and keeps it.

`demos/construction/src/__isograph/Query/HomePage/execution_plan.ts` is the file for `entrypoint Query.HomePage`. The file starts with these lines.

```ts
// generated by crates/typescript_artifacts/src/generated_plan.rs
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
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__user__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: {
      steps: [
        {
          kind: 'ConstructField',
          field: User__email__resolver,
          args: [],
          data: null,
          selectedWithoutSelectionSet: true,
          nested: null,
        },
```

The file ends with these lines. They are the two selection sets under `user`, the step of `Header` and the step of `HomePage`.

```ts
// generated by crates/typescript_artifacts/src/generated_plan.rs
      selectionSets: [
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
  {
    kind: 'ConstructDisposableOpaqueField',
    field: Query__Header__resolver,
    args: [],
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
- `kind` is `ConstructOpaqueField`, `ConstructDisposableOpaqueField`, `ConstructField` or `ConstructDisposableField`, from the step's `target` and `directive_set`.
- `args` is `[]`.
- `data` is `null` or the array of `{ alias: '<alias>' as SelectionName, valueIndex: <n> }`.
- `selectedWithoutSelectionSet` and `nested` are `true` and `null` for `ToStep::WithoutSelectionSet`, `false` and the nested object for `WithSelectionSets`, and `true` and the nested object for `WithAndWithoutSelectionSets`. The nested object is `{ steps: [...], selectionSets: [[...], ...] }`.

### The printer

`plan_expression`, `step_expression`, `to_properties`, `nested_expression` and `selection_set_expression` turn the plan into `Expression`s. They are plain functions of the plan. They take no database and return no `Result`. A generated `execution_plan.ts` has no comments. Each of them takes the module's `ModuleImports` and adds the name that it writes and another file exports: `step_expression` adds the field's function, and `selection_set_expression` adds `SelectionName` for each selection it writes. A plan without a selection therefore does not import `SelectionName`, and no second walk of the plan decides it. "Names and import paths" has `ModuleImports`.

```rust
// from crates/typescript_artifacts/src/generated_plan.rs
/// `<E>/<f>/execution_plan.ts`: the plan of the entrypoint, built on the first call and kept.
pub(crate) fn execution_plan_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entrypoint: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let plan = entrypoint_execution_plan(db, client, entrypoint.entity, entrypoint.selectable)
        .clone_err()?;
    let mut imports = ModuleImports::default();
    let items = vec![
        TypeScriptItem::NullInitializedLet(TypedName {
            name: EXECUTION_PLAN.to_owned(),
            type_: TypeScriptType::Union(vec![
                plan_type(&mut imports),
                TypeScriptType::Keyword(TypeScriptKeyword::Null),
            ]),
        }),
        TypeScriptItem::ExportDefault(Expression::Arrow(
            ArrowFunction {
                params: Vec::new(),
                return_type: plan_type(&mut imports).wrap_some(),
                body: Expression::NullishAssign(
                    NullishAssign {
                        target: EXECUTION_PLAN.to_owned(),
                        value: plan_expression(plan, &mut imports),
                    }
                    .boxed(),
                ),
            }
            .boxed(),
        )),
    ];
    let path = ArtifactPath(artifact_path(entrypoint, EXECUTION_PLAN_FILE));
    TypeScriptModule {
        imports: import_statements(db, client, path.reference(), imports)?,
        path,
        items,
    }
    .wrap_ok()
}

/// `ExecutionPlan`
fn plan_type(imports: &mut ModuleImports) -> TypeScriptType {
    imports.add(ImportedName::RuntimeType(RuntimeTypeName::ExecutionPlan));
    TypeScriptType::reference(RuntimeTypeName::ExecutionPlan.as_str())
}
```

```rust
// from crates/typescript_artifacts/src/generated_plan.rs
/// The steps of `plan`.
fn plan_expression(plan: &ExecutionPlan, imports: &mut ModuleImports) -> Expression {
    Expression::Array(
        plan.0
            .iter()
            .map(|step| step_expression(step, imports))
            .collect(),
    )
}

fn step_expression(step: &ExecutionPlanStep, imports: &mut ModuleImports) -> Expression {
    let kind = match (step.target.reference(), step.directive_set) {
        (ExecutionPlanStepTarget::Opaque, SelectableDeclarationDirectiveSet::None(_)) => {
            "ConstructOpaqueField"
        }
        (ExecutionPlanStepTarget::Opaque, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            "ConstructDisposableOpaqueField"
        }
        (ExecutionPlanStepTarget::To(_), SelectableDeclarationDirectiveSet::None(_)) => {
            "ConstructField"
        }
        (ExecutionPlanStepTarget::To(_), SelectableDeclarationDirectiveSet::Disposable(_)) => {
            "ConstructDisposableField"
        }
    };
    imports.add(ImportedName::Resolver(step.field));
    let field = Expression::Identifier(resolver_alias(step.field));
    let common = [
        property("kind", Expression::String(kind.to_owned())),
        property("field", field),
        property("args", Expression::Array(Vec::new())),
        property(
            "data",
            step.data.as_ref().map_or(Expression::Null, |data| {
                selection_set_expression(data, imports)
            }),
        ),
    ];
    let to = match step.target.reference() {
        ExecutionPlanStepTarget::Opaque => None,
        ExecutionPlanStepTarget::To(to) => to_properties(to, imports).wrap_some(),
    };
    Expression::Object(common.into_iter().chain(to.into_iter().flatten()).collect())
}

/// `selectedWithoutSelectionSet` and `nested` of the step of a field declared with `to`.
fn to_properties(
    to: &ToStep,
    imports: &mut ModuleImports,
) -> impl Iterator<Item = ObjectProperty> + use<> {
    let (selected_without_selection_set, nested) = match to {
        ToStep::WithoutSelectionSet => (BooleanLiteral::True, Expression::Null),
        ToStep::WithSelectionSets(nested) => {
            (BooleanLiteral::False, nested_expression(nested, imports))
        }
        ToStep::WithAndWithoutSelectionSets(nested) => {
            (BooleanLiteral::True, nested_expression(nested, imports))
        }
    };
    [
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        ),
        property("nested", nested),
    ]
    .into_iter()
}

/// `{ steps, selectionSets }` of `nested`.
fn nested_expression(nested: &NestedPlan, imports: &mut ModuleImports) -> Expression {
    Expression::Object(vec![
        property("steps", plan_expression(nested.steps.reference(), imports)),
        property(
            "selectionSets",
            Expression::Array(
                nested
                    .selection_sets
                    .iter()
                    .map(|selection_set| selection_set_expression(selection_set, imports))
                    .collect(),
            ),
        ),
    ])
}

/// `[{ alias: '<alias>' as SelectionName, valueIndex: <n> }, ...]`
fn selection_set_expression(
    selection_set: &PlanSelectionSet,
    imports: &mut ModuleImports,
) -> Expression {
    Expression::Array(
        selection_set
            .0
            .iter()
            .map(|selection| {
                imports.add(ImportedName::RuntimeType(RuntimeTypeName::SelectionName));
                let selection_name =
                    TypeScriptType::reference(RuntimeTypeName::SelectionName.as_str());
                Expression::Object(vec![
                    property(
                        "alias",
                        Expression::As(
                            AsExpression {
                                expression: Expression::String(selection.alias.lookup().to_owned()),
                                type_: selection_name,
                            }
                            .boxed(),
                        ),
                    ),
                    property("valueIndex", Expression::Number(selection.value_index)),
                ])
            })
            .collect(),
    )
}
```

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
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
    ExportDefault(Expression),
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
    Array(Vec<Expression>),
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
    pub name: String,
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

An `Import` holds its specifiers in the order it is given. `import_statements` orders them. `ImportKind` is ordered so that `import_statements` can key a map by module and kind, and `Type` is before `Value`.

```rust
// from crates/typescript_artifacts/src/module.rs
impl ImportSpecifier {
    /// `<imported>`
    pub(crate) fn plain(imported: &str) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local: None,
        }
    }

    /// `<imported> as <local>`
    pub(crate) fn renamed(imported: &str, local: String) -> Self {
        ImportSpecifier {
            imported: imported.to_owned(),
            local: local.wrap_some(),
        }
    }

    /// The name the specifier binds in the importing module.
    pub(crate) fn local_name(&self) -> &str {
        self.local.as_deref().unwrap_or(self.imported.as_str())
    }
}
```

Step 5 extends this model with default imports (`ImportClause`) and the items and types of the other artifacts ([05-typescript-artifacts.md](05-typescript-artifacts.md), "The module model").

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

One module, `crates/typescript_artifacts/src/generated_names.rs`, holds every name that two artifacts must agree on.

```rust
// from crates/typescript_artifacts/src/generated_names.rs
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
```

`crates/typescript_artifacts/src/imports.rs` is new. A module's imports are collected in one accumulator, `ModuleImports`, while the module's items are built, and one function, `import_statements`, turns them into the module's import statements. Upstream does the same with `ReaderImports` (`../isograph/crates/artifact_content/src/import_statements.rs:23`). In this step the accumulator knows two names. Step 5 adds the names its artifacts import, and ["Imports"](10-artifact-memos.md#imports) has the accumulator as it is after step 5.

```rust
// from crates/typescript_artifacts/src/imports.rs
/// What the items of one module refer to in other files, accumulated while the items are built.
#[derive(Default)]
pub(crate) struct ModuleImports(BTreeSet<ImportedName>);

/// One thing a module refers to that another file exports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum ImportedName {
    /// `import type { <name> } from '@isograph/runtime'`
    RuntimeType(RuntimeTypeName),
    /// The function of a field, from the source file that exports it.
    Resolver(SelectableKey),
}

/// A type that `@isograph/runtime` exports.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum RuntimeTypeName {
    ExecutionPlan,
    SelectionName,
}

impl RuntimeTypeName {
    /// The name as `@isograph/runtime` exports it.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            RuntimeTypeName::ExecutionPlan => "ExecutionPlan",
            RuntimeTypeName::SelectionName => "SelectionName",
        }
    }
}

impl ModuleImports {
    pub(crate) fn add(&mut self, name: ImportedName) {
        self.0.insert(name);
    }
}

/// The import statements of the module at `importer` for `imports`: one statement for each
/// module and kind, packages first and then relative modules, each in byte order of the
/// specifier, with the names of a statement in byte order of their local names. `Err` when an
/// imported field has no exported const, or when a source file has no path from the artifact
/// folder.
pub(crate) fn import_statements<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: &ArtifactPath,
    imports: ModuleImports,
) -> DiagnosticResult<Vec<Import>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
```

Import specifiers have no file extension.

- `source_from_artifact_folder` is a memo in `crates/typescript_artifacts/src/project.rs` that returns the path of a source file from the artifact folder, without its extension and without a `./` prefix. ["The config is a source"](10-artifact-memos.md#the-config-is-a-source) has it. For `src/HomePage.tsx` and the artifact folder `src/__isograph` it is `../HomePage`.
- `relative_module` in `imports.rs` turns a path from the artifact folder into the specifier from the importing module: one `..` for each folder between the artifact folder and the importing module, then the path. From `Query/HomePage/execution_plan.ts` the same file is `../../../HomePage`.
- `field_export` is a memo in `project.rs` that returns the exported const name and the source file of one `field` literal, as a `SourceExport`. ["`project.rs`"](10-artifact-memos.md#projectrs) has `SourceExport` and `field_export`. The plan module imports each field as `<export name> as <Entity>__<field>__resolver`.
- `import_statements` is the one function that looks up an export, computes a specifier, groups the names by module and kind, and orders the statements. It is plain, because the builder calls it once, with the set that only the builder filled.

The type import from the runtime comes first, because a package is before a relative module. The value imports follow, one per source file, in byte order of the specifier. The specifiers of one import are in byte order of their local names. In byte order `I` comes before `_`, so `User__bestFriendId__resolver` comes before `User__bestFriend__resolver`.

The formatter keeps the order of the specifiers. dprint sorts named imports case-insensitively by imported name unless told otherwise, so `configuration()` sets it to keep the order it is given, as it already does for import declarations.

```rust
// from crates/typescript_artifacts/src/format_typescript.rs, before
        .module_sort_import_declarations(SortOrder::Maintain)
        .module_blank_lines_after_imports(1)
```

```rust
// from crates/typescript_artifacts/src/format_typescript.rs, after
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
/// `Err` when any one artifact cannot be made.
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
        .map(|artifact| artifact.clone_err())
        .chain(std::iter::once(tsconfig_artifact(db).wrap_ok()))
        .collect()
}
```

`iso.ts` is a constant module in this step, so its memo takes only the database. Step 5 adds the two files of each field and `entrypoint.ts` to `generate_artifacts`, and `iso_artifact` takes the client ([05-typescript-artifacts.md](05-typescript-artifacts.md), "The seam"; ["`generate_artifacts`"](10-artifact-memos.md#generate_artifacts) has the function after step 5).

```rust
// from crates/typescript_artifacts/src/iso.rs
/// `iso.ts`.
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
- ["The config is a source"](10-artifact-memos.md#the-config-is-a-source) has the singleton `CompilerConfig`, the memo `artifact_folder`, and the place where the daemon sets the singleton.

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

`typescript_artifacts` gains the dependency `pathdiff`, and `intern` moves from its dev-dependencies to its dependencies. `isograph_compiler` gains `indexmap` and `nonempty`.

## The demo

`demos/construction/src/__isograph/Query/HomePage/execution_plan.ts` is the compiler's output. Every other file in the demo's `__isograph/` folder is written by hand in this step, and step 5 generates those.

The demo has no `isograph.config.json` in this step. The compiler deletes every file in the artifact folder that it did not generate, so a run of this step's compiler on the demo deletes the hand-written files. To regenerate the plan at this step, run the compiler with a temporary config and keep only `execution_plan.ts`.

The comment at the top of `demos/construction/src/HomePage.tsx` says that the compiler generates `execution_plan.ts`. The comment does not write the word `iso` directly before a backtick, because the extractor reads the text from such a backtick to the next backtick as an iso literal.

The demo typechecks and builds with the generated file.

## Tests

Tests assert the message of a `Diagnostic` and facts about the returned value. No test matches an error variant, and no test compares against a printed plan. ["Tests"](10-artifact-memos.md#tests) states the layout: where each test lives, why the generation tests of `typescript_artifacts` are the integration test `tests/generate_artifacts.rs`, and its helpers.

`crates/isograph_compiler/src/test_profile.rs` holds `DEMO`, the iso literals of a project about presidents in which `HomePage` and `Header` both select `featuredPresident`, and `DEMO_ENTRYPOINT`, the entrypoint of that project.

The `tests` module of `crates/isograph_compiler/src/execution_plan.rs` asserts these facts.

- The plan of the demo's literals equals every fact of "The result on the construction demo".
- One field selected on two records (`name` under `bestFriend` and under `friends`) has a step in each nested plan.
- A field without braces has the braces `Ok(None)`.
- A field with empty braces `{}` has an empty selection set, and its plan has one step whose `data` is an empty selection set.
- Two fields whose braces have the same text at different positions return equal `ReaderSelectionSet` values.
- `declared_field` of a field whose braces select a field that is not defined is `Ok`.
- A field declared with `to` that is selected only without braces is `ToStep::WithoutSelectionSet` and fills one position. One that is selected only with braces is `WithSelectionSets` and fills one position per selection set. One that is selected both ways is `WithAndWithoutSelectionSets`, and the position of the selection without braces is first, whichever selection is written first.
- Two readers that wrote equal braces under one field share one selection set, and both readers have the same `value_index`.
- Two readers that wrote the same selections in a different order get two selection sets.
- A reader and the own braces of a field that the reader selects write different braces under one field, and the two selection sets are in the order in which the walk meets them.
- `record_plan`, called with a `NonEmpty` of two `MemoRef`s from `intern_ref`, returns the steps and one selection set for each reader.
- A selection with an alias has the alias in its `PlanSelection`.
- `field User.Card { bestFriend { Card } }` with an entrypoint that reaches it returns the cycle message for `User.Card`.
- A cycle that the entrypoint reaches through other fields names the first field in step order that selects itself.
- A field with variable definitions and a selection with arguments return their two messages. A second selection of one field that passes arguments returns the arguments message.
- The plan of an entrypoint is `Ok` when another field, which the entrypoint does not reach, has an unknown directive, declares variables, or selects a field that is not defined.
- Braces under a field declared without `to` return "Field `Query.name` has no target to select into.".
- `field_directive_set` is `Disposable` for a field declared with `@disposable` and `None` without. For `@updatable` its message starts with "Error when deserializing.". For a field that no literal declares its message is "Field `Query.missing` is not defined.".
- `entrypoint Query.user`, where `user` is declared with `to`, has one step, `ToStep::WithoutSelectionSet`. An entrypoint on a field declared without `to` has one `Opaque` step. An entrypoint on a field that is not defined returns "Field `Query.nope` is not defined.".

The `tests` module of `crates/isograph_compiler/src/schema.rs` asserts these facts.

- `entrypoint_keys` on the demo's literals is `[Query.HomePage]`.
- The `entrypoint` literal written in two files is one key.
- An empty project has no keys.

The `tests` module of `crates/isograph_compiler/src/directive_set.rs` asserts one fact.


The tests of `crates/typescript_artifacts/tests/generate_artifacts.rs` assert with `contains`, or with the position of one substring before another in the generated text.

- `tsconfig.json` has upstream's text with a trailing newline.
- The four combinations of a target and `@disposable` print the four `kind` strings in `execution_plan.ts`.
- The step of a field declared with `to` prints `selectedWithoutSelectionSet` and `nested` as the field is selected: `true` and `null` when it is selected only without braces, and `true` and a nested object with `selectionSets` when it is selected both ways.
- A plan has no comment.
- A plan with no selection does not import `SelectionName`.
- The specifier of `User.bestFriendId` is before the specifier of `User.bestFriend`.
- A `field` literal that is not exported, a database without a `CompilerConfig`, a config without an artifact folder, and a field that selects a field that is not defined return their messages.

The module `generation_tests` of `crates/isograph_cli/src/compile.rs` changes as follows.

- `ARTIFACT_FILES` is `Query/HomeRoute/execution_plan.ts`, `iso.ts` and `tsconfig.json`, in path order. The fixtures `HOME_ROUTE` and `INLINED` do not change.
- The helper `state_of` sets a `CompilerConfig` whose artifact folder is `src/__isograph` when the state has an artifact folder, and `None` otherwise.
- A project whose field selects itself has no project errors and writes nothing. The test writes its own literals and does not use `HOME_ROUTE`.
- Removing the `entrypoint` literal deletes `Query/HomeRoute/execution_plan.ts` and writes nothing.
- The other tests of the module keep what they assert about writes, deletes and unchanged files.

## Checks

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test --workspace
```

As a PR this step is one commit: ``Derive the execution plan of an entrypoint and write it as `execution_plan.ts` ``.
