//! These tests run the built `isograph` binary with `HOME` set to a temporary
//! directory, so each daemon's lock and log are private to one test.

use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use lsp_server::{Message, Request, RequestId};
use lsp_types::notification::{DidOpenTextDocument, Initialized, Notification, ShowMessage};
use lsp_types::request::{
    Initialize, Request as LspRequest, SemanticTokensFullRequest, SemanticTokensRefresh,
};
use prelude::Postfix;

const DEADLINE: Duration = Duration::from_secs(10);
const SETTLE: Duration = Duration::from_millis(250);

fn settle() {
    std::thread::sleep(SETTLE);
}

fn isograph_bin() -> PathBuf {
    match std::env::var_os("ISOGRAPH_BIN") {
        Some(path) => PathBuf::from(path),
        None => PathBuf::from(env!("CARGO_BIN_EXE_isograph")),
    }
}

struct Daemon(tempfile::TempDir);

impl Daemon {
    fn start() -> Self {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config = dir.path().join("isograph.config.json");
        std::fs::write(config.reference(), "{\"source_files\":[]}\n")
            .expect("a test can write a config file");
        let daemon = Self(dir);
        let output = daemon.isograph(["start", "--filesystem", "injected"].reference());
        assert!(
            output.status.success(),
            "start failed: {}",
            String::from_utf8_lossy(output.stderr.reference())
        );
        let text = stdout(output.reference());
        let path = dunce::canonicalize(config.reference()).expect("the fixture exists");
        assert!(text.contains("started"), "{text}");
        assert!(text.contains(&path.display().to_string()), "{text}");
        daemon
    }

    fn start_watch(source_files: &str) -> Self {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config = dir.path().join("isograph.config.json");
        std::fs::write(config.reference(), source_files).expect("a test can write a config file");
        let daemon = Self(dir);
        let output = daemon.isograph(["start"].reference());
        assert!(
            output.status.success(),
            "start failed: {}",
            String::from_utf8_lossy(output.stderr.reference())
        );
        daemon
    }

    fn command(&self, executable: &Path, args: &[&str]) -> Command {
        let home = self.0.path().join("home");
        std::fs::create_dir_all(home.reference()).expect("a test can create its private HOME");
        let mut command = Command::new(executable);
        command
            .args(args)
            .current_dir(self.0.path())
            .env("HOME", home.reference())
            .env("XDG_STATE_HOME", home.join("state"))
            .env("LOCALAPPDATA", home.join("appdata"));
        command
    }

    fn isograph(&self, args: &[&str]) -> Output {
        self.isograph_at(isograph_bin().as_path(), args)
    }

    fn isograph_at(&self, executable: &Path, args: &[&str]) -> Output {
        self.command(executable, args)
            .output()
            .expect("the isograph binary runs")
    }

    fn spawn(&self, args: &[&str]) -> std::process::Child {
        self.spawn_at(isograph_bin().as_path(), args)
    }

    fn spawn_at(&self, executable: &Path, args: &[&str]) -> std::process::Child {
        self.command(executable, args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .expect("the isograph binary runs")
    }

    fn log_text(&self) -> String {
        let home = self.0.path().join("home");
        let mut out = String::new();
        let mut stack = home.wrap_vec();
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(dir.reference()) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().is_some_and(|e| e == "log") {
                    let Ok(text) = std::fs::read_to_string(path.reference()) else {
                        continue;
                    };
                    out.push_str(text.reference());
                }
            }
        }
        out
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = self.isograph(["stop", "--force"].reference());
    }
}

fn poll<T>(mut f: impl FnMut() -> Option<T>) -> T {
    let start = Instant::now();
    loop {
        if let Some(value) = f() {
            return value;
        }
        assert!(start.elapsed() < DEADLINE, "deadline passed");
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(output.stdout.reference()).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(output.stderr.reference()).into_owned()
}

fn path_in_json_log(path: &str) -> String {
    path.replace('\\', "\\\\")
}

fn write_frame(dir: &std::path::Path, contents: &str) -> std::path::PathBuf {
    let path = dir.join("frame.json");
    std::fs::write(path.reference(), contents).expect("a test can write a frame");
    path
}

fn port_file_path(daemon: &Daemon) -> PathBuf {
    let home = daemon.0.path().join("home");
    let mut stack = home.wrap_vec();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(dir.reference()) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "port") {
                return path;
            }
        }
    }
    panic!("the daemon wrote a port file");
}

fn daemon_port(daemon: &Daemon) -> u16 {
    let text = std::fs::read_to_string(port_file_path(daemon).reference()).expect("the port file");
    let port_file =
        serde_json::from_str::<serde_json::Value>(text.reference()).expect("the port file is JSON");
    port_file["port"]
        .as_u64()
        .and_then(|port| u16::try_from(port).ok())
        .expect("the port file names a port")
}

fn write_initialize(stdin: &mut impl std::io::Write) {
    lsp_server::Message::Request(lsp_server::Request {
        id: lsp_server::RequestId::from(1),
        method: lsp_types::request::Initialize::METHOD.to_owned(),
        params: serde_json::json!({ "capabilities": {} }),
    })
    .write(stdin)
    .expect("writing initialize");
    stdin.flush().expect("flushing initialize");
}

fn read_initialize_result(stdout: &mut impl std::io::BufRead) -> lsp_server::Response {
    let message = lsp_server::Message::read(stdout)
        .expect("reading an lsp message")
        .expect("the proxy stayed open");
    let lsp_server::Message::Response(response) = message else {
        panic!("initialize must be answered with a response, got {message:?}");
    };
    assert!(response.error.is_none(), "{response:?}");
    let result = response
        .result
        .as_ref()
        .expect("initialize result is present");
    assert!(result.get("capabilities").is_some(), "{result}");
    response
}

const STOP: &[&str] = &["stop"];

#[test]
fn start_then_status_reports_running() {
    let daemon = Daemon::start();
    let status = daemon.isograph(["status"].reference());
    assert!(status.status.success());
    let text = stdout(status.reference());
    let path = dunce::canonicalize(daemon.0.path().join("isograph.config.json"))
        .expect("the fixture exists");
    assert!(text.contains("is running"), "{text}");
    assert!(text.contains(&path.display().to_string()), "{text}");
}

#[test]
fn send_after_start_needs_no_extra_wait() {
    let daemon = Daemon::start();
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
}

#[test]
fn send_after_restart_needs_no_extra_wait() {
    let daemon = Daemon::start();
    let restarted = daemon.isograph(["restart", "--filesystem", "injected"].reference());
    assert!(
        restarted.status.success(),
        "stdout: {} stderr: {}",
        stdout(restarted.reference()),
        stderr(restarted.reference())
    );
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
}

#[test]
fn start_does_not_open_an_lsp_session() {
    let daemon = Daemon::start();
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(sent.status.success(), "{}", stderr(sent.reference()));
    let log = poll(|| {
        let log = daemon.log_text();
        log.contains("hello world").to_option().map(|()| log)
    });
    assert!(!log.contains("lsp session did not start"), "{log}");
}

#[test]
fn start_with_a_garbage_leftover_port_file_then_send() {
    let daemon = Daemon::start();
    let path = port_file_path(daemon.reference());
    let _ = daemon.isograph(STOP);
    std::fs::write(path.reference(), "not-a-port\n")
        .expect("a test can write a leftover port file");
    let started = daemon.isograph(["start", "--filesystem", "injected"].reference());
    assert!(
        started.status.success(),
        "stdout: {} stderr: {}",
        stdout(started.reference()),
        stderr(started.reference())
    );
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
}

#[test]
fn start_with_a_closed_leftover_port_then_send() {
    let daemon = Daemon::start();
    let path = port_file_path(daemon.reference());
    let mut port_file = serde_json::from_str::<serde_json::Value>(
        std::fs::read_to_string(path.reference())
            .expect("the port file")
            .reference(),
    )
    .expect("the port file is JSON");
    let _ = daemon.isograph(STOP);
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .expect("binding an ephemeral port");
    let port = listener
        .local_addr()
        .expect("the leftover listener has an address")
        .port();
    drop(listener);
    // `build` stays, because another process can listen on the port by now, and
    // `start` refuses a daemon of another build.
    port_file["port"] = port.to();
    port_file["pid"] = std::process::id().to();
    std::fs::write(path.reference(), port_file.to_string())
        .expect("a test can write a leftover port file");
    let started = daemon.isograph(["start", "--filesystem", "injected"].reference());
    assert!(
        started.status.success(),
        "stdout: {} stderr: {}",
        stdout(started.reference()),
        stderr(started.reference())
    );
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
}

#[test]
fn a_command_of_another_build_than_the_running_daemon_exits_2() {
    let daemon = Daemon::start();
    let path = port_file_path(daemon.reference());
    let mut port_file = serde_json::from_str::<serde_json::Value>(
        std::fs::read_to_string(path.reference())
            .expect("the port file")
            .reference(),
    )
    .expect("the port file is JSON");
    assert!(port_file["build"].is_string(), "{port_file}");
    port_file["build"] = "another-build".to();
    std::fs::write(path.reference(), port_file.to_string())
        .expect("a test can write the port file");

    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let commands: [&[&str]; 8] = [
        &[],
        &["start"],
        &["logs"],
        &["errors"],
        &["format"],
        &["send", "--file", frame.to_str().expect("utf-8")],
        &["config-path"],
        &["lsp"],
    ];
    for args in commands {
        let output = daemon.isograph(args);
        assert_eq!(output.status.code(), Some(2), "{args:?}");
        let text = stderr(output.reference());
        assert!(text.contains("daemon:  another-build"), "{args:?}: {text}");
        assert!(
            text.contains("isograph restart --config"),
            "{args:?}: {text}"
        );
    }

    let status = daemon.isograph(["status"].reference());
    assert!(status.status.success(), "{}", stderr(status.reference()));
    let restarted = daemon.isograph(["restart", "--filesystem", "injected"].reference());
    assert!(
        restarted.status.success(),
        "{}",
        stderr(restarted.reference())
    );
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(sent.status.success(), "{}", stderr(sent.reference()));
}

