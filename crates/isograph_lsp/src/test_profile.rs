use std::path::PathBuf;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, DefinitionLocation, FileSpan, Plugin, PluginName,
    ProvidedDeclaration, ProvidedDeclarations, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_compiler::{CompilationProfile, IsographDb};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;
use span::Span;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

/// What the plugin of `PluginTestProfile` provides. A literal declares `Pet`.
const SHAPES: [&str; 5] = [
    "struct Shape { name: String, owner: Pet }",
    "enum Kind { Round, Square(Shape) }",
    "field Root.shape to Shape",
    "field Shape.kind to Kind",
    "struct Stack<Item>(List<Item>)",
];

/// The location of the declaration at `index` in the file of the plugin.
pub(crate) fn location_in_shapes(index: usize) -> DefinitionLocation {
    DefinitionLocation {
        path: source_path("shapes.txt"),
        span: FileSpan(Span::from_usize(index, index + 1)),
    }
}

pub(crate) struct PluginTestProfile;

impl CompilationProfile for PluginTestProfile {
    type HostLanguage = TypeScriptHostLanguage;

    const PLUGINS: &'static [Plugin] = &[Plugin {
        name: PluginName("shapes"),
        declarations: |_| provide(SHAPES.as_slice()),
    }];
}

/// Each name of the text at an index has the location `location_in_shapes` of
/// the index.
pub(crate) fn provide(texts: &[&str]) -> ProvidedDeclarations {
    let declarations = texts.iter().enumerate().map(|(index, text)| {
        let mut declaration = ProvidedDeclaration::new(location_in_shapes(index));
        declaration.push(text);
        declaration
    });
    (declarations.collect(), Vec::new())
}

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
    db_of_profile(files)
}

pub(crate) fn db_of_profile<TProfile: CompilationProfile>(
    files: &[(&str, &str)],
) -> IsographDb<TProfile> {
    let mut db = IsographDb::<TProfile>::default();
    db.set(config_directory());
    for (file, contents) in files {
        db.insert_disk_file(source_path(file), contents.dereference().to_owned());
    }
    db
}
