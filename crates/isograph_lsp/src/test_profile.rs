use intern::string_key::Intern;
use isograph_compiler::{CompilationProfile, IsographDb};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    for (file, contents) in files {
        db.insert_disk_file(file.intern().to(), contents.dereference().to_owned());
    }
    db
}
