//! Names that artifacts use, defined once so that two files that refer to
//! the same thing use the same name.

use common_lang_types::EntityName;
use intern::Lookup;
use iso_types::BooleanLiteral;
use isograph_compiler::{
    ArgumentValue, CompilationProfile, IsographDb, PlanVariable, ReaderSelectionSet, RecordPlanKey,
    SelectableKey,
};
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
pub(crate) const NOMINAL: &str = "nominal";
pub(crate) const READONLY_ARRAY: &str = "ReadonlyArray";
pub(crate) const RETURN_TYPE: &str = "ReturnType";
pub(crate) const VALUE: &str = "value";
/// The module that declares the alias of each iso type, relative to the
/// artifact folder and without an extension.
pub(crate) const TYPES: &str = "types";
pub(crate) const DISPOSABLE_TYPES: &str = "@isograph/disposable-types";

/// An artifact in the folder `{Type}/fields/{name}{parent}` of a field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[expect(
    clippy::enum_variant_names,
    reason = "each variant is named after the artifact file that it stands for"
)]
pub(crate) enum FieldArtifact {
    ParamType,
    ParametersType,
    OutputType,
}

impl FieldArtifact {
    fn stem(self) -> &'static str {
        match self {
            FieldArtifact::ParamType => "param_type",
            FieldArtifact::ParametersType => "parameters_type",
            FieldArtifact::OutputType => "output_type",
        }
    }
}

/// An artifact in the folder `{Type}/entrypoints/{name}` of an entrypoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EntrypointArtifact {
    Entrypoint,
    ExecutionPlan,
}

impl EntrypointArtifact {
    fn stem(self) -> &'static str {
        match self {
            EntrypointArtifact::Entrypoint => "entrypoint",
            EntrypointArtifact::ExecutionPlan => "execution_plan",
        }
    }
}

pub(crate) fn param_type_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    field_name(key, "param")
}

pub(crate) fn parameters_type_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    field_name(key, "parameters")
}

pub(crate) fn output_type_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    field_name(key, "output_type")
}

pub(crate) fn constructed_field_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    field_name(key, "constructed_field")
}

pub(crate) fn resolver_alias(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    field_name(key, "resolver")
}

fn field_name(key: SelectableKey, suffix: &str) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!(
        "{}__{}{}__{suffix}",
        key.entity, key.selectable, key.parent
    ))
}

pub(crate) fn entrypoint_import_name(key: SelectableKey) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!(
        "entrypoint_{}__{}{}",
        key.entity, key.selectable, key.parent
    ))
}

pub(crate) fn entity_alias(name: EntityName) -> Result<Identifier, IdentifierError> {
    Identifier::try_from(format!("{name}__entity"))
}

/// The path is relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, artifact: FieldArtifact) -> String {
    format!("{}.ts", artifact_module(key, artifact))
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
/// an alias only when it differs from the name, the encoded parent of the
/// field after the name, as `after$Cursor`, and the values of the arguments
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
            if alias.lookup() != selection.name.selectable.lookup() {
                text.push_str(alias.lookup());
                text.push(':');
            }
            text.push_str(selection.name.selectable.lookup());
            text.push_str(selection.name.parent.to_string().as_str());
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

/// Appends `value` as `48`, `"abc"`, `true`, `$0`, `'Size.Compact'`,
/// `{kind:'Range' from:$0 to:10}` or `[1 2]`. A string is quoted and escaped,
/// so no two values have one text.
fn push_argument_value_text(text: &mut String, value: &ArgumentValue<PlanVariable>) {
    match value {
        ArgumentValue::Variable(variable) => {
            text.push('$');
            text.push_str(variable.0.to_string().as_str());
        }
        ArgumentValue::String(string) => {
            text.push('"');
            text.extend(string.0.escape_debug());
            text.push('"');
        }
        ArgumentValue::Number(number) => text.push_str(number),
        ArgumentValue::Boolean(BooleanLiteral::True) => text.push_str("true"),
        ArgumentValue::Boolean(BooleanLiteral::False) => text.push_str("false"),
        ArgumentValue::Kind(kind) => text.push_str(kind.to_string().as_str()),
        ArgumentValue::Object(entries) => {
            text.push('{');
            push_separated(text, entries.iter(), |text, (key, entry)| {
                text.push_str(key.to_string().as_str());
                text.push(':');
                push_argument_value_text(text, entry);
            });
            text.push('}');
        }
        ArgumentValue::Array(items) => {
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
pub(crate) fn artifact_module(key: SelectableKey, artifact: FieldArtifact) -> String {
    module_in_folder(key, "fields", artifact.stem())
}

/// The path is relative to the artifact folder.
pub(crate) fn entrypoint_artifact_path(key: SelectableKey, artifact: EntrypointArtifact) -> String {
    format!("{}.ts", entrypoint_artifact_module(key, artifact))
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn entrypoint_artifact_module(
    key: SelectableKey,
    artifact: EntrypointArtifact,
) -> String {
    module_in_folder(key, "entrypoints", artifact.stem())
}

/// `{Type}/{folder}/{name}{parent}/{stem}`, relative to the artifact folder.
fn module_in_folder(key: SelectableKey, folder: &str, stem: &str) -> String {
    format!(
        "{}/{folder}/{}{}/{stem}",
        key.entity, key.selectable, key.parent
    )
}
