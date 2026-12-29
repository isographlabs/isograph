use std::fmt::Debug;

use prelude::Postfix;
use serde::de::DeserializeOwned;

use crate::HostLanguage;

/// An extension of the compiler that is compiled into the binary.
pub trait Plugin<THostLanguage: HostLanguage>: Debug {
    /// The key of the plugin in the section `plugins` of the config. A plugin
    /// without a key in the config is off.
    const NAME: &'static str;

    /// The value under that key. Each key in the value that this type does not
    /// read is an error, also without `#[serde(deny_unknown_fields)]`. The
    /// compiler does not find such a key in a type with `#[serde(flatten)]`, in
    /// an untagged enum and in an internally tagged enum.
    type Config: DeserializeOwned;
}

/// A `Plugin` of any type, so that different plugins can be in one list. Every
/// `Plugin` implements it.
pub trait AnyPlugin<THostLanguage: HostLanguage>: Debug {
    fn name(&self) -> &'static str;

    /// Returns the reasons why `config` is not a valid `Plugin::Config`.
    fn check_config(&self, config: &serde_json::Value) -> Vec<String>;
}

impl<TPlugin: Plugin<THostLanguage>, THostLanguage: HostLanguage> AnyPlugin<THostLanguage>
    for TPlugin
{
    fn name(&self) -> &'static str {
        TPlugin::NAME
    }

    fn check_config(&self, config: &serde_json::Value) -> Vec<String> {
        let mut errors = Vec::new();
        let result = serde_ignored::deserialize::<_, _, TPlugin::Config>(config, |path| {
            errors.push(format!("unknown key `{path}`."));
        });
        errors.extend(result.err().map(|error| error.to_string()));
        errors
    }
}

pub type Plugins<THostLanguage> = &'static [&'static dyn AnyPlugin<THostLanguage>];

pub(crate) fn plugin_config_errors<THostLanguage: HostLanguage>(
    plugins: Plugins<THostLanguage>,
    name: &str,
    config: &serde_json::Value,
) -> Vec<String> {
    let Some(plugin) = plugins.iter().find(|plugin| plugin.name() == name) else {
        return format!("This compiler has no plugin `{name}`.").wrap_vec();
    };
    plugin
        .check_config(config)
        .into_iter()
        .map(|error| format!("The config of the plugin `{name}` is not valid: {error}"))
        .collect()
}
