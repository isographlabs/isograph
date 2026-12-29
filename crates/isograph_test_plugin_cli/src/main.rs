use std::path::PathBuf;
use std::process::ExitCode;

use common_lang_types::SelectableName;
use intern::string_key::Intern;
use isograph_compiler::{
    ClientId, CompilationProfile, Field, FieldOwner, IsographDb, Plugin, root_type, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use serde::Deserialize;
use typescript_artifacts::TypeScriptArtifact;

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

/// Defines the field `Root.silly to String`.
#[derive(Debug)]
struct TestPlugin;

#[derive(Deserialize)]
struct TestConfig {}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = TestConfig;

    fn files(_: &TestConfig) -> Vec<PathBuf> {
        Vec::new()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        _: FieldOwner,
        name: SelectableName,
    ) -> Option<Field<TypeScriptHostLanguage>> {
        (name == "silly").to_option().map(|()| Field {
            parent: root_type(),
            target: string_type().wrap_some(),
            function: TypeScriptArtifact {
                name: name.unchecked_conversion(),
                contents: "import { applyDirectly } from '@isograph/runtime';\n\nexport const silly = () => applyDirectly('silly');\n".to_owned(),
            },
        })
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        _: &TestConfig,
        owner: FieldOwner,
    ) -> Vec<SelectableName> {
        if owner == FieldOwner::from(root_type().reference()) {
            "silly".intern().to::<SelectableName>().wrap_vec()
        } else {
            Vec::new()
        }
    }
}

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[&TestPlugin])
}
