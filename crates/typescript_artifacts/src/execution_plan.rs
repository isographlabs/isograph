use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{DiagnosticResult, LoadableText, SelectableName, VariableName};
use indexmap::IndexSet;
use intern::Lookup;
use isograph_compiler::{
    AddedStep, ArgumentValue, ArtifactPath, ClientId, CompilationProfile, ExecutionPlanStep,
    ExportOfPlugin, HostLanguage, IsoType, IsographDb, LoadablePlanKey, LoadableStep,
    LocalOrGlobal, MatchProjection, PlanIndex, PlanReader, PlanSelectionSet, PlanStep,
    PlanVariable, RecordPlanKey, RecordPlanReader, SelectableDeclarationDirectiveSet,
    SelectableFunction, SelectableKey, StepIndex, ValueIndex, VariantStep, additions,
    field_function, global_value, loadable_record_plan_key, nested_record_plan, reached_plans,
    received_values,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::{IdentifierError, NotIdentifierNameError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName, RuntimeTypeName};
use crate::iso_type::{WrapperForm, wrapper_form};
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, Const, Expression, Member, MemberExpression,
    MemberKey, NullishAssign, ObjectProperty, TypeScriptItem, TypeScriptKeyword, TypeScriptModule,
    TypeScriptType, TypedName,
};
use crate::names::{
    GeneratedModule, STEPS, VARIANT_KIND, VARIANT_VALUE, WRAPPER_VALUE, record_plan_hash,
    variant_tag,
};
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed};

/// The alias of what a `fn` loads.
const VALUE: &str = "value";

/// The key of a plan in the generated files.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum GeneratedPlan {
    /// No plugin adds a step to the plan or to a plan below it.
    WithoutAdditions(LoadablePlanKey),
    WithAdditions(PlanWithAdditions),
}

/// One of the `reached_plans` of `root`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PlanWithAdditions {
    pub(crate) root: LoadablePlanKey,
    pub(crate) plan: PlanIndex,
}

struct PlanContents<'a> {
    key: &'a LoadablePlanKey,
    /// The steps in the order in which they run.
    steps: Vec<GeneratedStep<'a>>,
    selection_sets: &'a [PlanReader],
}

enum GeneratedStep<'a> {
    Added(&'a AddedStep),
    Selected(SelectedStep<'a>),
}

struct SelectedStep<'a> {
    step: &'a PlanStep,
    /// The plan of the records of the step, if a plugin adds a step to that plan
    /// or to a plan below it.
    nested: Option<PlanIndex>,
}

impl GeneratedPlan {
    /// The plan of the records of a step of this plan. `key` and `nested` are
    /// those of the step.
    fn of_records(&self, key: &RecordPlanKey, nested: Option<PlanIndex>) -> Self {
        match (self, nested) {
            (Self::WithAdditions(parent), Some(plan)) => Self::WithAdditions(PlanWithAdditions {
                root: parent.root.clone(),
                plan,
            }),
            _ => Self::WithoutAdditions(key.clone().to()),
        }
    }

    fn contents<'a, TProfile: CompilationProfile>(
        &'a self,
        db: &'a IsographDb<TProfile>,
        client: ClientId,
    ) -> DiagnosticResult<PlanContents<'a>> {
        let (key, nested, added) = match self {
            Self::WithoutAdditions(key) => (key, [].as_slice(), [].as_slice()),
            Self::WithAdditions(PlanWithAdditions { root, plan }) => {
                let plan = plan_of_fn(db, client, root.clone(), plan.dereference()).clone_err()?;
                let nested = plan.nested.as_slice();
                (plan.key.reference(), nested, plan.added.as_slice())
            }
        };
        let plan = nested_record_plan(db, client, key.clone()).clone_err()?;
        let nested = nested.iter().copied().chain(std::iter::repeat(None));
        let selected = plan.steps.0.iter().zip(nested).enumerate();
        let selected = selected.map(|(index, (step, nested))| {
            let step = SelectedStep { step, nested };
            (StepIndex(index), GeneratedStep::Selected(step))
        });
        let added = added
            .iter()
            .map(|added| (added.addition.index, GeneratedStep::Added(added)));
        // The sort is stable, so an added step stays before the selected step
        // with the same index.
        let mut steps = added.chain(selected).collect::<Vec<_>>();
        steps.sort_by_key(|(index, _)| index.dereference());
        PlanContents {
            key,
            steps: steps.into_iter().map(|(_, step)| step).collect(),
            selection_sets: plan.selection_sets.as_slice(),
        }
        .wrap_ok()
    }

    /// The runtime has the plan that only reads the whole record.
    fn is_in_runtime(&self) -> bool {
        match self {
            Self::WithoutAdditions(key) => {
                key.selection.readers() == [RecordPlanReader::WholeRecord]
            }
            Self::WithAdditions(_) => false,
        }
    }
}

