use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;
use std::path::{Path, PathBuf};

use common_lang_types::{
    AbsolutePath, ConstExportName, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, FileSpan,
    RelativePathToSourceFile, SelectableName, VariableName,
    relative_path_from_absolute_and_working_directory,
};
use iso_types::IsoType;
use pico::MemoRef;
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use serde::de::DeserializeOwned;

use crate::database::DiskFile;
use crate::declaration::check_type;
use crate::declaration_index::{lowercase, names_by_key};
use crate::project_config::{compiler_config, config_directory};
use crate::selectable_definition::type_parameters_in;
use crate::{
    ClientId, CompilationProfile, FieldOwner, HostLanguage, IsographDb, LoadablePlanKey,
    ParameterSource, PlanIndex, PlanStep, SelectableDeclarationDirectiveSet, StepIndex,
    entity_names,
};

/// An extension of the compiler that is compiled into the binary.
///
/// `field` and `field_names` must not look up fields, neither directly nor
/// through another function, because Pico panics on the cycle. They can read
/// the text of files, `entity_names`, `entity_body` and
/// `named_type_parameters`. `artifact`, `additions` and `errors` can also look
/// up fields. `errors` must not read the errors of the project, neither
/// directly nor through another function, because that is a cycle too. Examples
/// are `compiler_errors_in_file` and
/// `IsographDb::editor_buffer_paths_of_client`.
#[expect(unused_variables, reason = "a default returns nothing")]
pub trait Plugin<THostLanguage: HostLanguage>: Debug + Sync {
    /// The key of the plugin in the section `plugins` of the config. A plugin
    /// without a key in the config is off.
    const NAME: &'static str;

    /// The value under that key. Each key in the value that this type does not
    /// read is an error, also without `#[serde(deny_unknown_fields)]`. The
    /// compiler does not find such a key in a type with `#[serde(flatten)]`, in
    /// an untagged enum and in an internally tagged enum.
    type Config: DeserializeOwned;

    /// The files that the plugin needs. The compiler reads and watches them. A
    /// relative path starts at the folder of the config.
    fn files(config: &Self::Config) -> Vec<PathBuf> {
        Vec::new()
    }

    /// The field `name` on `owner`. The parent of the field belongs to `owner`:
    /// it is a type of that entity, or a type parameter for `EveryType`. The
    /// compiler ignores a field with another parent.
    fn field<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field> {
        None
    }

    /// Every name for which `field` returns a field on `owner`. The compiler
    /// finds conflicts and wrong types only in the fields with these names.
    fn field_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
    ) -> Vec<SelectableName> {
        Vec::new()
    }

    /// The generated file with the function `name`, which is the `function` of a
    /// field of the plugin. The compiler asks for it only if a literal selects
    /// such a field or a step of a plan constructs one. `None` if the plugin has
    /// no function `name`.
    fn artifact<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        name: ConstExportName,
    ) -> Option<THostLanguage::Artifact> {
        None
    }

    /// The errors in `path`, which is one of `files`. The compiler asks for them
    /// only when it collects the errors of files, and not to resolve a
    /// selection. The spans are in the text that `file_contents` returns for
    /// `path`. A file without a text has no errors.
    fn errors<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        Vec::new()
    }

    /// The steps that the plugin adds to the plan `root` and to the plans that
    /// it reaches. The compiler calls this function once for each distinct plan
    /// of a `fn`, also of a `fn` in a selection set.
    ///
    /// `reached_plans` returns these plans, and `ReachedPlan::steps` the steps of
    /// one of them, both without the steps of any plugin.
    fn additions<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<Vec<Addition>> {
        Vec::new().wrap_ok()
    }
}

/// A step that a plugin adds to a plan. Steps with the same `plan` and
/// `index` run in the order of the plugins, and those of one plugin in the
/// order of its list.
///
/// The compile fails if a step constructs a field that is not defined, has the
/// wrong number of arguments, or needs a global that has another type in the
/// same `fn`. The compiler does not check the types of the arguments.
///
/// The steps, the selection sets and the captured values of the plan read the
/// same values as without the new step. Each `ValueIndex` in `step` is the
/// position of a value in the plan without the steps of any plugin. The value
/// of a `fn` does not change either.
pub struct Addition {
    /// The plan that gets the new step.
    pub plan: PlanIndex,
    /// The new step runs before the step at this index of the plan. It runs last
    /// if there is no such step.
    pub index: StepIndex,
    pub step: PlanStep,
}