#[test]
fn restart_ignores_a_leftover_port_that_another_program_has_taken() {
    let daemon = Daemon::start();
    let path = port_file_path(daemon.reference());
    let _ = daemon.isograph(STOP);
    let listener =
        std::net::TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).expect("binding an ephemeral port");
    let port = listener
        .local_addr()
        .expect("the listener has an address")
        .port();
    std::fs::write(
        path.reference(),
        serde_json::json!({ "port": port, "pid": 1, "build": "another-build" }).to_string(),
    )
    .expect("a test can write a leftover port file");
    let restarted = daemon.isograph(["restart", "--filesystem", "injected"].reference());
    assert!(
        restarted.status.success(),
        "{}",
        stderr(restarted.reference())
    );
}

#[test]
fn start_with_missing_source_files_exits_1() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let config = dir.path().join("isograph.config.json");
    std::fs::write(config.reference(), "{}\n").expect("a test can write a config file");
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.reference()).expect("a test can create its private HOME");
    let output = Command::new(isograph_bin())
        .args(["start"].reference())
        .current_dir(dir.path())
        .env("HOME", home.reference())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .output()
        .expect("the isograph binary runs");
    assert!(!output.status.success());
    let err = stderr(output.reference());
    assert!(err.contains("source_files"), "{err}");
}

#[test]
fn start_with_an_invalid_glob_exits_2() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    std::fs::write(
        dir.path().join("isograph.config.json"),
        r#"{"source_files":["src/[*.ts"]}"#,
    )
    .expect("a test can write a config file");
    let output = Daemon(dir).isograph(["start"].reference());
    assert_eq!(output.status.code(), 2.wrap_some());
    let err = stderr(output.reference());
    assert!(err.contains("invalid source_files glob src/[*.ts"), "{err}");
}

#[test]
fn the_log_contains_the_config_path() {
    let daemon = Daemon::start();
    let path = dunce::canonicalize(daemon.0.path().join("isograph.config.json"))
        .expect("the fixture exists")
        .display()
        .to_string();
    let path_in_log = path_in_json_log(path.reference());
    poll(|| {
        let log = daemon.log_text();
        (log.contains("isograph daemon up")
            && log.contains(path_in_log.reference())
            && log.contains("\"port\":"))
        .to_option()
    });
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
    poll(|| daemon.log_text().contains("hello world").to_option());
    assert!(frame.exists(), "send keeps --file");
}

#[test]
fn send_of_disk_changed_present_then_absent_exits_0() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/a.ts");
    send_json(
        daemon.reference(),
        present(path.reference(), "export const a = 1;\n"),
    );
    send_json(daemon.reference(), absent(path.reference()));
}

#[test]
fn send_of_folder_removed_exits_0() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/a.ts");
    send_json(
        daemon.reference(),
        present(path.reference(), "export const a = 1;\n"),
    );
    let folder = source_path(daemon.reference(), "src");
    send_json(
        daemon.reference(),
        serde_json::json!({
            "kind": "DiskChanged",
            "value": { "FolderRemoved": { "path": folder } }
        }),
    );
}

#[test]
fn send_with_the_daemon_stopped_fails() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let config = dir.path().join("isograph.config.json");
    std::fs::write(config.reference(), "{}\n").expect("a test can write a config file");
    let frame = write_frame(dir.path(), "{\"kind\":\"HelloWorld\"}\n");
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.reference()).expect("a test can create its private HOME");
    let output = Command::new(isograph_bin())
        .args(["send", "--file", frame.to_str().expect("utf-8")].reference())
        .current_dir(dir.path())
        .env("HOME", home.reference())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .output()
        .expect("the isograph binary runs");
    assert!(!output.status.success());
    let err = stderr(output.reference());
    assert!(err.contains("not running"), "{err}");
}

#[test]
fn send_of_not_json_fails() {
    let daemon = Daemon::start();
    poll(|| daemon.log_text().contains("isograph daemon up").to_option());
    let frame = write_frame(daemon.0.path(), "not json\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(!sent.status.success());
    let err = stderr(sent.reference());
    assert!(err.contains("Internal"), "{err}");
}

#[test]
fn send_of_unknown_kind_fails() {
    let daemon = Daemon::start();
    poll(|| daemon.log_text().contains("isograph daemon up").to_option());
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"Nope\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(!sent.status.success());
    let err = stderr(sent.reference());
    assert!(err.contains("Internal"), "{err}");
}

#[test]
fn send_is_not_in_help() {
    let output = Command::new(isograph_bin())
        .arg("--help")
        .output()
        .expect("the isograph binary runs");
    assert!(output.status.success());
    let text = stdout(output.reference());
    assert!(text.contains("start"), "{text}");
    assert!(!text.contains("send"), "{text}");
}

fn daemon_with_empty_source_files() -> Daemon {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let config = dir.path().join("isograph.config.json");
    std::fs::write(config.reference(), "{\"source_files\":[]}\n")
        .expect("a test can write a config file");
    Daemon(dir)
}

fn initialize_then_eof(child: &mut std::process::Child) {
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    write_initialize(&mut stdin);
    read_initialize_result(&mut stdout);
    drop(stdin);
    let status = child.wait().expect("the proxy exits");
    assert!(status.success(), "proxy exit: {status}");
    drop(stdout);
}

#[test]
fn lsp_is_in_help() {
    let output = Command::new(isograph_bin())
        .arg("--help")
        .output()
        .expect("the isograph binary runs");
    assert!(output.status.success());
    let text = stdout(output.reference());
    assert!(text.contains("lsp"), "{text}");
    let lsp_help = Command::new(isograph_bin())
        .args(["lsp", "--help"].reference())
        .output()
        .expect("the isograph binary runs");
    assert!(lsp_help.status.success());
    let text = stdout(lsp_help.reference());
    assert!(text.contains("config"), "{text}");
    assert!(!text.contains("--stdio"), "{text}");
}

#[test]
fn lsp_with_the_daemon_stopped_starts_it() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    initialize_then_eof(&mut child);
    assert!(daemon.isograph(["status"].reference()).status.success());
    let _ = daemon.isograph(STOP);
}

#[test]
fn lsp_with_the_daemon_already_running_dials_it() {
    let daemon = Daemon::start();
    let recorded = stdout(daemon.isograph(["status"].reference()).reference());
    let mut child = daemon.spawn(["lsp"].reference());
    initialize_then_eof(&mut child);
    assert_eq!(
        stdout(daemon.isograph(["status"].reference()).reference()),
        recorded
    );
}

#[test]
fn lsp_with_no_config_exits_1() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let output = Command::new(isograph_bin())
        .args(["lsp"].reference())
        .current_dir(dir.path())
        .output()
        .expect("the isograph binary runs");
    assert!(!output.status.success());
    assert!(stdout(output.reference()).is_empty());
    let err = stderr(output.reference());
    assert!(err.contains("no isograph.config"), "{err}");
}

#[test]
fn lsp_with_an_empty_object_config_exits_1() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let config = dir.path().join("isograph.config.json");
    std::fs::write(config.reference(), "{}\n").expect("a test can write a config file");
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.reference()).expect("a test can create its private HOME");
    let output = Command::new(isograph_bin())
        .args(["lsp"].reference())
        .current_dir(dir.path())
        .env("HOME", home.reference())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .output()
        .expect("the isograph binary runs");
    assert!(!output.status.success());
    let err = stderr(output.reference());
    assert!(err.contains("source_files"), "{err}");
    assert!(!err.contains("could not start the daemon"), "{err}");
}

fn read_shown_message(stdout: &mut impl BufRead) -> String {
    let Message::Notification(shown) = read_message(stdout) else {
        panic!("a notification has the message");
    };
    assert_eq!(shown.method, ShowMessage::METHOD);
    shown.params["message"]
        .as_str()
        .expect("the message is text")
        .to_owned()
}

#[test]
fn the_editor_shows_once_why_no_daemon_starts() {
    let daemon = new_project();
    write_project_file(daemon.reference(), "isograph.config.json", "{}");
    let mut child = daemon.spawn(["lsp"].reference());
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    write_initialize(&mut stdin);
    read_initialize_result(&mut stdout);
    let message = read_shown_message(&mut stdout);
    assert!(
        message.contains("missing field `source_files`"),
        "{message}"
    );

    drop(stdin);
    assert!(!child.wait().expect("the proxy exits").success());
    assert!(
        Message::read(&mut stdout)
            .expect("the output ends after a message")
            .is_none()
    );
}

#[test]
fn lsp_with_empty_stdin_exits_0_and_leaves_the_daemon() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    drop(child.stdin.take());
    let stdout = child.stdout.take();
    let status = child.wait().expect("the proxy exits");
    assert!(status.success(), "proxy exit: {status}");
    drop(stdout);
    assert!(daemon.isograph(["status"].reference()).status.success());
    let _ = daemon.isograph(STOP);
}

