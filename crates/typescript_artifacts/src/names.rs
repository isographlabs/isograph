//! Names that artifacts use, defined once so that two files that refer to
//! the same thing use the same name.

use std::fmt;

use common_lang_types::{
    ConstExportName, DiagnosticResult, EntityName, LoadableText, SelectableName, VariantName,
};
use intern::Lookup;
use iso_calls::{ISO_FILE, LoadableHash};
use iso_types::{ParentKey, ParentKeyKind};
use isograph_compiler::{
    ArtifactPath, CompilationProfile, FieldOwner, IsographDb, PluginName, SelectableKey,
};
use prelude::Postfix;
use sha2::{Digest, Sha256};

use crate::TypeScriptArtifact;
use crate::execution_plan::GeneratedPlan;

pub(crate) const RESOLVER: &str = "resolver";
pub(crate) const CONSTRUCTED_FIELD: &str = "constructedField";
pub(crate) const ITEM_CLEANUP_PAIR: &str = "ItemCleanupPair";
pub(crate) const RECORD_PLAN: &str = "recordPlan";

/// The keys of the value of an enum.
pub(crate) const VARIANT_KIND: &str = "kind";
pub(crate) const VARIANT_VALUE: &str = "value";

/// The key of the value of a struct that is a wrapper.
pub(crate) const WRAPPER_VALUE: &str = "value";

/// The steps of an execution plan.
pub(crate) const STEPS: &str = "steps";
/// A method of a constructed field.
pub(crate) const READER_SELECTION_SET: &str = "readerSelectionSet";

/// Global types of TypeScript.
pub(crate) const READONLY_ARRAY: &str = "ReadonlyArray";
pub(crate) const RECORD: &str = "Record";
pub(crate) const PROPERTY_KEY: &str = "PropertyKey";
pub(crate) const RETURN_TYPE: &str = "ReturnType";

pub(crate) const RUNTIME: &str = "@isograph/runtime";
pub(crate) const DISPOSABLE_TYPES: &str = "@isograph/disposable-types";

/// A file of the artifact folder.
#[derive(Clone, Copy, Debug)]
pub(crate) enum GeneratedFile {
    TsConfig,
    Module(GeneratedModule),
}

/// A TypeScript module of the artifact folder. Each variant is one fixed entry
/// of the root.
#[derive(Clone, Copy, Debug)]
pub(crate) enum GeneratedModule {
    Iso,
    Types,
    Entities(EntityFieldFile),
    EveryType(FieldFile),
    RecordPlans(RecordPlanHash),
    Loadables(LoadableHash),
    Plugins(PluginFile),
}

/// The file of a function of a plugin.
#[derive(Clone, Copy, Debug)]
pub(crate) struct PluginFile {
    plugin: PluginName,
    /// The hash of the JSON text of the name and the contents.
    hash: u64,
    function: ConstExportName,
}

/// A file of a field on an entity.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EntityFieldFile {
    entity: EntityName,
    /// The type arguments of a specialized parent, such as `Option<User>`.
    /// Empty for any other parent.
    arguments: &'static [ParentKey],
    file: FieldFile,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FieldFile {
    field: SelectableName,
    artifact: FieldArtifact,
}

impl GeneratedFile {
    pub(crate) fn path(self) -> DiagnosticResult<ArtifactPath> {
        ArtifactPath::try_from(match self {
            Self::TsConfig => "tsconfig.json".to_owned(),
            Self::Module(module) => format!("{}.ts", module.path_without_extension()),
        })
    }
}

impl GeneratedModule {
    pub(crate) fn of_field(key: SelectableKey, artifact: FieldArtifact) -> Self {
        let file = FieldFile {
            field: key.selectable,
            artifact,
        };
        match key.entity() {
            FieldOwner::Entity(entity) => Self::Entities(EntityFieldFile {
                entity,
                arguments: specialized_arguments(key),
                file,
            }),
            FieldOwner::EveryType => Self::EveryType(file),
        }
    }

    pub(crate) fn of_plugin(plugin: PluginName, function: &TypeScriptArtifact) -> Self {
        let json = serde_json::to_vec(&(function.name, function.contents.reference()))
            .expect("a name and a text have a JSON form");
        Self::Plugins(PluginFile {
            plugin,
            hash: hash_of_json(json.as_slice()),
            function: function.name,
        })
    }

    /// The path from the artifact folder.
    pub(crate) fn path_without_extension(self) -> String {
        match self {
            Self::Iso => ISO_FILE.to_owned(),
            Self::Types => "types".to_owned(),
            Self::Entities(EntityFieldFile {
                entity,
                arguments,
                file: FieldFile { field, artifact },
            }) => format!(
                "entities/{entity}/fields/{field}{}/{}",
                arguments_suffix(arguments),
                artifact.stem()
            ),
            Self::EveryType(FieldFile { field, artifact }) => {
                format!("every_type/fields/{field}/{}", artifact.stem())
            }
            Self::RecordPlans(RecordPlanHash(hash)) => format!("record_plans/{hash:016x}"),
            Self::Loadables(hash) => hash.path_without_extension(),
            Self::Plugins(PluginFile {
                plugin,
                hash,
                function,
            }) => format!("plugins/{plugin}/{hash:016x}/{function}"),
        }
    }
}

