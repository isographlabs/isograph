use common_lang_types::{DiagnosticResult, LoadableText};
use intern::Lookup;
use isograph_compiler::{
    AnonymousField, ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb,
    anonymous_field, selectable_kind,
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
use crate::param_type::type_without_selection_set;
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
    let field = anonymous_field(db, client, text).clone_err()?;
    let file = loadable_file(text);
    let mut imports = ModuleImports::default();
    let plan = Expression::Call(
        CallExpression {
            callee: imports.execution_plan(file)?,
            args: Vec::new(),
        }
        .boxed(),
    );
    let function = loadable_function_type(db, client, field, &mut imports)?;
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
    field: &AnonymousField,
) -> DiagnosticResult<String> {
    let mut imports = ModuleImports::default();
    let function = loadable_function_type(db, client, field, &mut imports)?;
    swc::type_text(TypeScriptType::Function(function.boxed()).reference())
}

/// `(<parameters>) => ItemCleanupPair<value>`
fn loadable_function_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: &AnonymousField,
    imports: &mut ModuleImports,
) -> DiagnosticResult<FunctionType> {
    let selected = field.selection.name;
    let params = field
        .parameters
        .iter()
        .map(|parameter| {
            TypedName {
                name: Identifier::escape_reserved(parameter.name.lookup())?,
                type_: imports.iso_type(selected, parameter.type_.reference())?,
            }
            .wrap_ok()
        })
        .collect::<DiagnosticResult<Vec<_>>>()?;
    let kind = selectable_kind(db, client, selected)
        .clone_err()?
        .dereference();
    let types = imports.type_arguments(selected, field.selection.type_arguments.as_slice())?;
    let value = type_without_selection_set(selected, kind, types, imports)?;
    FunctionType {
        type_params: Vec::new(),
        params,
        return_type: imports.item_cleanup_pair(value)?,
    }
    .wrap_ok()
}