#[test]
fn lsp_two_proxies_share_one_daemon() {
    let daemon = Daemon::start();
    let recorded = stdout(daemon.isograph(["status"].reference()).reference());
    let mut first = daemon.spawn(["lsp"].reference());
    let mut second = daemon.spawn(["lsp"].reference());
    let mut first_in = first.stdin.take().expect("the child has stdin");
    let mut second_in = second.stdin.take().expect("the child has stdin");
    let mut first_out = BufReader::new(first.stdout.take().expect("the child has stdout"));
    let mut second_out = BufReader::new(second.stdout.take().expect("the child has stdout"));
    write_initialize(&mut first_in);
    write_initialize(&mut second_in);
    read_initialize_result(&mut first_out);
    read_initialize_result(&mut second_out);
    drop(first_in);
    drop(second_in);
    assert!(first.wait().expect("the proxy exits").success());
    assert!(second.wait().expect("the proxy exits").success());
    drop(first_out);
    drop(second_out);
    assert_eq!(
        stdout(daemon.isograph(["status"].reference()).reference()),
        recorded
    );
    let _ = daemon.isograph(STOP);
}

#[test]
fn lsp_forwards_config_to_nested_start() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let cwd = dir.path().join("cwd");
    std::fs::create_dir_all(cwd.reference()).expect("a test can create cwd");
    let config = dir.path().join("other/isograph.config.json");
    std::fs::create_dir_all(config.parent().expect("the config has a parent"))
        .expect("a test can create the config directory");
    std::fs::write(config.reference(), "{\"source_files\":[]}\n")
        .expect("a test can write a config file");
    let home = dir.path().join("home");
    std::fs::create_dir_all(home.reference()).expect("a test can create its private HOME");
    let config_flag = config.to_str().expect("utf-8");
    let mut child = Command::new(isograph_bin())
        .args(["lsp", "--config", config_flag].reference())
        .current_dir(cwd.reference())
        .env("HOME", home.reference())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .expect("the isograph binary runs");
    initialize_then_eof(&mut child);
    let status = Command::new(isograph_bin())
        .args(["status", "--config", config_flag].reference())
        .current_dir(cwd.reference())
        .env("HOME", home.reference())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .output()
        .expect("the isograph binary runs");
    assert!(
        status.status.success(),
        "stdout: {} stderr: {}",
        stdout(status.reference()),
        stderr(status.reference())
    );
    let _ = Command::new(isograph_bin())
        .args(["stop", "--force", "--config", config_flag].reference())
        .current_dir(cwd.reference())
        .env("HOME", home.reference())
        .env("XDG_STATE_HOME", home.join("state"))
        .env("LOCALAPPDATA", home.join("appdata"))
        .output();
}

#[test]
fn lsp_stdio_flag_is_ignored() {
    let daemon = Daemon::start();
    let mut child = daemon.spawn(["lsp", "--stdio"].reference());
    initialize_then_eof(&mut child);
}

#[test]
fn errors_closes_its_output_although_the_daemon_keeps_running() {
    let daemon = new_project();
    write_project_file(
        daemon.reference(),
        "isograph.config.json",
        r#"{"source_files":[]}"#,
    );
    // `output` returns only when every process that holds the pipe closed it.
    let errors = daemon.isograph(["errors"].reference());
    assert_eq!(stdout(errors.reference()).trim_end(), "0 errors");
    let status = daemon.isograph(["status"].reference());
    assert!(stdout(status.reference()).contains("is running"));
}

#[test]
fn errors_watch_exits_2_when_the_daemon_stops() {
    let daemon = Daemon::start();
    let mut child = daemon.spawn(["errors", "--watch"].reference());
    let mut initial = String::new();
    BufReader::new(child.stdout.as_mut().expect("the test pipes stdout"))
        .read_line(&mut initial)
        .expect("the test can read the initial report");
    assert_eq!(initial.trim_end(), "0 errors");

    assert!(daemon.isograph(STOP).status.success());
    let status = child.wait().expect("the test can wait for the watcher");
    assert_eq!(status.code(), 2.wrap_some());
}

#[test]
fn stop_after_send_exits_without_force() {
    let daemon = Daemon::start();
    poll(|| daemon.log_text().contains("isograph daemon up").to_option());
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
    poll(|| daemon.log_text().contains("hello world").to_option());
    let stopped = daemon.isograph(STOP);
    assert!(
        stopped.status.success(),
        "stdout: {} stderr: {}",
        stdout(stopped.reference()),
        stderr(stopped.reference())
    );
    poll(|| (!daemon.isograph(["status"].reference()).status.success()).to_option());
    poll(|| daemon.log_text().contains("kill: exiting").to_option());
    #[cfg(windows)]
    assert!(!daemon.log_text().contains("SIGTERM: quitting"));
    #[cfg(not(windows))]
    assert!(daemon.log_text().contains("SIGTERM: quitting"));
}

#[test]
fn two_sends_then_stop_exits_without_force() {
    let daemon = Daemon::start();
    poll(|| daemon.log_text().contains("isograph daemon up").to_option());
    for _ in 0..2 {
        let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
        let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
        assert!(
            sent.status.success(),
            "stdout: {} stderr: {}",
            stdout(sent.reference()),
            stderr(sent.reference())
        );
    }
    poll(|| daemon.log_text().contains("hello world").to_option());
    let stopped = daemon.isograph(STOP);
    assert!(
        stopped.status.success(),
        "stdout: {} stderr: {}",
        stdout(stopped.reference()),
        stderr(stopped.reference())
    );
    poll(|| (!daemon.isograph(["status"].reference()).status.success()).to_option());
    poll(|| daemon.log_text().contains("kill: exiting").to_option());
    #[cfg(windows)]
    assert!(!daemon.log_text().contains("SIGTERM: quitting"));
    #[cfg(not(windows))]
    assert!(daemon.log_text().contains("SIGTERM: quitting"));
}

#[test]
fn truncated_body_does_not_kill_the_daemon() {
    use std::io::Write;

    let daemon = Daemon::start();
    poll(|| daemon.log_text().contains("isograph daemon up").to_option());
    let port = daemon_port(daemon.reference());
    {
        let mut stream = std::net::TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port))
            .expect("connecting to the daemon");
        stream
            .write_all(b"Content-Length: 100\r\n\r\n{")
            .expect("writing a truncated body");
    }
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
    poll(|| daemon.log_text().contains("hello world").to_option());
}

#[test]
fn stop_then_status_reports_not_running() {
    let daemon = Daemon::start();
    assert!(daemon.isograph(["status"].reference()).status.success());
    let stopped = daemon.isograph(STOP);
    assert!(
        stopped.status.success(),
        "stdout: {} stderr: {}",
        stdout(stopped.reference()),
        stderr(stopped.reference())
    );
    poll(|| (!daemon.isograph(["status"].reference()).status.success()).to_option());
    poll(|| daemon.log_text().contains("kill: exiting").to_option());
    #[cfg(windows)]
    assert!(!daemon.log_text().contains("SIGTERM: quitting"));
    #[cfg(not(windows))]
    assert!(daemon.log_text().contains("SIGTERM: quitting"));
}

#[test]
fn send_of_quit_then_status_reports_not_running() {
    let daemon = Daemon::start();
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"Quit\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
    poll(|| (!daemon.isograph(["status"].reference()).status.success()).to_option());
    poll(|| daemon.log_text().contains("kill: exiting").to_option());
    assert!(!daemon.log_text().contains("SIGTERM: quitting"));
}

#[test]
fn stop_when_not_running_exits_0() {
    let daemon = Daemon::start();
    assert!(daemon.isograph(STOP).status.success());
    poll(|| (!daemon.isograph(["status"].reference()).status.success()).to_option());
    let again = daemon.isograph(STOP);
    assert!(
        again.status.success(),
        "stdout: {} stderr: {}",
        stdout(again.reference()),
        stderr(again.reference())
    );
}

#[test]
fn stop_with_no_port_exits_1_and_force_destroys() {
    let daemon = Daemon::start();
    std::fs::remove_file(port_file_path(daemon.reference())).expect("the port file exists");
    let stopped = daemon.isograph(STOP);
    #[cfg(windows)]
    assert!(
        !stopped.status.success(),
        "stdout: {} stderr: {}",
        stdout(stopped.reference()),
        stderr(stopped.reference())
    );
    #[cfg(not(windows))]
    assert!(
        stopped.status.success(),
        "stdout: {} stderr: {}",
        stdout(stopped.reference()),
        stderr(stopped.reference())
    );
    let forced = daemon.isograph(["stop", "--force"].reference());
    assert!(
        forced.status.success(),
        "stdout: {} stderr: {}",
        stdout(forced.reference()),
        stderr(forced.reference())
    );
    poll(|| (!daemon.isograph(["status"].reference()).status.success()).to_option());
}

#[test]
fn start_help_contains_filesystem() {
    let output = Command::new(isograph_bin())
        .args(["start", "--help"].reference())
        .output()
        .expect("the isograph binary runs");
    assert!(output.status.success());
    let text = stdout(output.reference());
    assert!(text.contains("filesystem"), "{text}");
}

#[test]
fn watch_of_empty_source_files_logs_scan_finished() {
    let daemon = Daemon::start_watch("{\"source_files\":[]}\n");
    poll(|| {
        let log = daemon.log_text();
        (log.contains("scan finished") && log.contains("isograph daemon up")).to_option()
    });
}

