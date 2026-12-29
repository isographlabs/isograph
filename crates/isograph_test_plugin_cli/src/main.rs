use std::process::ExitCode;

use isograph_compiler::{CompilationProfile, Plugin};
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
}

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[&TestPlugin])
}
