use std::process::ExitCode;

use common_lang_types::Diagnostic;
use isograph_compiler::CompilationProfile;
use prelude::Postfix;

use crate::ConfigFlag;
use crate::compile::{CompilerErrorReport, ProjectErrorsError, generate_artifacts, project_errors};
use crate::discover::{self, DiscoverError};
use crate::event::{DiskChanged, DiskFileChanged, InternalEvent, Presence};
use crate::state::{IsographState, ProjectConfig, ProjectConfigError, handle};
use crate::watch::{self, ReadFileError};
use crate::write_artifacts::{
    ReadArtifactError, WriteArtifactsError, try_read_artifact_files, write_artifacts,
};

#[derive(Debug, thiserror::Error)]
enum BatchCompileError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("the config path has no parent directory")]
    NoConfigDirectory,
    #[error("{0}")]
    Config(#[from] ProjectConfigError),
    #[error("{0}")]
    Read(#[from] ReadFileError),
    #[error("{0}")]
    Project(#[from] ProjectErrorsError),
    #[error("{}", .0.0.message)]
    Generate(Diagnostic),
    #[error("{0}")]
    ReadArtifact(#[from] ReadArtifactError),
    #[error("{0}")]
    Write(#[from] WriteArtifactsError),
}

#[expect(clippy::print_stderr)]
pub(crate) fn run<TProfile: CompilationProfile>(id: &ConfigFlag) -> ExitCode {
    match compile_and_write::<TProfile>(id) {
        Ok(reports) if reports.is_empty() => ExitCode::SUCCESS,
        Ok(reports) => {
            reports.iter().for_each(print_report);
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

#[expect(clippy::print_stderr)]
fn print_report(report: &CompilerErrorReport) {
    let start = report.range.start;
    eprintln!(
        "{}:{}:{}: {}",
        report.path.display(),
        start.line + 1,
        start.character + 1,
        report.message,
    );
}

fn compile_and_write<TProfile: CompilationProfile>(
    id: &ConfigFlag,
) -> Result<Vec<CompilerErrorReport>, BatchCompileError> {
    let mut state = read_project::<TProfile>(id)?;
    let reports = project_errors(state.compile_input().reference())?;
    if reports.is_empty() {
        if let Some(folder) = state.artifact_folder.as_ref() {
            state.artifact_files = try_read_artifact_files(folder)?;
        }
        if let Some(effect) = generate_artifacts(&mut state).map_err(BatchCompileError::Generate)? {
            write_artifacts(effect)?;
        }
    }
    reports.wrap_ok()
}

fn read_project<TProfile: CompilationProfile>(
    id: &ConfigFlag,
) -> Result<IsographState<TProfile>, BatchCompileError> {
    let path = discover::config_path(id.config.as_deref())?;
    let config = discover::load_config(path.reference()).map_err(DiscoverError::Load)?;
    let directory = path.parent().ok_or(BatchCompileError::NoConfigDirectory)?;
    let project = ProjectConfig::new(directory, config)?;
    let globs = project.globs.clone();
    let mut state = IsographState::<TProfile>::from_config(project);
    watch::scan::<TProfile>(path.reference(), directory, globs.reference()).try_for_each(
        |result| {
            let (path, contents) = result?;
            let change = DiskChanged::File(DiskFileChanged {
                path,
                presence: Presence::Present(contents),
            });
            handle(&mut state, InternalEvent::DiskChanged(change).to());
            ().wrap_ok::<ReadFileError>()
        },
    )?;
    state.wrap_ok()
}