#[test]
fn watch_interns_matching_files_and_skips_the_rest() {
    let daemon = {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config = dir.path().join("isograph.config.json");
        std::fs::write(
            config.reference(),
            r#"{"source_files":["src/**/*.ts","!src/**/*.test.ts"]}"#,
        )
        .expect("a test can write a config file");
        let src = dir.path().join("src");
        std::fs::create_dir_all(src.reference()).expect("a test can create src");
        std::fs::write(
            src.join("Home.ts"),
            "export const Home = iso(`fn() => HomeRoute`)\n",
        )
        .expect("a test can write Home.ts");
        let daemon = Daemon(dir);
        let output = daemon.isograph(["start"].reference());
        assert!(
            output.status.success(),
            "start failed: {}",
            String::from_utf8_lossy(output.stderr.reference())
        );
        daemon
    };
    poll(|| {
        let log = daemon.log_text();
        (log.contains("disk present") && log.contains("Home.ts")).to_option()
    });
    let src = daemon.0.path().join("src");
    std::fs::write(
        src.join("Other.ts"),
        "export const Other = iso(`fn() => Other`)\n",
    )
    .expect("a test can write Other.ts");
    poll(|| daemon.log_text().contains("Other.ts").to_option());
    std::fs::write(src.join("skip.rs"), "fn skip() {}\n").expect("a test can write skip.rs");
    std::fs::write(
        src.join("Home.test.ts"),
        "export const HomeTest = iso(`fn() => HomeTest`)\n",
    )
    .expect("a test can write Home.test.ts");
    // The daemon logs Later.ts after it handles the two files written before
    // it.
    std::fs::write(
        src.join("Later.ts"),
        "export const Later = iso(`fn() => Later`)\n",
    )
    .expect("a test can write Later.ts");
    let log = poll(|| {
        let log = daemon.log_text();
        log.contains("Later.ts").to_option().map(|()| log)
    });
    assert!(!log.contains("skip.rs"), "skip.rs should not intern: {log}");
    assert!(
        !log.contains("Home.test.ts"),
        "Home.test.ts should not intern: {log}"
    );
}

#[test]
fn a_second_start_adopts_the_running_daemon() {
    let daemon = Daemon::start();
    let again = daemon.isograph(["start"].reference());
    assert!(again.status.success());
    assert!(
        stdout(again.reference()).contains("already running"),
        "{}",
        stdout(again.reference())
    );
    assert!(daemon.isograph(["status"].reference()).status.success());
    let frame = write_frame(daemon.0.path(), "{\"kind\":\"HelloWorld\"}\n");
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
}

#[test]
fn simultaneous_starts_name_the_same_pid() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    std::fs::write(
        dir.path().join("isograph.config.json"),
        "{\"source_files\":[]}\n",
    )
    .expect("a test can write a config file");
    let daemon = Daemon(dir);
    let starts = std::iter::repeat_with(|| daemon.spawn(["start"].reference()))
        .take(4)
        .collect::<Vec<_>>();
    let pids = starts
        .into_iter()
        .map(|start| {
            let output = start.wait_with_output().expect("start exits");
            assert!(output.status.success());
            let text = stdout(output.reference());
            let (_, pid) = text.rsplit_once("(pid ").expect("start names a pid");
            pid.to_owned()
        })
        .collect::<BTreeSet<_>>();
    assert_eq!(pids.len(), 1, "{pids:?}");
}

#[test]
fn config_path_prints_the_canonical_path() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let config = dir.path().join("isograph.config.json");
    std::fs::write(config.reference(), "{}\n").expect("a test can write a config file");
    let nested = dir.path().join("src");
    std::fs::create_dir_all(nested.reference()).expect("a test can create a nested directory");
    let output = Command::new(isograph_bin())
        .args(["config-path"].reference())
        .current_dir(nested.reference())
        .output()
        .expect("the isograph binary runs");
    assert!(
        output.status.success(),
        "stderr: {}",
        stderr(output.reference())
    );
    let expected = dunce::canonicalize(config.reference()).expect("the fixture exists");
    assert_eq!(
        stdout(output.reference()).trim(),
        expected.to_str().expect("utf-8")
    );
}

#[test]
fn config_path_with_flag_prints_that_file() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let config = dir.path().join("isograph.config.json");
    std::fs::write(config.reference(), "{}\n").expect("a test can write a config file");
    let output = Command::new(isograph_bin())
        .args(["config-path", "--config", config.to_str().expect("utf-8")].reference())
        .current_dir(dir.path())
        .output()
        .expect("the isograph binary runs");
    assert!(output.status.success());
    let expected = dunce::canonicalize(config.reference()).expect("the fixture exists");
    assert_eq!(
        stdout(output.reference()).trim(),
        expected.to_str().expect("utf-8")
    );
}

#[test]
fn config_path_with_no_config_exits_1() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    let output = Command::new(isograph_bin())
        .args(["config-path"].reference())
        .current_dir(dir.path())
        .output()
        .expect("the isograph binary runs");
    assert!(!output.status.success());
    assert!(stdout(output.reference()).is_empty());
    let err = stderr(output.reference());
    assert!(err.contains("no isograph.config.json"), "{err}");
}

struct LspClient {
    writer: TcpStream,
    reader: BufReader<TcpStream>,
    next_id: i32,
}

impl LspClient {
    fn connect(port: u16) -> Self {
        let stream =
            TcpStream::connect((Ipv4Addr::LOCALHOST, port)).expect("connecting to the daemon");
        let writer = stream.try_clone().expect("cloning the stream");
        let mut client = Self {
            writer,
            reader: BufReader::new(stream),
            next_id: 2,
        };
        client.initialize();
        client
    }

    fn initialize(&mut self) {
        let id = RequestId::from(1);
        write_message(
            &mut self.writer,
            Message::Request(Request {
                id: id.clone(),
                method: Initialize::METHOD.to_owned(),
                params: serde_json::json!({ "capabilities": {} }),
            }),
        );
        let response = read_response(&mut self.reader, id.reference());
        assert!(response.error.is_none(), "{response:?}");
        write_message(
            &mut self.writer,
            Message::Notification(lsp_server::Notification {
                method: Initialized::METHOD.to_owned(),
                params: serde_json::json!({}),
            }),
        );
    }

    fn semantic_tokens_full(&mut self, uri: &str) -> Option<Vec<lsp_types::SemanticToken>> {
        let id = RequestId::from(self.next_id);
        self.next_id += 1;
        write_message(
            &mut self.writer,
            Message::Request(Request {
                id: id.clone(),
                method: SemanticTokensFullRequest::METHOD.to_owned(),
                params: serde_json::json!({ "textDocument": { "uri": uri } }),
            }),
        );
        tokens_from_response(read_response(&mut self.reader, id.reference()))
    }
}

fn write_message(writer: &mut impl Write, message: Message) {
    message.write(writer).expect("writing an lsp message");
}

fn read_message(reader: &mut impl BufRead) -> Message {
    Message::read(reader)
        .expect("reading an lsp message")
        .expect("the connection stayed open")
}

fn read_response(reader: &mut impl BufRead, expected: &RequestId) -> lsp_server::Response {
    loop {
        let Message::Response(response) = read_message(reader) else {
            continue;
        };
        assert_eq!(&response.id, expected);
        return response;
    }
}

fn tokens_from_response(response: lsp_server::Response) -> Option<Vec<lsp_types::SemanticToken>> {
    assert!(response.error.is_none(), "{response:?}");
    let value = response.result?;
    if value.is_null() {
        return None;
    }
    match serde_json::from_value(value).expect("the result is SemanticTokensResult") {
        lsp_types::SemanticTokensResult::Tokens(tokens) => tokens.data.wrap_some(),
        lsp_types::SemanticTokensResult::Partial(_) => {
            panic!("the daemon does not send partial semantic tokens")
        }
    }
}

fn source_path(daemon: &Daemon, relative: &str) -> std::path::PathBuf {
    dunce::canonicalize(daemon.0.path())
        .expect("the fixture exists")
        .join(relative)
}

fn file_uri(path: &std::path::Path) -> String {
    url::Url::from_file_path(path)
        .expect("the path is absolute")
        .to_string()
}

fn send_json(daemon: &Daemon, value: serde_json::Value) {
    let frame = write_frame(daemon.0.path(), value.to_string().as_str());
    let sent = daemon.isograph(["send", "--file", frame.to_str().expect("utf-8")].reference());
    assert!(
        sent.status.success(),
        "stdout: {} stderr: {}",
        stdout(sent.reference()),
        stderr(sent.reference())
    );
}

fn present(path: &std::path::Path, contents: &str) -> serde_json::Value {
    serde_json::json!({
        "kind": "DiskChanged",
        "value": {
            "File": {
                "path": path,
                "presence": { "Present": contents }
            }
        }
    })
}

fn absent(path: &std::path::Path) -> serde_json::Value {
    serde_json::json!({
        "kind": "DiskChanged",
        "value": {
            "File": {
                "path": path,
                "presence": "Absent"
            }
        }
    })
}

const CONTENTS: &str = "export const Home = iso(`fn() => HomeRoute`)";
const KEYWORD: u32 = 0;

#[test]
fn send_of_a_present_iso_literal_returns_loadable_as_keyword() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/Home.ts");
    assert!(!path.exists(), "injected send does not write the path");
    send_json(daemon.reference(), present(path.reference(), CONTENTS));
    settle();
    let mut client = LspClient::connect(daemon_port(daemon.reference()));
    let uri = file_uri(path.reference());
    let tokens = client
        .semantic_tokens_full(uri.as_str())
        .expect("the test interned this path");
    assert!(!path.exists(), "injected send does not write the path");
    assert_eq!(tokens[0].delta_line, 0);
    assert_eq!(tokens[0].token_type, KEYWORD);
    assert_eq!(tokens[0].length, 2);
    assert_eq!(
        tokens[0].delta_start,
        "export const Home = iso(`".encode_utf16().count() as u32
    );
}

