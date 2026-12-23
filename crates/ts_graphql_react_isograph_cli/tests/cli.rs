//! These tests run the built `isograph` binary with `HOME` set to a temporary
//! directory, so each daemon's lock and log are private to one test.

use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use lsp_server::{Message, Request, RequestId};
use lsp_types::notification::{DidOpenTextDocument, Initialized, Notification};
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
        let path = config.canonicalize().expect("the fixture exists");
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

    fn command(&self, args: &[&str]) -> Command {
        let home = self.0.path().join("home");
        std::fs::create_dir_all(home.reference()).expect("a test can create its private HOME");
        let mut command = Command::new(isograph_bin());
        command
            .args(args)
            .current_dir(self.0.path())
            .env("HOME", home.reference())
            .env("XDG_STATE_HOME", home.join("state"))
            .env("LOCALAPPDATA", home.join("appdata"));
        command
    }

    fn isograph(&self, args: &[&str]) -> Output {
        self.command(args)
            .output()
            .expect("the isograph binary runs")
    }

    fn spawn(&self, args: &[&str]) -> std::process::Child {
        self.command(args)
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
    let path = daemon
        .0
        .path()
        .join("isograph.config.json")
        .canonicalize()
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
    let _ = daemon.isograph(STOP);
    let listener = std::net::TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))
        .expect("binding an ephemeral port");
    let port = listener
        .local_addr()
        .expect("the leftover listener has an address")
        .port();
    drop(listener);
    std::fs::write(
        path.reference(),
        serde_json::json!({ "port": port, "pid": std::process::id() }).to_string(),
    )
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
fn the_log_contains_the_config_path() {
    let daemon = Daemon::start();
    let path = daemon
        .0
        .path()
        .join("isograph.config.json")
        .canonicalize()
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
    assert!(!frame.exists(), "send deletes --file");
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
    assert!(!frame.exists(), "send deletes --file");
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
    assert!(!frame.exists(), "send deletes --file");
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
    assert!(!frame.exists(), "send deletes --file");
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
            "export const Home = iso(`loadable Query.HomeRoute`)\n",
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
        "export const Other = iso(`loadable Query.Other`)\n",
    )
    .expect("a test can write Other.ts");
    poll(|| daemon.log_text().contains("Other.ts").to_option());
    std::fs::write(src.join("skip.rs"), "fn skip() {}\n").expect("a test can write skip.rs");
    std::fs::write(
        src.join("Home.test.ts"),
        "export const HomeTest = iso(`loadable Query.HomeTest`)\n",
    )
    .expect("a test can write Home.test.ts");
    // The daemon logs Later.ts after it handles the two files written before
    // it.
    std::fs::write(
        src.join("Later.ts"),
        "export const Later = iso(`loadable Query.Later`)\n",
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
    let expected = config.canonicalize().expect("the fixture exists");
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
    let expected = config.canonicalize().expect("the fixture exists");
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
    daemon
        .0
        .path()
        .canonicalize()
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

const CONTENTS: &str = "export const Home = iso(`loadable Query.HomeRoute`)";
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
    assert_eq!(tokens[0].length, 8);
    assert_eq!(
        tokens[0].delta_start,
        "export const Home = iso(`".encode_utf16().count() as u32
    );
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
    assert_eq!(after[0].length, 8);
}

