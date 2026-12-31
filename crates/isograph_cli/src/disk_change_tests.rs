//! After each change on disk, a daemon that starts on the same folder has to
//! find the errors of the running daemon, and has to change no generated file.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Instant;

use isograph_compiler::ClientId;
use notify::event::{DataChange, ModifyKind};
use notify::{Event, EventKind};
use notify_debouncer_full::DebouncedEvent;
use prelude::Postfix;
use tokio::sync::mpsc::unbounded_channel;

use crate::compile::{CompilerErrorReport, project_errors};
use crate::daemon::perform;
use crate::discover::{ConfigPath, ProjectFiles, config_path};
use crate::effect::IsographEffect;
use crate::event::IsographEvent;
use crate::state::{IsographState, handle};
use crate::test_profile::{PLUGINS, TestProfile};
use crate::watch::{
    changed_artifacts, config_edit, read_plugin_files, read_project, scan_changes, warn_unreadable,
};
use crate::write_artifacts::ArtifactWriter;

const CONFIG: &str = "isograph.config.json";

/// The state, the files and the writer of a daemon, without its watcher and its
/// timers.
struct Daemon {
    state: IsographState<TestProfile>,
    files: ProjectFiles,
    writer: ArtifactWriter,
}

impl Daemon {
    fn start(config_path: ConfigPath) -> Self {
        let (mut change, files) =
            read_project::<TestProfile>(config_path.reference(), PLUGINS, warn_unreadable);
        read_plugin_files(&mut change.scan, files.reference(), config_path.directory());
        let mut daemon = Self {
            state: IsographState::new(config_path, ClientId(0), PLUGINS),
            files,
            writer: ArtifactWriter::default(),
        };
        daemon.handle(change.to());
        daemon
    }

    /// Does what `run_disk_reader` does with the events of the watcher.
    fn paths_changed(&mut self, events: &[DebouncedEvent]) {
        let config_path = self.state.config_path.clone();
        if config_edit(events, config_path.reference()) {
            let (mut change, files) =
                read_project::<TestProfile>(config_path.reference(), PLUGINS, warn_unreadable);
            read_plugin_files(&mut change.scan, files.reference(), config_path.directory());
            self.handle(change.to());
            let every_file_was_read = files.globs.is_some();
            self.files = files.or_globs(self.files.globs.take());
            if every_file_was_read {
                return;
            }
        }
        let scan =
            scan_changes::<TestProfile>(events, self.files.reference(), config_path.reference());
        self.handle(scan.to());
        let Some(globs) = self.files.globs.as_ref() else {
            return;
        };
        if let Some(changed) = changed_artifacts(events, globs, config_path.reference()) {
            self.handle(changed.to());
        }
    }

    /// Handles `event` and everything that follows from it. Each timer fires at
    /// once.
    fn handle(&mut self, event: IsographEvent) {
        let (event_tx, mut event_rx) = unbounded_channel();
        let (disk_tx, _) = unbounded_channel();
        let mut next = event.wrap_some();
        while let Some(event) = next {
            for effect in handle(&mut self.state, event) {
                match effect {
                    IsographEffect::Timer(timer) => {
                        let _ = event_tx.send(timer.event.to());
                    }
                    effect => {
                        let _ = perform(
                            effect,
                            &mut self.writer,
                            event_tx.reference(),
                            disk_tx.reference(),
                        );
                    }
                }
            }
            next = event_rx.try_recv().ok();
        }
    }

    fn errors(&self) -> Vec<CompilerErrorReport> {
        project_errors(self.state.compile_input().reference()).expect("each listed file has a text")
    }
}

struct Project {
    folder: tempfile::TempDir,
    daemon: Daemon,
}

