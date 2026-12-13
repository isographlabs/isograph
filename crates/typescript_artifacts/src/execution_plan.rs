use common_lang_types::{DiagnosticResult, EntityName, SelectableName};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, ExecutionPlan, ExecutionPlanStep,
    ExecutionPlanStepTarget, HostLanguage, IsographDb, NestedPlan, PlanSelectionSet,
    SelectableDeclarationDirectiveSet, SelectableKey, ToStep, entrypoint_execution_plan,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::imports::{ImportedName, ModuleImports, RuntimeTypeName, import_statements};
use crate::module::{
    ArrowFunction, AsExpression, BooleanLiteral, Expression, NullishAssign, ObjectProperty,
    TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{EXECUTION_PLAN, EXECUTION_PLAN_FILE, artifact_path, resolver_alias};
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn execution_plan_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(execution_plan_module(
        db,
        client,
        SelectableKey { entity, selectable },
    )?)
}

/// Builds the module `<E>/<f>/execution_plan.ts`. Its default export builds the entrypoint's
/// plan on the first call and returns the same plan on every later call.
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

fn plan_type(imports: &mut ModuleImports) -> TypeScriptType {
    imports.add(ImportedName::RuntimeType(RuntimeTypeName::ExecutionPlan));
    TypeScriptType::reference(RuntimeTypeName::ExecutionPlan.as_str())
}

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

fn property(name: &str, value: Expression) -> ObjectProperty {
    ObjectProperty {
        name: name.to_owned(),
        value,
    }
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
                    property("valueIndex", Expression::Number(selection.value_index.0)),
                ])
            })
            .collect(),
    )
}

fn to_properties(
    to: &ToStep,
    imports: &mut ModuleImports,
) -> impl Iterator<Item = ObjectProperty> + use<> {
    let selected_without_selection_set = if to.selected_without_selection_set {
        BooleanLiteral::True
    } else {
        BooleanLiteral::False
    };
    let nested = to.nested.as_ref().map_or(Expression::Null, |nested| {
        nested_expression(nested, imports)
    });
    [
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        ),
        property("nested", nested),
    ]
    .into_iter()
}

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
