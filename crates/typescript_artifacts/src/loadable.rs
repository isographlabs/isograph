use common_lang_types::{DiagnosticResult, LoadableText, VariableName};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, ReaderLoadable,
    anonymous_field, loadable_record_plan_key,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::built_in::ROOT_VALUE;
use crate::identifier::{Identifier, NotIdentifierNameError, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName, RuntimeTypeName, TypeOwner};
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, Expression, FunctionType, MemberExpression,
    TupleMember, TypeParam, TypeScriptItem, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{GeneratedFile, GeneratedModule, STEPS, loadable_hash, record_plan_hash};
use crate::param_type::item_type;
use crate::{TypeScriptLiteralContext, printed, swc};

const PARAMETERS: &str = "parameters";
const ENVIRONMENT: &str = "environment";

#[memo(raw)]
pub(crate) fn loadable_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(loadable_module(db, client, text)?)
}

/// The module `loadables/<hash>/loadable.ts` default-exports a function
/// that runs the loadable's plan on the value of `Root`, in the store of the
/// environment and with the arguments that it receives.
pub(crate) fn loadable_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let loadable = anonymous_field(db, client, text).clone_err()?;
    let key = loadable_record_plan_key(db, client, text).clone_err()?;
    let mut imports = ModuleImports::default();
    let plan = Expression::Call(
        CallExpression {
            callee: imports.record_plan(record_plan_hash(db, key))?,
            args: Vec::new(),
        }
        .boxed(),
    );
    let environment = environment_parameter(&mut imports)?;
    let function = literal_function_type(db, client, loadable, &mut imports)?;
    let (rest, arguments) = if function.params.is_empty() {
        (None, Expression::Array(Vec::new()))
    } else {
        let parameters = imports.identifier(LocalName::Generated(PARAMETERS))?;
        let members = function
            .params
            .into_iter()
            .map(|parameter| TupleMember {
                label: parameter.name,
                type_: parameter.type_,
            })
            .collect();
        (
            TypedName {
                name: parameters,
                type_: TypeScriptType::Tuple(members),
            }
            .wrap_some(),
            Expression::Identifier(parameters),
        )
    };
    let executed = Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::Execute)?,
            args: vec![
                member(Expression::Identifier(environment.name), "store")?,
                member(plan, STEPS)?,
                arguments,
                ROOT_VALUE,
            ],
        }
        .boxed(),
    );
    let file = GeneratedModule::Loadables(loadable_hash(text));
    let items = TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            type_params: function.type_params,
            params: environment.wrap_vec(),
            rest,
            return_type: None,
            body: Expression::As(
                AsExpression {
                    expression: executed,
                    type_: function.return_type,
                }
                .boxed(),
            ),
        }
        .boxed(),
    ))
    .wrap_vec();
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

/// `<object>.<property>`
fn member(object: Expression, property: &str) -> Result<Expression, NotIdentifierNameError> {
    Expression::Member(
        MemberExpression {
            object,
            property: property.parse::<PropertyName>()?,
        }
        .boxed(),
    )
    .wrap_ok()
}

pub fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath> {
    GeneratedFile::Module(GeneratedModule::Loadables(loadable_hash(text))).path()
}

pub fn loadable_function_type_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &ReaderLoadable<VariableName>,
) -> DiagnosticResult<String> {
    let mut imports = ModuleImports::default();
    let environment = environment_parameter(&mut imports)?;
    let function = literal_function_type(db, client, loadable, &mut imports)?;
    let function = FunctionType {
        params: std::iter::once(environment)
            .chain(function.params)
            .collect(),
        ..function
    };
    swc::type_text(TypeScriptType::Function(function.boxed()).reference())
}

/// `environment: Environment`
fn environment_parameter(imports: &mut ModuleImports) -> DiagnosticResult<TypedName> {
    TypedName {
        name: imports.identifier(LocalName::Generated(ENVIRONMENT))?,
        type_: imports.runtime_type(RuntimeTypeName::Environment)?,
    }
    .wrap_ok()
}

/// The type of the function of a top-level `fn`, without its environment
/// parameter.
fn literal_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &ReaderLoadable<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType> {
    loadable_function_type(db, client, TypeOwner::Loadable, loadable, imports)
}

/// `<T>(<parameters>) => ItemCleanupPair<ReadonlyCell<value>>`
pub(crate) fn loadable_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: TypeOwner,
    loadable: &ReaderLoadable<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType> {
    let type_params = loadable
        .type_parameters
        .iter()
        .map(|name| {
            imports
                .identifier(LocalName::TypeParameter((owner, name.dereference())))
                .map(TypeParam::unconstrained)
        })
        .collect::<Result<Vec<_>, _>>()?;
    let value = item_type(db, client, owner, loadable.selection.reference(), imports)?;
    let params = loadable
        .parameters
        .iter()
        .zip(loadable.parameter_types.iter())
        .map(|(name, type_)| {
            TypedName {
                name: Identifier::escape_reserved(name.lookup())?,
                type_: imports.iso_type(owner, type_)?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let cell = imports.generic_runtime_type(RuntimeTypeName::ReadonlyCell, value.wrap_vec())?;
    FunctionType {
        type_params,
        params,
        return_type: imports.item_cleanup_pair(cell)?,
    }
    .wrap_ok()
}