#[test]
fn the_daemon_answers_for_a_file_that_makes_swc_panic() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/Home.ts");
    send_json(
        daemon.reference(),
        present(
            path.reference(),
            &(CONTENTS.to_owned() + "\nconst y = -`\\u`;"),
        ),
    );
    settle();
    let mut client = LspClient::connect(daemon_port(daemon.reference()));
    let tokens = client
        .semantic_tokens_full(file_uri(path.reference()).as_str())
        .expect("the test interned this path");
    assert_eq!(tokens[0].token_type, KEYWORD);
}

#[test]
fn send_of_a_path_never_interned_returns_null_tokens() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/missing.ts");
    let mut client = LspClient::connect(daemon_port(daemon.reference()));
    let uri = file_uri(path.reference());
    assert!(client.semantic_tokens_full(uri.as_str()).is_none());
}

#[test]
fn send_of_a_present_file_with_no_iso_returns_empty_data() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/Home.ts");
    send_json(
        daemon.reference(),
        present(path.reference(), "export const x = 1;\n"),
    );
    settle();
    let mut client = LspClient::connect(daemon_port(daemon.reference()));
    let uri = file_uri(path.reference());
    let tokens = client
        .semantic_tokens_full(uri.as_str())
        .expect("the test interned this path");
    assert!(tokens.is_empty());
}

#[test]
fn send_of_absent_after_present_returns_null_tokens() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/Home.ts");
    send_json(daemon.reference(), present(path.reference(), CONTENTS));
    settle();
    let mut client = LspClient::connect(daemon_port(daemon.reference()));
    let uri = file_uri(path.reference());
    let _present = client
        .semantic_tokens_full(uri.as_str())
        .expect("the test interned this path");
    send_json(daemon.reference(), absent(path.reference()));
    settle();
    assert!(client.semantic_tokens_full(uri.as_str()).is_none());
}

#[test]
fn send_prefix_increments_delta_line_and_keeps_keyword() {
    let daemon = Daemon::start();
    let path = source_path(daemon.reference(), "src/Home.ts");
    send_json(daemon.reference(), present(path.reference(), CONTENTS));
    settle();
    let mut client = LspClient::connect(daemon_port(daemon.reference()));
    let uri = file_uri(path.reference());
    let before = client
        .semantic_tokens_full(uri.as_str())
        .expect("the test interned this path");
    send_json(
        daemon.reference(),
        present(path.reference(), &("const x = 1;\n".to_owned() + CONTENTS)),
    );
    settle();
    let after = client
        .semantic_tokens_full(uri.as_str())
        .expect("the test interned this path");
    assert_eq!(after[0].delta_line, 1);
    assert_eq!(after[0].delta_start, before[0].delta_start);
    assert_eq!(after[0].token_type, KEYWORD);
    assert_eq!(after[0].length, 2);
}

#[test]
fn semantic_tokens_see_the_boot_scan_and_a_later_edit_on_disk() {
    let dir = tempfile::tempdir().expect("a test can create a temp directory");
    std::fs::create_dir_all(dir.path().join("src")).expect("a test can create src");
    std::fs::write(dir.path().join("src/Home.ts"), CONTENTS).expect("a test can write a source");
    std::fs::write(
        dir.path().join("isograph.config.json"),
        "{\"source_files\":[\"src/**\"]}",
    )
    .expect("a test can write a config file");
    let daemon = Daemon(dir);
    let output = daemon.isograph(["start"].reference());
    assert!(
        output.status.success(),
        "start failed: {}",
        String::from_utf8_lossy(output.stderr.reference())
    );
    let path = source_path(daemon.reference(), "src/Home.ts");
    let mut client = LspClient::connect(daemon_port(daemon.reference()));
    let tokens = client
        .semantic_tokens_full(file_uri(path.reference()).as_str())
        .expect("the boot scan interned this path");
    assert_eq!(tokens[0].token_type, KEYWORD);
    assert_eq!(tokens[0].length, 2);
    std::fs::write(path.reference(), "").expect("a test can edit a source");
    poll(|| {
        client
            .semantic_tokens_full(file_uri(path.reference()).as_str())
            .is_some_and(|tokens| tokens.is_empty())
            .to_option()
    });
}

#[test]
fn lsp_on_stdio_returns_semantic_tokens_for_an_opened_document() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    write_initialize(&mut stdin);
    read_initialize_result(&mut stdout);
    write_message(
        &mut stdin,
        Message::Notification(lsp_server::Notification {
            method: Initialized::METHOD.to_owned(),
            params: serde_json::json!({}),
        }),
    );
    let uri = file_uri(source_path(daemon.reference(), "src/Home.ts").reference());
    write_message(
        &mut stdin,
        Message::Notification(lsp_server::Notification {
            method: DidOpenTextDocument::METHOD.to_owned(),
            params: serde_json::json!({
                "textDocument": {
                    "uri": uri,
                    "languageId": "typescript",
                    "version": 1,
                    "text": CONTENTS
                }
            }),
        }),
    );
    let id = RequestId::from(2);
    write_message(
        &mut stdin,
        Message::Request(Request {
            id: id.clone(),
            method: SemanticTokensFullRequest::METHOD.to_owned(),
            params: serde_json::json!({ "textDocument": { "uri": uri } }),
        }),
    );
    let tokens = tokens_from_response(read_response(&mut stdout, id.reference()))
        .expect("the test opened this document");
    assert!(!tokens.is_empty());
    drop(stdin);
    child.wait().expect("the proxy exits");
}

/// Writes the executable to a new file at `path`, as a rebuild does. Windows
/// can rename the file of a running executable, but cannot delete it.
fn install_isograph(path: &Path) {
    let previous = path.with_extension("previous");
    let _ = std::fs::rename(path, previous.reference());
    let _ = std::fs::remove_file(previous);
    // Linux does not run a file that a process has open for writing. A process
    // that another test starts inherits this process's handles until it runs
    // its own executable, so `cp` writes the copy.
    #[cfg(unix)]
    {
        let copied = Command::new("cp")
            .arg(isograph_bin())
            .arg(path)
            .status()
            .expect("unix has cp");
        assert!(copied.success());
    }
    #[cfg(windows)]
    std::fs::copy(isograph_bin(), path).expect("a test can copy the executable");
}

/// Initializes the session with an editor that supports a refresh of the
/// semantic tokens, and opens one document.
fn open_document(stdin: &mut impl Write, stdout: &mut impl BufRead, uri: &str) {
    write_message(
        stdin,
        Message::Request(Request {
            id: RequestId::from(1),
            method: Initialize::METHOD.to_owned(),
            params: serde_json::json!({
                "capabilities": { "workspace": { "semanticTokens": { "refreshSupport": true } } }
            }),
        }),
    );
    read_initialize_result(stdout);
    write_message(
        stdin,
        Message::Notification(lsp_server::Notification {
            method: Initialized::METHOD.to_owned(),
            params: serde_json::json!({}),
        }),
    );
    write_message(
        stdin,
        Message::Notification(lsp_server::Notification {
            method: DidOpenTextDocument::METHOD.to_owned(),
            params: serde_json::json!({
                "textDocument": {
                    "uri": uri,
                    "languageId": "typescript",
                    "version": 1,
                    "text": CONTENTS
                }
            }),
        }),
    );
}

fn semantic_tokens(
    stdin: &mut impl Write,
    stdout: &mut impl BufRead,
    uri: &str,
    id: i32,
) -> Vec<lsp_types::SemanticToken> {
    let id = RequestId::from(id);
    write_message(
        stdin,
        Message::Request(Request {
            id: id.clone(),
            method: SemanticTokensFullRequest::METHOD.to_owned(),
            params: serde_json::json!({ "textDocument": { "uri": uri } }),
        }),
    );
    tokens_from_response(read_response(stdout, id.reference()))
        .expect("the test opened this document")
}

/// Waits for the refresh that the proxy requests after a reconnect, and answers
/// it.
fn answer_refresh(stdin: &mut impl Write, stdout: &mut impl BufRead) {
    let refresh = loop {
        if let Message::Request(request) = read_message(stdout)
            && request.method == SemanticTokensRefresh::METHOD
        {
            break request;
        }
    };
    write_message(
        stdin,
        Message::Response(lsp_server::Response {
            id: refresh.id,
            result: serde_json::Value::Null.wrap_some(),
            error: None,
        }),
    );
}

#[test]
fn lsp_survives_a_rebuild_and_a_daemon_restart() {
    let daemon = daemon_with_empty_source_files();
    let executable = daemon
        .0
        .path()
        .join(format!("isograph{}", std::env::consts::EXE_SUFFIX));
    install_isograph(executable.as_path());
    let mut child = daemon.spawn_at(executable.as_path(), ["lsp"].reference());
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    let uri = file_uri(source_path(daemon.reference(), "src/Home.ts").reference());
    open_document(&mut stdin, &mut stdout, uri.as_str());
    let before = semantic_tokens(&mut stdin, &mut stdout, uri.as_str(), 2);
    assert_eq!(before[0].token_type, KEYWORD);

    install_isograph(executable.as_path());
    let restarted = daemon.isograph_at(executable.as_path(), ["restart"].reference());
    assert!(
        restarted.status.success(),
        "stderr: {}",
        stderr(restarted.reference())
    );
    answer_refresh(&mut stdin, &mut stdout);

    let after = semantic_tokens(&mut stdin, &mut stdout, uri.as_str(), 3);
    assert_eq!(after, before);
    drop(stdin);
    let status = child.wait().expect("the proxy exits");
    assert!(status.success(), "proxy exit: {status}");
}