/// A field that a plugin adds to the project. A selection reads it like a
/// `field`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub parent: IsoType,
    /// In the order in which a selection passes the arguments.
    pub parameters: Vec<FieldParameter>,
    /// The type after `to` in a `field` literal.
    pub target: Option<IsoType>,
    /// `Disposable` is `@disposable` in a `field` literal.
    pub directive_set: SelectableDeclarationDirectiveSet,
    /// The function that constructs the value of the field. `Plugin::artifact`
    /// returns the file with this name. The fields of a plugin with one name
    /// here share one file and one function, also fields on different
    /// entities. Two functions need two names that differ in more than case.
    pub function: ConstExportName,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldParameter {
    pub name: VariableName,
    pub type_: IsoType,
    /// `Global` is `@global` in a `field` literal.
    pub source: ParameterSource,
}

/// `Plugin::NAME`, as an argument of a memo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, derive_more::Display)]
pub struct PluginName(pub(crate) &'static str);

/// The plugin that defines a field, and the owner that it was asked about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PluginFieldId {
    pub plugin: PluginName,
    pub owner: FieldOwner,
}

/// A `Plugin` of any type, so that different plugins can be in one list. Every
/// `Plugin` implements it.
pub trait AnyPlugin<TProfile: CompilationProfile>: Debug + Sync {
    fn name(&self) -> &'static str;

    /// Fails with the reasons why `config` is not a valid `Plugin::Config`.
    fn configured(
        &self,
        config: &serde_json::Value,
    ) -> Result<Box<dyn ConfiguredPlugin<TProfile>>, Vec<String>>;
}

/// The functions of a `Plugin` with its config.
pub trait ConfiguredPlugin<TProfile: CompilationProfile> {
    fn files(&self) -> Vec<PathBuf>;

    fn field(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field>;

    fn field_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
    ) -> Vec<SelectableName>;

    fn artifact(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: ConstExportName,
    ) -> Option<<TProfile::HostLanguage as HostLanguage>::Artifact>;

    fn errors(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>>;

    fn additions(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<Vec<Addition>>;
}

impl<TPlugin: Plugin<TProfile::HostLanguage> + 'static, TProfile: CompilationProfile>
    AnyPlugin<TProfile> for TPlugin
{
    fn name(&self) -> &'static str {
        TPlugin::NAME
    }

    fn configured(
        &self,
        config: &serde_json::Value,
    ) -> Result<Box<dyn ConfiguredPlugin<TProfile>>, Vec<String>> {
        let config = deserialize_config(config)?;
        let plugin = WithConfig::<TPlugin, TProfile::HostLanguage>(config).boxed();
        (plugin as Box<dyn ConfiguredPlugin<TProfile>>).wrap_ok()
    }
}

struct WithConfig<TPlugin: Plugin<THostLanguage>, THostLanguage: HostLanguage>(TPlugin::Config);

impl<TPlugin: Plugin<TProfile::HostLanguage>, TProfile: CompilationProfile>
    ConfiguredPlugin<TProfile> for WithConfig<TPlugin, TProfile::HostLanguage>
{
    fn files(&self) -> Vec<PathBuf> {
        TPlugin::files(self.0.reference())
    }

    fn field(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field> {
        TPlugin::field(db, client, self.0.reference(), owner, name)
    }

    fn field_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        owner: FieldOwner,
    ) -> Vec<SelectableName> {
        TPlugin::field_names(db, client, self.0.reference(), owner)
    }

    fn artifact(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: ConstExportName,
    ) -> Option<<TProfile::HostLanguage as HostLanguage>::Artifact> {
        TPlugin::artifact(db, client, self.0.reference(), name)
    }

    fn errors(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        TPlugin::errors(db, client, self.0.reference(), path)
    }

    fn additions(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        root: &LoadablePlanKey,
    ) -> DiagnosticResult<Vec<Addition>> {
        TPlugin::additions(db, client, self.0.reference(), root)
    }
}

/// Fails with each reason why `config` is not valid.
fn deserialize_config<TConfig: DeserializeOwned>(
    config: &serde_json::Value,
) -> Result<TConfig, Vec<String>> {
    let mut errors = Vec::new();
    let result = serde_ignored::deserialize::<_, _, TConfig>(config, |path| {
        errors.push(format!("unknown key `{path}`."));
    });
    match result {
        Ok(config) if errors.is_empty() => config.wrap_ok(),
        result => {
            errors.extend(result.err().map(|error| error.to_string()));
            errors.wrap_err()
        }
    }
}

pub type Plugins<TProfile> = &'static [&'static dyn AnyPlugin<TProfile>];

