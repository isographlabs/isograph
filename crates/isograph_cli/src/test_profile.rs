use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::TypeScriptHostLanguage;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}
