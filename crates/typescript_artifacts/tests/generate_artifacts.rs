//! Generates the artifacts of projects written as source text, with the TypeScript host.

use common_lang_types::RelativePathToArtifactFolder;
use intern::string_key::Intern;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, CompilerConfig, FileMembership, HostLanguage,
    IncludeFile, IsographDb,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;

struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

const CLIENT: ClientId = ClientId(1);

const SOURCE_FILE: FileMembership = FileMembership {
    source_file: IncludeFile::Include,
};

/// A database whose disk files are `files`, pairs of path and contents, and that has no
/// config.
fn sources(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    for (path, contents) in files {
        db.insert_disk_file(
            path.intern().to(),
            SOURCE_FILE,
            contents.dereference().to_owned(),
        );
    }
    db
}

/// `sources(files)` with the artifact folder `src/__isograph`.
fn project(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = sources(files);
    db.set(CompilerConfig {
        source_files: "src/**".to_owned().wrap_vec(),
        artifact_folder: "src/__isograph"
            .intern()
            .to::<RelativePathToArtifactFolder>()
            .wrap_some(),
    });
    db
}

fn generated(files: &[(&str, &str)]) -> Vec<(ArtifactPath, String)> {
    let db = project(files);
    TypeScriptHostLanguage::generate_artifacts(db.reference(), CLIENT)
        .expect("the test's project prints")
        .into_iter()
        .cloned()
        .collect()
}

fn text_at<'a>(artifacts: &'a [(ArtifactPath, String)], path: &str) -> &'a str {
    artifacts
        .iter()
        .find(|(artifact_path, _)| artifact_path.0 == path)
        .map(|(_, text)| text.as_str())
        .expect("the test generated this artifact")
}

#[test]
fn tsconfig_json_is_upstreams_text_with_a_trailing_newline() {
    let artifacts = generated(&[]);
    assert_eq!(
        text_at(artifacts.as_slice(), "tsconfig.json"),
        "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n"
    );
}
