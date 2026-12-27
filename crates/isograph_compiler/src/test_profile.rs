use std::path::{Path, PathBuf};

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, EntityName, LibraryName,
    LoadableText, Plugin, PluginName, PluginPath, ProvidedDeclarations, ProvidedEntity,
    ProvidedEntityBody, ProvidedStruct, RelativePathToSourceFile, SelectableName,
    relative_path_from_absolute_and_working_directory,
};
use intern::string_key::Intern;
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
use crate::{ArtifactPath, ClientId, FileSpan, IsoLiteralStartIndex, IsographDb, LiteralSpan};

pub(crate) struct TestHostLanguage;

impl HostLanguage for TestHostLanguage {
    type LiteralContext = ();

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

/// The value under its key is the list of its files. It provides an empty
/// struct for each name in these files.
pub(crate) const FILES: Plugin = Plugin {
    name: PluginName("files"),
    library: LibraryName("files"),
    files: |config| {
        let paths = Vec::<String>::deserialize(config)
            .map_err(|error| Diagnostic::new(error.to_string(), ()))?;
        paths
            .into_iter()
            .map(PluginPath)
            .collect::<Vec<_>>()
            .wrap_ok()
    },
    declarations: |_, files, _| ProvidedDeclarations {
        entities: files
            .iter()
            .flat_map(|file| file.contents.split_whitespace())
            .map(empty_struct)
            .collect(),
        ..Default::default()
    },
};

pub(crate) fn empty_struct(name: &str) -> ProvidedEntity {
    ProvidedEntity {
        name: name.intern().to(),
        body: ProvidedEntityBody::Struct(ProvidedStruct::default()),
        description: None,
    }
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
    db.set(config_directory());
    for (path, contents) in files {
        db.insert_disk_file(source_path(path), contents.dereference().to_owned());
    }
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