/// The plan `root` of a `fn`.
#[memo]
pub(crate) fn generated_root<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: LoadablePlanKey,
) -> DiagnosticResult<GeneratedPlan> {
    let addition = additions(db, client, root.reference())?.next();
    match addition {
        None => GeneratedPlan::WithoutAdditions(root),
        Some(_) => GeneratedPlan::WithAdditions(PlanWithAdditions {
            root,
            plan: PlanIndex(0),
        }),
    }
    .wrap_ok()
}

#[derive(Debug, PartialEq, Eq)]
struct PlanOfFn {
    key: LoadablePlanKey,
    /// For each step of the plan of `key`, the plan of its records, if a plugin
    /// adds a step to that plan or to a plan below it.
    nested: Vec<Option<PlanIndex>>,
    added: Vec<AddedStep>,
}

/// One of the `reached_plans` of `root`.
#[memo]
fn plan_of_fn<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: LoadablePlanKey,
    plan: PlanIndex,
) -> DiagnosticResult<PlanOfFn> {
    let with_additions = plans_with_additions(db, client, root.clone()).clone_err()?;
    let reached = reached_plans(db, client, root.clone()).clone_err()?[plan.0].reference();
    let nested = reached.nested.iter();
    PlanOfFn {
        key: reached.key.clone(),
        nested: nested
            .map(|nested| nested.filter(|nested| with_additions.contains(nested)))
            .collect(),
        added: additions(db, client, root.reference())?
            .filter(|added| added.addition.plan == plan)
            .cloned()
            .collect(),
    }
    .wrap_ok()
}

/// Each of the `reached_plans` of `root` that gets a step of a plugin or that
/// reaches such a plan.
#[memo]
fn plans_with_additions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: LoadablePlanKey,
) -> DiagnosticResult<BTreeSet<PlanIndex>> {
    let additions = additions(db, client, root.reference())?;
    let mut with_additions = additions
        .map(|added| added.addition.plan)
        .collect::<BTreeSet<_>>();
    let plans = reached_plans(db, client, root.clone()).clone_err()?;
    loop {
        let count = with_additions.len();
        // Most plans have a higher index than the plan that reaches them.
        for (index, plan) in plans.iter().enumerate().rev() {
            let mut nested = plan.nested.iter().flatten();
            if nested.any(|nested| with_additions.contains(nested)) {
                with_additions.insert(PlanIndex(index));
            }
        }
        if with_additions.len() == count {
            return with_additions.wrap_ok();
        }
    }
}

/// The plan of each of `literals` and of each nested `fn` that they reach,
/// once. The plans end only in a project without errors, where no argument
/// grows on the way from a field back to itself.
pub(crate) fn plans_of_fns<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    literals: impl Iterator<Item = LoadableText>,
) -> DiagnosticResult<IndexSet<LoadablePlanKey>> {
    let mut of_fns = literals
        .map(|text| loadable_record_plan_key(db, client, text).clone())
        .collect::<DiagnosticResult<IndexSet<_>>>()?;
    let mut plans = of_fns.clone();
    let mut walked = 0;
    while let Some(plan) = plans.get_index(walked) {
        let plan = nested_record_plan(db, client, plan.clone()).clone_err()?;
        let steps = plan.steps.0.iter();
        let of_records = steps.clone().filter_map(PlanStep::record_plan_key);
        plans.extend(of_records.map(|key| key.clone().to()));
        for step in steps {
            if let PlanStep::Loadable(step) = step {
                plans.insert(step.plan_key());
                of_fns.insert(step.plan_key());
            }
        }
        walked += 1;
    }
    of_fns.wrap_ok()
}