#[test]
fn a_config_edit_applies_to_later_saves_without_a_restart() {
    let daemon = Daemon::start_watch(r#"{"source_files":["model.iso"],"output_directory":"a"}"#);
    let project = daemon.0.path();
    let port = daemon_port(daemon.reference());
    let written = |types: &str| poll(|| project.join(types).is_file().to_option());
    std::fs::write(project.join("model.iso"), "struct UserId(String)")
        .expect("the test owns the project");
    written("a/__isograph/types.ts");
    std::fs::write(
        project.join("isograph.config.json"),
        r#"{"source_files":["*.iso"],"output_directory":"b"}"#,
    )
    .expect("the test owns the project");
    written("b/__isograph/types.ts");
    std::fs::write(project.join("later.iso"), "struct LaterId(String)")
        .expect("the test owns the project");
    poll(|| {
        std::fs::read_to_string(project.join("b/__isograph/types.ts"))
            .ok()
            .filter(|types| types.contains("LaterId"))
    });
    assert_eq!(daemon_port(daemon.reference()), port);
}

/// Stands in for `bun`, the first program that loads a JavaScript config. Once
/// the daemon has published its port, it prints other settings, and only after
/// the file `answered` exists.
#[cfg(unix)]
const LOAD_EDITED_CONFIG_SLOWLY: &str = r#"#!/bin/sh
[ "$1" = -e ] || exit 0
if [ -z "$(find home -name '*.port')" ]; then
    echo '{"source_files":[],"output_directory":"."}'
    exit
fi
for _ in $(seq 100); do
    if [ -e answered ]; then
        echo '{"source_files":["*.iso"],"output_directory":"."}'
        exit
    fi
    sleep 0.1
done
exit 1
"#;

#[cfg(unix)]
#[test]
fn a_config_edit_before_the_watcher_is_registered_applies() {
    use std::os::unix::fs::PermissionsExt;

    let daemon = Daemon(tempfile::tempdir().expect("a test can create a temp directory"));
    let project = daemon.0.path();
    let write = |relative: &str, contents: &str| {
        std::fs::write(project.join(relative), contents).expect("the test owns the project");
    };
    std::fs::create_dir(project.join("bin")).expect("the test owns the project");
    write("bin/bun", LOAD_EDITED_CONFIG_SLOWLY);
    std::fs::set_permissions(
        project.join("bin/bun"),
        std::fs::Permissions::from_mode(0o755),
    )
    .expect("the test owns the project");
    write("isograph.config.js", "");
    write("model.iso", "struct UserId(String)");
    let path = std::env::var("PATH").expect("the test runs with a PATH");
    let started = daemon
        .command(["start"].reference())
        .env("PATH", format!("{}/bin:{path}", project.display()))
        .output()
        .expect("the isograph binary runs");
    assert!(started.status.success(), "{}", stderr(started.reference()));
    // The daemon answers while the edited config is still loading.
    let _client = LspClient::connect(daemon_port(daemon.reference()));
    write("answered", "");
    poll(|| project.join("__isograph/types.ts").is_file().to_option());
}

#[test]
fn semantic_tokens_right_after_a_watch_start_see_the_boot_scan() {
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
    assert_eq!(tokens[0].length, 8);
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

#[test]
fn lsp_survives_a_daemon_restart() {
    let daemon = daemon_with_empty_source_files();
    let mut child = daemon.spawn(["lsp"].reference());
    let mut stdin = child.stdin.take().expect("the child has stdin");
    let mut stdout = BufReader::new(child.stdout.take().expect("the child has stdout"));
    write_message(
        &mut stdin,
        Message::Request(Request {
            id: RequestId::from(1),
            method: Initialize::METHOD.to_owned(),
            params: serde_json::json!({
                "capabilities": { "workspace": { "semanticTokens": { "refreshSupport": true } } }
            }),
        }),
    );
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
    let semantic_tokens = |stdin: &mut std::process::ChildStdin,
                           stdout: &mut BufReader<std::process::ChildStdout>,
                           id: i32| {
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
    };
    let before = semantic_tokens(&mut stdin, &mut stdout, 2);
    assert_eq!(before[0].token_type, KEYWORD);

    let restarted = daemon.isograph(["restart"].reference());
    assert!(
        restarted.status.success(),
        "stderr: {}",
        stderr(restarted.reference())
    );
    let refresh = loop {
        if let Message::Request(request) = read_message(&mut stdout)
            && request.method == SemanticTokensRefresh::METHOD
        {
            break request;
        }
    };
    write_message(
        &mut stdin,
        Message::Response(lsp_server::Response {
            id: refresh.id,
            result: serde_json::Value::Null.wrap_some(),
            error: None,
        }),
    );

    let after = semantic_tokens(&mut stdin, &mut stdout, 3);
    assert_eq!(after, before);
    drop(stdin);
    let status = child.wait().expect("the proxy exits");
    assert!(status.success(), "proxy exit: {status}");
}
