mod built_in;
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

use std::collections::BTreeSet;

use common_lang_types::{ConstExportName, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, SelectableFunction,
    SelectableKey, declared_field_keys, field_declaration_diagnostic, field_function,
    loadable_literals, plugin_function, selected_plugin_fields,
};
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

pub use crate::loadable::{loadable_function_type_text, loadable_path};
use crate::module::TypeScriptModule;
use crate::names::{GeneratedFile, GeneratedModule};

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true,\n        \"allowImportingTsExtensions\": true,\n        \"noEmit\": true\n    }\n}\n";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TypeScriptLiteralContext {
    /// The file exports the value of the call with this name.
    Exported(ConstExportName),
    NotExported,
    /// The file of the literal has a syntax error.
    Unknown,
}

/// A generated file that exports a function.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeScriptArtifact {
    /// The name of the file and of its export. Two artifacts with one name and
    /// different contents are two files.
    pub name: ConstExportName,
    pub contents: String,
}

pub fn generate_artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<&(ArtifactPath, String)>>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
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
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let fields = declared_field_keys(db, client).iter().flat_map(|key| {
        let key = key.dereference();
        [
            Artifact::File(param_type::param_type_artifact(db, client, key)),
            Artifact::OptionalFile(parameters_type::parameters_type_artifact(db, client, key)),
            Artifact::File(output_type::output_type_artifact(db, client, key)),
        ]
    });
    let literals = loadable_literals(db, client).iter().copied();
    let generated_plans = execution_plan::generated_plans(db, client, literals.clone())?;
    let selected_plugin_fields = selected_plugin_fields(db, client).iter().copied();
    let plugin_output_types = selected_plugin_fields
        .clone()
        .map(|key| output_type::output_type_artifact(db, client, key));
    let plugin_functions =
        execution_plan::constructed_fields(db, client, generated_plans.reference())?
            .into_iter()
            .filter(|key| {
                field_function(db, client, key.dereference())
                    .as_ref()
                    .is_ok_and(|function| *function == SelectableFunction::Plugin)
            })
            .chain(selected_plugin_fields)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|key| plugin_function_artifact(db, client, key));
    let loadables = literals.map(|text| loadable::loadable_artifact(db, client, text));
    let record_plans = generated_plans
        .iter()
        .map(|plan| execution_plan::record_plan_artifact(db, client, plan.clone()));
    [
        Artifact::File(iso::iso_artifact(db, client)),
        Artifact::File(types::types_artifact(db, client)),
    ]
    .into_iter()
    .chain(fields)
    .chain(
        plugin_output_types
            .chain(plugin_functions)
            .chain(loadables)
            .chain(record_plans)
            .map(Artifact::File),
    )
    .chain(std::iter::once(Artifact::File(tsconfig_artifact(db))))
    .collect::<Vec<_>>()
    .wrap_ok()
}

/// The file of the function of `field`, which a plugin defines.
#[memo(raw)]
fn plugin_function_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<Artifact = TypeScriptArtifact>,
{
    let (plugin, function) =
        plugin_function(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let module = GeneratedModule::of_plugin(plugin, function);
    let path = GeneratedFile::Module(module).path()?;
    (path, function.contents.clone()).wrap_ok()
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
