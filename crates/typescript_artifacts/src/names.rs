//! Names that artifacts use, defined once so that two files that refer to
//! the same thing use the same name.

use common_lang_types::EntityName;
use intern::Lookup;
use isograph_compiler::{
    ArgumentValue, CompilationProfile, IsographDb, PlanVariable, ReaderSelectionSet, RecordPlanKey,
    SelectableKey,
};
use isograph_parser::Boolean;
use prelude::Postfix;
use sha2::{Digest, Sha256};

use crate::identifier::{Identifier, IdentifierError};

pub(crate) const RESOLVER: &str = "resolver";
pub(crate) const CONSTRUCTED_FIELD: &str = "constructedField";
pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const EXECUTE_ENTRYPOINT: &str = "executeEntrypoint";
pub(crate) const ITEM_CLEANUP_PAIR: &str = "ItemCleanupPair";
pub(crate) const RECORD_PLAN: &str = "recordPlan";
pub(crate) const RUNTIME: &str = "@isograph/runtime";
pub(crate) const DISPOSABLE_TYPES: &str = "@isograph/disposable-types";

pub(crate) const PARAM_TYPE: &str = "param_type";
pub(crate) const PARAMETERS_TYPE: &str = "parameters_type";
pub(crate) const OUTPUT_TYPE: &str = "output_type";
pub(crate) const EXECUTION_PLAN_FILE: &str = "execution_plan";
pub(crate) const ENTRYPOINT: &str = "entrypoint";

pub(crate) fn param_type_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("{}__{}__param", key.entity, key.selectable))
}

pub(crate) fn parameters_type_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("{}__{}__parameters", key.entity, key.selectable))
}

pub(crate) fn output_type_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("{}__{}__output_type", key.entity, key.selectable))
}

pub(crate) fn constructed_field_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!(
        "{}__{}__constructed_field",
        key.entity, key.selectable
    ))
}

pub(crate) fn resolver_alias(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("{}__{}__resolver", key.entity, key.selectable))
}

pub(crate) fn entrypoint_import_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("entrypoint_{}__{}", key.entity, key.selectable))
}

pub(crate) fn entity_alias(name: EntityName) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("{name}__entity"))
}

pub(crate) fn field_folder(key: SelectableKey) -> String {
    format!("{}/fields/{}", key.entity, key.selectable)
}

/// The path is relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}.ts", field_folder(key))
}

/// The file of one record plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RecordPlanFile {
    pub entity: EntityName,
    /// The first 8 bytes of the SHA-256 of the text of the key, most
    /// significant byte first.
    pub hash: u64,
}

pub(crate) fn record_plan_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &RecordPlanKey,
) -> RecordPlanFile {
    RecordPlanFile {
        entity: key.entity,
        hash: Sha256::digest(text_for_hash(db, key))
            .iter()
            .take(8)
            .fold(0, |hash, byte| (hash << 8) | byte.dereference().to::<u64>()),
    }
}

/// The name of the entity of `key`, then each selection set of `key` on its own
/// line. Two keys that are not equal have different texts.
fn text_for_hash<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &RecordPlanKey,
) -> String {
    let mut text = key.entity.to_string();
    key.nested_selection_sets
        .iter()
        .for_each(|nested_selection_set| {
            text.push('\n');
            push_selection_set_text(&mut text, nested_selection_set.lookup(db));
        });
    text
}

/// Appends `selection_set` as `{email friend:bestFriend(10 $0){name}}`:
/// an alias only when it differs from the name, and the values of the arguments
/// only when there are any.
fn push_selection_set_text(text: &mut String, selection_set: &ReaderSelectionSet<PlanVariable>) {
    text.push('{');
    selection_set
        .0
        .iter()
        .enumerate()
        .for_each(|(index, (alias, selection))| {
            if index > 0 {
                text.push(' ');
            }
            if alias.lookup() != selection.name.lookup() {
                text.push_str(alias.lookup());
                text.push(':');
            }
            text.push_str(selection.name.lookup());
            if !selection.arguments.is_empty() {
                text.push('(');
                push_separated(text, selection.arguments.iter(), push_argument_value_text);
                text.push(')');
            }
            if let Some(nested_selection_set) = selection.selection_set.as_ref() {
                push_selection_set_text(text, nested_selection_set);
            }
        });
    text.push('}');
}

/// Calls `push` for each item, with one space between two items.
fn push_separated<T>(
    text: &mut String,
    items: impl Iterator<Item = T>,
    push: impl Fn(&mut String, T),
) {
    items.enumerate().for_each(|(index, item)| {
        if index > 0 {
            text.push(' ');
        }
        push(text, item);
    });
}

/// Appends `value` as `48`, `"abc"`, `true`, `null`, `$0`,
/// `{after:null first:10}` or `[1 2]`. A string is quoted and escaped, so no
/// two values have one text.
fn push_argument_value_text(text: &mut String, value: &ArgumentValue<PlanVariable>) {
    match value {
        ArgumentValue::Variable(variable) => {
            text.push('$');
            text.push_str(variable.0.to_string().as_str());
        }
        ArgumentValue::String(string) => {
            text.push('"');
            text.extend(string.lookup().escape_debug());
            text.push('"');
        }
        ArgumentValue::Integer(integer) => text.push_str(integer.to_string().as_str()),
        ArgumentValue::Boolean(Boolean::True) => text.push_str("true"),
        ArgumentValue::Boolean(Boolean::False) => text.push_str("false"),
        ArgumentValue::Null => text.push_str("null"),
        ArgumentValue::Object(entries) => {
            text.push('{');
            push_separated(text, entries.iter(), |text, (key, entry)| {
                text.push_str(key.lookup());
                text.push(':');
                push_argument_value_text(text, entry);
            });
            text.push('}');
        }
        ArgumentValue::List(items) => {
            text.push('[');
            push_separated(text, items.iter(), push_argument_value_text);
            text.push(']');
        }
    }
}

/// The path is relative to the artifact folder and has no `.ts` extension. The
/// name of the file is the hash as 16 hexadecimal digits.
pub(crate) fn record_plan_module_path(file: RecordPlanFile) -> String {
    format!("{}/record_plans/{:016x}", file.entity, file.hash)
}

pub(crate) fn record_plan_alias(file: RecordPlanFile) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("{}__record_plan__{:016x}", file.entity, file.hash))
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn artifact_module(key: SelectableKey, stem: &str) -> String {
    format!("{}/{stem}", field_folder(key))
}
