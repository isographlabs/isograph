use std::collections::BTreeSet;

use common_lang_types::EntityName;
use isograph_compiler::{
    ClientId, CompilationProfile, Entity, EntityBody, Enum, EnumDirectiveSet, IsographDb,
    PluginFile, Variant,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use typescript_artifacts::TypeScriptArtifact;

use crate::GraphQLConfig;
use crate::graphql_schema::{description_value, enum_values, is_supported_enum, type_description};

pub(crate) fn input_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<Entity> {
    is_supported_enum(db, client, config, name)
        .dereference()
        .to_option()?;
    let variants = enum_values(db, client, config, name)
        .map(|value| {
            let variant = Variant {
                payload: None,
                description: description_value(value.description.as_ref()),
            };
            (value.value.item.0.unchecked_conversion(), variant)
        })
        .collect();
    Entity {
        description: type_description(db, client, config, name).dereference(),
        type_parameters: Vec::new(),
        body: EntityBody::Enum(Enum {
            directive_set: EnumDirectiveSet::None,
            variants,
        }),
    }
    .wrap_some()
}

pub(crate) fn input_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> PluginFile<TypeScriptHostLanguage> {
    let values = enum_values(db, client, config, name)
        .map(|value| value.value.item.0)
        .collect::<BTreeSet<_>>();
    let values = values
        .into_iter()
        .map(|value| format!("  '{name}.{value}': '{value}',\n"))
        .collect::<Vec<_>>()
        .concat();
    let text = format!(
        "import type {{ ConvertInput }} from '../../store';

const values = {{
{values}}};
export const {name}$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').{name}).kind];
"
    );
    PluginFile::named(
        format!("entities/{name}/input").as_str(),
        TypeScriptArtifact(text.to()),
    )
}
