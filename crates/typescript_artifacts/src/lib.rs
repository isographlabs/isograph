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

use std::collections::BTreeMap;

use common_lang_types::{ConstExportName, DiagnosticResult, EntityName};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, LoadablePlanKey,
    PluginFile, PluginName, SelectableKey, addition_files, declared_field_keys, entity_files,
    entity_names, field_files, loadable_literals, selected_plugin_fields,
};
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

pub use crate::loadable::{loadable_function_type_text, loadable_path};
use crate::module::TypeScriptModule;
use crate::names::{GeneratedFile, GeneratedModule, PluginModule};

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true,\n        \"allowImportingTsExtensions\": true,\n        \"noEmit\": true\n    }\n}\n";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TypeScriptLiteralContext {
    /// The file exports the value of the call with this name.
    Exported(ConstExportName),
    NotExported,
    /// The file of the literal has a syntax error.
    Unknown,
}

/// The text of a generated file.
///
/// The function of a field constructs the value from an object with three keys.
/// `self` is the ID of the record if the entity has a key with `@id`, and
/// otherwise the record. `data` is `null`, and `parameters` has the value of
/// each parameter under its name. The function returns what the function of a
/// `field` literal with the same target and directives returns, such as
/// `applyDirectly(value)`.
///
/// The function of an added step receives the same object, but `self` is always
/// the record.
///
/// TypeScript reports a file without the export, and a function that returns no
/// pair for a `@disposable` field. If the field has a target, it also reports a
/// function that returns no constructed field. It does not check that the
/// function accepts the object or that the value has the type of the target.
#[derive(PartialEq)]
pub struct TypeScriptArtifact(pub String);

impl AsRef<[u8]> for TypeScriptArtifact {
    fn as_ref(&self) -> &[u8] {
        self.0.as_bytes()
    }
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
    let plans_of_fns =
        execution_plan::plans_of_fns(db, client, literals.clone(), generated_plans.reference())?;
    let sources = selected_plugin_fields
        .map(PluginFileSource::Field)
        .chain(
            entity_names(db, client)
                .iter()
                .copied()
                .map(PluginFileSource::Entity),
        )
        .chain(plans_of_fns.into_iter().map(PluginFileSource::Fn));
    let mut plugin_files = BTreeMap::new();
    for source in sources {
        for (plugin, files) in files_of_source(db, client, source.reference())? {
            for file in files {
                let (name, content) = (file.name(), file.content());
                let (_, other) = plugin_files
                    .entry(PluginModule { plugin, file: name })
                    .or_insert_with(|| (source.clone(), content));
                assert!(
                    other.dereference() == content,
                    "The plugin `{plugin}` returned two files `{name}` with different contents."
                );
            }
        }
    }
    let plugin_files = plugin_files.into_iter().map(|(module, (source, _))| {
        Artifact::File(plugin_file_artifact(db, client, source, module))
    });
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
    .chain(plugin_files)
    .chain(
        plugin_output_types
            .chain(loadables)
            .chain(record_plans)
            .map(Artifact::File),
    )
    .chain(std::iter::once(Artifact::File(tsconfig_artifact(db))))
    .collect::<Vec<_>>()
    .wrap_ok()
}

/// What a plugin returns with files.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum PluginFileSource {
    Field(SelectableKey),
    Entity(EntityName),
    Fn(LoadablePlanKey),
}

fn files_of_source<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    client: ClientId,
    source: &PluginFileSource,
) -> DiagnosticResult<impl Iterator<Item = (PluginName, &'db [PluginFile<TProfile::HostLanguage>])>>
{
    let files = match source {
        PluginFileSource::Field(field) => field_files(db, client, field.dereference())
            .into_iter()
            .collect::<Vec<_>>(),
        PluginFileSource::Entity(entity) => entity_files(db, client, entity.dereference())
            .into_iter()
            .collect(),
        PluginFileSource::Fn(plan) => addition_files(db, client, plan)?.collect(),
    };
    files.into_iter().wrap_ok()
}

/// `module` is one of the files that a plugin returns with `source`.
#[memo(raw)]
fn plugin_file_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: PluginFileSource,
    module: PluginModule,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<Artifact = TypeScriptArtifact>,
{
    let file = files_of_source(db, client, source.reference())?
        .filter(|(plugin, _)| *plugin == module.plugin)
        .flat_map(|(_, files)| files)
        .find(|file| file.name() == module.file);
    let file = file.expect(
        "`artifacts` takes the module from this list, and a changed list runs `artifacts` first",
    );
    let path = GeneratedFile::Module(GeneratedModule::Plugins(module)).path()?;
    (path, file.content().0.clone()).wrap_ok()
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
