use std::process::ExitCode;

use common_lang_types::SelectableName;
use isograph_compiler::{CompilationProfile, Field, FieldOwner, Plugin};
use isograph_extract_typescript::TypeScriptHostLanguage;
use serde::Deserialize;

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

/// A plugin that does nothing.
#[derive(Debug)]
struct TestPlugin;

#[derive(Deserialize)]
struct TestConfig {}

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";

    type Config = TestConfig;

    fn field(_: &TestConfig, _: FieldOwner, _: SelectableName) -> Option<Field> {
        None
    }

    fn field_names(_: &TestConfig, _: FieldOwner) -> Vec<SelectableName> {
        Vec::new()
    }
}

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[&TestPlugin])
}
