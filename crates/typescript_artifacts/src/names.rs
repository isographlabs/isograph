//! Names that artifacts use, defined once so that two files that refer to
//! the same thing use the same name.

use std::fmt;

use common_lang_types::{
    CanonicalTypeArguments, DiagnosticResult, EntityName, SelectableName, VariantName,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{IsoType, ParentKey, ParentKeyKind};
use isograph_compiler::{
    ArgumentValue, ClientId, CompilationProfile, IsographDb, LoadableKey, NestedFields,
    PlanVariable, ReaderBody, ReaderMatch, ReaderSelectionItem, ReaderSelectionSet, RecordPlanKey,
    RecordPlanReader, SelectableKey, field_declaration_diagnostic, field_type_parameters,
};
use isograph_parser::Boolean;
use prelude::{ErrClone, Postfix};
use sha2::{Digest, Sha256};

pub(crate) const RESOLVER: &str = "resolver";
pub(crate) const CONSTRUCTED_FIELD: &str = "constructedField";
pub(crate) const EXECUTION_PLAN: &str = "executionPlan";
pub(crate) const ITEM_CLEANUP_PAIR: &str = "ItemCleanupPair";
pub(crate) const RECORD_PLAN: &str = "recordPlan";
pub(crate) const RUNTIME: &str = "@isograph/runtime";
pub(crate) const DISPOSABLE_TYPES: &str = "@isograph/disposable-types";

/// An artifact in the folder `{Type}/fields/{name}` of a field.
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

/// An artifact in the folder `{Type}/loadables/{name}` of a loadable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LoadableArtifact {
    Loadable,
    ExecutionPlan,
}

impl LoadableArtifact {
    fn stem(self) -> &'static str {
        match self {
            LoadableArtifact::Loadable => "loadable",
            LoadableArtifact::ExecutionPlan => "execution_plan",
        }
    }
}

fn parent_suffix(key: SelectableKey) -> impl fmt::Display {
    fmt::from_fn(move |out| match key.parent().kind() {
        ParentKeyKind::General(_) | ParentKeyKind::EveryType => ().wrap_ok(),
        ParentKeyKind::Specific(entity) => entity
            .arguments()
            .iter()
            .try_for_each(|arg| encode(arg, out)),
    })
}

fn encode(parent: &ParentKey, out: &mut fmt::Formatter<'_>) -> fmt::Result {
    match parent {
        ParentKey::Position(index) => write!(out, "$${index}"),
        ParentKey::Entity(entity) => {
            write!(out, "${}", entity.name())?;
            entity
                .arguments()
                .iter()
                .try_for_each(|arg| encode(arg, out))
        }
    }
}

fn field_name(key: SelectableKey, suffix: &str) -> String {
    format!(
        "{}__{}{}__{suffix}",
        key.entity(),
        key.selectable,
        parent_suffix(key)
    )
}

pub(crate) fn param_type_name(key: SelectableKey) -> String {
    field_name(key, "param")
}

pub(crate) fn parameters_type_name(key: SelectableKey) -> String {
    field_name(key, "parameters")
}

pub(crate) fn output_type_name(key: SelectableKey) -> String {
    field_name(key, "output_type")
}

pub(crate) fn constructed_field_name(key: SelectableKey) -> String {
    field_name(key, "constructed_field")
}

pub(crate) fn read_name(key: SelectableKey) -> String {
    field_name(key, "read")
}

pub(crate) fn no_selection_set_name(key: SelectableKey) -> String {
    field_name(key, "no_selection_set")
}

pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    field_name(key, "resolver")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LoadableFile {
    entity: EntityName,
    selectable: SelectableName,
    arguments: CanonicalTypeArguments,
}

pub(crate) fn loadable_file<'a, TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    loadable: &'a LoadableKey,
) -> DiagnosticResult<(LoadableFile, &'a [IsoType])> {
    let parameters = field_type_parameters(db, client, loadable.field).clone_err()?;
    let own = loadable
        .type_arguments
        .get(parameters.parent.len()..)
        .ok_or_else(|| field_declaration_diagnostic(loadable.field))?;
    let mut arguments = String::new();
    loadable
        .record
        .arguments()
        .iter()
        .chain(own)
        .for_each(|argument| {
            push_type_argument(&mut arguments, argument);
        });
    let file = LoadableFile {
        entity: loadable.record.name(),
        selectable: loadable.field.selectable,
        arguments: arguments.intern().to(),
    };
    (file, own).wrap_ok()
}

fn push_type_argument(text: &mut String, argument: &IsoType) {
    text.push('$');
    match argument {
        IsoType::Parameter(name) => text.push_str(name.lookup()),
        IsoType::Entity(entity) => {
            text.push_str(entity.name().lookup());
            entity
                .arguments()
                .iter()
                .for_each(|ty| push_type_argument(text, ty));
        }
    }
}

pub(crate) fn loadable_import_name(key: LoadableFile) -> String {
    format!(
        "loadable_{}__{}{}",
        key.entity, key.selectable, key.arguments
    )
}

pub(crate) fn variant_tag(entity: EntityName, variant: VariantName) -> String {
    format!("{entity}.{variant}")
}

pub(crate) fn entity_alias(name: EntityName) -> String {
    format!("{name}__entity")
}

/// The path is relative to the artifact folder.
pub(crate) fn artifact_path(key: SelectableKey, artifact: FieldArtifact) -> String {
    format!("{}.ts", artifact_module(key, artifact))
}

