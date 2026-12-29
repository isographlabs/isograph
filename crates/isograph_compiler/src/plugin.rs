use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use common_lang_types::SelectableName;
use iso_types::IsoType;
use pico_macros::memo;
use prelude::Postfix;
use serde::de::DeserializeOwned;

use crate::declaration_index::{lowercase, names_by_key};
use crate::project_config::compiler_config;
use crate::resolve_selection::definition_with_key;
use crate::selectable_definition::SelectableDefinitionId;
use crate::{
    ClientId, CompilationProfile, FieldOwner, HostLanguage, IsographDb, SelectableKey, entity_names,
};

/// An extension of the compiler that is compiled into the binary.
///
/// The functions of a plugin must not look up fields, neither directly nor
/// through another function, because Pico panics on the cycle. They can read
/// the text of files, `entity_names` and `entity_definition`.
pub trait Plugin<THostLanguage: HostLanguage>: Debug {
    /// The key of the plugin in the section `plugins` of the config. A plugin
    /// without a key in the config is off.
    const NAME: &'static str;

    /// The value under that key. Each key in the value that this type does not
    /// read is an error, also without `#[serde(deny_unknown_fields)]`. The
    /// compiler does not find such a key in a type with `#[serde(flatten)]`, in
    /// an untagged enum and in an internally tagged enum.
    type Config: DeserializeOwned;

    /// The field `name` on `owner`. The parent of the field belongs to `owner`:
    /// it is a type of that entity, or a type parameter for `EveryType`. The
    /// compiler ignores a field with another parent.
    fn field<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field<THostLanguage>>;

    /// The names of the fields on `owner`.
    fn field_names<TProfile: CompilationProfile<HostLanguage = THostLanguage>>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &Self::Config,
        owner: FieldOwner,
    ) -> Vec<SelectableName>;
}

/// A field that a plugin adds to the project. A selection reads it like a
/// `field` without parameters and without `to`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field<THostLanguage: HostLanguage> {
    pub parent: IsoType,
    /// The function that constructs the value of the field. It receives an
    /// object with three keys. `self` is the ID of the record if the entity has
    /// a key with `@id`, and otherwise the record. `data` is `null`, and
    /// `parameters` is `{}`. TypeScript does not check that the function accepts
    /// this object.
    pub function: THostLanguage::Artifact,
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
pub trait AnyPlugin<TProfile: CompilationProfile>: Debug {
    fn name(&self) -> &'static str;

    /// Returns the reasons why `config` is not a valid `Plugin::Config`.
    fn check_config(&self, config: &serde_json::Value) -> Vec<String>;

    /// `None` also if `config` is not a valid `Plugin::Config`.
    fn field(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &serde_json::Value,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field<TProfile::HostLanguage>>;

    /// Empty also if `config` is not a valid `Plugin::Config`.
    fn field_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &serde_json::Value,
        owner: FieldOwner,
    ) -> Vec<SelectableName>;
}

impl<TPlugin: Plugin<TProfile::HostLanguage>, TProfile: CompilationProfile> AnyPlugin<TProfile>
    for TPlugin
{
    fn name(&self) -> &'static str {
        TPlugin::NAME
    }

    fn check_config(&self, config: &serde_json::Value) -> Vec<String> {
        deserialize_config::<TPlugin::Config>(config)
            .err()
            .unwrap_or_default()
    }

    fn field(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &serde_json::Value,
        owner: FieldOwner,
        name: SelectableName,
    ) -> Option<Field<TProfile::HostLanguage>> {
        let config = deserialize_config::<TPlugin::Config>(config).ok()?;
        <TPlugin as Plugin<TProfile::HostLanguage>>::field(
            db,
            client,
            config.reference(),
            owner,
            name,
        )
    }

    fn field_names(
        &self,
        db: &IsographDb<TProfile>,
        client: ClientId,
        config: &serde_json::Value,
        owner: FieldOwner,
    ) -> Vec<SelectableName> {
        deserialize_config::<TPlugin::Config>(config).map_or_default(|config| {
            <TPlugin as Plugin<TProfile::HostLanguage>>::field_names(
                db,
                client,
                config.reference(),
                owner,
            )
        })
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

fn plugin_with_name<TProfile: CompilationProfile>(
    plugins: Plugins<TProfile>,
    name: &str,
) -> Option<&'static dyn AnyPlugin<TProfile>> {
    plugins.iter().copied().find(|plugin| plugin.name() == name)
}

pub(crate) fn plugin_config_errors<TProfile: CompilationProfile>(
    plugins: Plugins<TProfile>,
    name: &str,
    config: &serde_json::Value,
) -> Vec<String> {
    let Some(plugin) = plugin_with_name(plugins, name) else {
        return format!("This compiler has no plugin `{name}`.").wrap_vec();
    };
    plugin
        .check_config(config)
        .into_iter()
        .map(|error| format!("The config of the plugin `{name}` is not valid: {error}"))
        .collect()
}

/// The plugins of the compiler, also those that the config does not have.
pub(crate) fn plugin_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> impl Iterator<Item = PluginName> {
    db.plugins().iter().map(|plugin| PluginName(plugin.name()))
}

/// The value of the plugin in the config. `Err` when the config or this value is
/// not valid, which is an error of the config.
#[memo]
pub(crate) fn plugin_config<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    plugin: PluginName,
) -> Result<Option<serde_json::Value>, ()> {
    let config = compiler_config(db).as_ref().map_err(|_| ())?;
    let value = config.plugins.get(plugin.0);
    let errors = value.map_or_default(|value| plugin_config_errors(db.plugins(), plugin.0, value));
    if errors.is_empty() {
        value.cloned().wrap_ok()
    } else {
        ().wrap_err()
    }
}

/// The field `name` that `plugin` defines on `owner`.
#[memo]
pub(crate) fn plugin_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    plugin: PluginName,
    owner: FieldOwner,
    name: SelectableName,
) -> Option<Field<TProfile::HostLanguage>> {
    let config = plugin_config(db, plugin).as_ref().ok()?.as_ref()?;
    plugin_with_name(db.plugins(), plugin.0)?
        .field(db, client, config, owner, name)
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
        .next()
        .zip(plugin_with_name(db.plugins(), plugin.0))
        .map_or_default(|(config, plugin)| plugin.field_names(db, client, config, owner))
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

/// The function of `field` and the plugin that defines `field`. `None` if no
/// plugin defines it.
pub fn plugin_function<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(
    PluginName,
    &<TProfile::HostLanguage as HostLanguage>::Artifact,
)> {
    let SelectableDefinitionId::Plugin(id) = definition_with_key(db, client, field)? else {
        return None;
    };
    let definition = plugin_field(db, client, id.plugin, id.owner, field.selectable).as_ref()?;
    (id.plugin, definition.function.reference()).wrap_some()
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
