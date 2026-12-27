use std::collections::BTreeSet;

use common_lang_types::{
    Diagnostic, EntityName, LibraryName, Plugin, PluginFile, PluginName, PluginPath,
    ProvidedDeclarations,
};
use prelude::Postfix;
use serde::Deserialize;
use serde_json::Value;

/// The value under the key `graphql` in the section `plugins` of the config.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphQLConfig {
    /// The path of the schema, relative to the folder of the config file.
    schema: String,
}

/// A plugin for a GraphQL schema. It does not declare anything yet.
pub const fn plugin(library: LibraryName) -> Plugin {
    Plugin {
        name: PluginName("graphql"),
        library,
        files,
        declarations,
    }
}

fn files(config: &Value) -> Result<Vec<PluginPath>, Diagnostic<()>> {
    let GraphQLConfig { schema } = GraphQLConfig::deserialize(config)
        .map_err(|error| Diagnostic::new(error.to_string(), ()))?;
    PluginPath(schema).wrap_vec().wrap_ok()
}

fn declarations(
    _config: &Value,
    _files: &[PluginFile<'_>],
    _built_ins: &BTreeSet<EntityName>,
) -> ProvidedDeclarations {
    ProvidedDeclarations::default()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{Diagnostic, PluginPath};
    use prelude::Postfix;
    use serde_json::json;

    use super::files;

    #[test]
    fn the_schema_is_the_only_file() {
        assert_eq!(
            files(json!({ "schema": "schema.graphql" }).reference()),
            PluginPath("schema.graphql".to_owned()).wrap_vec().wrap_ok()
        );
    }

    #[test]
    fn an_unknown_key_is_an_error() {
        assert_eq!(
            files(json!({ "schem": "schema.graphql" }).reference()),
            Diagnostic::new("unknown field `schem`, expected `schema`", ()).wrap_err()
        );
    }
}