#[test]
fn the_editor_shows_why_a_stopped_daemon_does_not_start_again() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    // The open stream shows that the proxy does not end because of the editor.
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    write_initialize(&mut stdin);
    read_initialize_result(&mut stdout);

    write_project_file(daemon.reference(), "isograph.config.json", "{}");
    assert!(daemon.isograph(STOP).status.success());

    let message = read_shown_message(&mut stdout);
    assert!(
        message.contains("missing field `source_files`"),
        "{message}"
    );
    assert!(!child.wait().expect("the proxy exits").success());
}

#[cfg(unix)]
fn crash(daemon: &Daemon) {
    let port_file =
        std::fs::read_to_string(port_file_path(daemon)).expect("the daemon wrote its port file");
    let port_file = serde_json::from_str::<serde_json::Value>(port_file.reference())
        .expect("the port file is JSON");
    let killed = Command::new("kill")
        .args(["-ABRT", port_file["pid"].to_string().as_str()].reference())
        .status()
        .expect("unix has kill");
    assert!(killed.success());
}

/// Replaces the lock file of a daemon with a folder, which no process can lock.
fn break_lock(port_file: &Path) {
    let lock = port_file.with_extension("lock");
    std::fs::remove_file(lock.as_path()).expect("the daemon created its lock file");
    std::fs::create_dir(lock).expect("a test can create a folder");
}

/// `isograph lsp` starts the daemon again after this code, and not after 2.
#[test]
fn start_exits_1_when_the_daemon_cannot_take_its_lock() {
    let daemon = Daemon::start();
    let port_file = port_file_path(daemon.reference());
    assert!(daemon.isograph(STOP).status.success());
    break_lock(port_file.as_path());
    let output = daemon.isograph(["start"].reference());
    assert_eq!(
        output.status.code(),
        Some(1),
        "{}",
        stderr(output.reference())
    );
}

#[cfg(unix)]
#[test]
fn the_editor_shows_why_a_crashed_daemon_does_not_start_again() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    // The open stream shows that the proxy does not end because of the editor.
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    write_initialize(&mut stdin);
    read_initialize_result(&mut stdout);

    break_lock(port_file_path(daemon.reference()).as_path());
    crash(daemon.reference());

    let message = read_shown_message(&mut stdout);
    assert!(
        message.contains("could not take the single-instance lock"),
        "{message}"
    );
    assert!(!child.wait().expect("the proxy exits").success());
}

#[cfg(unix)]
#[test]
fn the_proxy_starts_a_crashed_daemon_4_times_and_then_shows_a_message() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    // The open stream shows that the proxy does not end because of the editor.
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    let uri = file_uri(source_path(daemon.reference(), "src/Home.ts").reference());
    open_document(&mut stdin, &mut stdout, uri.as_str());
    for id in 2..6 {
        assert!(!semantic_tokens(&mut stdin, &mut stdout, uri.as_str(), id).is_empty());
        crash(daemon.reference());
        answer_refresh(&mut stdin, &mut stdout);
    }
    assert!(!semantic_tokens(&mut stdin, &mut stdout, uri.as_str(), 6).is_empty());
    crash(daemon.reference());

    let message = read_shown_message(&mut stdout);
    assert!(
        message.contains("crashed or did not start 5 times in 3 minutes"),
        "{message}"
    );
    let status = poll(|| child.try_wait().expect("the proxy is a child"));
    assert!(!status.success());
    // The connections of a dying process can close before its lock is free.
    poll(|| {
        let status = daemon.isograph(["status"].reference()).status;
        (!status.success()).to_option()
    });
}

fn write_project_file(daemon: &Daemon, relative: &str, contents: &str) {
    let path = daemon.0.path().join(relative);
    let folder = path.parent().expect("the file is in the project");
    std::fs::create_dir_all(folder).expect("a test can create a folder");
    std::fs::write(path.reference(), contents).expect("a test can write a project file");
}

fn new_project() -> Daemon {
    Daemon(tempfile::tempdir().expect("a test can create a temp directory"))
}

/// Returns when the daemon watches the project, because it answers no request
/// before that.
fn start(daemon: &Daemon) {
    let output = daemon.isograph(["start"].reference());
    assert!(
        output.status.success(),
        "start failed: {}",
        stderr(output.reference())
    );
    errors_text(daemon);
}

fn errors_text(daemon: &Daemon) -> String {
    stdout(daemon.isograph(["errors"].reference()).reference())
}

