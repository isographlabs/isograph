use common_lang_types::{DiagnosticResult, SelectableName};
use intern::Lookup;
use isograph_compiler::{
    ArgumentValue, ArtifactPath, ClientId, CompilationProfile, ExecutionPlan, ExecutionPlanStep,
    ExecutionPlanStepTarget, HostLanguage, IsographDb, LoadablePlanKey, LoadableStep,
    MatchProjection, NestedPlan, PlanReader, PlanSelectionSet, PlanStep, PlanVariable,
    RecordPlanKey, RecordPlanReader, SelectableDeclarationDirectiveSet, SelectableFunction,
    SelectableKey, ValueIndex, VariantStep, WrittenFieldName, field_argument_definitions,
    field_function, nested_record_plan,
};
use isograph_parser::Boolean;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::equal::equal_expression;
use crate::identifier::{Identifier, IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName, RuntimeTypeName, TypeOwner};
use crate::iso_type::{WrapperForm, wrapper_form};
use crate::module::{
    ArrowFunction, AsExpression, BooleanLiteral, CallExpression, Expression, NullishAssign,
    ObjectProperty, TypeScriptItem, TypeScriptKeyword, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{
    GeneratedModule, RECORD_PLAN, STEPS, VARIANT_KIND, VARIANT_VALUE, WRAPPER_VALUE,
    record_plan_hash, variant_tag,
};
use crate::{TypeScriptLiteralContext, printed};

#[memo(raw)]
pub(crate) fn record_plan_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: LoadablePlanKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(record_plan_module(db, client, key.reference())?)
}

/// Builds the module `record_plans/<hash>.ts`. Its default export builds
/// the record plan of `key` on the first call and returns the same plan on
/// every later call.
pub(crate) fn record_plan_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: &LoadablePlanKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let record_plan = nested_record_plan(db, client, key.clone()).clone_err()?;
    let file = GeneratedModule::RecordPlans(record_plan_hash(db, key));
    let mut imports = ModuleImports::default();
    let name = imports.identifier(LocalName::Generated(RECORD_PLAN))?;
    let type_ = imports.runtime_type(RuntimeTypeName::NestedPlan)?;
    let value = nested_expression(db, client, record_plan, &mut imports)?;
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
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
    client: ClientId,
    plan: &ExecutionPlan,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    plan.0
        .iter()
        .map(|step| {
            match step {
                PlanStep::Field(field) => step_expression(db, client, field, imports)?,
                PlanStep::Variant(variant) => variant_step_expression(db, variant, imports)?,
                PlanStep::SelectionSet(set) => selection_set_step_expression(set, imports)?,
                PlanStep::Loadable(loadable) => loadable_step_expression(db, loadable, imports)?,
            }
            .wrap_ok()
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
    step_object(
        SelectableDeclarationDirectiveSet::None(isograph_compiler::EmptyDirectiveSet::default()),
        field,
        Expression::Null,
        None,
        Vec::new(),
        Expression::Null,
        nested_plan_expression(db, variant.nested.reference(), imports)?.wrap_some(),
    )
}

fn selection_set_step_expression(
    selection_set: &PlanSelectionSet,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    step_object(
        SelectableDeclarationDirectiveSet::None(isograph_compiler::EmptyDirectiveSet::default()),
        imports.runtime_function(RuntimeFunctionName::ReturnData)?,
        Expression::Null,
        None,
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
    let plan = imports.record_plan(record_plan_hash(db, step.plan_key().reference()))?;
    let captured_variables = step
        .captured_variables
        .iter()
        .map(|variable| variable_index_expression(variable.dereference(), imports))
        .collect::<Result<_, _>>()?;
    let captured_values = step
        .captured_values()
        .iter()
        .map(|(_, index)| value_index_expression(index.dereference(), imports))
        .collect::<Result<_, _>>()?;
    Expression::Object(vec![
        property("kind", Expression::String("Loadable".to_owned()))?,
        property("plan", plan)?,
        property("capturedVariables", Expression::Array(captured_variables))?,
        property("capturedValues", Expression::Array(captured_values))?,
    ])
    .wrap_ok()
}

fn function_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression> {
    let name = match field_function(db, client, field).clone_err()? {
        SelectableFunction::Attached => return imports.resolver(field)?.wrap_ok(),
        SelectableFunction::SelectMember => RuntimeFunctionName::SelectMember,
        SelectableFunction::SelectListMember => RuntimeFunctionName::SelectListMember,
    };
    Expression::Call(
        CallExpression {
            callee: imports.runtime_function(name)?,
            args: Expression::String(field.selectable.lookup().to_owned()).wrap_vec(),
        }
        .boxed(),
    )
    .wrap_ok()
}

fn step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    step: &ExecutionPlanStep,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let field = function_expression(db, client, step.field, imports)?;
    let args = step
        .arguments
        .iter()
        .map(|argument| argument_value_expression(argument, imports))
        .collect::<Result<Vec<_>, _>>()?;
    let data = match step.data.as_ref() {
        None => Expression::Null,
        Some(data) => selection_set_expression(data, imports)?,
    };
    let nested = match step.target.reference() {
        ExecutionPlanStepTarget::Opaque => None,
        ExecutionPlanStepTarget::To(key) => nested_plan_expression(db, key, imports)?.wrap_some(),
    };
    let identity = match step.identity.as_ref() {
        None => Expression::Null,
        Some(name) => identity_expression(db, client, step.field, name, imports)?,
    };
    step_object(
        step.directive_set,
        field,
        identity,
        step.self_key,
        args,
        data,
        nested,
    )?
    .wrap_ok()
}

/// `{ name: 'Root.neighbor', equal: [Object.is, equalNeighbor] }`
fn identity_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    name: &WrittenFieldName,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let owner = TypeOwner::Field(field);
    let equal = field_argument_definitions(db, client, field)
        .clone_err()?
        .iter()
        .map(|definition| {
            let type_ = definition.type_.clone_err()?;
            equal_expression(db, client, owner, type_, imports)
        })
        .collect::<DiagnosticResult<_>>()?;
    Expression::Object(vec![
        property("name", Expression::String(name.to_string()))?,
        property("equal", Expression::Array(equal))?,
    ])
    .wrap_ok()
}

