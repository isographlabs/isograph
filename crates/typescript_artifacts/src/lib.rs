//! TypeScript artifacts: the modules the compiler writes, and their printing as TypeScript.

mod format;
mod iso;
mod module;
mod swc;

use common_lang_types::{ConstExportName, DiagnosticResult};
use isograph_compiler::{ArtifactPath, CompilationProfile, IsographDb};
use pico_macros::memo;
use prelude::Postfix;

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

/// The path and text of every artifact: `iso.ts`, then `tsconfig.json`, each borrowed from
/// the result of the memo that made it. `Err` when any one artifact cannot be made.
pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>> {
    std::iter::once(iso::iso_artifact(db))
        .map(|artifact| artifact.as_ref().map_err(Clone::clone))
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
