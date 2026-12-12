use std::collections::BTreeSet;

use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, DeclaredEntrypoint, ExecutionPlan, ExecutionPlanStep, ExecutionPlanStepKind,
    NestedPlan, PlanSelectionSet, ReaderSelection, ReaderSelectionKind, ReaderSelectionSet,
    SelectableDeclarationDirectiveSet, ToStep, WithoutSelectionSet,
};
use prelude::Postfix;

use crate::ArtifactError;
use crate::module::{
    ArrayElement, ArrowFunction, AsExpression, BooleanLiteral, ExportDefault, Expression, Import,
    ImportKind, ImportSpecifier, NullishAssign, ObjectProperty, TypeScriptItem, TypeScriptKeyword,
    TypeScriptModule, TypeScriptType, TypedName, sorted_group,
};
use crate::names::{
    EXECUTION_PLAN, EXECUTION_PLAN_FILE, RUNTIME, artifact_path, resolver_alias,
    source_from_field_folder,
};
use crate::project::Project;

const EXECUTION_PLAN_TYPE: &str = "ExecutionPlan";
const SELECTION_NAME: &str = "SelectionName";

/// `<E>/<f>/execution_plan.ts`: the plan of the entrypoint, built on the first call and kept.
/// A comment gives the index, in the plan's values, of each value that a selection reads.
pub(crate) fn execution_plan_module(
    project: &Project<'_>,
    entrypoint: &DeclaredEntrypoint,
) -> Result<TypeScriptModule, ArtifactError> {
    let steps: Vec<&ExecutionPlanStep> = steps_at_any_depth(entrypoint.plan.reference()).collect();
    let has_selection = steps
        .iter()
        .map(|step| selection_in_step(step))
        .find(|has_selection| matches!(has_selection, HasSelection::Yes))
        .unwrap_or(HasSelection::No);
    let runtime_names = match has_selection {
        HasSelection::Yes => vec![EXECUTION_PLAN_TYPE, SELECTION_NAME],
        HasSelection::No => vec![EXECUTION_PLAN_TYPE],
    };
    let resolver_imports = Import::named_by_module(
        ImportKind::Value,
        steps
            .iter()
            .map(|step| step.field)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|key| {
                let field = project.field(key)?;
                (
                    source_from_field_folder(
                        project.source_from_artifact_folder(field.path).as_str(),
                    ),
                    ImportSpecifier::renamed(field.context.lookup(), resolver_alias(key)),
                )
                    .wrap_ok()
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?,
    );
    let plan_type = || TypeScriptType::reference(EXECUTION_PLAN_TYPE);
    TypeScriptModule {
        path: ArtifactPath(artifact_path(entrypoint.field, EXECUTION_PLAN_FILE)),
        imports: [
            Import::named(
                ImportKind::Type,
                runtime_names
                    .into_iter()
                    .map(ImportSpecifier::plain)
                    .collect(),
                RUNTIME.to_owned(),
            )
            .wrap_vec(),
            sorted_group(resolver_imports),
        ]
        .concat(),
        items: vec![
            TypeScriptItem::NullInitializedLet(TypedName {
                name: EXECUTION_PLAN.to_owned(),
                type_: TypeScriptType::Union(vec![
                    plan_type(),
                    TypeScriptType::Keyword(TypeScriptKeyword::Null),
                ]),
            }),
            TypeScriptItem::ExportDefault(ExportDefault {
                comment: format!("on the {} record", entrypoint.field.entity).wrap_some(),
                expression: Expression::Arrow(
                    ArrowFunction {
                        params: Vec::new(),
                        return_type: plan_type().wrap_some(),
                        body: Expression::NullishAssign(
                            NullishAssign {
                                target: EXECUTION_PLAN.to_owned(),
                                value: plan_expression(project, entrypoint.plan.reference(), &[])?,
                            }
                            .boxed(),
                        ),
                    }
                    .boxed(),
                ),
            }),
        ],
    }
    .wrap_ok()
}

/// Whether a plan has at least one selection, which decides whether `SelectionName` is imported.
enum HasSelection {
    Yes,
    No,
}

/// Each step of `plan`, at any depth.
fn steps_at_any_depth(plan: &ExecutionPlan) -> Box<dyn Iterator<Item = &ExecutionPlanStep> + '_> {
    plan.0
        .iter()
        .flat_map(|step| {
            std::iter::once(step).chain(
                nested_of(step)
                    .into_iter()
                    .flat_map(|nested| steps_at_any_depth(nested.steps.reference())),
            )
        })
        .boxed()
}