fn step_object(
    directive_set: SelectableDeclarationDirectiveSet,
    field: Expression,
    identity: Expression,
    self_key: Option<SelectableName>,
    args: Vec<Expression>,
    data: Expression,
    nested: Option<Expression>,
) -> Result<Expression, IdentifierError> {
    let kind = match (nested.as_ref(), directive_set) {
        (None, SelectableDeclarationDirectiveSet::None(_)) => "ConstructOpaqueField",
        (None, SelectableDeclarationDirectiveSet::Disposable(_)) => {
            "ConstructDisposableOpaqueField"
        }
        (Some(_), SelectableDeclarationDirectiveSet::None(_)) => "ConstructField",
        (Some(_), SelectableDeclarationDirectiveSet::Disposable(_)) => "ConstructDisposableField",
    };
    let self_key = self_key.map_or(Expression::Null, |key| {
        Expression::String(key.lookup().to_owned())
    });
    let common = [
        property("kind", Expression::String(kind.to_owned()))?,
        property("field", field)?,
        property("identity", identity)?,
        property("selfKey", self_key)?,
        property("args", Expression::Array(args))?,
        property("data", data)?,
    ];
    let nested = nested
        .map(|nested| property("nested", nested))
        .transpose()?;
    Expression::Object(common.into_iter().chain(nested).collect()).wrap_ok()
}