impl Project {
    fn new(files: &[(&str, &str)]) -> Self {
        let folder = tempfile::tempdir().expect("a test can create a temporary folder");
        let config = folder.path().join(CONFIG);
        std::fs::write(config.reference(), r#"{"source_files":["src/**"]}"#)
            .expect("the test owns the folder");
        for (path, text) in files {
            write_file(folder.path().join(path).as_path(), text);
        }
        let config_path = config_path(config.as_path().wrap_some()).expect("the config exists");
        Self {
            folder,
            daemon: Daemon::start(config_path),
        }
    }

    fn write(&mut self, path: &str, text: &str) {
        let absolute = self.folder.path().join(path);
        let kind = if absolute.exists() {
            EventKind::Modify(ModifyKind::Data(DataChange::Content))
        } else {
            EventKind::Any
        };
        write_file(absolute.as_path(), text);
        self.changed(&[(kind, path)]);
    }

    fn delete(&mut self, path: &str) {
        std::fs::remove_file(self.folder.path().join(path)).expect("the file exists");
        self.changed(&[(EventKind::Any, path)]);
    }

    fn rename(&mut self, from: &str, to: &str) {
        let folder = self.folder.path();
        std::fs::rename(folder.join(from), folder.join(to)).expect("the test wrote the path");
        self.changed(&[(EventKind::Any, from), (EventKind::Any, to)]);
    }

    /// Reports the paths to the running daemon, and compares it with a new one.
    fn changed(&mut self, changes: &[(EventKind, &str)]) {
        let config_path = self.daemon.state.config_path.clone();
        let directory = config_path.directory();
        let events = changes
            .iter()
            .map(|(kind, path)| {
                let event = Event::new(kind.dereference()).add_path(directory.as_path().join(path));
                DebouncedEvent::new(event, Instant::now())
            })
            .collect::<Vec<_>>();
        self.daemon.paths_changed(events.as_slice());
        let files = files(self.folder.path());
        let restarted = Daemon::start(config_path);
        // Without a valid config, only the running daemon knows source files.
        if restarted.files.globs.is_some() {
            assert_eq!(self.daemon.errors(), restarted.errors(), "{changes:?}");
        }
        assert_eq!(files, self::files(self.folder.path()), "{changes:?}");
    }

    fn messages(&self) -> Vec<String> {
        self.daemon
            .errors()
            .into_iter()
            .map(|report| report.message)
            .collect()
    }
}

fn write_file(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().expect("a file is in a folder"))
        .expect("the test owns the folder");
    std::fs::write(path, text).expect("the test owns the folder");
}

/// The text of each file at every depth of `folder`.
fn files(folder: &Path) -> BTreeMap<PathBuf, String> {
    let mut files = BTreeMap::new();
    let mut folders = folder.to_owned().wrap_vec();
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).expect("the folder is readable") {
            let path = entry.expect("the folder is readable").path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let text = std::fs::read_to_string(path.reference()).expect("the file is UTF-8");
                files.insert(path, text);
            }
        }
    }
    files
}

const USER: &str = "struct User { name: String }";
const PAGE: &str = "export const user = iso(`field Root.user to User`)(() => null);
export const page = iso(`field Root.page { user { name } }`)(() => null);
iso(`fn() => page`);";
const SELECTS_MISSING: &str =
    "export const broken = iso(`field Root.broken { missing }`)(() => null);";

const NO_ERRORS: [&str; 0] = [];
const NO_NAME: [&str; 1] = ["Field `User.name` is not defined."];
const NO_MISSING: [&str; 1] = ["Field `Root.missing` is not defined."];

#[test]
fn an_edit_makes_and_removes_an_error_in_another_file() {
    let mut project = Project::new(&[("src/user.iso", USER), ("src/page.ts", PAGE)]);
    project.write("src/user.iso", "struct User { id: String }");
    assert_eq!(project.messages(), NO_NAME);
    project.write("src/user.iso", USER);
    assert_eq!(project.messages(), NO_ERRORS);
}

#[test]
fn a_deleted_and_a_new_file_change_the_errors_of_another_file() {
    let mut project = Project::new(&[("src/user.iso", USER), ("src/page.ts", PAGE)]);
    project.delete("src/user.iso");
    assert_ne!(project.messages(), NO_ERRORS);
    project.write("src/new.iso", USER);
    assert_eq!(project.messages(), NO_ERRORS);
}

#[test]
fn an_edit_that_removes_a_field_deletes_its_generated_files() {
    let mut project = Project::new(&[("src/user.iso", USER), ("src/page.ts", PAGE)]);
    let generated = "__isograph/entities/Root/fields/page";
    assert!(project.folder.path().join(generated).exists());
    project.write("src/page.ts", "");
    assert!(!project.folder.path().join(generated).exists());
}

#[test]
fn a_renamed_file_has_its_errors_at_the_new_path() {
    let mut project = Project::new(&[("src/old.ts", SELECTS_MISSING)]);
    project.rename("src/old.ts", "src/new.ts");
    assert_eq!(project.messages(), NO_MISSING);
}

#[test]
fn a_folder_that_moves_out_of_the_source_globs_has_no_errors() {
    let mut project = Project::new(&[("src/pages/page.ts", SELECTS_MISSING)]);
    project.rename("src/pages", "pages");
    assert_eq!(project.messages(), NO_ERRORS);
    project.rename("pages", "src/pages");
    assert_eq!(project.messages(), NO_MISSING);
}

