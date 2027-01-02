mod format_typescript;
mod generated_names;
mod generated_plan;
mod identifier;
mod imports;
mod iso;
mod iso_type_alias;
mod loadable;
mod module;
mod native_type;
mod output_type;
mod param_type;
mod parameters_type;
mod project;
mod swc;
mod types_artifact;

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::sync::Arc;

use common_lang_types::{ConstExportName, DiagnosticResult};
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, PluginFile, PluginName,
    addition_files, declared_field_keys, entity_files, entity_names, field_files,
    loadable_literals, selected_plugin_fields,
};
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::generated_names::{GeneratedFile, GeneratedModule, PluginModule};
pub use crate::loadable::{loadable_function_type_text, loadable_path};
use crate::module::TypeScriptModule;
pub use crate::param_type::reader_item_type_text;

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true,\n        \"allowImportingTsExtensions\": true,\n        \"noEmit\": true\n    }\n}\n";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TypeScriptLiteralContext {
    Exported(ConstExportName),
    NotExported,
    Unknown,
}

/// The text of a generated file. If a memo returns the text as an `Arc<str>`,
/// the calls of a function such as `Plugin::field` share it and copy nothing.
///
/// The function of a field constructs the value from an object with three keys.
/// `self` is the ID of the record if the entity has a key with `@id`, and
/// otherwise the record. `data` is `null`, and `parameters` has the value of
/// each parameter under its name. The function returns what the function of a
/// `field` literal with the same target and directives returns, such as
/// `applyDirectly(value)`, or the cell itself if the target starts with `Cell`.
///
/// The function of an added step receives the same object, but `self` is always
/// the record.
///
/// TypeScript reports a file without the export, and a function that returns no
/// pair for a `@disposable` field. If the field has a target other than `_`,
/// it also reports a function that returns no constructed field. If the target
/// starts with `Cell`, it reports a function that returns no cell instead, and
/// only if a `fn` reaches the field. If such a target has no `_`, the other two
/// errors also need a `fn` that reaches the field. TypeScript does not check
/// that the function accepts the object, or any other part of the type of the
/// value.
#[derive(Clone, PartialEq)]
pub struct TypeScriptArtifact(pub Arc<str>);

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
    let plugin_files = plugin_files(db, client).clone_err()?;
    artifacts(db, client)
        .iter()
        .filter_map(|artifact| artifact.lookup(db))
        .chain(plugin_files.iter().map(Ok))
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Artifact {
    File(MemoRef<DiagnosticResult<(ArtifactPath, String)>>),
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

/// A memo, because Pico keeps only a limited number of the results that no memo
/// reads.
#[memo]
fn artifacts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<Artifact>
where
    TProfile::HostLanguage:
        HostLanguage<LiteralContext = TypeScriptLiteralContext, Artifact = TypeScriptArtifact>,
{
    let fields = declared_field_keys(db, client).iter().flat_map(|key| {
        let key = key.dereference();
        [
            Artifact::File(param_type::param_type_artifact(db, client, key)),
            Artifact::OptionalFile(parameters_type::parameters_type_artifact(db, client, key)),
            Artifact::OptionalFile(output_type::output_type_artifact(db, client, key)),
        ]
    });
    let literals = loadable_literals(db, client).iter().copied();
    let plugin_output_types = selected_plugin_fields(db, client)
        .iter()
        .map(|key| output_type::output_type_artifact(db, client, key.dereference()))
        .map(Artifact::OptionalFile);
    let loadables = literals
        .map(|text| loadable::loadable_artifact(db, client, text))
        .map(Artifact::File);
    [
        Artifact::File(iso::iso_artifact(db, client)),
        Artifact::File(types_artifact::types_artifact(db, client)),
    ]
    .into_iter()
    .chain(fields)
    .chain(plugin_output_types.chain(loadables))
    .chain(std::iter::once(Artifact::File(tsconfig_artifact(db))))
    .collect()
}

#[memo]
fn plugin_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<Vec<(ArtifactPath, String)>>
where
    TProfile::HostLanguage: HostLanguage<Artifact = TypeScriptArtifact>,
{
    let of_definitions = definition_files(db, client)
        .iter()
        .map(|(module, file)| (module.plugin, file));
    let files = of_definitions.chain(addition_files(db, client)?);
    files_by_module(files.map(|(plugin, file)| (plugin, file.clone())))
        .into_iter()
        .map(|(module, file)| {
            let path = GeneratedFile::Module(GeneratedModule::Plugins(module)).path()?;
            (path, file.content().0.to_string()).wrap_ok()
        })
        .collect()
}

/// A memo, so that an edit of a `fn` does not ask the plugins about all fields
/// and entities again.
#[memo]
fn definition_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<PluginModule, PluginFile<TProfile::HostLanguage>> {
    let of_fields = selected_plugin_fields(db, client)
        .iter()
        .filter_map(|field| field_files(db, client, field.dereference()));
    let of_entities = entity_names(db, client)
        .iter()
        .filter_map(|entity| entity_files(db, client, entity.dereference()));
    files_by_module(
        of_fields
            .chain(of_entities)
            .flat_map(|(plugin, files)| files.into_iter().map(move |file| (plugin, file))),
    )
}

fn files_by_module<THostLanguage: HostLanguage>(
    files: impl Iterator<Item = (PluginName, PluginFile<THostLanguage>)>,
) -> BTreeMap<PluginModule, PluginFile<THostLanguage>> {
    let mut by_module = BTreeMap::new();
    files.for_each(|(plugin, file)| {
        let name = file.name();
        match by_module.entry(PluginModule { plugin, file: name }) {
            Entry::Vacant(entry) => {
                entry.insert(file);
            }
            Entry::Occupied(entry) => assert!(
                *entry.get() == file,
                "The plugin `{plugin}` returned two files `{name}` with different contents."
            ),
        }
    });
    by_module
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
    let text = format_typescript::formatted(
        format_typescript::configuration().reference(),
        path,
        printed,
    )?;
    (path, text).wrap_ok()
}
