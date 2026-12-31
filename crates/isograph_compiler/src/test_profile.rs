use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, EntityName, LoadableText,
    RelativePathToSourceFile, SelectableName, ValueKeyName, VariableName,
    relative_path_from_absolute_and_working_directory,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{EntityType, IsoType};
use iso_value_check::{ArgumentValue, finite_number};
use isograph_parser::NumberValue;
use pico::Database;
use prelude::Postfix;
use serde::Deserialize;
use span::Span;

use crate::host_language::{
    CompilationProfile, ExtractedIsoLiterals, HostLanguage, IncludeFile, IsoLiteral,
    IsoLiteralExtraction,
};
use crate::validation::SelectableKey;
use crate::{
    Addition, ArtifactPath, ClientId, ConfigFile, ConfigText, DisposableDirectiveSet,
    EmptyDirectiveSet, Entity, Field, FieldOwner, FieldParameter, FileSpan, IsoLiteralStartIndex,
    IsographDb, LiteralSpan, LoadablePlanKey, ParameterSource, Plugin, PluginFile, PluginName,
    SelectableDeclarationDirectiveSet, Struct, WithFiles,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TestHostLanguage;

impl HostLanguage for TestHostLanguage {
    type LiteralContext = ();
    type Artifact = String;

    const MARKDOWN_LANGUAGE: &'static str = "test";

    /// Extracts the text between each `` iso(` `` and the next `` ` ``.
    fn extract_iso_literals_from_text(_path: &Path, contents: &str) -> ExtractedIsoLiterals<Self> {
        const OPEN: &str = "iso(`";
        let literals = contents
            .match_indices(OPEN)
            .filter_map(|(open, _)| {
                let start = open + OPEN.len();
                let length = contents[start..].find('`')?;
                IsoLiteralExtraction {
                    literal: IsoLiteral {
                        iso_literal_text: contents[start..start + length].to_owned(),
                        context: ().wrap_some(),
                    },
                    iso_literal_start_index: IsoLiteralStartIndex(start),
                }
                .wrap_some()
            })
            .collect();
        (literals, Vec::new())
    }

    fn extract_iso_literals_for_formatting(
        path: &Path,
        contents: &str,
    ) -> Result<Vec<crate::FileSpan>, Diagnostic<crate::FileSpan>> {
        Self::extract_iso_literals_from_text(path, contents)
            .0
            .iter()
            .map(IsoLiteralExtraction::span)
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn should_include_source_file(_relative_path: &Path) -> IncludeFile {
        IncludeFile::Include
    }

    fn new_field(_field: crate::EntityNameAndSelectableName, _declaration: &str) -> String {
        String::new()
    }

    fn literal_errors(
        _literal: &IsoLiteral<Self::LiteralContext>,
        _parsed: &isograph_parser::ParsedIsoLiteral,
    ) -> Vec<Diagnostic<LiteralSpan>> {
        Vec::new()
    }

    fn generate_artifacts<TProfile: CompilationProfile<HostLanguage = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
    ) -> DiagnosticResult<Vec<&(ArtifactPath, String)>> {
        Vec::new().wrap_ok()
    }

    fn loadable_function_type<TProfile: CompilationProfile<HostLanguage = Self>>(
        _db: &IsographDb<TProfile>,
        _client: ClientId,
        _text: LoadableText,
        _of_steps: &BTreeSet<(VariableName, IsoType, PluginName)>,
    ) -> DiagnosticResult<String> {
        String::new().wrap_ok()
    }

    fn loadable_path(_text: LoadableText) -> DiagnosticResult<ArtifactPath> {
        ArtifactPath::try_from("loadable".to_owned())?.wrap_ok()
    }
}

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TestHostLanguage;
}

/// The iso literals of a project about presidents. `HomePage` and `Header`
/// both select `featuredPresident`, each with a selection set of its own.
pub(crate) const DEMO: &str = "
    iso(`entity President`) iso(`entity Int`)
    iso(`entity Name`)
    iso(`field Root.featuredPresident to President @disposable`)
    iso(`field President.name to Name`)
    iso(`field Name.asString to String`)
    iso(`field String.uppercase to String`)
    iso(`field President.yearsInOffice to String`)
    iso(`field President.number to Int`)
    iso(`field President.predecessor to President @disposable { number }`)
    iso(`field President.othersOnMountRushmore to President @disposable`)
    iso(`field Root.Header @disposable {
        featuredPresident { name { asString { uppercase } }, yearsInOffice }
    }`)
    iso(`field Root.HomePage {
        Header,
        featuredPresident { name, predecessor { name }, othersOnMountRushmore { name } }
    }`)
";

/// The loadable of the project of [`DEMO`].
pub(crate) const DEMO_LOADABLE: &str = "iso(`fn() => HomePage`)";

pub(crate) const CLIENT: ClientId = ClientId(1);

pub(crate) fn config_directory() -> CurrentWorkingDirectory {
    let directory =
        AbsolutePath::try_from(PathBuf::from("/tmp/proj")).expect("the test path is absolute");
    CurrentWorkingDirectory::try_from(directory.reference()).expect("the test path is UTF-8")
}