fn nested_of(step: &ExecutionPlanStep) -> Option<&NestedPlan> {
    match step.kind.reference() {
        ExecutionPlanStepKind::Opaque => None,
        ExecutionPlanStepKind::To(to) => to.nested.as_ref(),
    }
}

/// Whether `step`'s own braces or the selection sets under it have a selection.
fn selection_in_step(step: &ExecutionPlanStep) -> HasSelection {
    let in_data = step.data.iter().any(|data| !data.0.is_empty());
    let in_nested = nested_of(step).is_some_and(|nested| {
        nested
            .selection_sets
            .iter()
            .any(|selection_set| !selection_set.0.is_empty())
    });
    if in_data || in_nested {
        HasSelection::Yes
    } else {
        HasSelection::No
    }
}

/// The steps of `plan`. `selection_sets` are the braces readers wrote on the plan's record. A
/// comment gives the index of each of the plan's values that a selection reads: above the step
/// of a field without `to`, and inside the step of a field with `to`.
fn plan_expression(
    project: &Project<'_>,
    plan: &ExecutionPlan,
    selection_sets: &[PlanSelectionSet],
) -> Result<Expression, ArtifactError> {
    let read = ReadIndices::of(plan, selection_sets);
    let first_values = plan.0.iter().scan(0, |next_value, step| {
        let first_value = *next_value;
        *next_value += value_count(step);
        first_value.wrap_some()
    });
    Expression::Array(
        plan.0
            .iter()
            .zip(first_values)
            .map(|(step, first_value)| {
                ArrayElement {
                    comment: match step.kind.reference() {
                        ExecutionPlanStepKind::Opaque => read.comment(first_value, ""),
                        ExecutionPlanStepKind::To(_) => None,
                    },
                    value: step_expression(project, step, first_value, read.reference())?,
                }
                .wrap_ok()
            })
            .collect::<Result<Vec<_>, ArtifactError>>()?,
    )
    .wrap_ok()
}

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

/// `step`, which fills the positions from `first_value` on.
fn step_expression(
    project: &Project<'_>,
    step: &ExecutionPlanStep,
    first_value: usize,
    read: &ReadIndices,
) -> Result<Expression, ArtifactError> {
    let kind = match (step.kind.reference(), step.directive_set) {
        (ExecutionPlanStepKind::Opaque, SelectableDeclarationDirectiveSet::None(_)) => {
            "ConstructOpaqueField"
        }
        (ExecutionPlanStepKind::Opaque, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            "ConstructDisposableOpaqueField"
        }
        (ExecutionPlanStepKind::To(_), SelectableDeclarationDirectiveSet::None(_)) => {
            "ConstructField"
        }
        (ExecutionPlanStepKind::To(_), SelectableDeclarationDirectiveSet::Disposable(_)) => {
            "ConstructDisposableField"
        }
    };
    let name = step.field.selectable;
    let common = vec![
        property("kind", Expression::String(kind.to_owned())),
        property("field", Expression::Identifier(resolver_alias(step.field))),
        property("args", Expression::Array(Vec::new())),
        ObjectProperty {
            comment: project
                .field(step.field)?
                .data
                .as_ref()
                .map(|data| format!("{name}'s braces: {}", braces(data))),
            name: "data".to_owned(),
            value: step
                .data
                .as_ref()
                .map_or(Expression::Null, selection_set_expression),
        },
    ];
    let to = match step.kind.reference() {
        ExecutionPlanStepKind::Opaque => Vec::new(),
        ExecutionPlanStepKind::To(to) => to_properties(project, step, to, first_value, read)?,
    };
    Expression::Object([common, to].concat()).wrap_ok()
}

