//! Names that artifacts use, defined once so that two files that refer to
//! the same thing use the same name.

use std::fmt;

use common_lang_types::{DiagnosticResult, EntityName, LoadableText, SelectableName, VariantName};
use intern::Lookup;
use iso_calls::{ISO_FILE, LoadableHash};
use iso_types::{ParentKey, ParentKeyKind};
use isograph_compiler::{
    ArgumentValue, ArtifactPath, CompilationProfile, FieldOwner, IsographDb, LoadablePlanKey,
    PlanVariable, ReaderBody, ReaderMatch, ReaderSelection, ReaderSelectionItem,
    ReaderSelectionSet, RecordPlanReader, SelectableKey, SelectedTarget,
};
use prelude::Postfix;
use sha2::{Digest, Sha256};

pub(crate) const RESOLVER: &str = "resolver";
pub(crate) const CONSTRUCTED_FIELD: &str = "constructedField";
pub(crate) const ITEM_CLEANUP_PAIR: &str = "ItemCleanupPair";
pub(crate) const RECORD_PLAN: &str = "recordPlan";

/// The keys of the value of an enum.
pub(crate) const VARIANT_KIND: &str = "kind";
pub(crate) const VARIANT_VALUE: &str = "value";

/// The key of the value of a struct that is a wrapper.
pub(crate) const WRAPPER_VALUE: &str = "value";

/// The steps of an execution plan.
pub(crate) const STEPS: &str = "steps";
/// A method of a constructed field.
pub(crate) const READER_SELECTION_SET: &str = "readerSelectionSet";

/// Global types of TypeScript.
pub(crate) const READONLY_ARRAY: &str = "ReadonlyArray";
pub(crate) const RECORD: &str = "Record";
pub(crate) const PROPERTY_KEY: &str = "PropertyKey";
pub(crate) const RETURN_TYPE: &str = "ReturnType";

pub(crate) const RUNTIME: &str = "@isograph/runtime";
pub(crate) const DISPOSABLE_TYPES: &str = "@isograph/disposable-types";

/// A file of the artifact folder.
#[derive(Clone, Copy, Debug)]
pub(crate) enum GeneratedFile {
    TsConfig,
    Module(GeneratedModule),
}

/// A TypeScript module of the artifact folder. Each variant is one fixed entry
/// of the root.
#[derive(Clone, Copy, Debug)]
pub(crate) enum GeneratedModule {
    Iso,
    Types,
    Entities(EntityFieldFile),
    EveryType(FieldFile),
    RecordPlans(RecordPlanHash),
    Loadables(LoadableHash),
}

/// A file of a field on an entity.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EntityFieldFile {
    entity: EntityName,
    /// The type arguments of a specialized parent, such as `Option<User>`.
    /// Empty for any other parent.
    arguments: &'static [ParentKey],
    file: FieldFile,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct FieldFile {
    field: SelectableName,
    artifact: FieldArtifact,
}

impl GeneratedFile {
    pub(crate) fn path(self) -> DiagnosticResult<ArtifactPath> {
        ArtifactPath::try_from(match self {
            Self::TsConfig => "tsconfig.json".to_owned(),
            Self::Module(module) => format!("{}.ts", module.path_without_extension()),
        })
    }
}

impl GeneratedModule {
    pub(crate) fn of_field(key: SelectableKey, artifact: FieldArtifact) -> Self {
        let file = FieldFile {
            field: key.selectable,
            artifact,
        };
        match key.entity() {
            FieldOwner::Entity(entity) => Self::Entities(EntityFieldFile {
                entity,
                arguments: specialized_arguments(key),
                file,
            }),
            FieldOwner::EveryType => Self::EveryType(file),
        }
    }

