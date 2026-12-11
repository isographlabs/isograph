//! The isograph binary: TypeScript host, React artifacts.

use std::process::ExitCode;

use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::TypeScriptHostLanguage;

struct TypeScriptGraphQL;

impl CompilationProfile for TypeScriptGraphQL {
    type HostLanguage = TypeScriptHostLanguage;
}

fn main() -> ExitCode {
    isograph_cli::run::<TypeScriptGraphQL>()
}
