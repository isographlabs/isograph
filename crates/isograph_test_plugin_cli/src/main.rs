use std::process::ExitCode;

use graphql_plugin::GraphQLPlugin;
use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::TypeScriptHostLanguage;
use isograph_test_plugin::TestPlugin;

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[&GraphQLPlugin, &TestPlugin])
}
