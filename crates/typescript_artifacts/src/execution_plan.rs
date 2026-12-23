use common_lang_types::{DiagnosticResult, LoadableText};
use intern::Lookup;
use isograph_compiler::{
    ArgumentValue, ArmProjection, ArtifactPath, ClientId, CompilationProfile, ExecutionPlan,
    ExecutionPlanStep, ExecutionPlanStepTarget, HostLanguage, IsographDb, LoadableStep,
    MatchProjection, NestedPlan, PlanReader, PlanSelectionSet, PlanStep, PlanVariable,
    RecordPlanKey, SelectableDeclarationDirectiveSet, ToStep, VariantStep, loadable_execution_plan,
    nested_record_plan,
};
use isograph_parser::Boolean;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName, RuntimeTypeName};
use crate::iso_type::{WrapperForm, wrapper_form};
use crate::module::{
    ArrowFunction, AsExpression, BooleanLiteral, CallExpression, Expression, NullishAssign,
    ObjectProperty, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{
    EXECUTION_PLAN, LoadableArtifact, RECORD_PLAN, loadable_artifact_path, loadable_file,
    record_plan_file, record_plan_module_path, variant_tag,
};
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn execution_plan_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(execution_plan_module(db, client, text)?)
}

/// The module `loadables/<hash>/execution_plan.ts` default-exports a
/// function that builds the loadable's plan on the first call and returns
/// the same plan on every later call.
pub(crate) fn execution_plan_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let file = loadable_file(text);
    let plan = loadable_execution_plan(db, client, text).clone_err()?;
    let path = ArtifactPath::try_from(loadable_artifact_path(
        file,
        LoadableArtifact::ExecutionPlan,
    ))?;
    let mut imports = ModuleImports::default();
    let name = imports.identifier(LocalName::Generated(EXECUTION_PLAN))?;
    let type_ = imports.runtime_type(RuntimeTypeName::ExecutionPlan)?;
    let value = plan_expression(db, plan, &mut imports)?;
    TypeScriptModule {
        imports: imports.statements(db, client, path)?,
        path,
        items: lazy_default_export(name, type_, value),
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
    let name = imports.identifier(LocalName::Generated(RECORD_PLAN))?;
    let type_ = imports.runtime_type(RuntimeTypeName::NestedPlan)?;
    let value = nested_expression(db, record_plan, &mut imports)?;
    TypeScriptModule {
        imports: imports.statements(db, client, path)?,
        path,
        items: lazy_default_export(name, type_, value),
    }
    .wrap_ok()
}

/// `let <name>: <type_> | null = null;` and
/// `export default (): <type_> => (<name> ??= <value>);`
fn lazy_default_export(
    name: Identifier,
    type_: TypeScriptType,
    value: Expression,
) -> Vec<TypeScriptItem> {
    vec![
        TypeScriptItem::NullInitializedLet(TypedName {
            name,
            type_: TypeScriptType::Union(vec![
                type_.clone(),
                TypeScriptType::Keyword(TypeScriptKeyword::Null),
            ]),
        }),
        TypeScriptItem::ExportDefault(Expression::Arrow(
            ArrowFunction {
                type_params: Vec::new(),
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
}

fn plan_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plan: &ExecutionPlan,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    plan.0
        .iter()
        .map(|step| match step {
            PlanStep::Field(field) => step_expression(db, field, imports),
            PlanStep::Variant(variant) => variant_step_expression(db, variant, imports),
            PlanStep::SelectionSet(set) => selection_set_step_expression(set, imports),
            PlanStep::Loadable(loadable) => loadable_step_expression(db, loadable, imports),
        })
        .collect::<Result<_, _>>()
        .map(Expression::Array)
}

fn variant_step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    variant: &VariantStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let tag = variant_tag(variant.entity, variant.variant);
    let field = Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::SelectVariant)?,
            args: Expression::String(tag).wrap_vec(),
        }
        .boxed(),
    );
    let nested = imports.record_plan(record_plan_file(db, variant.nested.reference()))?;
    step_object(
        SelectableDeclarationDirectiveSet::None(isograph_compiler::EmptyDirectiveSet::default()),
        field,
        Vec::new(),
        Expression::Null,
        to_properties(BooleanLiteral::False, nested)?.wrap_some(),
    )
}

