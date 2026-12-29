use std::process::ExitCode;

use common_lang_types::SelectableName;
use intern::string_key::Intern;
use isograph_compiler::{CompilationProfile, Field, FieldOwner, Plugin, root_type};
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;
use serde::Deserialize;
use typescript_artifacts::TypeScriptArtifact;

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

/// Defines the field `Root.silly`.
#[derive(Debug)]
struct TestPlugin;

#[derive(Deserialize)]
struct TestConfig {}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = TestConfig;

    fn field(
        _: &TestConfig,
        _: FieldOwner,
        name: SelectableName,
    ) -> Option<Field<TypeScriptHostLanguage>> {
        (name == "silly").to_option().map(|()| Field {
            parent: root_type(),
            function: TypeScriptArtifact {
                name: name.unchecked_conversion(),
                contents: "export const silly = () => 'silly';\n".to_owned(),
            },
        })
    }

    fn field_names(_: &TestConfig, owner: FieldOwner) -> Vec<SelectableName> {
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
