use common_lang_types::DiagnosticResult;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, LoadableKey,
    field_argument_names, selectable_kind,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::imports::{LocalName, ModuleImports, RuntimeFunctionName, TypeOwner};
use crate::iso_type::typescript_entity_type;
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, Expression, TypeScriptItem, TypeScriptModule,
    TypedName,
};
use crate::names::{LoadableArtifact, loadable_artifact_path, loadable_file};
use crate::param_type::type_without_selection_set;
use crate::{TypeScriptLiteralContext, printed};

const RECORD: &str = "record";
const PARAMETERS: &str = "parameters";

#[memo]
pub(crate) fn loadable_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: LoadableKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(loadable_module(db, client, loadable.reference())?)
}

/// The module `<E>/loadables/<f>/loadable.ts` default-exports a function
/// that runs the loadable's plan on the record that it receives, with the
/// arguments of the loadable's field that it receives after the record.
/// That function returns the value of the loadable's field, typed as a
/// selection of that field without a selection set.
pub(crate) fn loadable_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &LoadableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let field = loadable.field;
    let (file, _) = loadable_file(db, client, loadable)?;
    let kind = selectable_kind(db, client, field)
        .clone_err()?
        .dereference();
    let mut imports = ModuleImports::default();
    let record = imports.identifier(LocalName::Generated(RECORD))?;
    let plan = Expression::Call(
        CallExpression {
            callee: imports.execution_plan(file)?,
            args: Vec::new(),
        }
        .boxed(),
    );
    let definitions = field_argument_names(db, client, field).clone_err()?;
    let types = imports.type_arguments(field, loadable.type_arguments.as_slice())?;
    let (rest, arguments) = if definitions.is_empty() {
        (None, Expression::Array(Vec::new()))
    } else {
        let parameters = imports.identifier(LocalName::Generated(PARAMETERS))?;
        (
            TypedName {
                name: parameters,
                type_: imports.parameters_type(field, types.clone())?,
            }
            .wrap_some(),
            Expression::Identifier(parameters),
        )
    };
    let executed = Expression::Call(
        CallExpression {
            callee: imports.runtime_function(RuntimeFunctionName::ExecuteLoadable)?,
            args: vec![plan, arguments, Expression::Identifier(record)],
        }
        .boxed(),
    );
    let item_type = type_without_selection_set(field, kind, types, &mut imports)?;
    let result_type = imports.item_cleanup_pair(item_type)?;
    let path = ArtifactPath::try_from(loadable_artifact_path(file, LoadableArtifact::Loadable))?;
    let record_type = typescript_entity_type(
        loadable.record.reference(),
        TypeOwner::Field(field),
        &mut imports,
    )?;
    let items = TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            params: TypedName {
                name: record,
                type_: record_type,
            }
            .wrap_vec(),
            rest,
            return_type: None,
            body: Expression::As(
                AsExpression {
                    expression: executed,
                    type_: result_type,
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
