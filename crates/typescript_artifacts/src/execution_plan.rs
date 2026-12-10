use std::collections::{BTreeMap, BTreeSet};

use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, DeclaredEntrypoint, ExecutionPlan, ExecutionPlanStep, ExecutionPlanStepKind,
    NestedPlan, PlanSelectionSet, SelectableDeclarationDirectiveSet, WithoutSelectionSet,
};
use prelude::Postfix;

use crate::ArtifactError;
use crate::module::{
    ArrowFunction, AsExpression, BooleanLiteral, Expression, Import, ImportKind, ImportSpecifier,
    NullishAssign, ObjectProperty, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType, TypedName, sorted_group,
};
use crate::names::{
    EXECUTION_PLAN, EXECUTION_PLAN_FILE, RUNTIME, artifact_path, resolver_alias,
    source_from_field_folder,
};
use crate::project::Project;

const EXECUTION_PLAN_TYPE: &str = "ExecutionPlan";
const SELECTION_NAME: &str = "SelectionName";

/// `<E>/<f>/execution_plan.ts`: the plan of the entrypoint, built on the first call and kept.
pub(crate) fn execution_plan_module(
    project: &Project<'_>,
    entrypoint: &DeclaredEntrypoint,
) -> Result<TypeScriptModule, ArtifactError> {
    let mut fields = BTreeSet::new();
    let mut has_selection = HasSelection::No;
    visit_plan(entrypoint.plan.reference(), &mut |step| {
        fields.insert(step.field);
        if let HasSelection::Yes = selection_in_step(step) {
            has_selection = HasSelection::Yes;
        }
    });
    let runtime_names = match has_selection {
        HasSelection::Yes => vec![EXECUTION_PLAN_TYPE, SELECTION_NAME],
        HasSelection::No => vec![EXECUTION_PLAN_TYPE],
    };
    let mut by_module: BTreeMap<String, Vec<ImportSpecifier>> = BTreeMap::new();
    fields
        .into_iter()
        .try_for_each(|key| -> Result<(), ArtifactError> {
            let field = project.field(key)?;
            by_module
                .entry(source_from_field_folder(
                    project.source_from_artifact_folder(field.path).as_str(),
                ))
                .or_default()
                .push(ImportSpecifier::renamed(
                    field.context.lookup(),
                    resolver_alias(key),
                ));
            ().wrap_ok()
        })?;
    let resolver_imports = by_module
        .into_iter()
        .map(|(from, specifiers)| Import::named(ImportKind::Value, specifiers, from))
        .collect();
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
            TypeScriptItem::ExportDefault(Expression::Arrow(
                ArrowFunction {
                    params: Vec::new(),
                    return_type: plan_type().wrap_some(),
                    body: Expression::NullishAssign(
                        NullishAssign {
                            target: EXECUTION_PLAN.to_owned(),
                            value: plan_expression(entrypoint.plan.reference()),
                        }
                        .boxed(),
                    ),
                }
                .boxed(),
            )),
        ],
    }
    .wrap_ok()
}

/// Whether a plan has at least one selection, which decides whether `SelectionName` is imported.
enum HasSelection {
    Yes,
    No,
}

/// Calls `visit` on each step of `plan`, at any depth.
fn visit_plan(plan: &ExecutionPlan, visit: &mut impl FnMut(&ExecutionPlanStep)) {
    plan.0.iter().for_each(|step| {
        visit(step);
        if let Some(nested) = nested_of(step) {
            visit_plan(nested.steps.reference(), visit);
        }
    });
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

fn plan_expression(plan: &ExecutionPlan) -> Expression {
    Expression::Array(plan.0.iter().map(step_expression).collect())
}

fn step_expression(step: &ExecutionPlanStep) -> Expression {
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
    let common = vec![
        property("kind", Expression::String(kind.to_owned())),
        property("field", Expression::Identifier(resolver_alias(step.field))),
        property("args", Expression::Array(Vec::new())),
        property(
            "data",
            step.data
                .as_ref()
                .map_or(Expression::Null, selection_set_expression),
        ),
    ];
    let to = match step.kind.reference() {
        ExecutionPlanStepKind::Opaque => Vec::new(),
        ExecutionPlanStepKind::To(to) => vec![
            property(
                "selectedWithoutSelectionSet",
                Expression::Boolean(match to.without_selection_set {
                    WithoutSelectionSet::Selected => BooleanLiteral::True,
                    WithoutSelectionSet::NotSelected => BooleanLiteral::False,
                }),
            ),
            property(
                "nested",
                to.nested.as_ref().map_or(Expression::Null, |nested| {
                    Expression::Object(vec![
                        property("steps", plan_expression(nested.steps.reference())),
                        property(
                            "selectionSets",
                            Expression::Array(
                                nested
                                    .selection_sets
                                    .iter()
                                    .map(selection_set_expression)
                                    .collect(),
                            ),
                        ),
                    ])
                }),
            ),
        ],
    };
    Expression::Object([common, to].concat())
}

/// `[{ alias: '<alias>' as SelectionName, valueIndex: <n> }, ...]`
fn selection_set_expression(selection_set: &PlanSelectionSet) -> Expression {
    Expression::Array(
        selection_set
            .0
            .iter()
            .map(|selection| {
                Expression::Object(vec![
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
                ])
            })
            .collect(),
    )
}

fn property(name: &str, value: Expression) -> ObjectProperty {
    ObjectProperty {
        name: name.to_owned(),
        value,
    }
}