    /// The path from the artifact folder.
    pub(crate) fn path_without_extension(self) -> String {
        match self {
            Self::Iso => ISO_FILE.to_owned(),
            Self::Types => "types".to_owned(),
            Self::Entities(EntityFieldFile {
                entity,
                arguments,
                file: FieldFile { field, artifact },
            }) => format!(
                "entities/{entity}/fields/{field}{}/{}",
                arguments_suffix(arguments),
                artifact.stem()
            ),
            Self::EveryType(FieldFile { field, artifact }) => {
                format!("every_type/fields/{field}/{}", artifact.stem())
            }
            Self::RecordPlans(RecordPlanHash(hash)) => format!("record_plans/{hash:016x}"),
            Self::Loadables(hash) => hash.path_without_extension(),
        }
    }
}

/// One of the files in the folder of a field.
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

fn specialized_arguments(key: SelectableKey) -> &'static [ParentKey] {
    match key.parent().kind() {
        ParentKeyKind::General(_) | ParentKeyKind::EveryType => &[],
        ParentKeyKind::Specific(entity) => entity.arguments(),
    }
}

fn arguments_suffix(arguments: &[ParentKey]) -> impl fmt::Display {
    fmt::from_fn(|out| arguments.iter().try_for_each(|arg| encode(arg, out)))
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
        arguments_suffix(specialized_arguments(key))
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

pub(crate) fn resolver_alias(key: SelectableKey) -> String {
    field_name(key, "resolver")
}

pub(crate) fn loadable_hash(text: LoadableText) -> LoadableHash {
    LoadableHash::of(text.lookup())
}

pub(crate) fn loadable_import_name(key: LoadableHash) -> String {
    format!("loadable__{}", key.folder())
}

pub(crate) fn variant_tag(entity: EntityName, variant: VariantName) -> String {
    format!("{entity}.{variant}")
}

pub(crate) fn entity_alias(name: EntityName) -> String {
    format!("{name}__entity")
}

/// The hash of the text of a record plan's key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct RecordPlanHash(u64);

pub(crate) fn record_plan_hash<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &LoadablePlanKey,
) -> RecordPlanHash {
    // The first 8 bytes, most significant byte first.
    let hash = Sha256::digest(text_for_hash(db, key))
        .iter()
        .take(8)
        .fold(0, |hash, byte| (hash << 8) | byte.dereference().to::<u64>());
    RecordPlanHash(hash)
}

/// Each reader and each captured value of `key` on its own line. Two keys of
/// one project that are not equal have different texts. The text does not say
/// whether a field has a target, because all selections of it agree on that.
fn text_for_hash<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    key: &LoadablePlanKey,
) -> String {
    let mut text = String::new();
    key.selection.readers().iter().for_each(|reader| {
        push_reader_text(db, &mut text, reader);
        text.push('\n');
    });
    key.captured_values().iter().for_each(|value| {
        text.push_str("captured ");
        push_field_text(&mut text, value.field, value.arguments.as_slice());
        match value.reader.as_ref() {
            None | Some(RecordPlanReader::WholeRecord) => {}
            Some(RecordPlanReader::Fields(fields)) => {
                push_selection_set_text(&mut text, fields.lookup(db));
            }
            Some(RecordPlanReader::Match(matched)) => {
                push_match_text(&mut text, matched.lookup(db));
            }
        }
        text.push('\n');
    });
    text
}

fn push_reader_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    text: &mut String,
    reader: &RecordPlanReader,
) {
    match reader {
        RecordPlanReader::WholeRecord => text.push_str("whole record"),
        RecordPlanReader::Fields(fields) => push_selection_set_text(text, fields.lookup(db)),
        RecordPlanReader::Match(matched) => push_match_text(text, matched.lookup(db)),
    }
}

fn push_nested_text(
    text: &mut String,
    nested: &isograph_compiler::NestedSelectionSet<PlanVariable, (), ()>,
) {
    match nested {
        ReaderBody::Fields(fields) => push_selection_set_text(text, fields),
        ReaderBody::Match(matched) => push_match_text(text, matched),
    }
}

fn push_match_text(text: &mut String, matched: &ReaderMatch<PlanVariable, (), ()>) {
    text.push_str("match ");
    text.push_str(matched.entity.lookup());
    text.push('{');
    push_separated(text, matched.arms.iter(), |text, (variant, body)| {
        text.push_str(variant.lookup());
        text.push(':');
        push_nested_text(text, body);
    });
    text.push('}');
}

