use std::process::ExitCode;

use common_lang_types::Plugin;
use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::{NpmPackage, TypeScriptHostLanguage};

struct TypeScript;

impl CompilationProfile for TypeScript {
    type HostLanguage = TypeScriptHostLanguage;
}

const GRAPHQL: Plugin<NpmPackage> = graphql_plugin::plugin(NpmPackage("@isograph/graphql"));

fn main() -> ExitCode {
    isograph_cli::run::<TypeScript>(&[GRAPHQL])
}
