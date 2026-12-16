use std::collections::BTreeMap;

use common_lang_types::{DiagnosticResult, EntityName, SelectableName};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableKey,
    selectable_kind,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::imports::ModuleImports;
use crate::module::{
    ArrowFunction, AsExpression, CallExpression, Expression, TypeScriptItem, TypeScriptModule,
    TypedName,
};
use crate::names::{ENTRYPOINT, artifact_path};
use crate::param_type::type_without_selection_set;
use crate::{TypeScriptLiteralContext, printed};

const RECORD: &str = "record";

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

/// The module `<E>/fields/<f>/entrypoint.ts` default-exports a function that
/// runs the entrypoint's plan on the record that it receives. That function
/// returns the value of the entrypoint's field, typed as a selection of that
/// field without a selection set.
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
    let record_type = imports.entity_type(entrypoint.entity);
    let plan = Expression::Call(
        CallExpression {
            callee: imports.execution_plan(entrypoint),
            args: Vec::new(),
        }
        .boxed(),
    );
    let executed = Expression::Call(
        CallExpression {
            callee: imports.execute_entrypoint(),
            args: vec![
                plan,
                Expression::Object(BTreeMap::new()),
                Expression::Identifier(RECORD.to_owned()),
            ],
        }
        .boxed(),
    );
    let item_type = type_without_selection_set(entrypoint, kind, &mut imports);
    let result_type = imports.item_cleanup_pair(item_type);
    let items = TypeScriptItem::ExportDefault(Expression::Arrow(
        ArrowFunction {
            params: TypedName {
                name: RECORD.to_owned(),
                type_: record_type,
            }
            .wrap_vec(),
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
    let path = ArtifactPath(artifact_path(entrypoint, ENTRYPOINT));
    TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    }
    .wrap_ok()
}