pub(crate) fn source_path(path: &str) -> RelativePathToSourceFile {
    let directory = config_directory();
    let path =
        AbsolutePath::try_from(directory.as_path().join(path)).expect("the test path is absolute");
    relative_path_from_absolute_and_working_directory(directory, path.reference())
        .expect("the test path is UTF-8")
}

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    set_files(&mut db, files);
    db
}

fn set_files(db: &mut IsographDb<TestProfile>, files: &[(&str, &str)]) {
    db.set(config_directory());
    for (path, contents) in files {
        db.insert_disk_file(source_path(path), contents.dereference().to_owned());
    }
}

/// The parent and the header of each field of the plugin. The header has the
/// name, the type parameters, the parameters, the target and the directive, as
/// in `silly<U>(x: String, y: Number @global) to U @disposable`. The types `T`
/// and `U` are type parameters. Another type is an entity with at most one type
/// argument.
/// The second text can also define the first one as an entity, as in
/// `struct name: String`, `struct(name) name: String` for `@id` on `name`, and
/// `enum Happy, Hungry: Food`.
///
/// The second text can also be an error, as in `error: No pet.`. The first one
/// is then an entity, a field such as `Root.silly`, `entity_names`,
/// `Root.field_names`, or `additions`. The name is in no list if the text
/// starts with `unlisted error: `.
#[derive(Deserialize)]
pub(crate) struct TestFields(Vec<(String, String)>);

fn test_field((parent, header): &(String, String)) -> (SelectableName, Field) {
    let (header, directive_set) = header.strip_suffix(" @disposable").map_or(
        (
            header.as_str(),
            SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
        ),
        |header| {
            let disposable = DisposableDirectiveSet::default();
            (
                header,
                SelectableDeclarationDirectiveSet::Disposable(disposable),
            )
        },
    );
    let (header, target) = header
        .split_once(" to ")
        .map_or((header, None), |(header, target)| {
            (header, target.wrap_some())
        });
    let (name, parameters) = header.split_once('(').unwrap_or((header, ")"));
    let (name, type_parameters) = name.split_once('<').unwrap_or((name, ">"));
    let type_parameters = type_parameters.trim_end_matches('>').split_terminator(", ");
    let parameters = parameters.trim_end_matches(')').split_terminator(", ");
    let parameters = parameters.map(|parameter| {
        let (name, type_) = parameter
            .split_once(": ")
            .expect("a parameter of a test has a type");
        let (type_, source) = type_
            .strip_suffix(" @global")
            .map_or((type_, ParameterSource::Caller), |type_| {
                (type_, ParameterSource::Global)
            });
        FieldParameter {
            name: name.intern().to(),
            type_: parent_type(type_),
            source,
        }
    });
    let field = Field {
        description: None,
        parent: parent_type(parent),
        type_parameters: type_parameters.map(|name| name.intern().to()).collect(),
        parameters: parameters.collect(),
        target: target.map(parent_type),
        directive_set,
        function: PluginFile::<TestHostLanguage>::named(name, String::new()).export(name),
    };
    (name.intern().to(), field)
}

fn test_entity(text: &str) -> Option<Entity> {
    if let Some(variants) = text.strip_prefix("enum ") {
        let variants = variants.split(", ").map(|variant| {
            let (name, payload) = variant
                .split_once(": ")
                .map_or((variant, None), |(name, type_)| {
                    (name, parent_type(type_).wrap_some())
                });
            (name.intern().to(), payload)
        });
        return Entity::Enum(variants.collect()).wrap_some();
    }
    let (id, members) = text.strip_prefix("struct")?.split_once(' ')?;
    let id = id.strip_prefix('(').and_then(|id| id.strip_suffix(')'));
    let members = members.split(", ").map(|member| {
        let (name, type_) = member.split_once(": ").expect("each member has a type");
        (name.intern().to(), parent_type(type_))
    });
    let mut members = members.collect::<BTreeMap<ValueKeyName, _>>();
    let id = id.and_then(|id| members.remove_entry(&id.intern().to()));
    Entity::Struct(Struct { id, members }).wrap_some()
}

/// Fails if the config has an error for `key`.
fn check_for_error(TestFields(definitions): &TestFields, key: &str) -> DiagnosticResult<()> {
    let mut texts = definitions.iter().filter(|(name, _)| name == key);
    match texts.find_map(|(_, text)| text.split_once("error: ")) {
        Some((_, message)) => Diagnostic::new(message, None).wrap_err(),
        None => ().wrap_ok(),
    }
}

/// The keys with an error whose names are in a list.
fn listed_errors(TestFields(definitions): &TestFields) -> impl Iterator<Item = &str> {
    let errors = definitions.iter();
    errors.filter_map(|(key, text)| {
        text.starts_with("error: ")
            .to_option()
            .map(|()| key.as_str())
    })
}

fn entities(TestFields(definitions): &TestFields) -> impl Iterator<Item = (EntityName, Entity)> {
    definitions
        .iter()
        .filter_map(|(name, text)| (name.intern().to(), test_entity(text)?).wrap_some())
}