/// The globals of the steps of plugins in the plans of `text`.
#[memo]
pub(crate) fn globals_of_steps<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<BTreeSet<(VariableName, IsoType)>> {
    let mut globals = BTreeSet::new();
    for plan in plans_of_fns(db, client, std::iter::once(text))? {
        for added in additions(db, client, plan.reference())? {
            let of_step = added.addition.step.globals.iter();
            globals.extend(of_step.map(|(name, type_)| (name.dereference(), type_.clone())));
        }
    }
    globals.wrap_ok()
}

#[memo(raw)]
pub(crate) fn record_plan_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plan: LoadablePlanKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let plan = generated_root(db, client, plan).clone_err()?;
    printed(record_plan_module(db, client, plan)?)
}

/// Builds the module `record_plans/<hash>.ts`. Its default export builds
/// the plan `plan` of a `fn` on the first call and returns the same plan on
/// every later call.
pub(crate) fn record_plan_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plan: &GeneratedPlan,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let file = GeneratedModule::RecordPlans(record_plan_hash(db, plan));
    let mut imports = ModuleImports::default();
    let mut items = record_plan_items(db, client, plan, &mut imports)?;
    let get_plan = imports.identifier(LocalName::GetRecordPlan(0))?;
    items.push(TypeScriptItem::ExportDefault(Expression::Identifier(
        get_plan,
    )));
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

/// The variables of the plans of a file: `plan`, and then each other
/// `GeneratedPlan` once, in the order in which a step first points to it. Two
/// different `PlanWithAdditions` can have equal steps.
fn record_plan_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plan: &GeneratedPlan,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Vec<TypeScriptItem>> {
    let mut plans = IndexSet::from([plan.clone()]);
    let mut items = Vec::new();
    let mut index = 0;
    while let Some(plan) = plans.get_index(index).cloned() {
        let value = record_plan_expression(db, client, plan.reference(), &mut plans, imports)?;
        items.extend(record_plan_variable(index, value, imports)?);
        index += 1;
    }
    items.wrap_ok()
}

/// `let recordPlan<index>: NestedPlan | null = null;` and
/// `const getRecordPlan<index> = (): NestedPlan =>
/// (recordPlan<index> ??= <value>);`.
/// The file of a field can import this file, so the function of a field can be
/// uninitialized while this file loads.
fn record_plan_variable(
    index: usize,
    value: Expression,
    imports: &mut ModuleImports,
) -> Result<[TypeScriptItem; 2], IdentifierError> {
    let name = imports.identifier(LocalName::RecordPlan(index))?;
    let type_ = imports.runtime_type(RuntimeTypeName::NestedPlan)?;
    let variable = TypeScriptItem::NullInitializedLet(TypedName {
        name,
        type_: TypeScriptType::Union(vec![
            type_.clone(),
            TypeScriptType::Keyword(TypeScriptKeyword::Null),
        ]),
    });
    let function = Expression::Arrow(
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
    );
    let function = TypeScriptItem::Const(Const {
        name: imports.identifier(LocalName::GetRecordPlan(index))?,
        value: function,
    });
    [variable, function].wrap_ok()
}

