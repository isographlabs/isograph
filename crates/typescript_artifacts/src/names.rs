//! The artifacts take every name from this module, so that two files that refer to the same
//! thing use the same name.

use isograph_compiler::SelectableKey;

pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const RUNTIME: &str = "@isograph/runtime";

pub(crate) const EXECUTION_PLAN_FILE: &str = "execution_plan";

pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    format!("{}__{}__resolver", key.entity, key.selectable)
}

pub(crate) fn field_folder(key: SelectableKey) -> String {
    format!("{}/{}", key.entity, key.selectable)
}

/// Returns the path of the artifact `<stem>.ts` of `key`, relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}.ts", field_folder(key))
}
