use std::process::ExitCode;

use common_lang_types::{LibraryName, Plugin};
use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::TypeScriptHostLanguage;

struct TypeScriptGraphQL;

impl CompilationProfile for TypeScriptGraphQL {
    type HostLanguage = TypeScriptHostLanguage;
}

const JSON: Plugin = json_plugin::plugin(LibraryName("@isograph/json"));

fn main() -> ExitCode {
    isograph_cli::run::<TypeScriptGraphQL>(&[JSON])
}
