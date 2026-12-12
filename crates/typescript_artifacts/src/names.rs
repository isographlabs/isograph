//! Every name and import specifier the artifacts use, so that two files that refer to one thing
//! agree.

use isograph_compiler::SelectableKey;

pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const RUNTIME: &str = "@isograph/runtime";

pub(crate) const EXECUTION_PLAN_FILE: &str = "execution_plan";

/// `User__bestFriend__resolver`
pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    format!("{}__{}__resolver", key.entity, key.selectable)
}

/// `User/bestFriend`
pub(crate) fn field_folder(key: SelectableKey) -> String {
    format!("{}/{}", key.entity, key.selectable)
}

/// The path of the artifact `<stem>.ts` of `key`, relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}.ts", field_folder(key))
}

/// The specifier, from a file in a field's folder, of the source file whose specifier from
/// `iso.ts` is `from_artifact_folder`.
pub(crate) fn source_from_field_folder(from_artifact_folder: &str) -> String {
    format!("../../{from_artifact_folder}")
}
