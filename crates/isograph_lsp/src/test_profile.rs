use std::path::PathBuf;

use common_lang_types::{AbsolutePath, CurrentWorkingDirectory};
use intern::string_key::Intern;
use isograph_compiler::{CompilationProfile, IsographDb};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

pub(crate) fn config_directory() -> CurrentWorkingDirectory {
    let directory =
        AbsolutePath::try_from(PathBuf::from("/tmp/proj")).expect("the test path is absolute");
    CurrentWorkingDirectory::try_from(directory.reference()).expect("the test path is UTF-8")
}

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    db.set(config_directory());
    for (file, contents) in files {
        db.insert_disk_file(file.intern().to(), contents.dereference().to_owned());
    }
    db
}
