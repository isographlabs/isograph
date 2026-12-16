//! TypeScript artifacts: the modules the compiler writes, and their printing as TypeScript.

mod entrypoint;
mod execution_plan;
mod format;
mod imports;
mod iso;
mod module;
mod names;
mod output_type;
mod param_type;
mod project;
mod swc;

use common_lang_types::{ConstExportName, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, declared_field_keys,
    entrypoint_keys, record_plan_keys,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::module::TypeScriptModule;

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n";

/// What the TypeScript host records about the call around one iso literal.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptLiteralContext {
    pub const_export_name: Option<ConstExportName>,
    pub call: IsoCall,
    pub associated_js_function: AssociatedJsFunction,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum IsoCall {
    FunctionCall,
    TaggedTemplate,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AssociatedJsFunction {
    Present,
    Absent,
}

/// Returns the path and text of every artifact, in this order: `iso.ts`, two files for each
/// field, two files for each entrypoint, each record plan, and `tsconfig.json`. Each entry is a
/// reference into the result of the memo that made the artifact. Returns `Err` when any artifact
/// cannot be made.
pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let fields = declared_field_keys(db, client).iter().flat_map(|key| {
        [
            param_type::param_type_artifact(db, client, key.entity, key.selectable),
            output_type::output_type_artifact(db, client, key.entity, key.selectable),
        ]
    });
    let entrypoints = entrypoint_keys(db, client).iter().flat_map(|key| {
        [
            execution_plan::execution_plan_artifact(db, client, key.entity, key.selectable),
            entrypoint::entrypoint_artifact(db, client, key.entity, key.selectable),
        ]
    });
    let record_plans = record_plan_keys(db, client)
        .clone_err()?
        .iter()
        .map(|key| execution_plan::record_plan_artifact(db, client, key.clone()));
    std::iter::once(iso::iso_artifact(db, client))
        .chain(fields)
        .chain(entrypoints)
        .chain(record_plans)
        .map(|artifact| artifact.clone_err())
        .chain(std::iter::once(tsconfig_artifact(db).wrap_ok()))
        .collect()
}

/// `tsconfig.json`. A memo so that `generate_artifacts` can borrow it from the database like
/// every other artifact.
#[memo]
fn tsconfig_artifact<TProfile: CompilationProfile>(
    _db: &IsographDb<TProfile>,
) -> (ArtifactPath, String) {
    (
        ArtifactPath("tsconfig.json".to_owned()),
        TSCONFIG_JSON.to_owned(),
    )
}

/// The path of `module` and its text, printed by swc and formatted by dprint.
fn printed(module: TypeScriptModule) -> DiagnosticResult<(ArtifactPath, String)> {
    let text = format::formatted(
        format::configuration().reference(),
        module.path.reference(),
        swc::print(module.reference()),
    )?;
    (module.path, text).wrap_ok()
}
