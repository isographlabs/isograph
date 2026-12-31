use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{Diagnostic, DiagnosticResult, LoadableText, VariableName};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsoType, IsographDb, ReaderLoadable,
    anonymous_field, loadable_record_plan_key, reachable_globals,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::built_in::ROOT_VALUE;
use crate::execution_plan::{generated_root, globals_of_steps, record_plan_items};
use crate::identifier::{Identifier, PropertyName};
use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName, TypeOwner};
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, Expression, FunctionType, Member,
    MemberExpression, MemberKey, TypeParam, TypeScriptItem, TypeScriptModule, TypeScriptType,
    TypedName,
};
use crate::names::{GeneratedFile, GeneratedModule, STEPS, loadable_hash};
use crate::param_type::item_type;
use crate::{TypeScriptArtifact, TypeScriptLiteralContext, printed, swc};

const PARAMETERS: &str = "parameters";
const GLOBALS: &str = "globals";

#[memo(raw)]
pub(crate) fn loadable_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    printed(loadable_module(db, client, text)?)
}

/// The module `loadables/<hash>/loadable.ts` has the plan of a top-level `fn`,
/// with each plan that it reaches. It default-exports a function that runs the
/// plan on the value of `Root`, with the globals and the arguments that it
/// receives.
pub(crate) fn loadable_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let loadable = anonymous_field(db, client, text).clone_err()?;
    let key = loadable_record_plan_key(db, client, text).clone()?;
    let plan = generated_root(db, client, key).clone_err()?;
    let mut imports = ModuleImports::default();
    let mut items = record_plan_items(db, client, plan, &mut imports)?;
    let get_plan = imports.identifier(LocalName::GetRecordPlan(0))?;
    let plan = Expression::Call(
        CallExpression {
            callee: Expression::Identifier(get_plan),
            args: Vec::new(),
        }
        .boxed(),
    );
    let of_steps = globals_of_steps(db, client, text).clone_err()?;
    let globals = globals_parameter(db, client, text, of_steps, &mut imports)?;
    let function = loadable_function_type(db, client, TypeOwner::Loadable, loadable, &mut imports)?;
    let (rest, arguments) = if function.params.is_empty() {
        (None, Expression::Array(Vec::new()))
    } else {
        let parameters = imports.identifier(LocalName::Generated(PARAMETERS))?;
        (
            TypedName {
                name: parameters,
                type_: TypeScriptType::Tuple(function.params),
            }
            .wrap_some(),
            Expression::Identifier(parameters),
        )
    };
    let executed = Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::Execute)?,
            args: vec![
                Expression::Member(
                    MemberExpression {
                        object: plan,
                        property: STEPS.parse::<PropertyName>()?,
                    }
                    .boxed(),
                ),
                arguments,
                Expression::Identifier(globals.name),
                ROOT_VALUE,
            ],
        }
        .boxed(),
    );
    let file = GeneratedModule::Loadables(loadable_hash(text));
    items.push(TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            type_params: function.type_params,
            params: globals.wrap_vec(),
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
    )));
    TypeScriptModule {
        imports: imports.statements(db, client, file)?,
        file,
        items,
    }
    .wrap_ok()
}

pub fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath> {
    GeneratedFile::Module(GeneratedModule::Loadables(loadable_hash(text))).path()
}

/// The type of the function in the file of the loadable, without the globals
/// that only steps of plugins use. The plans have no end in some projects with
/// errors, so this function does not read them.
pub fn loadable_function_type_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<String> {
    let loadable = anonymous_field(db, client, text).clone_err()?;
    let mut imports = ModuleImports::default();
    let globals = globals_parameter(db, client, text, &BTreeSet::new(), &mut imports)?;
    let function = loadable_function_type(db, client, TypeOwner::Loadable, loadable, &mut imports)?;
    let function = FunctionType {
        params: std::iter::once(globals).chain(function.params).collect(),
        ..function
    };
    swc::type_text(TypeScriptType::Function(function.boxed()).reference())
}

/// `globals: { readonly <name>: <type> }`, with one property for each global of
/// the page and for each of `of_steps`.
fn globals_parameter<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
    of_steps: &BTreeSet<(VariableName, IsoType)>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<TypedName> {
    let mut globals = BTreeMap::<_, BTreeSet<_>>::new();
    reachable_globals(db, client, text.lookup().to_owned())
        .iter()
        .flat_map(|(name, types)| types.keys().map(move |type_| (name, type_)))
        .chain(of_steps.iter().map(|(name, type_)| (name, type_)))
        .for_each(|(name, type_)| {
            globals.entry(name).or_default().insert(type_);
        });
    let properties = globals
        .iter()
        .map(|(name, types)| {
            let mut types = types.iter();
            let (Some(type_), None) = (types.next(), types.next()) else {
                return Diagnostic::new(
                    format!("The global `{name}` has more than one type in this page."),
                    None,
                )
                .wrap_err();
            };
            (
                MemberKey::Named(name.lookup().parse::<PropertyName>()?),
                Member::undescribed(imports.iso_type(TypeOwner::Loadable, type_)?),
            )
                .wrap_ok()
        })
        .collect::<DiagnosticResult<BTreeMap<_, _>>>()?;
    TypedName {
        name: imports.identifier(LocalName::Generated(GLOBALS))?,
        type_: TypeScriptType::Object(properties),
    }
    .wrap_ok()
}

/// `<T>(<parameters>) => ItemCleanupPair<value>`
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
    FunctionType {
        type_params,
        params,
        return_type: imports.item_cleanup_pair(value)?,
    }
    .wrap_ok()
}