/// `selectedWithoutSelectionSet` and `nested` of the step `step`, whose kind is `to`. A comment
/// gives the index of each value the step appends that a selection reads.
fn to_properties(
    project: &Project<'_>,
    step: &ExecutionPlanStep,
    to: &ToStep,
    first_value: usize,
    read: &ReadIndices,
) -> Result<Vec<ObjectProperty>, ArtifactError> {
    let name = step.field.selectable;
    let first_selection_set_value =
        first_value + without_selection_set_count(to.without_selection_set);
    let nested = to
        .nested
        .as_ref()
        .map(|nested| {
            Expression::Object(vec![
                ObjectProperty {
                    comment: format!("on each record that `{name}` leads to").wrap_some(),
                    name: "steps".to_owned(),
                    value: plan_expression(
                        project,
                        nested.steps.reference(),
                        nested.selection_sets.as_slice(),
                    )?,
                },
                property(
                    "selectionSets",
                    Expression::Array(
                        nested
                            .selection_sets
                            .iter()
                            .zip(first_selection_set_value..)
                            .map(|(selection_set, value)| ArrayElement {
                                comment: read
                                    .comment(value, format!(". Braces under `{name}`").as_str()),
                                value: selection_set_expression(selection_set),
                            })
                            .collect(),
                    ),
                ),
            ])
            .wrap_ok::<ArtifactError>()
        })
        .transpose()?;
    vec![
        match to.without_selection_set {
            WithoutSelectionSet::Selected => ObjectProperty {
                comment: read.comment(first_value, format!(". `{name}` without braces").as_str()),
                name: "selectedWithoutSelectionSet".to_owned(),
                value: Expression::Boolean(BooleanLiteral::True),
            },
            WithoutSelectionSet::NotSelected => property(
                "selectedWithoutSelectionSet",
                Expression::Boolean(BooleanLiteral::False),
            ),
        },
        property("nested", nested.unwrap_or(Expression::Null)),
    ]
    .wrap_ok()
}

/// `{ a b { c } }`: the aliases of `selection_set`, with the braces under each.
fn braces(selection_set: &ReaderSelectionSet) -> String {
    let selections = selection_set
        .0
        .iter()
        .map(selection_text)
        .collect::<Vec<_>>()
        .join(" ");
    if selections.is_empty() {
        "{}".to_owned()
    } else {
        format!("{{ {selections} }}")
    }
}

fn selection_text(selection: &ReaderSelection) -> String {
    match selection.kind.reference() {
        ReaderSelectionKind::Opaque | ReaderSelectionKind::WithoutSelectionSet => {
            selection.alias.lookup().to_owned()
        }
        ReaderSelectionKind::WithSelectionSet(selection_set) => {
            format!("{} {}", selection.alias.lookup(), braces(selection_set))
        }
    }
}

/// `[{ alias: '<alias>' as SelectionName, valueIndex: <n> }, ...]`
fn selection_set_expression(selection_set: &PlanSelectionSet) -> Expression {
    Expression::Array(
        selection_set
            .0
            .iter()
            .map(|selection| {
                ArrayElement::uncommented(Expression::Object(vec![
                    property(
                        "alias",
                        Expression::As(
                            AsExpression {
                                expression: Expression::String(selection.alias.lookup().to_owned()),
                                type_: TypeScriptType::reference(SELECTION_NAME),
                            }
                            .boxed(),
                        ),
                    ),
                    property("valueIndex", Expression::Number(selection.value_index)),
                ]))
            })
            .collect(),
    )
}

fn property(name: &str, value: Expression) -> ObjectProperty {
    ObjectProperty {
        comment: None,
        name: name.to_owned(),
        value,
    }
}