fn argument_value_expression(
    value: &ArgumentValue<PlanVariable>,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    match value {
        ArgumentValue::Variable(variable) => tagged_argument(
            "Variable",
            "index",
            variable_index_expression(variable.dereference(), imports)?,
        ),
        ArgumentValue::String(string) => {
            literal_argument(Expression::String(string.lookup().to_owned()))
        }
        ArgumentValue::Number(number) => literal_argument(Expression::NumberLiteral(number.text())),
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
                    argument_value_expression(value, imports)
                        .map(|value| argument_entry(key.lookup(), value))
                })
                .collect::<Result<_, _>>()?;
            object_argument(entries)
        }
        ArgumentValue::List(items) => {
            let values = items
                .iter()
                .map(|item| argument_value_expression(item, imports))
                .collect::<Result<_, _>>()?;
            tagged_argument("List", "value", Expression::Array(values))
        }
        ArgumentValue::Wrapper(wrapper) => {
            let payload = argument_value_expression(wrapper.payload.reference(), imports)?;
            match wrapper_form(wrapper.declared_payload) {
                WrapperForm::BrandedPrimitive => payload.wrap_ok(),
                WrapperForm::Object => {
                    object_argument(argument_entry(WRAPPER_VALUE, payload).wrap_vec())
                }
            }
        }
        ArgumentValue::Variant(variant) => {
            let kind = variant_tag(variant.entity, variant.variant);
            let value = match variant.payload.as_ref() {
                Some(payload) => argument_value_expression(payload, imports)?,
                None => literal_argument(Expression::Null)?,
            };
            object_argument(vec![
                argument_entry(VARIANT_KIND, literal_argument(Expression::String(kind))?),
                argument_entry(VARIANT_VALUE, value),
            ])
        }
    }
}

fn tagged_argument(
    kind: &str,
    name: &str,
    value: Expression,
) -> Result<Expression, IdentifierError> {
    Expression::Object(vec![
        property("kind", Expression::String(kind.to_owned()))?,
        property(name, value)?,
    ])
    .wrap_ok()
}

fn literal_argument(value: Expression) -> Result<Expression, IdentifierError> {
    tagged_argument("Literal", "value", value)
}

fn object_argument(entries: Vec<Expression>) -> Result<Expression, IdentifierError> {
    tagged_argument("Object", "value", Expression::Array(entries))
}

fn argument_entry(key: &str, value: Expression) -> Expression {
    Expression::Array(vec![Expression::String(key.to_owned()), value])
}

fn property(name: &str, value: Expression) -> Result<ObjectProperty, NotIdentifierNameError> {
    ObjectProperty {
        name: name.parse::<PropertyName>()?,
        value,
    }
    .wrap_ok()
}

/// `<expression> as <name>`, where `name` is a type of `@isograph/runtime`.
fn as_runtime_type(
    expression: Expression,
    name: RuntimeTypeName,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let type_ = imports.runtime_type(name)?;
    Expression::As(AsExpression { expression, type_ }.boxed()).wrap_ok()
}

fn value_index_expression(
    index: ValueIndex,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    as_runtime_type(
        Expression::Number(index.0),
        RuntimeTypeName::ValueIndex,
        imports,
    )
}

fn variable_index_expression(
    variable: PlanVariable,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    as_runtime_type(
        Expression::Number(variable.0),
        RuntimeTypeName::VariableIndex,
        imports,
    )
}

