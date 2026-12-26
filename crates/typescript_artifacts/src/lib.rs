mod built_in;
mod equal;
mod execution_plan;
mod format;
mod identifier;
mod imports;
mod iso;
mod iso_type;
mod loadable;
mod module;
mod names;
mod output_type;
mod param_type;
mod parameters_type;
mod project;
mod swc;
mod types;

use common_lang_types::{ConstExportName, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, declared_field_keys,
    loadable_literals, record_plan_keys,
};
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

pub use crate::loadable::{loadable_function_type_text, loadable_path};
use crate::module::TypeScriptModule;
use crate::names::GeneratedFile;

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true,\n        \"allowImportingTsExtensions\": true,\n        \"noEmit\": true\n    }\n}\n";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TypeScriptLiteralContext {
    /// The file exports the value of the call with this name.
    Exported(LiteralExport),
    NotExported,
    /// The file of the literal has a syntax error.
    Unknown,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LiteralExport {
    pub name: ConstExportName,
    pub argument: LiteralArgument,
}

/// Whether the function that `iso` returns is called with an argument.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LiteralArgument {
    Passed,
    NotPassed,
}

pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    artifacts(db, client)
        .clone_err()?
        .iter()
        .filter_map(|artifact| artifact.lookup(db))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Artifact {
    File(MemoRef<DiagnosticResult<(ArtifactPath, String)>>),
    /// The result is `None` when the project does not need the file.
    OptionalFile(MemoRef<DiagnosticResult<Option<(ArtifactPath, String)>>>),
}

impl Artifact {
    fn lookup<TProfile: CompilationProfile>(
        self,
        db: &IsographDb<TProfile>,
    ) -> Option<DiagnosticResult<&(ArtifactPath, String)>> {
        match self {
            Self::File(file) => file.try_lookup_tracked(db).wrap_some(),
            Self::OptionalFile(file) => file.try_lookup_tracked(db).map(Option::as_ref).transpose(),
        }
    }
}

/// The files of the artifact folder. This function is a memo because Pico keeps
/// only a limited number of the results that no memo reads.
#[memo]
fn artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<Artifact>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let fields = declared_field_keys(db, client).iter().flat_map(|key| {
        let key = key.dereference();
        [
            Artifact::File(param_type::param_type_artifact(db, client, key)),
            Artifact::OptionalFile(parameters_type::parameters_type_artifact(db, client, key)),
            Artifact::File(output_type::output_type_artifact(db, client, key)),
        ]
    });
    let loadables = loadable_literals(db, client)
        .iter()
        .copied()
        .map(|text| loadable::loadable_artifact(db, client, text));
    let record_plans = record_plan_keys(db, client)
        .clone_err()?
        .iter()
        .map(|key| execution_plan::record_plan_artifact(db, client, key.clone()));
    [
        Artifact::File(iso::iso_artifact(db, client)),
        Artifact::File(types::types_artifact(db, client)),
        Artifact::OptionalFile(equal::equal_artifact(db, client)),
    ]
    .into_iter()
    .chain(fields)
    .chain(loadables.chain(record_plans).map(Artifact::File))
    .chain(std::iter::once(Artifact::File(tsconfig_artifact(db))))
    .collect::<Vec<_>>()
    .wrap_ok()
}

#[memo(raw)]
fn tsconfig_artifact<TProfile: CompilationProfile>(
    _db: &IsographDb<TProfile>,
) -> DiagnosticResult<(ArtifactPath, String)> {
    (GeneratedFile::TsConfig.path()?, TSCONFIG_JSON.to_owned()).wrap_ok()
}

fn printed(mut module: TypeScriptModule) -> DiagnosticResult<(ArtifactPath, String)> {
    let printed = swc::print(&mut module)?;
    let path = GeneratedFile::Module(module.file).path()?;
    let text = format::formatted(format::configuration().reference(), path, printed)?;
    (path, text).wrap_ok()
}