/// The plugin `name` with `config`, or the messages of the errors in `config`.
pub(crate) fn plugin_with_config<TProfile: CompilationProfile>(
    plugins: Plugins<TProfile>,
    name: &str,
    config: &serde_json::Value,
) -> Result<Box<dyn ConfiguredPlugin<TProfile>>, Vec<String>> {
    let Some(plugin) = plugins.iter().find(|plugin| plugin.name() == name) else {
        return format!("This compiler has no plugin `{name}`.")
            .wrap_vec()
            .wrap_err();
    };
    plugin.configured(config).map_err(|errors| {
        errors
            .into_iter()
            .map(|error| format!("The config of the plugin `{name}` is not valid: {error}"))
            .collect()
    })
}

/// The files of `plugin`, or the message about a file that the database cannot
/// have.
pub(crate) fn resolved_plugin_files<TProfile: CompilationProfile>(
    plugin: &dyn ConfiguredPlugin<TProfile>,
    name: &str,
    config_directory: CurrentWorkingDirectory,
) -> Result<Vec<RelativePathToSourceFile>, Vec<String>> {
    plugin
        .files()
        .iter()
        .map(|file| {
            resolved_plugin_file(config_directory, file).map_err(|reason| {
                let file = file.display();
                format!("The plugin `{name}` cannot read `{file}`, because {reason}.").wrap_vec()
            })
        })
        .collect()
}

/// The path under which the database has `file`, which `Plugin::files`
/// returned. Panics if there is no such path. The compiler reports such a file
/// as an error of the config and does not call the other functions of the
/// plugin.
pub fn plugin_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    file: &Path,
) -> RelativePathToSourceFile {
    let directory = config_directory(db)
        .expect("the compiler calls a plugin only if the database has the config directory");
    resolved_plugin_file(directory, file).unwrap_or_else(|reason| {
        let file = file.display();
        panic!("A plugin cannot read `{file}`, because {reason}.")
    })
}

/// Fails with the reason why the database cannot have `file`.
fn resolved_plugin_file(
    config_directory: CurrentWorkingDirectory,
    file: &Path,
) -> Result<RelativePathToSourceFile, String> {
    let path = AbsolutePath::try_from(config_directory.as_path().join(file))
        .map_err(|error| error.to_string())?;
    relative_path_from_absolute_and_working_directory(config_directory, path.reference())
        .map_err(|error| error.to_string())
}

/// The plugins of the compiler, also those that the config does not have.
pub(crate) fn plugin_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> impl Iterator<Item = PluginName> {
    db.plugins().iter().map(|plugin| PluginName(plugin.name()))
}

pub(crate) struct PluginConfig<TProfile: CompilationProfile> {
    value: serde_json::Value,
    files: Vec<RelativePathToSourceFile>,
    /// Made from `value`.
    plugin: Box<dyn ConfiguredPlugin<TProfile>>,
}

impl<TProfile: CompilationProfile> PartialEq for PluginConfig<TProfile> {
    fn eq(&self, other: &Self) -> bool {
        self.value == other.value && self.files == other.files
    }
}

