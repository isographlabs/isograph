use std::collections::BTreeMap;
use std::fs;
use std::path::{MAIN_SEPARATOR_STR, Path};

use anstream::StripStream;
use common_lang_types::AbsolutePath;
use intern::Lookup;
use isograph_compiler::{
    ClientId, FileOffset, entity_definition_locations, entity_names, file_contents,
};
use isograph_lsp::LineIndex;
use lsp_server::Message;
use lsp_types::request::Request;
use prelude::Postfix;
use tokio::sync::mpsc::unbounded_channel;

use super::fixtures::{check_fixtures, read_folder};
use super::{handle, lsp_request, start_client};
use crate::ConfigFlag;
use crate::compile::{CompileRequest, CompilerErrorReport};
use crate::daemon::perform;
use crate::discover::{ConfigPath, config_path};
use crate::effect::IsographEffect;
use crate::errors::write_reports;
use crate::event::{IsographEvent, ProjectReadEvent};
use crate::format::{FormatArgs, format_project};
use crate::state::IsographState;
use crate::test_profile::TestProfile;
use crate::watch::{DiskRequest, try_read_project};
use crate::write_artifacts::ArtifactWriter;

const CONFIG_FILE: &str = "isograph.config.json";
const DEFAULT_CONFIG: &str = r#"{"source_files":["src/**"]}"#;

#[test]
fn compile_fixtures() {
    check_fixtures("compile", |case| {
        let project = Project::new(case);
        let (state, reports) = compile(project.config_path.reference());
        let mut printed = StripStream::new(Vec::new());
        let directory = AbsolutePath::from(project.config_path.directory());
        write_reports(&mut printed, reports.as_slice(), directory.reference())
            .expect("writing to a Vec succeeds");
        let printed = String::from_utf8(printed.into_inner()).expect("the output is UTF-8");
        let generated = project
            .changed_files()
            .into_keys()
            .map(|path| path + "\n")
            .collect::<String>();
        BTreeMap::from([
            ("compile".to_owned(), project.portable(printed)),
            ("generated-files".to_owned(), generated),
            ("entities".to_owned(), entities(state.reference())),
        ])
    });
}

#[test]
fn format_fixtures() {
    check_fixtures("format", |case| {
        let project = Project::new(case);
        let format = |check| {
            let args = FormatArgs {
                id: ConfigFlag {
                    config: project.config_path.path().as_path().to_owned().wrap_some(),
                },
                check,
            };
            let mut messages = Vec::new();
            format_project::<TestProfile>(args, &mut |message| {
                messages.push(project.portable(message + "\n"));
            })
            .expect("the config of each case is valid");
            // The command visits the files in the order of the file system.
            messages.sort();
            messages.concat()
        };
        let check = format(true);
        assert_eq!(project.changed_files(), BTreeMap::new(), "{case:?}");
        let printed = format(false);
        project
            .changed_files()
            .into_iter()
            .map(|(path, contents)| {
                let text = String::from_utf8(contents).expect("the formatted text is UTF-8");
                (path, text)
            })
            .chain([("check".to_owned(), check), ("format".to_owned(), printed)])
            .collect()
    });
}

/// A copy of the project of a case in a temporary folder.
struct Project {
    config_path: ConfigPath,
    copied: BTreeMap<String, Vec<u8>>,
    directory: tempfile::TempDir,
}

impl Project {
    fn new(case: &Path) -> Self {
        let directory = tempfile::tempdir().expect("a test can create a temporary folder");
        let mut copied = read_folder(case);
        copied.retain(|path, _| !path.ends_with(".expected"));
        copied
            .entry(CONFIG_FILE.to_owned())
            .or_insert_with(|| DEFAULT_CONFIG.to_owned().into_bytes());
        for (path, contents) in copied.reference() {
            let path = directory.path().join(path);
            fs::create_dir_all(path.parent().expect("a file is in a folder"))
                .expect("the test owns the folder");
            fs::write(path, contents).expect("the test owns the folder");
        }
        let config = directory.path().join(CONFIG_FILE);
        Self {
            config_path: config_path(config.as_path().wrap_some()).expect("the config exists"),
            copied,
            directory,
        }
    }

    /// The files that a command wrote.
    fn changed_files(&self) -> BTreeMap<String, Vec<u8>> {
        let mut files = read_folder(self.directory.path());
        files.retain(|path, contents| self.copied.get(path) != (&*contents).wrap_some());
        files
    }

    /// The text that a command prints, with `/` in the paths of the project, and
    /// with `<project>` in place of the temporary folder.
    fn portable(&self, printed: String) -> String {
        let directory = self.config_path.directory().as_path().join("");
        let directory = directory.to_str().expect("the folder is UTF-8");
        let printed = printed.replace(directory, "<project>/");
        self.copied.keys().fold(printed, |printed, path| {
            printed.replace(path.replace('/', MAIN_SEPARATOR_STR).as_str(), path)
        })
    }
}

/// The entities of the project, by name, with the location of each definition
/// that go to definition finds.
fn entities(state: &IsographState<TestProfile>) -> String {
    let (db, client) = (state.db.reference(), state.compiler_client);
    entity_names(db, client)
        .iter()
        .flat_map(|name| {
            entity_definition_locations(db, client, name.dereference())
                .map(move |location| (name, location))
        })
        .map(|(name, location)| {
            let text = file_contents(db, client, location.path)
                .as_deref()
                .expect("a file with a definition has a text");
            let start = LineIndex::new(text).position(FileOffset(location.span.0.start));
            let path = location.path.lookup();
            format!("{name} {path}:{}:{}\n", start.line + 1, start.character + 1)
        })
        .collect::<Vec<_>>()
        .concat()
}

/// Answers the request of `isograph compile` with the state, the reader and the
/// writer of the daemon.
fn compile(config_path: &ConfigPath) -> (IsographState<TestProfile>, Vec<CompilerErrorReport>) {
    let mut state = IsographState::<TestProfile>::new(config_path.clone(), ClientId(0));
    let (sender, responses) = crossbeam::channel::unbounded();
    let client = start_client(&mut state, sender);
    let (event_tx, mut event_rx) = unbounded_channel();
    let (disk_tx, mut disk_rx) = unbounded_channel();
    let mut writer = ArtifactWriter::default();
    let mut next = lsp_request(
        client,
        1.to(),
        CompileRequest::METHOD,
        serde_json::Value::Null,
    )
    .wrap_some();
    while let Some(event) = next {
        for effect in handle(&mut state, event) {
            if !matches!(effect, IsographEffect::Timer(_)) {
                let _ = perform(
                    effect,
                    &mut writer,
                    event_tx.reference(),
                    disk_tx.reference(),
                );
            }
        }
        next = match disk_rx.try_recv() {
            Ok(DiskRequest::ReadProject(request)) => {
                let read = try_read_project::<TestProfile>(config_path).map(|(change, _)| change);
                ProjectReadEvent { request, read }
                    .to::<IsographEvent>()
                    .wrap_some()
            }
            Ok(DiskRequest::PathsChanged(_)) | Err(_) => event_rx.try_recv().ok(),
        };
    }
    let Ok(Message::Response(response)) = responses.try_recv() else {
        panic!("the last event sends the response");
    };
    let reports = response
        .result
        .expect("the files of a case can be read and written");
    let reports =
        serde_json::from_value(reports).expect("the response has the type of the request");
    (state, reports)
}