/// The position among the values of `steps` of each value of the plan without
/// the added steps. Its first `captured` values are captured ones.
fn value_positions(captured: usize, steps: &[GeneratedStep<'_>]) -> Vec<ValueIndex> {
    let mut positions = (0..captured).map(ValueIndex).collect::<Vec<_>>();
    let mut next = captured;
    for step in steps {
        next += match step {
            GeneratedStep::Added(_) => 1,
            GeneratedStep::Selected(SelectedStep { step, .. }) => {
                let count = step.value_count();
                positions.extend((next..next + count).map(ValueIndex));
                count
            }
        };
    }
    positions
}

/// `step` is a step of `plan`, and `positions` are the `value_positions` of
/// `plan`.
fn step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plan: &GeneratedPlan,
    step: &GeneratedStep<'_>,
    positions: &[ValueIndex],
    plans: &mut IndexSet<GeneratedPlan>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression> {
    let SelectedStep { step, nested } = match step {
        GeneratedStep::Added(step) => return added_step_expression(step, imports)?.wrap_ok(),
        GeneratedStep::Selected(step) => step,
    };
    let mut of_records = |key: &RecordPlanKey, imports: &mut ModuleImports| {
        let plan = plan.of_records(key, nested.dereference());
        nested_plan_expression(plan, plans, imports)
    };
    match step {
        PlanStep::Field(field) => {
            let nested = step.record_plan_key();
            let nested = nested.map(|key| of_records(key, imports)).transpose()?;
            field_step_expression(db, client, field, nested, positions, imports)?
        }
        PlanStep::Variant(variant) => {
            let nested = of_records(variant.nested.reference(), imports)?;
            variant_step_expression(variant, nested, imports)?
        }
        PlanStep::SelectionSet(set) => selection_set_step_expression(set, positions, imports)?,
        PlanStep::Loadable(loadable) => {
            let plan = generated_root(db, client, loadable.plan_key()).clone_err()?;
            let plan = imports.record_plan(record_plan_hash(db, plan))?;
            loadable_step_expression(loadable, plan, positions, imports)?
        }
    }
    .wrap_ok()
}

fn added_step_expression(
    AddedStep { plugin, addition }: &AddedStep,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let step = addition.step.reference();
    let function = ExportOfPlugin {
        plugin: plugin.dereference(),
        export: step.function,
    };
    let globals = step.globals.keys();
    let globals = globals.map(|name| global_value(name.dereference()));
    let arguments = step.arguments.iter();
    let arguments = arguments.map(|(name, value)| (name.dereference(), value.clone()));
    let arguments = arguments.chain(globals);
    step_object(
        step.directive_set,
        imports.plugin_function(function)?,
        None,
        argument_entries(arguments, imports)?,
        Expression::Null,
        None,
    )
}

fn variant_step_expression(
    variant: &VariantStep,
    nested: Expression,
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
        None,
        Vec::new(),
        Expression::Null,
        nested.wrap_some(),
    )
}

fn selection_set_step_expression(
    selection_set: &PlanSelectionSet,
    positions: &[ValueIndex],
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    step_object(
        SelectableDeclarationDirectiveSet::None(isograph_compiler::EmptyDirectiveSet::default()),
        imports.runtime_function(RuntimeFunctionName::ReturnData)?,
        None,
        Vec::new(),
        selection_set_expression(selection_set, positions, imports)?,
        None,
    )
}

/// A step whose value is that of `value` in `selection_set`. Its function is
/// `(input: { readonly data: ReadonlyCell<{ readonly value: unknown }> }) =>
/// input.data.getUnsafe().value`.
fn read_value_step_expression(
    selection_set: &PlanSelectionSet,
    positions: &[ValueIndex],
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let (data, get_unsafe, value) = ("data".parse()?, "getUnsafe".parse()?, VALUE.parse()?);
    let object_type = |name: PropertyName, type_: TypeScriptType| {
        let member = (MemberKey::Named(name), Member::undescribed(type_));
        TypeScriptType::Object(BTreeMap::from([member]))
    };
    let member = |object: Expression, property: PropertyName| {
        Expression::Member(MemberExpression { object, property }.boxed())
    };
    let object = object_type(value, TypeScriptType::Keyword(TypeScriptKeyword::Unknown));
    let cell = imports.generic_runtime_type(RuntimeTypeName::ReadonlyCell, object.wrap_vec())?;
    let input = imports.identifier(LocalName::Generated("input"))?;
    let object = CallExpression {
        callee: member(member(Expression::Identifier(input), data), get_unsafe),
        args: Vec::new(),
    };
    let field = ArrowFunction {
        type_params: Vec::new(),
        params: TypedName {
            name: input,
            type_: object_type(data, cell),
        }
        .wrap_vec(),
        rest: None,
        return_type: None,
        body: member(Expression::Call(object.boxed()), value),
    };
    step_object(
        SelectableDeclarationDirectiveSet::None(isograph_compiler::EmptyDirectiveSet::default()),
        Expression::Arrow(field.boxed()),
        None,
        Vec::new(),
        selection_set_expression(selection_set, positions, imports)?,
        None,
    )
}