#[test]
fn a_config_with_other_globs_changes_the_source_files() {
    let mut project = Project::new(&[("src/a.ts", ""), ("lib/page.ts", SELECTS_MISSING)]);
    project.write(CONFIG, r#"{"source_files":["lib/**"]}"#);
    assert_eq!(project.messages(), NO_MISSING);
    project.write(CONFIG, r#"{"source_files":["src/**"]}"#);
    assert_eq!(project.messages(), NO_ERRORS);
}

#[test]
fn a_config_with_another_output_directory_writes_the_files_there() {
    let mut project = Project::new(&[("src/user.iso", USER), ("src/page.ts", PAGE)]);
    project.write(
        CONFIG,
        r#"{"source_files":["src/**"],"output_directory":"src"}"#,
    );
    assert!(project.folder.path().join("src/__isograph/iso.ts").exists());
}

#[test]
fn a_file_that_changes_while_the_config_is_invalid_is_read() {
    let mut project = Project::new(&[("src/user.iso", USER), ("src/page.ts", PAGE)]);
    project.write(CONFIG, "{");
    project.write("src/user.iso", "struct User { id: String }");
    project.write(CONFIG, r#"{"source_files":["src/**"]}"#);
    assert_eq!(project.messages(), NO_NAME);
}

#[test]
fn a_missing_file_of_a_plugin_is_an_error_until_it_exists() {
    let mut project = Project::new(&[]);
    project.write(
        CONFIG,
        r#"{"source_files":[],"plugins":{"test":{"file":"a.txt"}}}"#,
    );
    let missing = ["The plugin `test` needs the file `a.txt`, which does not exist."];
    assert_eq!(project.messages(), missing);
    project.write("a.txt", "");
    assert_eq!(project.messages(), NO_ERRORS);
    project.delete("a.txt");
    assert_eq!(project.messages(), missing);
}

#[test]
fn an_edit_of_the_file_of_a_plugin_changes_the_errors_in_it() {
    let mut project = Project::new(&[("a.txt", "")]);
    project.write(
        CONFIG,
        r#"{"source_files":[],"plugins":{"test":{"file":"a.txt"}}}"#,
    );
    assert_eq!(project.messages(), NO_ERRORS);
    project.write("a.txt", "\na!");
    let [error] = project.daemon.errors().try_into().expect("one error");
    assert!(error.path.as_path().ends_with("a.txt"));
    assert_eq!(
        error.location.map(|location| location.range),
        lsp_types::Range::new(
            lsp_types::Position::new(1, 1),
            lsp_types::Position::new(1, 2)
        )
        .wrap_some()
    );
    project.write("a.txt", "a");
    assert_eq!(project.messages(), NO_ERRORS);
}

/// `silly` and `sillyPet` have the same error.
#[test]
fn an_error_of_a_field_of_a_plugin_is_at_its_location_once() {
    let mut project = Project::new(&[
        ("a.txt", "a?"),
        (
            "src/page.ts",
            r#"export const page = iso(`field Root.page { silly, sillyPet, log("a") }`)(() => null);"#,
        ),
    ]);
    project.write(
        CONFIG,
        r#"{"source_files":["src/**"],"plugins":{"test":{"file":"a.txt"}}}"#,
    );
    let [error] = project.daemon.errors().try_into().expect("one error");
    assert!(error.path.as_path().ends_with("a.txt"));
    assert_eq!(error.message, "The text cannot be a question.");
    assert_eq!(
        error.location.map(|location| location.range),
        lsp_types::Range::new(
            lsp_types::Position::new(0, 1),
            lsp_types::Position::new(0, 2)
        )
        .wrap_some()
    );
}

#[test]
fn a_literal_in_a_file_of_a_plugin_is_not_checked() {
    let mut project = Project::new(&[("a.txt", "!iso(`x`)")]);
    project.write(
        CONFIG,
        r#"{"source_files":[],"plugins":{"test":{"file":"a.txt"}}}"#,
    );
    assert_eq!(project.messages(), ["Unexpected `!`."]);
}

#[test]
fn a_file_of_a_plugin_is_not_a_source_file_while_the_config_is_invalid() {
    let mut project = Project::new(&[("a.txt", "iso(`x`)")]);
    project.write(
        CONFIG,
        r#"{"source_files":[],"plugins":{"test":{"file":"a.txt"}}}"#,
    );
    project.write(CONFIG, "{");
    let [error] = project.daemon.errors().try_into().expect("one error");
    assert!(error.path.as_path().ends_with(CONFIG));
}

#[test]
fn a_deleted_generated_file_is_written_again() {
    let mut project = Project::new(&[("src/user.iso", USER), ("src/page.ts", PAGE)]);
    project.delete("__isograph/iso.ts");
    assert!(project.folder.path().join("__isograph/iso.ts").exists());
}
