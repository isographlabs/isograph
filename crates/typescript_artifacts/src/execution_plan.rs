use common_lang_types::{DiagnosticResult, EntityName, SelectableName};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_compiler::{
    ArgumentValue, ArtifactPath, ClientId, CompilationProfile, ExecutionPlan, ExecutionPlanStep,
    ExecutionPlanStepTarget, HostLanguage, IsographDb, NestedPlan, PlanSelectionSet, PlanVariable,
    RecordPlanKey, SelectableDeclarationDirectiveSet, SelectableKey, ToStep,
    entrypoint_execution_plan, nested_record_plan,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{ModuleImports, RuntimeTypeName};
use crate::module::{
    ArrowFunction, AsExpression, BooleanLiteral, Expression, NullishAssign, ObjectProperty,
    TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{
    EXECUTION_PLAN, EntrypointArtifact, RECORD_PLAN, entrypoint_artifact_path, record_plan_file,
    record_plan_module_path,
};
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

/// The module `<E>/entrypoints/<f>/execution_plan.ts` default-exports a
/// function that builds the entrypoint's plan on the first call and returns
/// the same plan on every later call.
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
    let path = ArtifactPath::try_from(entrypoint_artifact_path(
        entrypoint,
        EntrypointArtifact::ExecutionPlan,
    ))?;
    let mut imports = ModuleImports::default();
    let type_ = imports.runtime_type(RuntimeTypeName::ExecutionPlan)?;
    let value = plan_expression(db, plan, &mut imports)?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items: lazy_default_export(EXECUTION_PLAN, type_, value)?,
    }
    .wrap_ok()
}

#[memo]
pub(crate) fn record_plan_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: RecordPlanKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(record_plan_module(db, client, key.reference())?)
}

/// Builds the module `<E>/record_plans/<hash>.ts`. Its default export builds
/// the record plan of `key` on the first call and returns the same plan on
/// every later call.
pub(crate) fn record_plan_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: &RecordPlanKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let record_plan = nested_record_plan(db, client, key.clone()).clone_err()?;
    let path = ArtifactPath::try_from(format!(
        "{}.ts",
        record_plan_module_path(record_plan_file(db, key))
    ))?;
    let mut imports = ModuleImports::default();
    let type_ = imports.runtime_type(RuntimeTypeName::NestedPlan)?;
    let value = nested_expression(db, record_plan, &mut imports)?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items: lazy_default_export(RECORD_PLAN, type_, value)?,
    }
    .wrap_ok()
}

/// `let <name>: <type_> | null = null;` and
/// `export default (): <type_> => (<name> ??= <value>);`
fn lazy_default_export(
    name: &str,
    type_: TypeScriptType,
    value: Expression,
) -> Result<Vec<TypeScriptItem>, IdentifierError> {
    let name = Identifier::try_from(name)?;
    vec![
        TypeScriptItem::NullInitializedLet(TypedName {
            name: name.clone(),
            type_: TypeScriptType::Union(vec![
                type_.clone(),
                TypeScriptType::Keyword(TypeScriptKeyword::Null),
            ]),
        }),
        TypeScriptItem::ExportDefault(Expression::Arrow(
            ArrowFunction {
                params: Vec::new(),
                rest: None,
                return_type: type_.wrap_some(),
                body: Expression::NullishAssign(
                    NullishAssign {
                        target: name,
                        value,
                    }
                    .boxed(),
                ),
            }
            .boxed(),
        )),
    ]
    .wrap_ok()
}

fn plan_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plan: &ExecutionPlan,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    plan.0
        .iter()
        .map(|step| step_expression(db, step, imports))
        .collect::<Result<_, _>>()
        .map(Expression::Array)
}

fn step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step: &ExecutionPlanStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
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
    let field = imports.resolver(step.field)?;
    let common = [
        property("kind", Expression::String(kind.to_owned()))?,
        property("field", field)?,
        property(
            "args",
            Expression::Array(
                step.arguments
                    .iter()
                    .map(argument_value_expression)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        )?,
        property(
            "data",
            match step.data.as_ref() {
                None => Expression::Null,
                Some(data) => selection_set_expression(data, imports)?,
            },
        )?,
    ];
    let to = match step.target.reference() {
        ExecutionPlanStepTarget::Opaque => None,
        ExecutionPlanStepTarget::To(to) => to_properties(db, to, imports)?.wrap_some(),
    };
    Expression::Object(common.into_iter().chain(to.into_iter().flatten()).collect()).wrap_ok()
}