/// `None` if the plugin is off. `Err` when the config or the value of the
/// plugin is not valid, which is an error of the config.
#[memo]
pub(crate) fn plugin_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: PluginName,
) -> Result<Option<PluginConfig<TProfile>>, ()> {
    let config = compiler_config(db).as_ref().map_err(|_| ())?;
    let directory = config_directory(db).map_err(|_| ())?;
    config
        .plugins
        .get(plugin.0)
        .map(|value| {
            let configured = plugin_with_config(db.plugins(), plugin.0, value)?;
            let files = resolved_plugin_files(configured.as_ref(), plugin.0, directory)?;
            PluginConfig {
                value: value.clone(),
                files,
                plugin: configured,
            }
            .wrap_ok()
        })
        .transpose()
        .map_err(|_: Vec<String>| ())
}

/// Empty if the plugin is off or its config is not valid.
#[memo]
pub(crate) fn files_of_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: PluginName,
) -> Vec<RelativePathToSourceFile> {
    plugin_config(db, plugin)
        .iter()
        .flatten()
        .flat_map(|config| config.files.reference())
        .copied()
        .collect()
}

/// The messages about the files of `plugin` that cannot be read from disk.
#[memo]
pub(crate) fn unreadable_plugin_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: PluginName,
) -> Vec<String> {
    files_of_plugin(db, plugin)
        .iter()
        .filter_map(|path| {
            match db.try_get(DiskFile::id_for_key(path)) {
                Some(file) => {
                    let error = file.contents.as_ref().err()?;
                    format!(
                        "The plugin `{plugin}` cannot read `{path}`. {}",
                        error.message
                    )
                }
                None => {
                    format!("The plugin `{plugin}` needs the file `{path}`, which does not exist.")
                }
            }
            .wrap_some()
        })
        .collect()
}

/// The field `name` that `plugin` defines on `owner`.
#[memo]
pub(crate) fn plugin_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    owner: FieldOwner,
    name: SelectableName,
) -> Option<Field> {
    let config = plugin_config(db, plugin).as_ref().ok()?.as_ref()?;
    config
        .plugin
        .field(db, client, owner, name)
        .filter(|field| FieldOwner::from(field.parent.reference()) == owner)
}

/// The names of the fields that `plugin` defines on `owner`.
#[memo]
pub(crate) fn plugin_field_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    owner: FieldOwner,
) -> Vec<SelectableName> {
    plugin_config(db, plugin)
        .iter()
        .flatten()
        .flat_map(|config| config.plugin.field_names(db, client, owner))
        .collect()
}

/// The errors that the plugins found in the file.
#[memo]
pub(crate) fn plugin_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<Diagnostic<FileSpan>> {
    plugin_names(db)
        .filter(|plugin| files_of_plugin(db, plugin.dereference()).contains(path.reference()))
        .flat_map(|plugin| plugin_config(db, plugin).iter().flatten())
        .flat_map(|config| config.plugin.errors(db, client, path))
        .collect()
}

/// The files in which the plugins found errors.
pub(crate) fn files_with_plugin_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = RelativePathToSourceFile> {
    plugin_names(db)
        .flat_map(|plugin| files_of_plugin(db, plugin))
        .copied()
        .filter(move |path| !plugin_errors_in_file(db, client, path.dereference()).is_empty())
}

/// The fields `name` that plugins define on `owner` or on a type parameter.
pub(crate) fn plugin_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> impl Iterator<Item = PluginFieldId> {
    [owner, FieldOwner::EveryType]
        .into_iter()
        .flat_map(|owner| plugin_names(db).map(move |plugin| PluginFieldId { plugin, owner }))
        .filter(move |id| plugin_field(db, client, id.plugin, id.owner, name).is_some())
}

/// An `Addition` whose step several memos share.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AddedStep {
    pub plan: PlanIndex,
    pub index: StepIndex,
    pub step: MemoRef<PlanStep>,
}