/// One of the files in the folder of a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
#[expect(
    clippy::enum_variant_names,
    reason = "each variant is named after the artifact file that it stands for"
)]
pub(crate) enum FieldArtifact {
    ParamType,
    ParametersType,
    OutputType,
}

impl FieldArtifact {
    fn stem(self) -> &'static str {
        match self {
            FieldArtifact::ParamType => "param_type",
            FieldArtifact::ParametersType => "parameters_type",
            FieldArtifact::OutputType => "output_type",
        }
    }
}

fn specialized_arguments(key: SelectableKey) -> &'static [ParentKey] {
    match key.parent().kind() {
        ParentKeyKind::General(_) | ParentKeyKind::EveryType => &[],
        ParentKeyKind::Specific(entity) => entity.arguments(),
    }
}

fn arguments_suffix(arguments: &[ParentKey]) -> impl fmt::Display {
    fmt::from_fn(|out| arguments.iter().try_for_each(|arg| encode(arg, out)))
}

fn encode(parent: &ParentKey, out: &mut fmt::Formatter<'_>) -> fmt::Result {
    match parent {
        ParentKey::Position(index) => write!(out, "$${index}"),
        ParentKey::Entity(entity) => {
            write!(out, "${}", entity.name())?;
            entity
                .arguments()
                .iter()
                .try_for_each(|arg| encode(arg, out))
        }
    }
}

fn field_name(key: SelectableKey, suffix: &str) -> String {
    format!(
        "{}__{}{}__{suffix}",
        key.entity(),
        key.selectable,
        arguments_suffix(specialized_arguments(key))
    )
}

pub(crate) fn field_type_name(key: SelectableKey, artifact: FieldArtifact) -> String {
    let suffix = match artifact {
        FieldArtifact::ParamType => "param",
        FieldArtifact::ParametersType => "parameters",
        FieldArtifact::OutputType => "output_type",
    };
    field_name(key, suffix)
}

pub(crate) fn constructed_field_name(key: SelectableKey) -> String {
    field_name(key, "constructed_field")
}

pub(crate) fn read_name(key: SelectableKey) -> String {
    field_name(key, "read")
}

pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    field_name(key, "resolver")
}

pub(crate) fn loadable_hash(text: LoadableText) -> LoadableHash {
    LoadableHash::of(text.lookup())
}

pub(crate) fn loadable_import_name(key: LoadableHash) -> String {
    format!("loadable__{}", key.folder())
}

pub(crate) fn variant_tag(entity: EntityName, variant: VariantName) -> String {
    format!("{entity}.{variant}")
}

pub(crate) fn entity_alias(name: EntityName) -> String {
    format!("{name}__entity")
}

/// The hash of the JSON text of a `GeneratedPlan`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RecordPlanHash(u64);

/// Two plans that are not equal have different JSON texts.
pub(crate) fn record_plan_hash<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plan: &GeneratedPlan,
) -> RecordPlanHash {
    let json = match plan {
        GeneratedPlan::WithoutAdditions(key) => {
            serde_json::to_vec(key.serializable(db).reference())
        }
        GeneratedPlan::WithAdditions { root, plan } => {
            serde_json::to_vec((root.serializable(db), plan.0).reference())
        }
    }
    .expect("a plan key has a JSON form, because the keys of its maps are names");
    RecordPlanHash(hash_of_json(json.as_slice()))
}

/// The first 8 bytes of the SHA-256 hash, most significant byte first.
fn hash_of_json(json: &[u8]) -> u64 {
    Sha256::digest(json)
        .iter()
        .take(8)
        .fold(0, |hash, byte| (hash << 8) | byte.dereference().to::<u64>())
}

pub(crate) fn record_plan_alias(hash: RecordPlanHash) -> String {
    format!("record_plan__{:016x}", hash.0)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use isograph_compiler::loadable_text;

    use super::{GeneratedFile, GeneratedModule, loadable_hash};

    #[test]
    fn the_folder_of_a_loadable_is_the_hash_of_its_text() {
        let folders = serde_json::from_str::<BTreeMap<String, String>>(include_str!(
            "../tests/fixtures/loadable_folders.json"
        ))
        .expect("the fixture maps texts to folders");
        for (text, folder) in folders {
            let file = GeneratedFile::Module(GeneratedModule::Loadables(loadable_hash(
                loadable_text(text.as_str()),
            )));
            assert_eq!(
                file.path().expect("the path has no empty segment").as_str(),
                format!("loadables/{folder}/loadable.ts"),
                "{text:?}"
            );
        }
    }
}
