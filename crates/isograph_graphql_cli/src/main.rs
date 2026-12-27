use std::process::ExitCode;

use common_lang_types::{LibraryName, Plugin};
use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::TypeScriptHostLanguage;

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

const GRAPHQL: Plugin = graphql_plugin::plugin(LibraryName("@isograph/graphql"));

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[GRAPHQL])
}