fn loadable_step_expression(
    step: &LoadableStep,
    plan: Expression,
    positions: &[ValueIndex],
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    let captured_variables = step
        .captured_variables
        .iter()
        .map(|variable| variable_index_expression(variable.dereference(), imports))
        .collect::<Result<_, _>>()?;
    let captured_values = step
        .captured_values()
        .iter()
        .map(|(_, index)| value_index_expression(positions[index.0], imports))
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
        SelectableFunction::Attached | SelectableFunction::Plugin(_) => {
            return imports.resolver(field)?.wrap_ok();
        }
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

fn field_step_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    step: &ExecutionPlanStep,
    nested: Option<Expression>,
    positions: &[ValueIndex],
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression> {
    let field = function_expression(db, client, step.field, imports)?;
    let arguments = received_values(db, client, step.field, step.arguments.as_slice())?;
    let args = argument_entries(arguments.into_iter(), imports)?;
    let data = match step.data.as_ref() {
        None => Expression::Null,
        Some(data) => selection_set_expression(data, positions, imports)?,
    };
    step_object(step.directive_set, field, step.self_key, args, data, nested)?.wrap_ok()
}

fn step_object(
    directive_set: SelectableDeclarationDirectiveSet,
    field: Expression,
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
        property("selfKey", self_key)?,
        property("args", Expression::Array(args))?,
        property("data", data)?,
    ];
    let nested = nested
        .map(|nested| property("nested", nested))
        .transpose()?;
    Expression::Object(common.into_iter().chain(nested).collect()).wrap_ok()
}

fn argument_entries(
    arguments: impl Iterator<Item = (VariableName, ArgumentValue<LocalOrGlobal>)>,
    imports: &mut ModuleImports,
) -> Result<Vec<Expression>, IdentifierError> {
    arguments
        .map(|(name, argument)| {
            argument_value_expression(argument.reference(), imports)
                .map(|value| argument_entry(name.lookup(), value))
        })
        .collect()
}

fn argument_value_expression(
    value: &ArgumentValue<LocalOrGlobal>,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    match value {
        ArgumentValue::Variable(LocalOrGlobal::Local(variable)) => tagged_argument(
            "Variable",
            "index",
            variable_index_expression(variable.dereference(), imports)?,
        ),
        ArgumentValue::Variable(LocalOrGlobal::Global(name)) => tagged_argument(
            "Global",
            "name",
            Expression::String(name.lookup().to_owned()),
        ),
        ArgumentValue::String(string) => {
            literal_argument(Expression::String(string.lookup().to_owned()))
        }
        ArgumentValue::Number(number) => literal_argument(Expression::NumberLiteral(number.text())),
        ArgumentValue::Boolean(boolean) => {
            literal_argument(Expression::Boolean(boolean.dereference()))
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
    positions: &[ValueIndex],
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
                    value_index_expression(positions[value_index.0], imports)?,
                )?,
            ])
            .wrap_ok()
        })
        .collect::<Result<_, _>>()
        .map(Expression::Array)
}

