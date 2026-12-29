use std::process::ExitCode;

use isograph_compiler::{CompilationProfile, Plugin};
use isograph_extract_typescript::TypeScriptHostLanguage;

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

/// A plugin that does nothing.
#[derive(Debug)]
struct TestPlugin;

impl Plugin<TypeScriptHostLanguage> for TestPlugin {
    const NAME: &'static str = "test";
}

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[&TestPlugin])
}
