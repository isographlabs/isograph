use intern::string_key::Intern;
use isograph_compiler::{CompilationProfile, FileMembership, IncludeFile, IsographDb};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

pub(crate) const SOURCE_FILE: FileMembership = FileMembership {
    source_file: IncludeFile::Include,
};

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    for (file, contents) in files {
        db.insert_disk_file(
            file.intern().to(),
            SOURCE_FILE,
            contents.dereference().to_owned(),
        );
    }
    db
}
