mod declarations;
mod names;
mod schema;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use common_lang_types::{
    DefinitionLocation, Diagnostic, EntityName, FileSpan, LibraryName, Plugin, PluginFile,
    PluginName, PluginPath, ProvidedDeclarations,
};
use prelude::Postfix;
use serde::Deserialize;
use serde_json::Value;

use crate::declarations::read_declarations;
use crate::names::entity_names;
use crate::schema::read_schema;

/// The value under the key `graphql` in the section `plugins` of the config.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct GraphQLConfig {
    /// The path of the schema, relative to the folder of the config file.
    schema: String,
}

/// A plugin that declares the types of a GraphQL schema.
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
    files: &[PluginFile<'_>],
    built_in_entities: &BTreeSet<EntityName>,
) -> ProvidedDeclarations {
    let [schema] = files else {
        panic!("the compiler passes the one file that `files` returns");
    };
    declarations_of_schema(schema.dereference(), built_in_entities)
}

/// Returns what the GraphQL schema `file` declares. No type of the schema gets
/// a name of `built_in_entities`.
fn declarations_of_schema(
    file: PluginFile<'_>,
    built_in_entities: &BTreeSet<EntityName>,
) -> ProvidedDeclarations {
    let mut errors = Vec::new();
    let schema = read_schema(file.contents, &mut errors);
    let names = entity_names(schema.types.keys().copied(), built_in_entities);
    let (entities, fields) = read_declarations(schema.reference(), names.reference(), &mut errors);
    ProvidedDeclarations {
        entities,
        fields,
        errors: errors
            .into_iter()
            .map(|error| {
                error.map_location(|span| DefinitionLocation {
                    path: file.path,
                    span: FileSpan(span),
                })
            })
            .collect(),
    }
}
