use common_lang_types::{DiagnosticResult, LoadableText, VariableName};
use intern::Lookup;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, ReaderLoadable,
    SelectableKey, anonymous_field,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::built_in::ROOT_VALUE;
use crate::identifier::Identifier;
use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName};
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, Expression, FunctionType, TupleMember,
    TypeScriptItem, TypeScriptModule, TypeScriptType, TypedName,
};
use crate::names::{LoadableArtifact, loadable_artifact_path, loadable_file};
use crate::param_type::selected_type;
use crate::{TypeScriptLiteralContext, printed, swc};

const PARAMETERS: &str = "parameters";

#[memo]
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
/// that runs the loadable's plan on the value of `Root`, with the arguments
/// that it receives. That function returns the value of the selected field,
/// typed as a selection of that field without a selection set.
pub(crate) fn loadable_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    text: LoadableText,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let loadable = anonymous_field(db, client, text).clone_err()?;
    let file = loadable_file(text);
    let mut imports = ModuleImports::default();
    let plan = Expression::Call(
        CallExpression {
            callee: imports.execution_plan(file)?,
            args: Vec::new(),
        }
        .boxed(),
    );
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
            callee: imports.runtime_function(RuntimeFunctionName::ExecuteLoadable)?,
            args: vec![plan, arguments, ROOT_VALUE],
        }
        .boxed(),
    );
    let path = loadable_path(text)?;
    let items = TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            params: Vec::new(),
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
        imports: imports.statements(db, client, path)?,
        path,
        items,
    }
    .wrap_ok()
}

pub fn loadable_path(text: LoadableText) -> DiagnosticResult<ArtifactPath> {
    ArtifactPath::try_from(loadable_artifact_path(
        loadable_file(text),
        LoadableArtifact::Loadable,
    ))?
    .wrap_ok()
}

pub fn loadable_function_type_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &ReaderLoadable<VariableName>,
) -> DiagnosticResult<String> {
    let mut imports = ModuleImports::default();
    let function = literal_function_type(db, client, loadable, &mut imports)?;
    swc::type_text(TypeScriptType::Function(function.boxed()).reference())
}

/// The type of the function that a top-level `loadable` returns.
fn literal_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &ReaderLoadable<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType> {
    loadable_function_type(db, client, loadable.selection.name, loadable, imports)
}

/// `(<parameters>) => ItemCleanupPair<value>`
pub(crate) fn loadable_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: SelectableKey,
    loadable: &ReaderLoadable<VariableName>,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType> {
    let value = selected_type(db, client, owner, loadable.selection.reference(), imports)?;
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
        type_params: Vec::new(),
        params,
        return_type: imports.item_cleanup_pair(value)?,
    }
    .wrap_ok()
}