fn read_fields_expression(
    selection_set: &PlanSelectionSet,
    positions: &[ValueIndex],
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::ReadFields)?,
            args: selection_set_expression(selection_set, positions, imports)?.wrap_vec(),
        }
        .boxed(),
    )
    .wrap_ok()
}

/// The function that returns `plan`. `plans` are the plans of the file.
fn nested_plan_expression(
    plan: GeneratedPlan,
    plans: &mut IndexSet<GeneratedPlan>,
    imports: &mut ModuleImports,
) -> Result<Expression, IdentifierError> {
    if plan.is_in_runtime() {
        imports.runtime_function(RuntimeFunctionName::WholeRecord)
    } else {
        let (index, _) = plans.insert_full(plan);
        Expression::Identifier(imports.identifier(LocalName::GetRecordPlan(index))?).wrap_ok()
    }
}

fn match_expression(
    projection: &MatchProjection,
    positions: &[ValueIndex],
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
                    value_index_expression(positions[index.0], imports)?,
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

fn record_plan_expression<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plan: &GeneratedPlan,
    plans: &mut IndexSet<GeneratedPlan>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<Expression> {
    let PlanContents {
        key,
        steps,
        selection_sets,
    } = plan.contents(db, client)?;
    let positions = value_positions(key.captured_values().len(), steps.as_slice());
    let positions = positions.as_slice();
    let last_is_added = matches!(steps.last(), Some(GeneratedStep::Added(_)));
    let mut steps = steps
        .iter()
        .map(|step| step_expression(db, client, plan, step, positions, plans, imports))
        .collect::<DiagnosticResult<Vec<_>>>()?;
    if let (
        GeneratedPlan::WithAdditions(PlanWithAdditions {
            plan: PlanIndex(0), ..
        }),
        true,
        [PlanReader::Fields(value)],
    ) = (plan, last_is_added, selection_sets)
    {
        // The runtime returns the last value of the plan of a `fn`.
        steps.push(read_value_step_expression(value, positions, imports)?);
    }
    Expression::Object(vec![
        property(STEPS, Expression::Array(steps))?,
        property(
            "selectionSets",
            Expression::Array(
                selection_sets
                    .iter()
                    .map(|reader| match reader {
                        PlanReader::WholeRecord => {
                            imports.runtime_function(RuntimeFunctionName::ReadRecord)
                        }
                        PlanReader::Fields(set) => read_fields_expression(set, positions, imports),
                        PlanReader::Match(projection) => {
                            match_expression(projection, positions, imports)
                        }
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
        ArgumentValue, LocalOrGlobal, MatchProjection, PlanVariable, ValueIndex,
        VariantArgumentValue, WrapperArgumentValue,
    };
    use isograph_parser::NumberValue;
    use prelude::Postfix;

    use super::{argument_value_expression, match_expression};
    use crate::imports::ModuleImports;
    use crate::module::{Expression, TypeScriptItem, TypeScriptModule};
    use crate::names::GeneratedModule;
    use crate::swc;

    fn number(text: &str) -> ArgumentValue<LocalOrGlobal> {
        finite_number(NumberValue(text.intern().to()))
            .map(ArgumentValue::Number)
            .expect("the test writes a finite number")
    }

    fn printed(value: &ArgumentValue<LocalOrGlobal>) -> String {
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
        let expression = match_expression(
            projection.reference(),
            [0, 1, 2, 3].map(ValueIndex).as_slice(),
            &mut ModuleImports::default(),
        )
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
            payload: ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(0))),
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
            payload: ArgumentValue::Variable(LocalOrGlobal::Local(PlanVariable(0))).wrap_some(),
        };
        assert!(printed(ArgumentValue::Variant(some.boxed()).reference()).contains(r#"{kind:"Object",value:[["kind",{kind:"Literal",value:"Option.Some"}],["value",{kind:"Variable",index:0asVariableIndex}]]}"#));
    }

    #[test]
    fn a_float_keeps_the_sign_of_negative_zero() {
        assert!(printed(number("-0.0").reference()).contains(r#"{kind:"Literal",value:-0}"#));
    }
}