/// Returns a project whose config can be a script, or `None` without Node. A
/// project that contains `tsx` runs its config with that `tsx`, so this one
/// stands in for an installed package.
fn new_script_project() -> Option<Daemon> {
    Command::new("node").arg("--version").output().ok()?;
    let daemon = new_project();
    write_project_file(daemon.reference(), "package.json", r#"{"type":"module"}"#);
    write_project_file(
        daemon.reference(),
        "node_modules/tsx/dist/cli.mjs",
        r#"import { pathToFileURL } from "node:url";
const config = await import(pathToFileURL(process.argv.at(-1)));
process.stdout.write(JSON.stringify(config.default));"#,
    );
    daemon.wrap_some()
}

#[test]
fn an_edit_of_the_config_changes_the_source_files() {
    let daemon = new_project();
    write_project_file(daemon.reference(), "src/a.ts", "iso(`fn`)");
    let config = "isograph.config.json";
    write_project_file(daemon.reference(), config, r#"{"source_files":[]}"#);
    start(daemon.reference());
    assert_eq!(errors_text(daemon.reference()), "0 errors\n");
    write_project_file(daemon.reference(), config, r#"{"source_files":["src/**"]}"#);
    poll(|| {
        errors_text(daemon.reference())
            .contains("a.ts:1:")
            .to_option()
    });
}

#[test]
fn an_edit_of_the_output_directory_writes_every_file_to_the_new_folder() {
    let daemon = new_project();
    let source = "export const x = iso(`field Root.x`)(() => null)";
    write_project_file(daemon.reference(), "src/a.ts", source);
    let config = "isograph.config.json";
    let generated = |folder: &str| {
        let file = |name: &str| {
            let path = daemon.0.path().join(folder).join("__isograph").join(name);
            std::fs::read_to_string(path).ok()
        };
        Some([
            file("iso.ts")?,
            file("types.ts")?,
            file("tsconfig.json")?,
            file("entities/Root/fields/x/output_type.ts")?,
        ])
    };
    write_project_file(
        daemon.reference(),
        config,
        r#"{"source_files":["src/**"],"output_directory":"one"}"#,
    );
    start(daemon.reference());
    let one = poll(|| generated("one"));
    write_project_file(
        daemon.reference(),
        config,
        r#"{"source_files":["src/**"],"output_directory":"two"}"#,
    );
    assert_eq!(poll(|| generated("two")), one);
}

#[test]
fn stop_works_while_a_config_script_runs() {
    let Some(daemon) = new_script_project() else {
        return;
    };
    let config = "isograph.config.js";
    write_project_file(
        daemon.reference(),
        config,
        "export default { source_files: [] };",
    );
    start(daemon.reference());
    // The script ends by itself, so that the test leaves no process behind.
    write_project_file(
        daemon.reference(),
        config,
        r#"import fs from "node:fs";
fs.writeFileSync("running", "");
Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 20000);
export default { source_files: [] };"#,
    );
    poll(|| daemon.0.path().join("running").exists().to_option());
    let stopped = daemon.isograph(STOP);
    assert!(stopped.status.success(), "{}", stderr(stopped.reference()));
}

#[test]
fn errors_prints_the_invalid_config_of_a_running_daemon() {
    let daemon = new_project();
    let config = "isograph.config.json";
    write_project_file(daemon.reference(), config, r#"{"source_files":[]}"#);
    start(daemon.reference());
    write_project_file(daemon.reference(), config, "{}");
    let output = poll(|| {
        let output = daemon.isograph(["errors"].reference());
        (output.status.code() == 1.wrap_some())
            .to_option()
            .map(|()| output)
    });
    let text = stdout(output.reference());
    assert!(text.contains("missing field `source_files`"), "{text}");
}

#[test]
fn restart_with_an_invalid_config_leaves_the_daemon_running() {
    let daemon = new_project();
    let config = "isograph.config.json";
    write_project_file(daemon.reference(), config, r#"{"source_files":[]}"#);
    start(daemon.reference());
    write_project_file(daemon.reference(), config, "{}");
    let restarted = daemon.isograph(["restart"].reference());
    assert_eq!(restarted.status.code(), 2.wrap_some());
    assert!(daemon.isograph(["status"].reference()).status.success());
}

#[test]
fn an_edit_during_startup_is_applied() {
    let Some(daemon) = new_script_project() else {
        return;
    };
    write_project_file(daemon.reference(), "src/a.ts", "iso(`fn`)");
    // `isograph start` runs the script first, and the daemon runs it second.
    write_project_file(
        daemon.reference(),
        "isograph.config.js",
        r#"import fs from "node:fs";
if (fs.existsSync("ran")) {
  fs.writeFileSync("isograph.config.js", `export default { source_files: ["src/**"] };`);
  // On macOS a watcher that starts right after an edit can still receive the
  // event of the edit. The wait keeps the edit hidden from such a watcher.
  Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 300);
}
fs.writeFileSync("ran", "");
export default { source_files: [] };"#,
    );
    start(daemon.reference());
    poll(|| {
        errors_text(daemon.reference())
            .contains("a.ts:1:")
            .to_option()
    });
}

#[test]
fn a_config_that_is_invalid_at_startup_can_be_fixed() {
    let Some(daemon) = new_script_project() else {
        return;
    };
    write_project_file(daemon.reference(), "src/a.ts", "iso(`fn`)");
    let config = "isograph.config.js";
    // `isograph start` runs the script first, and the daemon runs it second.
    write_project_file(
        daemon.reference(),
        config,
        r#"import fs from "node:fs";
const ran = fs.existsSync("ran");
fs.writeFileSync("ran", "");
export default ran ? {} : { source_files: [] };"#,
    );
    start(daemon.reference());
    let text = errors_text(daemon.reference());
    assert!(text.contains("missing field `source_files`"), "{text}");
    write_project_file(
        daemon.reference(),
        config,
        r#"export default { source_files: ["src/**"] };"#,
    );
    poll(|| {
        errors_text(daemon.reference())
            .contains("a.ts:1:")
            .to_option()
    });
}

/// Returns a project whose daemon is not running.
fn new_model_project(model: &str) -> Daemon {
    let daemon = new_project();
    write_project_file(
        daemon.reference(),
        "isograph.config.json",
        r#"{"source_files":["**/*.iso"],"output_directory":"."}"#,
    );
    write_project_file(daemon.reference(), "model.iso", model);
    daemon
}

fn read_project_file(daemon: &Daemon, relative: &str) -> String {
    std::fs::read_to_string(daemon.0.path().join(relative)).expect("the file exists")
}

fn compile(daemon: &Daemon) -> Output {
    daemon.isograph(["compile"].reference())
}

fn assert_compiles(daemon: &Daemon) {
    let output = compile(daemon);
    assert!(output.status.success(), "{}", stderr(output.reference()));
}

#[test]
fn compile_starts_the_daemon_and_leaves_it_running() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    assert!(read_project_file(daemon.reference(), "__isograph/types.ts").contains("UserId"));
    let status = daemon.isograph(["status"].reference());
    assert!(stdout(status.reference()).contains("is running"));
}

#[test]
fn compile_includes_edits_that_the_watcher_has_not_reported() {
    let daemon = new_model_project("struct UserId(String)");
    write_project_file(daemon.reference(), "other.iso", "struct OtherId(String)");
    assert_compiles(daemon.reference());

    write_project_file(daemon.reference(), "model.iso", "struct NewId(String)");
    std::fs::remove_file(daemon.0.path().join("other.iso")).expect("the test wrote other.iso");
    write_project_file(daemon.reference(), "__isograph/stale.ts", "stale");
    std::fs::remove_file(daemon.0.path().join("__isograph/iso.ts")).expect("compile wrote iso.ts");
    assert_compiles(daemon.reference());

    let types = read_project_file(daemon.reference(), "__isograph/types.ts");
    assert!(types.contains("NewId"), "{types}");
    assert!(!types.contains("UserId"), "{types}");
    assert!(!types.contains("OtherId"), "{types}");
    assert!(!daemon.0.path().join("__isograph/stale.ts").exists());
    read_project_file(daemon.reference(), "__isograph/iso.ts");
}

struct ProjectChanges {
    _watcher: notify::RecommendedWatcher,
    changes: std::sync::mpsc::Receiver<notify::Result<notify::Event>>,
}

impl ProjectChanges {
    fn new(daemon: &Daemon) -> Self {
        use notify::Watcher;

        let (sender, changes) = std::sync::mpsc::channel();
        let mut watcher = notify::recommended_watcher(sender).expect("a test can create a watcher");
        watcher
            .watch(daemon.0.path(), notify::RecursiveMode::Recursive)
            .expect("the project exists");
        Self {
            _watcher: watcher,
            changes,
        }
    }

    fn wait_for_change(&self) {
        std::iter::from_fn(|| self.changes.recv_timeout(DEADLINE).ok())
            .map(|change| change.expect("the watcher reports the change"))
            // On Linux, reading a file is reported too.
            .find(|change| !change.kind.is_access())
            .expect("the project changes until the condition holds");
    }
}

/// Watches the project anew before each check. On Linux, a watcher does not
/// report the files that a new folder already has when the watch of it starts.
fn wait_until(daemon: &Daemon, condition: impl Fn() -> bool) {
    loop {
        let project = ProjectChanges::new(daemon);
        if condition() {
            return;
        }
        project.wait_for_change();
    }
}

fn generated_files(daemon: &Daemon) -> BTreeMap<PathBuf, String> {
    fn read(folder: &Path, files: &mut BTreeMap<PathBuf, String>) {
        std::fs::read_dir(folder)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .for_each(|entry| match std::fs::read_to_string(entry.path()) {
                Ok(text) => {
                    files.insert(entry.path(), text);
                }
                Err(_) => read(entry.path().reference(), files),
            });
    }
    let mut files = BTreeMap::new();
    read(daemon.0.path().join("__isograph").reference(), &mut files);
    files
}

fn wait_until_types_contain(daemon: &Daemon, name: &str) {
    let types = daemon.0.path().join("__isograph/types.ts");
    wait_until(daemon, || {
        std::fs::read_to_string(types.reference()).is_ok_and(|text| text.contains(name))
    });
}

/// Edits a generated file, and returns when the daemon has corrected it.
fn edit_and_wait(daemon: &Daemon) {
    let generated = generated_files(daemon);
    write_project_file(daemon, "__isograph/iso.ts", "edited");
    wait_until(daemon, || generated_files(daemon) == generated);
}

/// Adds a type to the model, and returns when the daemon has written it.
fn save_and_wait(daemon: &Daemon, name: &str) {
    let model = read_project_file(daemon, "model.iso");
    write_project_file(
        daemon,
        "model.iso",
        format!("{model}\nstruct {name}(String)").as_str(),
    );
    wait_until_types_contain(daemon, name);
}

#[test]
fn an_edited_generated_file_is_corrected_without_a_save() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    edit_and_wait(daemon.reference());
}

#[test]
fn an_edited_generated_file_outside_the_project_is_corrected_without_a_save() {
    let parent = tempfile::tempdir().expect("a test can create a temp directory");
    let daemon =
        Daemon(tempfile::tempdir_in(parent.path()).expect("a test can create a temp directory"));
    write_project_file(daemon.reference(), "model.iso", "struct UserId(String)");
    write_project_file(
        daemon.reference(),
        "isograph.config.json",
        r#"{"source_files":["*.iso"],"output_directory":"../generated"}"#,
    );
    assert_compiles(daemon.reference());
    let file = parent.path().join("generated/__isograph/iso.ts");
    let read = || std::fs::read_to_string(file.reference()).ok();
    let generated = read();
    std::fs::write(file.reference(), "edited").expect("compile wrote the folder");
    poll(|| (read() == generated).to_option());
}

#[test]
fn a_deleted_generated_folder_comes_back_without_a_save() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    let generated = generated_files(daemon.reference());
    std::fs::remove_dir_all(daemon.0.path().join("__isograph")).expect("compile wrote the folder");
    wait_until(daemon.reference(), || {
        generated_files(daemon.reference()) == generated
    });
}

#[test]
fn a_deleted_built_ins_file_comes_back_in_a_project_with_errors() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    let generated = generated_files(daemon.reference());
    write_project_file(
        daemon.reference(),
        "model.iso",
        "struct Card { id: Missing }",
    );
    assert_eq!(compile(daemon.reference()).status.code(), 1.wrap_some());
    std::fs::remove_file(daemon.0.path().join("__isograph/built_ins.iso"))
        .expect("compile wrote the file");
    wait_until(daemon.reference(), || {
        generated_files(daemon.reference()) == generated
    });
}

#[test]
fn the_types_of_a_new_source_folder_go_away_with_it() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    let generated = generated_files(daemon.reference());
    write_project_file(daemon.reference(), "new/post.iso", "struct PostId(String)");
    wait_until_types_contain(daemon.reference(), "PostId");
    std::fs::remove_dir_all(daemon.0.path().join("new")).expect("the test wrote the folder");
    wait_until(daemon.reference(), || {
        generated_files(daemon.reference()) == generated
    });
}

#[test]
fn a_corrected_folder_is_not_written_again() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    let modified = || {
        std::fs::metadata(daemon.0.path().join("__isograph/iso.ts"))
            .and_then(|metadata| metadata.modified())
            .expect("the file exists")
    };
    edit_and_wait(daemon.reference());
    let corrected = modified();
    // The daemon handles its own changes of the folder before the second save.
    save_and_wait(daemon.reference(), "PostId");
    save_and_wait(daemon.reference(), "PageId");
    assert_eq!(modified(), corrected);
}

#[test]
fn a_formatter_of_the_generated_files_stops_the_writes_until_the_next_save() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    let generated = generated_files(daemon.reference());

    let mut watch = daemon.spawn(["errors", "--watch"].reference());
    let output = BufReader::new(watch.stdout.take().expect("the test pipes stdout"));
    let (sender, lines) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        output
            .lines()
            .map_while(Result::ok)
            .try_for_each(|line| sender.send(line))
    });
    assert_eq!(
        lines.recv_timeout(DEADLINE).expect("the initial report"),
        "0 errors"
    );

    for _ in 0..2 {
        write_project_file(daemon.reference(), "__isograph/iso.ts", "formatted");
        wait_until(daemon.reference(), || {
            generated_files(daemon.reference()) == generated
        });
    }
    write_project_file(daemon.reference(), "__isograph/iso.ts", "formatted");
    std::iter::from_fn(|| lines.recv_timeout(DEADLINE).ok())
        .find(|line| line.contains("iso.ts: another program changed this file"))
        .expect("the daemon stops and reports the file");

    let errors = errors_text(daemon.reference());
    assert!(errors.contains("iso.ts: another program"), "{errors}");
    assert_eq!(
        read_project_file(daemon.reference(), "__isograph/iso.ts"),
        "formatted"
    );
    save_and_wait(daemon.reference(), "PostId");
    assert_eq!(
        read_project_file(daemon.reference(), "__isograph/iso.ts"),
        generated[daemon.0.path().join("__isograph/iso.ts").reference()]
    );

    watch.kill().expect("the test owns the process");
    watch.wait().expect("the process ends");
}

