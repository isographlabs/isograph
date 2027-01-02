use std::collections::BTreeSet;

use common_lang_types::EntityName;
use isograph_compiler::{
    ClientId, CompilationProfile, Entity, EntityBody, Enum, EnumDirectiveSet, IsographDb, Member,
    PluginFile, Struct, Variant,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico_macros::memo;
use prelude::Postfix;
use typescript_artifacts::TypeScriptArtifact;

use crate::graphql_schema::{
    GraphQLType, description_value, enum_values, input_member_definitions, input_members,
    is_supported_enum, named_type, type_description, type_names,
};
use crate::{
    Code, ConversionFunction, GraphQLConfig, imports, input_conversions, input_type, iso_type,
    scalar,
};

/// An input object can contain itself, and a memo that calls itself panics.
#[memo]
fn supported_inputs<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
) -> BTreeSet<EntityName> {
    let mut supported = type_names(db, client, config)
        .filter(|name| {
            *is_supported_enum(db, client, config, *name)
                || !input_members(db, client, config, *name).is_empty()
        })
        .collect::<BTreeSet<_>>();
    loop {
        let previous = supported.clone();
        supported.retain(|name| {
            let mut types = input_members(db, client, config, name.dereference()).values();
            types.all(|type_| {
                let name = named_type(type_);
                scalar(name).is_some() || previous.contains(name.reference())
            })
        });
        if supported.len() == previous.len() {
            return supported;
        }
    }
}

#[memo]
pub(crate) fn is_supported_input<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> bool {
    supported_inputs(db, client, config).contains(name.reference())
}

pub(crate) fn input_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Option<Entity> {
    is_supported_input(db, client, config, name)
        .dereference()
        .to_option()?;
    let body = if is_supported_enum(db, client, config, name).dereference() {
        let variants = enum_values(db, client, config, name)
            .map(|value| {
                let variant = Variant {
                    payload: None,
                    description: description_value(value.description.as_ref()),
                };
                (value.value.item.0.unchecked_conversion(), variant)
            })
            .collect();
        EntityBody::Enum(Enum {
            directive_set: EnumDirectiveSet::None,
            variants,
        })
    } else {
        let members = input_member_definitions(db, client, config, name)
            .map(|(_, member)| {
                let name = member.name.item.0.unchecked_conversion();
                let type_ = GraphQLType::from(member.type_.item.reference());
                let member = Member {
                    type_: iso_type(type_.reference(), &|name| {
                        input_type(db, client, config, name)
                    })?,
                    description: description_value(member.description.as_ref()),
                };
                (name, member).wrap_some()
            })
            .collect::<Option<_>>()?;
        EntityBody::Struct(Struct { id: None, members })
    };
    Entity {
        description: type_description(db, client, config, name).dereference(),
        type_parameters: Vec::new(),
        body,
    }
    .wrap_some()
}

#[memo]
pub(crate) fn reached_input_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> Vec<PluginFile<TypeScriptHostLanguage>> {
    let mut pending = name.wrap_vec();
    let mut reached = BTreeSet::new();
    while let Some(name) = pending.pop() {
        if scalar(name).is_none() && reached.insert(name) {
            let types = input_members(db, client, config, name).values();
            pending.extend(types.map(named_type));
        }
    }
    reached
        .into_iter()
        .map(|name| input_file(db, client, config, name).clone())
        .collect()
}

#[memo]
fn input_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> PluginFile<TypeScriptHostLanguage> {
    let text = if is_supported_enum(db, client, config, name).dereference() {
        enum_input_text(db, client, config, name)
    } else {
        input_object_text(db, client, config, name)
    };
    PluginFile::named(
        format!("entities/{name}/input").as_str(),
        TypeScriptArtifact(text.to()),
    )
}

fn enum_input_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> String {
    let values = enum_values(db, client, config, name)
        .map(|value| value.value.item.0)
        .collect::<BTreeSet<_>>();
    let values = values
        .into_iter()
        .map(|value| format!("  '{name}.{value}': '{value}',\n"))
        .collect::<Vec<_>>()
        .concat();
    format!(
        "import type {{ ConvertInput }} from '../../store';

const values = {{
{values}}};
export const {name}$input: ConvertInput = (value) =>
  values[(value as import('../../../../types').{name}).kind];
"
    )
}

fn input_object_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    config: &GraphQLConfig,
    name: EntityName,
) -> String {
    let Code {
        text: conversions,
        mut functions,
    } = input_conversions(input_members(db, client, config, name).iter());
    functions.insert(ConversionFunction::BuiltIn("inputObject"));
    functions.remove(ConversionFunction::Input(name).reference());
    let imports = imports(functions.reference(), "../..");
    format!(
        "import type {{ ArgumentName }} from '@isograph/runtime';
import type {{ ConvertInput }} from '../../store';
{imports}
export const {name}$input: ConvertInput = (value) =>
  inputObject(value, [{conversions}]);
"
    )
}
