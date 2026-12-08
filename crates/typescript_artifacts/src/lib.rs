//! TypeScript artifacts: the modules the compiler writes, and their printing as TypeScript.

mod custom_scalar;
mod format;
mod iso;
mod module;
mod swc;

use dprint_plugin_typescript::configuration::Configuration;
use isograph_compiler::ArtifactPath;
use prelude::Postfix;

pub use custom_scalar::{ModuleSpecifier, TypeScriptCustomScalarType};
pub use format::ArtifactFormatError;

use crate::module::TypeScriptModule;

const TSCONFIG_JSON: &str = "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n";

/// The path and text of every artifact: `iso.ts`, then `tsconfig.json`.
pub fn generate_artifacts() -> Result<Vec<(ArtifactPath, String)>, Box<ArtifactFormatError>> {
    vec![
        printed(format::configuration().reference(), iso::iso_module())?,
        (
            ArtifactPath("tsconfig.json".to_owned()),
            TSCONFIG_JSON.to_owned(),
        ),
    ]
    .wrap_ok()
}

/// The path of `module` and its text, printed by swc and formatted by dprint.
fn printed(
    configuration: &Configuration,
    module: TypeScriptModule,
) -> Result<(ArtifactPath, String), Box<ArtifactFormatError>> {
    let text = format::formatted(
        configuration,
        module.path.reference(),
        swc::print(module.reference()),
    )?;
    (module.path, text).wrap_ok()
}

#[cfg(test)]
mod tests {
    use super::generate_artifacts;

    fn text_at<'a>(
        artifacts: &'a [(isograph_compiler::ArtifactPath, String)],
        path: &str,
    ) -> &'a str {
        artifacts
            .iter()
            .find(|(artifact_path, _)| artifact_path.0 == path)
            .map(|(_, text)| text.as_str())
            .expect("the test generated this artifact")
    }

    #[test]
    fn tsconfig_json_is_upstreams_text_with_a_trailing_newline() {
        let artifacts = generate_artifacts().expect("iso.ts prints");
        assert_eq!(
            text_at(artifacts.as_slice(), "tsconfig.json"),
            "{\n    \"compilerOptions\": {\n        \"noUnusedLocals\": false,\n        \"noUnusedParameters\": false,\n        \"jsx\": \"preserve\",\n        \"esModuleInterop\": true\n    }\n}\n"
        );
    }
}
