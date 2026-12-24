use std::process::ExitCode;

use crate::ConfigFlag;
use crate::discover;

#[expect(clippy::print_stdout, clippy::print_stderr)]
pub(crate) fn run(id: &ConfigFlag) -> ExitCode {
    match discover::config_path(id.config.as_deref()) {
        Ok(config) => {
            println!("{}", config.path().as_path().display());
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
