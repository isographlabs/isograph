use colored::Colorize;
use common_lang_types::{
    CurrentWorkingDirectory, LocationFreeDiagnostic, LocationFreeDiagnosticVecResult,
};
use isograph_config::{CompilerConfig, create_config};
use isograph_schema::CompilationProfile;
use notify::{
    Error, EventKind, RecommendedWatcher, RecursiveMode,
    event::{CreateKind, ModifyKind, RemoveKind, RenameMode},
};
use notify_debouncer_full::{
    DebounceEventResult, DebouncedEvent, Debouncer, RecommendedCache, new_debouncer,
};
use prelude::Postfix;
use std::{fs::Metadata, path::PathBuf, time::Duration};
use tokio::{runtime::Handle, sync::mpsc::Receiver};
use tracing::{info, warn};

use crate::{
    batch_compile::{compile, print_result},
    compiler_state::CompilerState,
    read_files::is_javascript_source_file,
    source_files::update_sources,
    with_duration::WithDuration,
};

pub async fn handle_watch_command<TCompilationProfile: CompilationProfile>(
    config: CompilerConfig,
    current_working_directory: CurrentWorkingDirectory,
) -> LocationFreeDiagnosticVecResult<()> {
    let mut state =
        CompilerState::new(config, current_working_directory).map_err(|e| e.wrap_vec())?;

    let config = state.db.get_isograph_config().clone();

    info!("{}", "Starting to compile.".green());
    let result = WithDuration::new(|| compile::<TCompilationProfile>(&mut state));
    let _ = print_result(&state.db, result);

    let (mut file_system_receiver, mut file_system_watcher) =
        create_debounced_file_watcher(&config);
    while let Some(res) = file_system_receiver.recv().await {
        match res {
            Ok(changes) => {
                if has_config_changes(&changes) {
                    info!(
                        "{}",
                        "Config change detected. Starting a full compilation.".cyan()
                    );
                    let config = create_config(&config.config_location, current_working_directory);
                    state = CompilerState::new(config.clone(), current_working_directory)
                        .map_err(|e| e.wrap_vec())?;
                    file_system_watcher.stop();
                    // TODO is this a bug? Will we continue to watch the old folders? I think so.
                    (file_system_receiver, file_system_watcher) =
                        create_debounced_file_watcher(&config);
                } else {
                    info!("{}", "File changes detected. Starting to compile.".cyan());
                    update_sources(&mut state.db, &changes)?;
                };
                let result = WithDuration::new(|| compile::<TCompilationProfile>(&mut state));
                let _ = print_result(&state.db, result);
                state.run_garbage_collection();
            }
            Err(errors) => {
                return errors
                    .into_iter()
                    .map(|x| x.to_string().to::<LocationFreeDiagnostic>())
                    .collect::<Vec<_>>()
                    .wrap_err();
            }
        }
    }
    Ok(())
}

pub fn has_config_changes(changes: &[SourceFileEvent]) -> bool {
    changes
        .iter()
        .any(|(_, changed_file_kind)| matches!(changed_file_kind, ChangedFileKind::Config))
}

fn categorize_and_filter_events(
    events: &[DebouncedEvent],
    config: &CompilerConfig,
) -> Option<Vec<SourceFileEvent>> {
    let source_file_events = events
        .iter()
        .flat_map(|event| {
            let paths = event.paths.as_slice();
            let change = match event.kind {
                EventKind::Modify(ModifyKind::Name(mode)) => {
                    return rename_events(config, mode, paths);
                }
                EventKind::Create(kind) => process_create_event(config, kind, paths),
                EventKind::Modify(kind) => process_modify_event(config, kind, paths),
                EventKind::Remove(kind) => process_remove_event(config, kind, paths),
                _ => None,
            };
            [change, None]
        })
        .flatten()
        .collect::<Vec<_>>();
    if source_file_events.is_empty() {
        None
    } else {
        source_file_events.wrap_some()
    }
}

fn process_create_event(
    config: &CompilerConfig,
    create_kind: CreateKind,
    paths: &[PathBuf],
) -> Option<SourceFileEvent> {
    match create_kind {
        // Note: maybe we should add CreateKind::Folder as well. Need a confirmation
        // that move folder from outside a watch directory could fire a create event.
        // Now it's always Modify(Name(Any)) i.e. Rename
        CreateKind::File => {
            if paths.len() != 1 {
                panic!(
                    "File create event should contain exactly one file. \
                    This is indicative of a bug in Isograph."
                )
            }
            categorize_changed_file_and_filter_changes_in_artifact_directory(config, &paths[0])
                .map(|file_kind| (SourceEventKind::CreateOrModify(paths[0].clone()), file_kind))
        }
        // TODO: handle symlinks
        CreateKind::Other => None,
        _ => None,
    }
}