fn selection_set_step_expression(
    selection_set: &PlanSelectionSet,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    step_object(
        SelectableDeclarationDirectiveSet::None(isograph_compiler::EmptyDirectiveSet::default()),
        imports.runtime_function(RuntimeFunctionName::ReturnData)?,
        Vec::new(),
        selection_set_expression(selection_set, imports)?,
        None,
    )
}

fn loadable_step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step: &LoadableStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let captured = step
        .captured
        .iter()
        .map(|variable| Expression::Number(variable.0))
        .collect();
    Expression::Object(vec![
        property("kind", Expression::String("Loadable".to_owned()))?,
        property(
            "plan",
            imports.record_plan(record_plan_file(db, step.plan.reference()))?,
        )?,
        property("captured", Expression::Array(captured))?,
    ])
    .wrap_ok()
}

fn step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    step: &ExecutionPlanStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let field = imports.resolver(step.field)?;
    let args = step
        .arguments
        .iter()
        .map(argument_value_expression)
        .collect::<Result<Vec<_>, _>>()?;
    let data = match step.data.as_ref() {
        None => Expression::Null,
        Some(data) => selection_set_expression(data, imports)?,
    };
    let to = match step.target.reference() {
        ExecutionPlanStepTarget::Opaque => None,
        ExecutionPlanStepTarget::To(to) => field_target_properties(db, to, imports)?.wrap_some(),
    };
    step_object(step.directive_set, field, args, data, to)
}

fn step_object(
    directive_set: SelectableDeclarationDirectiveSet,
    field: Expression,
    args: Vec<Expression>,
    data: Expression,
    to: Option<[ObjectProperty; 2]>,
) -> Result<Expression, IdentifierError> {
    let kind = match (to.as_ref(), directive_set) {
        (None, SelectableDeclarationDirectiveSet::None(_)) => "ConstructOpaqueField",
        (None, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            "ConstructDisposableOpaqueField"
        }
        (Some(_), SelectableDeclarationDirectiveSet::None(_)) => "ConstructField",
        (Some(_), SelectableDeclarationDirectiveSet::Disposable(_)) => "ConstructDisposableField",
    };
    let common = [
        property("kind", Expression::String(kind.to_owned()))?,
        property("field", field)?,
        property("args", Expression::Array(args))?,
        property("data", data)?,
    ];
    Expression::Object(common.into_iter().chain(to.into_iter().flatten()).collect()).wrap_ok()
}

fn argument_value_expression(
    value: &ArgumentValue<PlanVariable>,
) -> Result<Expression, NotIdentifierNameError> {
    match value {
        ArgumentValue::Variable(variable) => {
            tagged_argument("Variable", "index", Expression::Number(variable.0))
        }
        ArgumentValue::String(string) => {
            literal_argument(Expression::String(string.lookup().to_owned()))
        }
        ArgumentValue::Number(number) => {
            literal_argument(Expression::NumberLiteral(number.dereference()))
        }
        ArgumentValue::Boolean(Boolean::True) => {
            literal_argument(Expression::Boolean(BooleanLiteral::True))
        }
        ArgumentValue::Boolean(Boolean::False) => {
            literal_argument(Expression::Boolean(BooleanLiteral::False))
        }
        ArgumentValue::Object(record) => {
            let entries = record
                .entries
                .iter()
                .map(|(key, value)| {
                    argument_value_expression(value)
                        .map(|value| argument_entry(key.lookup(), value))
                })
                .collect::<Result<_, _>>()?;
            object_argument(entries)
        }
        ArgumentValue::List(items) => {
            let values = items
                .iter()
                .map(argument_value_expression)
                .collect::<Result<_, _>>()?;
            tagged_argument("List", "value", Expression::Array(values))
        }
        ArgumentValue::Wrapper(wrapper) => {
            let payload = argument_value_expression(wrapper.payload.reference())?;
            match wrapper_form(wrapper.declared_payload.reference()) {
                WrapperForm::BrandedPrimitive => payload.wrap_ok(),
                WrapperForm::Object => object_argument(argument_entry("value", payload).wrap_vec()),
            }
        }
        ArgumentValue::Variant(variant) => {
            let kind = variant_tag(variant.entity, variant.variant);
            let value = match variant.payload.as_ref() {
                Some(payload) => argument_value_expression(payload)?,
                None => literal_argument(Expression::Null)?,
            };
            object_argument(vec![
                argument_entry("kind", literal_argument(Expression::String(kind))?),
                argument_entry("value", value),
            ])
        }
    }
}