/// `[{ alias: '<alias>' as SelectionName, valueIndex: <n> as ValueIndex },
/// ...]`
fn selection_set_expression(
    selection_set: &PlanSelectionSet,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    selection_set
        .0
        .iter()
        .map(|(alias, value_index)| {
            Expression::Object(vec![
                property(
                    "alias",
                    as_runtime_type(
                        Expression::String(alias.lookup().to_owned()),
                        RuntimeTypeName::SelectionName,
                        imports,
                    )?,
                )?,
                property(
                    "valueIndex",
                    value_index_expression(value_index.dereference(), imports)?,
                )?,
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

fn nested_plan_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &RecordPlanKey,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    match key.readers() {
        [RecordPlanReader::WholeRecord] => {
            imports.runtime_function(RuntimeFunctionName::WholeRecord)
        }
        _ => {
            let key = key.clone().to::<LoadablePlanKey>();
            imports.record_plan(record_plan_hash(db, key.reference()))
        }
    }
}

fn match_expression(
    projection: &MatchProjection,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let arms = projection
        .arms
        .iter()
        .map(|(variant, index)| {
            let kind = variant_tag(projection.entity, variant.dereference());
            Expression::Object(vec![
                property("kind", Expression::String(kind))?,
                property(
                    "valueIndex",
                    value_index_expression(index.dereference(), imports)?,
                )?,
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
    client: ClientId,
    nested: &NestedPlan,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    Expression::Object(vec![
        property(
            STEPS,
            plan_expression(db, client, nested.steps.reference(), imports)?,
        )?,
        property(
            "selectionSets",
            Expression::Array(
                nested
                    .selection_sets
                    .iter()
                    .map(|reader| match reader {
                        PlanReader::WholeRecord => {
                            imports.runtime_function(RuntimeFunctionName::ReadRecord)
                        }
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
    use iso_types::{EntityName, STRING, root_type};
    use iso_value_check::finite_number;
    use isograph_compiler::{
        ArgumentValue, MatchProjection, PlanVariable, ValueIndex, VariantArgumentValue,
        WrapperArgumentValue,
    };
    use isograph_parser::NumberValue;
    use prelude::Postfix;

    use super::{argument_value_expression, match_expression};
    use crate::imports::ModuleImports;
    use crate::module::{Expression, TypeScriptItem, TypeScriptModule};
    use crate::names::GeneratedModule;
    use crate::swc;

    fn number(text: &str) -> ArgumentValue<PlanVariable> {
        finite_number(NumberValue(text.intern().to()))
            .map(ArgumentValue::Number)
            .expect("the test writes a finite number")
    }

    fn printed(value: &ArgumentValue<PlanVariable>) -> String {
        let expression = argument_value_expression(value, &mut ModuleImports::default())
            .expect("the plan property names are valid identifiers");
        printed_expression(expression)
    }

    fn printed_expression(expression: Expression) -> String {
        let mut module = TypeScriptModule {
            file: GeneratedModule::Types,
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
                ("Some".intern().to(), ValueIndex(3)),
                ("None".intern().to(), ValueIndex(1)),
            ]
            .into_iter()
            .collect(),
        };
        let expression = match_expression(projection.reference(), &mut ModuleImports::default())
            .expect("all arm property names are valid");
        assert_eq!(
            printed_expression(expression),
            r#"exportdefaultreadMatch([{kind:"Option.None",valueIndex:1asValueIndex},{kind:"Option.Some",valueIndex:3asValueIndex}]);"#
        );
    }

    #[test]
    fn a_primitive_wrapper_prints_its_payload() {
        let cursor = WrapperArgumentValue {
            entity: "Cursor".intern().to(),
            declared_payload: STRING.intern().to::<EntityName>().wrap_some(),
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
            declared_payload: None,
            payload: number("1"),
        };
        assert!(
            printed(ArgumentValue::Wrapper(wrapper.boxed()).reference())
                .contains(r#"{kind:"Object",value:[["value",{kind:"Literal",value:1}]]}"#)
        );
    }

    #[test]
    fn a_wrapper_of_root_is_an_object() {
        let wrapper = WrapperArgumentValue {
            entity: "Boxed".intern().to(),
            declared_payload: root_type().entity_name(),
            payload: ArgumentValue::Variable(PlanVariable(0)),
        };
        assert!(
            printed(ArgumentValue::Wrapper(wrapper.boxed()).reference()).contains(
                r#"{kind:"Object",value:[["value",{kind:"Variable",index:0asVariableIndex}]]}"#
            )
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
        assert!(printed(ArgumentValue::Variant(some.boxed()).reference()).contains(r#"{kind:"Object",value:[["kind",{kind:"Literal",value:"Option.Some"}],["value",{kind:"Variable",index:0asVariableIndex}]]}"#));
    }

    #[test]
    fn a_float_keeps_the_sign_of_negative_zero() {
        assert!(printed(number("-0.0").reference()).contains(r#"{kind:"Literal",value:-0}"#));
    }
}