/// `git checkout` brings back the same old text of a generated file each time.
#[test]
fn switches_between_branches_with_different_sources_do_not_stop_the_writes() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    let generated = read_project_file(daemon.reference(), "__isograph/iso.ts");
    for name in ["One", "Two", "Three", "Four"] {
        write_project_file(daemon.reference(), "__isograph/iso.ts", "formatted");
        save_and_wait(daemon.reference(), name);
        assert_eq!(
            read_project_file(daemon.reference(), "__isograph/iso.ts"),
            generated
        );
    }
}

#[test]
fn format_replaces_a_file_that_is_open_for_reading() {
    let daemon = new_model_project("struct  UserId(String)");
    let _reader = std::fs::File::open(daemon.0.path().join("model.iso")).expect("the file exists");
    let output = daemon.isograph(["format"].reference());
    assert!(output.status.success(), "{}", stderr(output.reference()));
    assert_eq!(
        read_project_file(daemon.reference(), "model.iso"),
        "struct UserId(String)\n"
    );
}

#[test]
fn format_check_fails_for_a_file_that_is_not_formatted_and_does_not_change_it() {
    let unformatted = "struct  UserId(String)";
    let daemon = new_model_project(unformatted);
    let output = daemon.isograph(["format", "--check"].reference());
    assert_eq!(output.status.code(), 1.wrap_some());
    let errors = stderr(output.reference());
    assert!(errors.contains("model.iso needs formatting"), "{errors}");
    assert_eq!(
        read_project_file(daemon.reference(), "model.iso"),
        unformatted
    );
}

#[test]
fn format_fails_for_a_file_with_a_syntax_error_and_prints_its_position() {
    let daemon = new_model_project("struct UserId(String)\nstruct Name(String");
    let output = daemon.isograph(["format"].reference());
    assert_eq!(output.status.code(), 1.wrap_some());
    let errors = stderr(output.reference());
    assert!(errors.contains("model.iso:2:12: "), "{errors}");
}

#[test]
fn compile_uses_the_config_on_disk() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    write_project_file(
        daemon.reference(),
        "isograph.config.json",
        r#"{"source_files":["*.iso"],"output_directory":"generated"}"#,
    );
    assert_compiles(daemon.reference());
    read_project_file(daemon.reference(), "generated/__isograph/types.ts");
}

#[test]
fn compile_prints_an_invalid_config_and_keeps_the_artifacts() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    write_project_file(daemon.reference(), "isograph.config.json", "{}");
    let output = compile(daemon.reference());
    assert_eq!(output.status.code(), 1.wrap_some());
    let errors = stdout(output.reference());
    assert!(errors.contains("missing field `source_files`"), "{errors}");
    assert!(read_project_file(daemon.reference(), "__isograph/types.ts").contains("UserId"));
}

/// Returns a project in the folder `parent/__isograph`, with an output
/// directory that makes this folder the artifact folder.
fn new_project_in_its_artifact_folder(parent: &Path) -> Daemon {
    let folder = tempfile::Builder::new()
        .prefix("__isograph")
        .rand_bytes(0)
        .tempdir_in(parent)
        .expect("a test can create a temp directory");
    let daemon = Daemon(folder);
    write_project_file(daemon.reference(), "model.iso", "struct UserId(String)");
    write_project_file(
        daemon.reference(),
        "isograph.config.json",
        r#"{"source_files":["*.iso"],"output_directory":".."}"#,
    );
    daemon
}

fn assert_project_is_left(daemon: &Daemon) {
    read_project_file(daemon, "isograph.config.json");
    read_project_file(daemon, "model.iso");
    assert!(!daemon.0.path().join("types.ts").exists());
}

#[test]
fn an_artifact_folder_that_holds_the_config_is_an_error() {
    let parent = tempfile::tempdir().expect("a test can create a temp directory");
    let daemon = new_project_in_its_artifact_folder(parent.path());
    for command in ["start", "compile", "errors", "graph"] {
        let output = daemon.isograph([command].reference());
        assert_eq!(output.status.code(), 2.wrap_some(), "{command}");
        let error = stderr(output.reference());
        assert!(error.contains("it holds the config"), "{command}: {error}");
        assert_project_is_left(daemon.reference());
    }
}

#[test]
fn a_running_daemon_does_not_delete_the_folder_of_the_config() {
    let parent = tempfile::tempdir().expect("a test can create a temp directory");
    let daemon = new_project_in_its_artifact_folder(parent.path());
    let config = read_project_file(daemon.reference(), "isograph.config.json");
    write_project_file(
        daemon.reference(),
        "isograph.config.json",
        r#"{"source_files":["*.iso"],"output_directory":"generated"}"#,
    );
    assert_compiles(daemon.reference());
    write_project_file(daemon.reference(), "isograph.config.json", config.as_str());
    let output = compile(daemon.reference());
    assert_eq!(output.status.code(), 1.wrap_some());
    let errors = stdout(output.reference());
    assert!(errors.contains("it holds the config"), "{errors}");
    assert_project_is_left(daemon.reference());
}

#[test]
fn compile_prints_source_errors_and_writes_only_the_built_ins() {
    let daemon = new_model_project("struct Card { id: Missing }");
    let output = compile(daemon.reference());
    assert_eq!(output.status.code(), 1.wrap_some());
    let errors = stdout(output.reference());
    assert!(errors.contains("model.iso:1:19"), "{errors}");
    let built_ins = daemon.0.path().join("__isograph/built_ins.iso");
    assert!(
        generated_files(daemon.reference())
            .keys()
            .eq([built_ins.reference()])
    );
}

#[test]
fn graph_prints_the_diagram_of_a_project_with_errors() {
    let daemon = new_model_project("struct Card { id: Missing }");
    let output = daemon.isograph(["graph"].reference());
    assert_eq!(output.status.code(), 0.wrap_some());
    let diagram = stdout(output.reference());
    assert!(diagram.contains("flowchart LR"), "{diagram}");
}

#[test]
fn graph_prints_the_format_of_the_option() {
    let daemon = new_model_project("struct Card { id: String }");
    let output = daemon.isograph(["graph", "--format", "graphviz"].reference());
    assert_eq!(output.status.code(), 0.wrap_some());
    let diagram = stdout(output.reference());
    assert!(diagram.starts_with("digraph {"), "{diagram}");
}

fn make_unreadable(daemon: &Daemon, relative: &str) {
    std::fs::write(daemon.0.path().join(relative), [0xff]).expect("the test owns the project");
}

#[test]
fn an_unreadable_source_is_reported_beside_other_errors_and_keeps_the_artifacts() {
    let daemon = new_model_project("struct UserId(String)");
    assert_compiles(daemon.reference());
    make_unreadable(daemon.reference(), "model.iso");
    assert_eq!(compile(daemon.reference()).status.code(), 1.wrap_some());
    assert!(read_project_file(daemon.reference(), "__isograph/types.ts").contains("UserId"));
    write_project_file(daemon.reference(), "b.iso", "struct Card { id: Missing }");
    for command in ["compile", "errors"] {
        let output = daemon.isograph([command].reference());
        assert_eq!(output.status.code(), 1.wrap_some(), "{command}");
        let errors = stdout(output.reference());
        assert!(errors.contains("model.iso: The file"), "{errors}");
        assert!(errors.contains("b.iso:1:19"), "{errors}");
    }
}

#[test]
fn errors_watch_reports_a_source_that_becomes_unreadable() {
    let daemon = new_model_project("struct UserId(String)");
    let mut child = daemon.spawn(["errors", "--watch"].reference());
    let mut lines = BufReader::new(child.stdout.take().expect("the test pipes stdout"))
        .lines()
        .map(|line| line.expect("the output is UTF-8"));
    assert_eq!(lines.next(), "0 errors".to_owned().wrap_some());
    make_unreadable(daemon.reference(), "model.iso");
    assert!(lines.any(|line| line.contains("model.iso: The file")));
    assert!(daemon.isograph(STOP).status.success());
    child.wait().expect("the command ends with the daemon");
}

#[cfg(unix)]
#[test]
fn compile_fails_when_it_cannot_write_the_artifacts() {
    use std::os::unix::fs::PermissionsExt;

    let daemon = new_model_project("struct UserId(String)");
    write_project_file(
        daemon.reference(),
        "isograph.config.json",
        r#"{"source_files":["*.iso"],"output_directory":"generated"}"#,
    );
    let generated = daemon.0.path().join("generated");
    std::fs::create_dir(generated.reference()).expect("the test owns the project");
    std::fs::set_permissions(generated, std::fs::Permissions::from_mode(0o555))
        .expect("the test owns the project");
    let output = compile(daemon.reference());
    assert_eq!(output.status.code(), 2.wrap_some());
    assert!(stderr(output.reference()).contains("__isograph"));
}

#[cfg(target_os = "linux")]
#[test]
fn compile_reports_a_source_path_that_is_not_utf8() {
    use std::os::unix::ffi::OsStrExt;

    let daemon = new_model_project("");
    let path = std::ffi::OsStr::from_bytes(b"invalid-\xff.iso");
    std::fs::write(daemon.0.path().join(path), "struct Id(String)")
        .expect("the test owns the project");
    let output = compile(daemon.reference());
    assert_eq!(output.status.code(), 2.wrap_some());
    assert!(stderr(output.reference()).contains("the path is not UTF-8"));
}