fn push_selection_set_text(
    text: &mut String,
    selection_set: &ReaderSelectionSet<PlanVariable, (), ()>,
) {
    text.push('{');
    push_separated(text, selection_set.0.iter(), |text, (alias, item)| {
        match item {
            ReaderSelectionItem::Field(selection)
                if alias.lookup() == selection.name.selectable.lookup() => {}
            _ => {
                text.push_str(alias.lookup());
                text.push(':');
            }
        }
        push_item_text(text, item);
    });
    text.push('}');
}

fn push_item_text(text: &mut String, item: &ReaderSelectionItem<PlanVariable, (), ()>) {
    match item {
        ReaderSelectionItem::Variant(variant) => {
            text.push_str("as ");
            text.push_str(variant_tag(variant.entity, variant.variant).as_str());
            push_selection_set_text(text, variant.selection_set.reference());
        }
        ReaderSelectionItem::SelectionSet(set) => push_selection_set_text(text, set),
        ReaderSelectionItem::Loadable(loadable) => {
            text.push_str("loadable ");
            text.push_str(loadable.parameters.len().to_string().as_str());
            text.push('(');
            push_separated(
                text,
                loadable.captured.iter().map(|variable| variable.outside),
                push_variable_text,
            );
            text.push_str(") ");
            push_item_text(text, loadable.selection.reference());
        }
        ReaderSelectionItem::Field(selection) => push_selection_text(text, selection),
    }
}

fn push_field_text(
    text: &mut String,
    key: SelectableKey,
    arguments: &[ArgumentValue<PlanVariable>],
) {
    let name = format!(
        "{}.{}{}",
        key.entity(),
        key.selectable,
        arguments_suffix(specialized_arguments(key))
    );
    text.push_str(name.as_str());
    if !arguments.is_empty() {
        text.push('(');
        push_separated(text, arguments.iter(), push_argument_value_text);
        text.push(')');
    }
}

fn push_selection_text(text: &mut String, selection: &ReaderSelection<PlanVariable, (), ()>) {
    push_field_text(text, selection.name, selection.arguments.as_slice());
    match selection.target.reference() {
        SelectedTarget::Opaque | SelectedTarget::WholeRecord(()) => {}
        SelectedTarget::Body(body) => push_nested_text(text, body),
    }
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

fn push_variable_text(text: &mut String, variable: PlanVariable) {
    text.push('$');
    text.push_str(variable.0.to_string().as_str());
}

fn push_argument_value_text(text: &mut String, value: &ArgumentValue<PlanVariable>) {
    match value {
        ArgumentValue::Variable(variable) => push_variable_text(text, variable.dereference()),
        ArgumentValue::String(string) => {
            text.push('"');
            text.extend(string.lookup().escape_debug());
            text.push('"');
        }
        ArgumentValue::Number(number) => text.push_str(number.text().lookup()),
        ArgumentValue::Boolean(boolean) => text.push_str(boolean.into_str()),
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

pub(crate) fn record_plan_alias(hash: RecordPlanHash) -> String {
    format!("record_plan__{:016x}", hash.0)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use isograph_compiler::loadable_text;

    use super::{GeneratedFile, GeneratedModule, loadable_hash};

    #[test]
    fn the_folder_of_a_loadable_is_the_hash_of_its_text() {
        let folders = serde_json::from_str::<BTreeMap<String, String>>(include_str!(
            "../tests/fixtures/loadable_folders.json"
        ))
        .expect("the fixture maps texts to folders");
        for (text, folder) in folders {
            let file = GeneratedFile::Module(GeneratedModule::Loadables(loadable_hash(
                loadable_text(text.as_str()),
            )));
            assert_eq!(
                file.path().expect("the path has no empty segment").as_str(),
                format!("loadables/{folder}/loadable.ts"),
                "{text:?}"
            );
        }
    }
}