fn tagged_argument(
    kind: &str,
    name: &str,
    value: Expression,
) -> Result<Expression, NotIdentifierNameError> {
    Expression::Object(vec![
        property("kind", Expression::String(kind.to_owned()))?,
        property(name, value)?,
    ])
    .wrap_ok()
}

fn literal_argument(value: Expression) -> Result<Expression, NotIdentifierNameError> {
    tagged_argument("Literal", "value", value)
}

fn object_argument(entries: Vec<Expression>) -> Result<Expression, NotIdentifierNameError> {
    tagged_argument("Object", "value", Expression::Array(entries))
}

fn argument_entry(key: &str, value: Expression) -> Expression {
    Expression::Array(vec![Expression::String(key.to_owned()), value])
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

fn read_fields_expression(
    selection_set: &PlanSelectionSet,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::ReadFields)?,
            args: selection_set_expression(selection_set, imports)?.wrap_vec(),
        }
        .boxed(),
    )
    .wrap_ok()
}

fn field_target_properties<TProfile: CompilationProfile>(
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
    to_properties(selected_without_selection_set, nested)
}

fn to_properties(
    selected_without_selection_set: BooleanLiteral,
    nested: Expression,
) -> Result<[ObjectProperty; 2], IdentifierError> {
    [
        property(
            "selectedWithoutSelectionSet",
            Expression::Boolean(selected_without_selection_set),
        )?,
        property("nested", nested)?,
    ]
    .wrap_ok()
}