fn process_modify_event(
    config: &CompilerConfig,
    modify_kind: ModifyKind,
    paths: &[PathBuf],
) -> Option<SourceFileEvent> {
    let (ModifyKind::Data(_), [path]) = (modify_kind, paths) else {
        return None;
    };
    let kind = match path.metadata() {
        Ok(metadata) if metadata.is_file() => {
            categorize_path(config, path, metadata.reference().wrap_some())?
        }
        Err(error)
            if error.kind() == std::io::ErrorKind::NotFound
                && path.starts_with(&config.project_root)
                && !path.starts_with(&config.artifact_directory.absolute_path)
                && is_javascript_source_file(path) =>
        {
            ChangedFileKind::JavaScriptSourceFile
        }
        _ => return None,
    };
    (SourceEventKind::CreateOrModify(path.clone()), kind).wrap_some()
}

fn rename_events(
    config: &CompilerConfig,
    mode: RenameMode,
    paths: &[PathBuf],
) -> [Option<SourceFileEvent>; 2] {
    let (from, to) = match (mode, paths) {
        (RenameMode::Both, [from, to]) => (from.wrap_some(), to.wrap_some()),
        (RenameMode::From, [from]) => (from.wrap_some(), None),
        (RenameMode::To, [to]) => (None, to.wrap_some()),
        (RenameMode::Any, [path]) if path.exists() => (None, path.wrap_some()),
        (RenameMode::Any, [path]) => (path.wrap_some(), None),
        _ => return [None, None],
    };
    // The old path may already hold a replacement of a different type.
    let metadata = to.and_then(|path| path.metadata().ok());
    let removed = from.and_then(|path| {
        let kind = categorize_path(config, path, metadata.as_ref())?;
        match kind {
            // The watcher reloads the config on arrival at its configured path.
            ChangedFileKind::Config => None,
            ChangedFileKind::Schema | ChangedFileKind::SchemaExtension if path.is_file() => None,
            _ => (SourceEventKind::Remove(path.clone()), kind).wrap_some(),
        }
    });
    let added = to.filter(|_| metadata.is_some()).and_then(|path| {
        let kind = categorize_path(config, path, metadata.as_ref())?;
        (SourceEventKind::CreateOrModify(path.clone()), kind).wrap_some()
    });
    [removed, added]
}

fn process_remove_event(
    config: &CompilerConfig,
    remove_kind: RemoveKind,
    paths: &[PathBuf],
) -> Option<SourceFileEvent> {
    match remove_kind {
        RemoveKind::File | RemoveKind::Folder | RemoveKind::Any => {
            if paths.len() != 1 {
                panic!(
                    "Remove event should contain exactly one path. \
                    This is indicative of a bug in Isograph."
                )
            }
            categorize_changed_file_and_filter_changes_in_artifact_directory(config, &paths[0])
                .map(|file_kind| (SourceEventKind::Remove(paths[0].clone()), file_kind))
        }
        // TODO: handle symlinks
        RemoveKind::Other => None,
    }
}

fn categorize_changed_file_and_filter_changes_in_artifact_directory(
    config: &CompilerConfig,
    path: &PathBuf,
) -> Option<ChangedFileKind> {
    categorize_path(config, path, path.metadata().ok().as_ref())
}

fn categorize_path(
    config: &CompilerConfig,
    path: &PathBuf,
    metadata: Option<&Metadata>,
) -> Option<ChangedFileKind> {
    if !path.starts_with(&config.artifact_directory.absolute_path) {
        if path.starts_with(&config.project_root) {
            if metadata.is_some_and(Metadata::is_file) {
                // Ignore files that cannot contain iso literals (for example vim's
                // `.Foo.tsx.swp`), instead of failing to read them as UTF-8.
                if !is_javascript_source_file(path) {
                    return None;
                }
                return ChangedFileKind::JavaScriptSourceFile.wrap_some();
            } else {
                return ChangedFileKind::JavaScriptSourceFolder.wrap_some();
            }
        } else if path == &config.schema.absolute_path {
            return ChangedFileKind::Schema.wrap_some();
        } else if config
            .schema_extensions
            .iter()
            .any(|x| x.absolute_path == *path)
        {
            return ChangedFileKind::SchemaExtension.wrap_some();
        } else if path == &config.config_location {
            return ChangedFileKind::Config.wrap_some();
        }
    }
    None
}

