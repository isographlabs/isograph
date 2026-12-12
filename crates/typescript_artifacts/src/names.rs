//! Every name and import specifier the artifacts use, so that two files that refer to one thing
//! agree.

use common_lang_types::EntityName;
use isograph_compiler::SelectableKey;

pub(crate) const RESOLVER: &str = "resolver";
pub(crate) const CONSTRUCTED_FIELD: &str = "constructedField";
pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const RUNTIME: &str = "@isograph/runtime";
pub(crate) const DISPOSABLE_TYPES: &str = "@isograph/disposable-types";

pub(crate) const PARAM_TYPE: &str = "param_type";
pub(crate) const OUTPUT_TYPE: &str = "output_type";
pub(crate) const EXECUTION_PLAN_FILE: &str = "execution_plan";
pub(crate) const ENTRYPOINT: &str = "entrypoint";

/// `User__bestFriend__param`
pub(crate) fn param_type_name(key: SelectableKey) -> String {
    format!("{}__{}__param", key.entity, key.selectable)
}

/// `User__bestFriend__output_type`
pub(crate) fn output_type_name(key: SelectableKey) -> String {
    format!("{}__{}__output_type", key.entity, key.selectable)
}

/// `User__bestFriend__constructed_field`
pub(crate) fn constructed_field_name(key: SelectableKey) -> String {
    format!("{}__{}__constructed_field", key.entity, key.selectable)
}

/// `User__bestFriend__resolver`
pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    format!("{}__{}__resolver", key.entity, key.selectable)
}

/// `entrypoint_User__bestFriend`
pub(crate) fn entrypoint_import_name(key: SelectableKey) -> String {
    format!("entrypoint_{}__{}", key.entity, key.selectable)
}

/// `User__entity`
pub(crate) fn entity_alias(name: EntityName) -> String {
    format!("{name}__entity")
}

/// `User/bestFriend`
pub(crate) fn field_folder(key: SelectableKey) -> String {
    format!("{}/{}", key.entity, key.selectable)
}

/// The path of the artifact `<stem>.ts` of `key`, relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}.ts", field_folder(key))
}

/// The specifier of the artifact `stem` of `key`, from `iso.ts`.
pub(crate) fn artifact_from_artifact_folder(key: SelectableKey, stem: &str) -> String {
    format!("./{}/{stem}", field_folder(key))
}

/// The specifier of the artifact `stem` of `key`, from a file in another field's folder.
pub(crate) fn artifact_from_field_folder(key: SelectableKey, stem: &str) -> String {
    format!("../../{}/{stem}", field_folder(key))
}

/// The specifier of the artifact `stem` in the same folder.
pub(crate) fn same_folder(stem: &str) -> String {
    format!("./{stem}")
}

/// The specifier, from a file in a field's folder, of the source file whose specifier from
/// `iso.ts` is `from_artifact_folder`.
pub(crate) fn source_from_field_folder(from_artifact_folder: &str) -> String {
    format!("../../{from_artifact_folder}")
}