/// See `Plugin::additions`.
#[memo]
fn plugin_additions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    root: LoadablePlanKey,
) -> DiagnosticResult<Vec<AddedStep>> {
    let Ok(Some(config)) = plugin_config(db, plugin) else {
        return Vec::new().wrap_ok();
    };
    config
        .plugin
        .additions(db, client, root.reference())?
        .into_iter()
        .map(|Addition { plan, index, step }| AddedStep {
            plan,
            index,
            step: pico::intern_value(db, step),
        })
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// The additions of all plugins, in the order of the plugins. See
/// `Plugin::additions`.
pub fn additions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    root: &LoadablePlanKey,
) -> DiagnosticResult<impl Iterator<Item = AddedStep>> {
    plugin_names(db)
        .map(|plugin| plugin_additions(db, client, plugin, root.clone()).clone_err())
        .collect::<DiagnosticResult<Vec<_>>>()
        .map(|additions| additions.into_iter().flatten().copied())
}

/// The file with the function `name` of `plugin`. `None` if the plugin has no
/// such function, is off, or has a config that is not valid.
pub fn plugin_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    name: ConstExportName,
) -> Option<<TProfile::HostLanguage as HostLanguage>::Artifact> {
    let config = plugin_config(db, plugin).as_ref().ok()?.as_ref()?;
    config.plugin.artifact(db, client, name)
}

/// The plugins that define each field. The key has the parent and the name of the
/// field as text, and the name.
fn conflict_message(fields: &BTreeMap<(String, SelectableName), BTreeSet<PluginName>>) -> String {
    let mut definitions = fields.iter().map(|((field, _), plugins)| {
        let plugins = plugins
            .iter()
            .map(|plugin| format!("by the plugin `{plugin}`"))
            .collect::<Vec<_>>();
        (field, plugins.join(" and "))
    });
    if fields.len() == 1
        && let Some((field, plugins)) = definitions.next()
    {
        return format!("Field `{field}` is defined more than once, {plugins}.");
    }
    let names = fields.keys().map(|(_, name)| name);
    let problem = if names.collect::<BTreeSet<_>>().len() > 1 {
        "The names of these fields differ only in case"
    } else {
        "These fields have the same name, and a record can match more than one of them"
    };
    let definitions = definitions
        .map(|(field, plugins)| format!("`{field}` {plugins}"))
        .collect::<Vec<_>>();
    format!("{problem}: {}.", definitions.join(", "))
}

/// The message of each conflict between fields of plugins, and the plugins that
/// define them. One conflict has all fields on one entity whose names are the
/// same when case is ignored. Fields on several entities are one conflict if a
/// field on a type parameter conflicts with them. A field on an entity that no
/// literal declares is not found.
#[memo]
pub(crate) fn plugin_conflicts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<(String, BTreeSet<PluginName>)> {
    let mut conflicts = BTreeMap::<_, BTreeMap<_, BTreeSet<_>>>::new();
    let entities = entity_names(db, client).iter().copied();
    for owner in entities
        .map(FieldOwner::Entity)
        .chain([FieldOwner::EveryType])
    {
        let names = plugin_names(db)
            .flat_map(|plugin| plugin_field_names(db, client, plugin, owner))
            .map(|name| (lowercase(name.dereference()), name.dereference()));
        for (lowercase_name, names) in names_by_key(names) {
            let fields = names
                .into_iter()
                .flat_map(|name| {
                    plugin_definitions(db, client, owner, name).map(move |id| (id, name))
                })
                .filter_map(|(id, name)| {
                    let field = plugin_field(db, client, id.plugin, id.owner, name).as_ref()?;
                    (id, name, field.parent.reference()).wrap_some()
                })
                .collect::<Vec<_>>();
            let conflicts_with =
                |(id, name, parent): &(PluginFieldId, SelectableName, &IsoType)| {
                    fields.iter().any(|(other_id, other_name, other_parent)| {
                        if other_name == name {
                            other_id != id
                                && iso_types::common_record(other_parent, parent).is_some()
                        } else {
                            other_id.owner == id.owner
                        }
                    })
                };
            let in_conflict = fields.iter().filter(|field| conflicts_with(field));
            let owner = in_conflict
                .clone()
                .map(|(id, _, _)| id.owner)
                .find(|owner| matches!(owner, FieldOwner::EveryType))
                .unwrap_or(owner);
            for (id, name, parent) in in_conflict {
                conflicts
                    .entry((owner, lowercase_name))
                    .or_default()
                    .entry((format!("{parent}.{name}"), name.dereference()))
                    .or_default()
                    .insert(id.plugin);
            }
        }
    }
    conflicts
        .into_values()
        .map(|fields| {
            let message = conflict_message(fields.reference());
            (message, fields.into_values().flatten().collect())
        })
        .collect()
}

