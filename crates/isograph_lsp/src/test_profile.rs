use std::path::PathBuf;

use common_lang_types::{
    AbsolutePath, CurrentWorkingDirectory, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_compiler::{ClientId, CompilationProfile, IsographDb};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;

use crate::hover_for_position;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

pub(crate) fn client() -> ClientId {
    ClientId(1)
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

pub(crate) fn hover_text(
    db: &IsographDb<TestProfile>,
    file: &str,
    position: lsp_types::Position,
) -> Option<String> {
    let hover = hover_for_position(db, client(), source_path(file), position, |_| None)?;
    match hover.contents {
        lsp_types::HoverContents::Markup(markup) => markup.value.wrap_some(),
        contents => panic!("expected markup contents, got {contents:?}"),
    }
}

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    db.set(config_directory());
    for (file, contents) in files {
        db.insert_disk_file(source_path(file), contents.dereference().to_owned());
    }
    db
}