fn record_directory(entity: Option<EntityName>) -> &'static str {
    entity.map_or("$any", |name| name.lookup())
}

/// The file of one record plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RecordPlanFile {
    pub entity: Option<EntityName>,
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
    let mut text = record_directory(key.entity).to_owned();
    key.nested_selection_sets
        .iter()
        .for_each(|nested_selection_set| {
            text.push('\n');
            match nested_selection_set {
                RecordPlanReader::Fields(fields) => {
                    push_selection_set_text(&mut text, fields.lookup(db));
                }
                RecordPlanReader::Match(matched) => push_match_text(&mut text, matched.lookup(db)),
            }
        });
    text
}

fn push_field_set_text(text: &mut String, nested: &NestedFields<PlanVariable, ()>) {
    text.push('>');
    text.push_str(record_directory(nested.entity));
    push_selection_set_text(text, nested.selections.reference());
}

fn push_nested_text(
    text: &mut String,
    nested: &isograph_compiler::NestedSelectionSet<PlanVariable, ()>,
) {
    match nested {
        ReaderBody::Fields(fields) => push_field_set_text(text, fields),
        ReaderBody::Match(matched) => push_match_text(text, matched),
    }
}

fn push_match_text(text: &mut String, matched: &ReaderMatch<PlanVariable, ()>) {
    text.push_str("match ");
    text.push_str(matched.entity.lookup());
    text.push('{');
    push_separated(text, matched.arms.iter(), |text, (variant, payload)| {
        text.push_str(variant.lookup());
        if let Some(body) = payload {
            text.push(':');
            push_nested_text(text, body);
        }
    });
    text.push('}');
}

fn push_selection_set_text(
    text: &mut String,
    selection_set: &ReaderSelectionSet<PlanVariable, ()>,
) {
    text.push('{');
    push_separated(
        text,
        selection_set.0.iter(),
        |text, (alias, item)| match item {
            ReaderSelectionItem::Variant(variant) => {
                text.push_str(alias.lookup());
                text.push_str(":as ");
                text.push_str(variant_tag(variant.entity, variant.variant).as_str());
                push_field_set_text(text, variant.selection_set.reference());
            }
            ReaderSelectionItem::SelectionSet(set) => {
                text.push_str(alias.lookup());
                text.push(':');
                push_selection_set_text(text, set);
            }
            ReaderSelectionItem::Field(selection) => {
                let key = selection.name;
                if alias.lookup() != key.selectable.lookup() {
                    text.push_str(alias.lookup());
                    text.push(':');
                }
                let name = format!("{}.{}{}", key.entity(), key.selectable, parent_suffix(key));
                text.push_str(name.as_str());
                if !selection.arguments.is_empty() {
                    text.push('(');
                    push_separated(text, selection.arguments.iter(), push_argument_value_text);
                    text.push(')');
                }
                match selection.selection_set.as_ref() {
                    Some(Ok(nested)) => push_nested_text(text, nested),
                    Some(Err(_)) => text.push('!'),
                    None => {}
                }
            }
        },
    );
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
        ArgumentValue::Number(number) => text.push_str(number.lookup()),
        ArgumentValue::Boolean(Boolean::True) => text.push_str("true"),
        ArgumentValue::Boolean(Boolean::False) => text.push_str("false"),
        ArgumentValue::Object(record) => {
            text.push_str(record.entity.lookup());
            text.push('{');
            push_separated(text, record.entries.iter(), |text, (key, entry)| {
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
        ArgumentValue::Wrapper(wrapper) => {
            text.push_str(wrapper.entity.lookup());
            text.push('(');
            push_argument_value_text(text, wrapper.payload.reference());
            text.push(')');
        }
        ArgumentValue::Variant(variant) => {
            text.push_str(variant.entity.lookup());
            text.push('.');
            text.push_str(variant.variant.lookup());
            if let Some(payload) = variant.payload.as_ref() {
                text.push('(');
                push_argument_value_text(text, payload);
                text.push(')');
            }
        }
    }
}

/// The path is relative to the artifact folder and has no `.ts` extension. The
/// name of the file is the hash as 16 hexadecimal digits.
pub(crate) fn record_plan_module_path(file: RecordPlanFile) -> String {
    format!(
        "{}/record_plans/{:016x}",
        record_directory(file.entity),
        file.hash
    )
}

pub(crate) fn record_plan_alias(file: RecordPlanFile) -> String {
    format!(
        "{}__record_plan__{:016x}",
        record_directory(file.entity),
        file.hash
    )
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn artifact_module(key: SelectableKey, artifact: FieldArtifact) -> String {
    format!(
        "{}/fields/{}{}/{}",
        key.entity(),
        key.selectable,
        parent_suffix(key),
        artifact.stem()
    )
}

/// The path is relative to the artifact folder.
pub(crate) fn loadable_artifact_path(key: LoadableFile, artifact: LoadableArtifact) -> String {
    format!("{}.ts", loadable_artifact_module(key, artifact))
}

/// The path is relative to the artifact folder and has no `.ts` extension.
pub(crate) fn loadable_artifact_module(key: LoadableFile, artifact: LoadableArtifact) -> String {
    format!(
        "{}/loadables/{}{}/{}",
        key.entity,
        key.selectable,
        key.arguments,
        artifact.stem()
    )
}
