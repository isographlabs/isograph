use prelude::Postfix;
use serde::Deserialize;
use zed_extension_api::settings::LspSettings;
use zed_extension_api::{self as zed, LanguageServerId, Result, Worktree, serde_json};

struct IsographExtension;

impl zed::Extension for IsographExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &Worktree,
    ) -> Result<zed::Command> {
        let command = worktree.which("isograph").ok_or_else(|| {
            "`isograph` is not on the PATH of this project's shell environment. \
             Put it there, or set `lsp.isograph.binary.path` and \
             `lsp.isograph.binary.arguments` ([\"lsp\"]) in the Zed settings."
                .to_owned()
        })?;
        let config_arguments = path_to_config(language_server_id, worktree)?
            .into_iter()
            .flat_map(|path| ["--config".to_owned(), path]);
        zed::Command {
            command,
            args: std::iter::once("lsp".to_owned())
                .chain(config_arguments)
                .collect(),
            env: Vec::new(),
        }
        .wrap_ok()
    }
}

/// The value of `lsp.isograph.settings` in the Zed settings.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct IsographSettings {
    path_to_config: Option<String>,
}

fn path_to_config(
    language_server_id: &LanguageServerId,
    worktree: &Worktree,
) -> Result<Option<String>> {
    LspSettings::for_worktree(language_server_id.as_ref(), worktree)?
        .settings
        .map(serde_json::from_value::<IsographSettings>)
        .transpose()
        .map_err(|error| format!("`lsp.isograph.settings` in the Zed settings: {error}"))?
        .and_then(|settings| settings.path_to_config)
        .wrap_ok()
}

zed::register_extension!(IsographExtension);