/// The first error in the parent, in the target and in the type of each
/// parameter of each field of a plugin, and the plugin. A field on an entity
/// that no literal declares is not checked.
pub(crate) fn plugin_type_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (PluginName, String)> {
    let entities = entity_names(db, client).iter().copied();
    entities
        .map(FieldOwner::Entity)
        .chain([FieldOwner::EveryType])
        .flat_map(|owner| plugin_names(db).map(move |plugin| PluginFieldId { plugin, owner }))
        .flat_map(move |id| {
            let names = plugin_field_names(db, client, id.plugin, id.owner).iter();
            names.map(move |name| (id, name.dereference()))
        })
        .filter_map(move |(id, name)| {
            let PluginFieldId { plugin, owner } = id;
            let field = plugin_field(db, client, plugin, owner, name).as_ref()?;
            let parent = field.parent.reference();
            let target = field.target.as_ref();
            let target = target.map(|type_| (format!("target `{type_}`"), type_));
            let parameters = field.parameters.iter().map(|parameter| {
                let type_ = parameter.type_.reference();
                (format!("parameter `{}: {type_}`", parameter.name), type_)
            });
            let scope = type_parameters_in(parent);
            let types = std::iter::once((format!("parent `{parent}`"), parent));
            let types = types.chain(target).chain(parameters);
            types
                .filter_map(move |(part, type_)| {
                    let error = check_type(db, client, scope.as_slice(), type_).err()??;
                    let message = format!(
                        "The plugin `{plugin}` gives the field `{parent}.{name}` the {part}. {error}"
                    );
                    (plugin, message).wrap_some()
                })
                .wrap_some()
        })
        .flatten()
}

#[cfg(test)]
mod tests {
    use pico::Database;
    use prelude::Postfix;

    use super::{PluginName, plugin_field};
    use crate::declaration_index::definitions_of_name;
    use crate::test_profile::{
        CLIENT, PLUGIN_LOOKUPS, TestProfile, db_with_plugins, key, source_path,
    };
    use crate::{ConfigFile, ConfigText, IsographDb};

    /// The plugin `a` defines `Root.silly`.
    fn config(plugin_b: &str) -> String {
        format!(
            r#"{{ "source_files": ["src/**"], "plugins": {{ "a": [["Root", "silly"]], "b": {plugin_b} }} }}"#
        )
    }

    #[test]
    fn only_a_change_of_its_config_asks_a_plugin_again() {
        let mut db = db_with_plugins(config("[]").as_str(), &[]);
        let key = key("Root", "silly");
        let definition_count = |db: &IsographDb<TestProfile>| {
            definitions_of_name(db, CLIENT, key.entity(), key.selectable).len()
        };
        assert_eq!(definition_count(db.reference()), 1);
        let lookups = PLUGIN_LOOKUPS.get();
        db.insert_disk_file(source_path("src/a.ts"), "iso(`field String.x`)".to_owned());
        assert_eq!(definition_count(db.reference()), 1);
        assert_eq!(PLUGIN_LOOKUPS.get(), lookups);
        db.set(ConfigFile::Readable(ConfigText::Json(config(
            r#"[["Root", "silly"]]"#,
        ))));
        assert_eq!(definition_count(db.reference()), 2);
        // `b` is asked about `Root` and about every type.
        assert_eq!(PLUGIN_LOOKUPS.get(), lookups + 2);
    }

    #[test]
    fn a_field_whose_parent_does_not_belong_to_the_owner_is_ignored() {
        let db = db_with_plugins(config("[]").as_str(), &[]);
        let key = key("String", "silly");
        assert_eq!(
            plugin_field(
                db.reference(),
                CLIENT,
                PluginName("a"),
                key.entity(),
                key.selectable
            ),
            &None
        );
    }
}