/// `{ kind: 'Literal', value: 48 }`, `{ kind: 'Literal', value: 'abc' }`,
/// `{ kind: 'Literal', value: 'Size.Compact' }`,
/// `{ kind: 'Variable', index: 0 }`,
/// `{ kind: 'Object', value: [['kind', ...], ['from', ...]] }` or
/// `{ kind: 'List', value: [...] }`.
fn argument_value_expression(
    value: &ArgumentValue<PlanVariable>,
) -> Result<Expression, NotIdentifierNameError> {
    let tagged = |kind: &str, name: &str, value: Expression| {
        Expression::Object(vec![
            property("kind", Expression::String(kind.to_owned()))?,
            property(name, value)?,
        ])
        .wrap_ok()
    };
    match value {
        ArgumentValue::Variable(variable) => {
            tagged("Variable", "index", Expression::Number(variable.0))
        }
        ArgumentValue::String(string) => {
            tagged("Literal", "value", Expression::String(string.0.clone()))
        }
        ArgumentValue::Number(text) => tagged(
            "Literal",
            "value",
            Expression::Integer(text.as_str().intern().to()),
        ),
        ArgumentValue::Boolean(iso_types::BooleanLiteral::True) => tagged(
            "Literal",
            "value",
            Expression::Boolean(BooleanLiteral::True),
        ),
        ArgumentValue::Boolean(iso_types::BooleanLiteral::False) => tagged(
            "Literal",
            "value",
            Expression::Boolean(BooleanLiteral::False),
        ),
        ArgumentValue::Kind(kind) => tagged("Literal", "value", Expression::String(kind.text())),
        ArgumentValue::Object(entries) => tagged(
            "Object",
            "value",
            Expression::Array(
                entries
                    .iter()
                    .map(|(key, entry)| {
                        Expression::Array(vec![
                            Expression::String(key.to_string()),
                            argument_value_expression(entry)?,
                        ])
                        .wrap_ok()
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        ),
        ArgumentValue::Array(items) => tagged(
            "List",
            "value",
            Expression::Array(
                items
                    .iter()
                    .map(argument_value_expression)
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        ),
    }
}

fn property(name: &str, value: Expression) -> Result<ObjectProperty, NotIdentifierNameError> {
    ObjectProperty {
        name: PropertyName::try_from(name)?,
        value,
    }
    .wrap_ok()
}

/// `[{ alias: '<alias>' as SelectionName, valueIndex: <n> }, ...]`
fn selection_set_expression(
    selection_set: &PlanSelectionSet,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    selection_set
        .0
        .iter()
        .map(|(alias, value_index)| {
            let selection_name = imports.runtime_type(RuntimeTypeName::SelectionName)?;
            Expression::Object(vec![
                property(
                    "alias",
                    Expression::As(
                        AsExpression {
                            expression: Expression::String(alias.lookup().to_owned()),
                            type_: selection_name,
                        }
                        .boxed(),
                    ),
                )?,
                property("valueIndex", Expression::Number(value_index.0))?,
            ])
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(Expression::Array)
}

fn to_properties<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    to: &ToStep,
    imports: &mut ModuleImports,
) -> Result<[ObjectProperty; 2], IdentifierError> {
    let selected_without_selection_set = if to.selected_without_selection_set {
        BooleanLiteral::True
    } else {
        BooleanLiteral::False
    };
    let nested = match to.nested.as_ref() {
        None => Expression::Null,
        Some(key) => imports.record_plan(record_plan_file(db, key))?,
    };
    [
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        )?,
        property("nested", nested)?,
    ]
    .wrap_ok()
}

fn nested_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    nested: &NestedPlan,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    Expression::Object(vec![
        property(
            "steps",
            plan_expression(db, nested.steps.reference(), imports)?,
        )?,
        property(
            "selectionSets",
            Expression::Array(
                nested
                    .selection_sets
                    .iter()
                    .map(|selection_set| selection_set_expression(selection_set, imports))
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        )?,
    ])
    .wrap_ok()
}