// TODO reimplement this as create_debounced_file_watcher.map(...)
#[expect(clippy::complexity)]
pub fn create_debounced_file_watcher(
    config: &CompilerConfig,
) -> (
    Receiver<Result<Vec<(SourceEventKind, ChangedFileKind)>, Vec<Error>>>,
    Debouncer<RecommendedWatcher, RecommendedCache>,
) {
    let (sender, receiver) = tokio::sync::mpsc::channel(1);
    let current_runtime = Handle::current();
    let config_for_watcher = config.clone();

    let mut watcher = new_debouncer(
        // TODO control this with config
        Duration::from_millis(100),
        None,
        move |result: DebounceEventResult| {
            let events = result
                .map(|events| categorize_and_filter_events(&events, &config_for_watcher))
                .transpose();

            if let Some(events) = events {
                let sender = sender.clone();
                current_runtime.spawn(async move {
                    if let Err(e) = sender.send(events).await {
                        warn!("Error sending event result: {e:?}");
                    }
                });
            }
        },
    )
    .expect("Expected to be able to create debouncer");

    watcher
        .watch(&config.config_location, RecursiveMode::NonRecursive)
        .expect("Failure when watching project root");
    watcher
        .watch(&config.project_root, RecursiveMode::Recursive)
        .expect("Failure when watching project root");
    watcher
        .watch(&config.schema.absolute_path, RecursiveMode::NonRecursive)
        .expect("Failing when watching schema");
    for extension in &config.schema_extensions {
        watcher
            .watch(&extension.absolute_path, RecursiveMode::NonRecursive)
            .expect("Failing when watching schema extension");
    }

    (receiver, watcher)
}

#[derive(Debug, Clone)]
pub enum SourceEventKind {
    CreateOrModify(PathBuf),
    Remove(PathBuf),
}

pub enum ChangedFileKind {
    Config,
    Schema,
    SchemaExtension,
    JavaScriptSourceFile,
    JavaScriptSourceFolder,
}

pub type SourceFileEvent = (SourceEventKind, ChangedFileKind);

#[cfg(test)]
mod tests {
    use super::*;
    use intern::string_key::Intern;
    use std::fs;

    /// A project with `src/Component.tsx`, `src/.Component.tsx.swp` and `src/folder`.
    fn project(name: &str) -> (PathBuf, CompilerConfig) {
        let dir =
            std::env::temp_dir().join(format!("isograph_watch_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src/folder")).unwrap();
        fs::write(dir.join("schema.graphql"), "type Query { a: String }").unwrap();
        fs::write(
            dir.join("isograph.config.json"),
            r#"{ "project_root": "src", "schema": "schema.graphql" }"#,
        )
        .unwrap();
        fs::write(dir.join("src/Component.tsx"), "").unwrap();
        fs::write(dir.join("src/.Component.tsx.swp"), [0xff, 0xfe, 0x00]).unwrap();

        let dir = dir.canonicalize().unwrap();
        let cwd: CurrentWorkingDirectory = dir.to_str().unwrap().intern().into();
        let config = create_config(&dir.join("isograph.config.json"), cwd);
        (dir, config)
    }

    #[test]
    fn source_files_and_folders_in_the_project_are_categorized() {
        let (dir, config) = project("categorize");

        let kind = |path: PathBuf| {
            categorize_changed_file_and_filter_changes_in_artifact_directory(&config, &path)
        };

        assert!(matches!(
            kind(dir.join("src/Component.tsx")),
            Some(ChangedFileKind::JavaScriptSourceFile)
        ));
        assert!(matches!(
            kind(dir.join("src/folder")),
            Some(ChangedFileKind::JavaScriptSourceFolder)
        ));

        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn files_that_are_not_source_files_are_ignored() {
        let (dir, config) = project("ignored");

        // an editor swap file is not valid UTF-8 and cannot contain iso literals
        assert!(
            categorize_changed_file_and_filter_changes_in_artifact_directory(
                &config,
                &dir.join("src/.Component.tsx.swp")
            )
            .is_none()
        );

        let _ = fs::remove_dir_all(dir);
    }
}
