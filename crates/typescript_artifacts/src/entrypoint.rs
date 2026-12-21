use common_lang_types::{DiagnosticResult, EntityName, SelectableName};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
    field_argument_definitions, selectable_kind,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::identifier::Identifier;
use crate::imports::ModuleImports;
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, Expression, TypeScriptItem, TypeScriptModule,
    TypedName,
};
use crate::names::{EntrypointArtifact, entrypoint_artifact_path};
use crate::param_type::type_without_selection_set;
use crate::{TypeScriptLiteralContext, printed};

const RECORD: &str = "record";
const PARAMETERS: &str = "parameters";

#[memo]
pub(crate) fn entrypoint_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    printed(entrypoint_module(
        db,
        client,
        SelectableKey { entity, selectable },
    )?)
}

/// The module `<E>/entrypoints/<f>/entrypoint.ts` default-exports a function
/// that runs the entrypoint's plan on the record that it receives, with the
/// arguments of the entrypoint's field that it receives after the record.
/// That function returns the value of the entrypoint's field, typed as a
/// selection of that field without a selection set.
pub(crate) fn entrypoint_module<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entrypoint: SelectableKey,
) -> DiagnosticResult<TypeScriptModule>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let kind = selectable_kind(db, client, entrypoint.entity, entrypoint.selectable)
        .clone_err()?
        .dereference();
    let mut imports = ModuleImports::default();
    let record_type = imports.entity_type(entrypoint.entity, Vec::new())?;
    let plan = Expression::Call(
        CallExpression {
            callee: imports.execution_plan(entrypoint)?,
            args: Vec::new(),
        }
        .boxed(),
    );
    let definitions =
        field_argument_definitions(db, client, entrypoint.entity, entrypoint.selectable)
            .clone_err()?;
    let (rest, arguments) = if definitions.is_empty() {
        (None, Expression::Array(Vec::new()))
    } else {
        (
            TypedName {
                name: Identifier::try_from(PARAMETERS)?,
                type_: imports.parameters_type(entrypoint)?,
            }
            .wrap_some(),
            Expression::Identifier(Identifier::try_from(PARAMETERS)?),
        )
    };
    let executed = Expression::Call(
        CallExpression {
            callee: imports.execute_entrypoint()?,
            args: vec![
                plan,
                arguments,
                Expression::Identifier(Identifier::try_from(RECORD)?),
            ],
        }
        .boxed(),
    );
    let item_type = type_without_selection_set(entrypoint, kind, &mut imports)?;
    let result_type = imports.item_cleanup_pair(item_type)?;
    let items = TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            params: TypedName {
                name: Identifier::try_from(RECORD)?,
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
    let path = ArtifactPath::try_from(entrypoint_artifact_path(
        entrypoint,
        EntrypointArtifact::Entrypoint,
    ))?;
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}