fn fields_on(
    TestFields(definitions): &TestFields,
    owner: FieldOwner,
) -> impl Iterator<Item = (SelectableName, Field)> {
    definitions
        .iter()
        .filter(|(_, text)| test_entity(text).is_none() && !text.contains("error: "))
        .map(test_field)
        .filter(move |(_, field)| FieldOwner::from(field.parent.reference()) == owner)
}

fn parent_type(text: &str) -> IsoType {
    if matches!(text, "T" | "U") {
        return IsoType::Parameter(text.intern().to());
    }
    let (entity, arguments) = text
        .trim_end_matches('>')
        .split_once('<')
        .map_or((text, Vec::new()), |(entity, argument)| {
            (entity, parent_type(argument).wrap_vec())
        });
    IsoType::Entity(EntityType::new(entity.intern().to(), arguments))
}

thread_local! {
    /// How often this thread asked a `TestPlugin` about a field.
    pub(crate) static PLUGIN_LOOKUPS: Cell<usize> = const { Cell::new(0) };
}

/// The plugin `a`, or the plugin `b`.
#[derive(Debug)]
struct TestPlugin<const IS_B: bool>;

impl<const IS_B: bool> Plugin<TestHostLanguage> for TestPlugin<IS_B> {
    const NAME: &'static str = if IS_B { "b" } else { "a" };

    type Config = TestFields;

    fn files(_: &TestFields) -> DiagnosticResult<Vec<PathBuf>> {
        Vec::new().wrap_ok()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &TestFields,
        owner: FieldOwner,
        name: SelectableName,
    ) -> DiagnosticResult<Option<WithFiles<Field, TestHostLanguage>>> {
        PLUGIN_LOOKUPS.set(PLUGIN_LOOKUPS.get() + 1);
        check_for_error(config, format!("{owner}.{name}").as_str())?;
        fields_on(config, owner)
            .find(|(other, _)| *other == name)
            .map(|(_, value)| WithFiles {
                value,
                files: Vec::new(),
            })
            .wrap_ok()
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &TestFields,
        owner: FieldOwner,
    ) -> DiagnosticResult<Vec<SelectableName>> {
        let prefix = format!("{owner}.");
        check_for_error(config, format!("{prefix}field_names").as_str())?;
        let errors = listed_errors(config).filter_map(|key| key.strip_prefix(prefix.as_str()));
        fields_on(config, owner)
            .map(|(name, _)| name)
            .chain(errors.map(|name| name.intern().to()))
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn entity<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &TestFields,
        name: EntityName,
    ) -> DiagnosticResult<Option<WithFiles<Entity, TestHostLanguage>>> {
        check_for_error(config, name.lookup())?;
        entities(config)
            .find(|(other, _)| *other == name)
            .map(|(_, value)| WithFiles {
                value,
                files: Vec::new(),
            })
            .wrap_ok()
    }

    fn entity_names<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &TestFields,
    ) -> DiagnosticResult<Vec<EntityName>> {
        check_for_error(config, "entity_names")?;
        let errors = listed_errors(config).filter(|key| !key.contains('.'));
        entities(config)
            .map(|(name, _)| name)
            .chain(errors.map(|name| name.intern().to()))
            .collect::<Vec<_>>()
            .wrap_ok()
    }

    fn additions<TProfile: CompilationProfile<HostLanguage = TestHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        config: &TestFields,
        _: &LoadablePlanKey,
    ) -> DiagnosticResult<WithFiles<Vec<Addition>, TestHostLanguage>> {
        check_for_error(config, "additions")?;
        WithFiles {
            value: Vec::new(),
            files: Vec::new(),
        }
        .wrap_ok()
    }
}

/// The compiler has the plugins `a` and `b`. The value of each is a
/// `TestFields`.
pub(crate) fn db_with_plugins(config: &str, files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::new(&[&TestPlugin::<false>, &TestPlugin::<true>]);
    set_files(&mut db, files);
    db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
    db
}

pub(crate) fn key(entity: &str, selectable: &str) -> SelectableKey {
    SelectableKey::bare(
        entity.intern().to::<EntityName>(),
        selectable.intern().to::<SelectableName>(),
    )
}

/// Splits `marked` into the text without `^` and the span of each text
/// between two `^`.
pub(crate) fn unmarked(marked: &str) -> (String, Vec<FileSpan>) {
    let mut text = String::new();
    let mut spans = Vec::new();
    marked.split('^').enumerate().for_each(|(index, part)| {
        let start = text.len();
        text.push_str(part);
        if index % 2 == 1 {
            spans.push(FileSpan(Span::from_usize(start, text.len())));
        }
    });
    (text, spans)
}

/// Each literal in a call of `iso`, one on each line.
pub(crate) fn file(literals: &[&str]) -> String {
    literals.iter().fold(String::new(), |text, literal| {
        text + "iso(`" + literal + "`)\n"
    })
}

pub(crate) fn number<TVariable>(text: &str) -> ArgumentValue<TVariable> {
    finite_number(NumberValue(text.intern().to()))
        .map(ArgumentValue::Number)
        .expect("the test writes a finite number")
}