fn match_expression(
    projection: &MatchProjection,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let arms = projection
        .arms
        .iter()
        .map(|(variant, arm)| {
            let (index, payload) = match arm {
                ArmProjection::Unit(index) => (index, "Unit"),
                ArmProjection::Selected(index) => (index, "Selected"),
            };
            let kind = variant_tag(projection.entity, variant.dereference());
            Expression::Object(vec![
                property("kind", Expression::String(kind))?,
                property("valueIndex", Expression::Number(index.0))?,
                property("payload", Expression::String(payload.to_owned()))?,
            ])
            .wrap_ok()
        })
        .collect::<Result<Vec<_>, IdentifierError>>()?;
    Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::ReadMatch)?,
            args: Expression::Array(arms).wrap_vec(),
        }
        .boxed(),
    )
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
                    .map(|reader| match reader {
                        PlanReader::Fields(set) => read_fields_expression(set, imports),
                        PlanReader::Match(projection) => match_expression(projection, imports),
                    })
                    .collect::<Result<Vec<_>, _>>()?,
            ),
        )?,
    ])
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use intern::string_key::Intern;
    use iso_types::{EntityHead, IsoType};
    use isograph_compiler::{
        ArgumentValue, ArmProjection, ArtifactPath, MatchProjection, PlanVariable, ValueIndex,
        VariantArgumentValue, WrapperArgumentValue,
    };
    use prelude::Postfix;

    use super::{argument_value_expression, match_expression};
    use crate::imports::ModuleImports;
    use crate::module::{Expression, TypeScriptItem, TypeScriptModule};
    use crate::swc;

    fn printed(value: &ArgumentValue<PlanVariable>) -> String {
        let expression = argument_value_expression(value)
            .expect("the plan property names are valid identifiers");
        printed_expression(expression)
    }

    fn printed_expression(expression: Expression) -> String {
        let mut module = TypeScriptModule {
            path: ArtifactPath::try_from("plan.ts".to_owned()).expect("plan.ts is a file name"),
            imports: crate::imports::ResolvedImports::default(),
            items: TypeScriptItem::ExportDefault(expression).wrap_vec(),
        };
        swc::print(&mut module)
            .expect("the expression is a valid default export")
            .split_whitespace()
            .collect::<String>()
    }

    #[test]
    fn a_match_reads_only_the_projected_slots_of_its_arms() {
        let projection = MatchProjection {
            entity: "Option".intern().to(),
            arms: [
                ("Some".intern().to(), ArmProjection::Selected(ValueIndex(3))),
                ("None".intern().to(), ArmProjection::Unit(ValueIndex(1))),
            ]
            .into_iter()
            .collect(),
        };
        let expression = match_expression(projection.reference(), &mut ModuleImports::default())
            .expect("all arm property names are valid");
        assert_eq!(
            printed_expression(expression),
            r#"exportdefaultreadMatch([{kind:"Option.None",valueIndex:1,payload:"Unit"},{kind:"Option.Some",valueIndex:3,payload:"Selected"}]);"#
        );
    }

    #[test]
    fn a_primitive_wrapper_prints_its_payload() {
        let string = EntityHead::resolve("String".intern().to(), || None)
            .expect("String is a built-in entity");
        let cursor = WrapperArgumentValue {
            entity: "Cursor".intern().to(),
            declared_payload: IsoType::Entity(
                string.apply(Vec::new()).expect("String has no parameters"),
            ),
            payload: ArgumentValue::String("after".intern().to()),
        };
        let payload = printed(cursor.payload.reference());
        assert_eq!(
            printed(ArgumentValue::Wrapper(cursor.boxed()).reference()),
            payload
        );
    }

    #[test]
    fn a_wrapper_of_a_parameter_is_an_object_even_with_a_primitive_value() {
        let wrapper = WrapperArgumentValue {
            entity: "Box".intern().to(),
            declared_payload: IsoType::Parameter("T".intern().to()),
            payload: ArgumentValue::Number("1".intern().to()),
        };
        assert!(
            printed(ArgumentValue::Wrapper(wrapper.boxed()).reference())
                .contains(r#"{kind:"Object",value:[["value",{kind:"Literal",value:1}]]}"#)
        );
    }

    #[test]
    fn a_wrapper_of_root_is_an_object() {
        let root =
            EntityHead::resolve("Root".intern().to(), || None).expect("Root is a built-in entity");
        let wrapper = WrapperArgumentValue {
            entity: "Boxed".intern().to(),
            declared_payload: IsoType::Entity(
                root.apply(Vec::new()).expect("Root has no parameters"),
            ),
            payload: ArgumentValue::Variable(PlanVariable(0)),
        };
        assert!(
            printed(ArgumentValue::Wrapper(wrapper.boxed()).reference())
                .contains(r#"{kind:"Object",value:[["value",{kind:"Variable",index:0}]]}"#)
        );
    }

    #[test]
    fn a_unit_variant_has_a_null_value() {
        let none = VariantArgumentValue {
            entity: "Option".intern().to(),
            variant: "None".intern().to(),
            payload: None,
        };
        assert!(
            printed(ArgumentValue::Variant(none.boxed()).reference()).contains(
                r#"{kind:"Object",value:[["kind",{kind:"Literal",value:"Option.None"}],["value",{kind:"Literal",value:null}]]}"#
            )
        );
    }

    #[test]
    fn a_variant_prints_its_kind_before_its_payload() {
        let some = VariantArgumentValue {
            entity: "Option".intern().to(),
            variant: "Some".intern().to(),
            payload: ArgumentValue::Variable(PlanVariable(0)).wrap_some(),
        };
        assert!(printed(ArgumentValue::Variant(some.boxed()).reference()).contains(r#"{kind:"Object",value:[["kind",{kind:"Literal",value:"Option.Some"}],["value",{kind:"Variable",index:0}]]}"#));
    }

    #[test]
    fn a_float_keeps_the_sign_of_negative_zero() {
        assert!(
            printed(ArgumentValue::Number("-0.0".intern().to()).reference())
                .contains(r#"{kind:"Literal",value:-0.0}"#)
        );
    }
}
