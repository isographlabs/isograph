use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use crossbeam::channel::{Receiver, Sender};
use isograph_compiler::CompilationProfile;
use lsp_server::{Message, Response};
use lsp_types::notification::{Exit, Notification, ShowMessage};
use lsp_types::request::{Formatting, GotoDefinition, References, Request, WillSaveWaitUntil};
use prelude::Postfix;

use crate::LspArgs;
use crate::daemon::connect_without_config;
use crate::discover::{ConfigPath, DiscoverError};
use crate::lsp_client::{
    ConnectError, DaemonConnection, DaemonProcess, LspError, connect, current_exe,
};
use crate::lsp_frame::{Frame, ReadMessageError};
use crate::lsp_proxy::{
    DaemonClosedEvent, Outgoing, ProxyEffect, ProxyEvent, ProxyState, ReconnectFailedEvent,
    StreamEvent, handle,
};
use crate::lsp_without_daemon::NoDaemon;

struct ProxyIo<'a> {
    args: &'a LspArgs,
    /// Read once, at startup. After a rebuild replaces the file, Linux reports
    /// the path of this process's executable with ` (deleted)` appended.
    executable: PathBuf,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    daemon: DaemonWriter,
}

struct DaemonWriter {
    sender: Sender<Outgoing>,
    worker: thread::JoinHandle<()>,
}

impl ProxyIo<'_> {
    fn finish(self, state: &ProxyState, code: ExitCode) -> ExitCode {
        drop(self.daemon.sender);
        if state.is_connected() {
            let _ = self.daemon.worker.join();
        }
        code
    }
}

#[expect(clippy::print_stderr)]
pub fn run<TProfile: CompilationProfile>(args: &LspArgs) -> ExitCode {
    let (events, received) = crossbeam::channel::unbounded();
    let connected = current_exe()
        .map_err(ConnectError::NotConnected)
        .and_then(|executable| {
            let daemon = spawn_connect(executable.clone(), args.id.config.clone(), events.clone());
            match received.recv().expect("the proxy owns a sender") {
                ProxyEvent::Connected(config) => (executable, daemon, config).wrap_ok(),
                ProxyEvent::ReconnectFailed(failed) => failed.error.wrap_err(),
                _ => unreachable!("only the connection worker can send the first event"),
            }
        });
    let (executable, daemon, config) = match connected {
        Ok(connected) => connected,
        Err(error) => {
            let reason = match error {
                ConnectError::NotConnected(LspError::Discover(DiscoverError::NotFound(_))) => None,
                ConnectError::NotRunning(error) => NoDaemon::NotRunning(error).wrap_some(),
                ConnectError::NotConnected(error) => NoDaemon::NotConnected(error).wrap_some(),
            };
            if let Some(reason) = reason.as_ref() {
                eprintln!("{reason}");
            }
            if let Err(error) = serve_without_daemon::<TProfile>(reason.as_ref()) {
                eprintln!("{error}");
                return ExitCode::FAILURE;
            }
            return reason.map_or(ExitCode::SUCCESS, |reason| reason.exit_code());
        }
    };
    let editor_events = events.clone();
    thread::spawn(move || {
        read_stream(
            io::stdin().lock(),
            ProxyEvent::Editor,
            editor_events.reference(),
        );
    });
    run_event_loop(
        received.reference(),
        ProxyIo {
            args,
            executable,
            events,
            stdout: io::stdout(),
            daemon,
        },
        config,
    )
}

fn serve_without_daemon<TProfile: CompilationProfile>(
    reason: Option<&NoDaemon>,
) -> Result<(), ReadMessageError> {
    let mut to_server = connect_without_config::<TProfile>(std::env::current_dir()?)?;
    let mut from_server = BufReader::new(to_server.try_clone()?);
    let shown = reason.map(|reason| Outgoing::Composed(reason.show_message()));
    thread::spawn(move || {
        let mut messages = std::iter::from_fn(|| Frame::read(&mut from_server).ok()?)
            .map(|frame| Outgoing::Forwarded(frame.bytes));
        let initialize_response = messages.next();
        initialize_response
            .into_iter()
            .chain(shown)
            .chain(messages)
            .try_for_each(|message| write(&mut io::stdout().lock(), message))
    });
    let mut editor = io::stdin().lock();
    while let Some(Frame { bytes, message }) = Frame::read(&mut editor)? {
        match message {
            Message::Notification(notification) if notification.method == Exit::METHOD => break,
            // The files can belong to a project of another version of Isograph,
            // and a save must not reformat them. A definition can be in
            // `built_ins.iso`, which does not exist here.
            Message::Request(request)
                if matches!(
                    request.method.as_str(),
                    Formatting::METHOD
                        | WillSaveWaitUntil::METHOD
                        | GotoDefinition::METHOD
                        | References::METHOD
                ) =>
            {
                let response = Response::new_ok(request.id, ());
                write(&mut io::stdout().lock(), Outgoing::Composed(response.to()))?;
            }
            _ => write(&mut to_server, Outgoing::Forwarded(bytes))?,
        }
    }
    ().wrap_ok()
}

fn spawn_daemon_reader(stream: TcpStream, process: DaemonProcess, events: Sender<ProxyEvent>) {
    let closed = move |error| {
        ProxyEvent::DaemonClosed(DaemonClosedEvent {
            exit: process.exit(),
            error,
        })
    };
    thread::spawn(move || {
        read_stream(
            BufReader::new(stream),
            |event| match event {
                StreamEvent::Message(frame) => ProxyEvent::DaemonMessage(frame),
                StreamEvent::Ended => closed(None),
                StreamEvent::Failed(error) => closed(error.wrap_some()),
            },
            events.reference(),
        );
    });
}

fn spawn_connect(
    executable: PathBuf,
    config: Option<PathBuf>,
    events: Sender<ProxyEvent>,
) -> DaemonWriter {
    let (sender, outgoing) = crossbeam::channel::unbounded();
    let worker = thread::spawn(
        move || match connect(executable.as_path(), config.as_deref()) {
            Ok(DaemonConnection {
                to_daemon,
                from_daemon,
                process,
                config,
            }) => {
                if events.send(ProxyEvent::Connected(config)).is_err() {
                    return;
                }
                spawn_daemon_reader(from_daemon, process, events);
                let _ = write_daemon(to_daemon, outgoing);
            }
            Err(error) => {
                let failed = ReconnectFailedEvent {
                    at: Instant::now(),
                    error,
                };
                let _ = events.send(ProxyEvent::ReconnectFailed(failed));
            }
        },
    );
    DaemonWriter { sender, worker }
}

fn write_daemon(mut writer: TcpStream, outgoing: Receiver<Outgoing>) -> io::Result<()> {
    outgoing
        .into_iter()
        .try_for_each(|message| write(&mut writer, message))
}

fn read_stream(
    mut reader: impl BufRead,
    event: impl Fn(StreamEvent) -> ProxyEvent,
    events: &Sender<ProxyEvent>,
) {
    let end = loop {
        match Frame::read(&mut reader) {
            Ok(Some(frame)) => {
                if events.send(event(StreamEvent::Message(frame))).is_err() {
                    return;
                }
            }
            Ok(None) => break StreamEvent::Ended,
            Err(error) => break StreamEvent::Failed(error),
        }
    };
    let _ = events.send(event(end));
}

/// The editor's `Ended` and `Failed` exit, and its reader sends one of them, so
/// the channel does not close while this runs.
fn run_event_loop(
    received: &Receiver<ProxyEvent>,
    mut io: ProxyIo<'_>,
    config: ConfigPath,
) -> ExitCode {
    let mut state = ProxyState::new(config);
    let code = received
        .iter()
        .try_for_each(|event| {
            handle(&mut state, event)
                .into_iter()
                .try_for_each(|effect| perform(&mut io, effect))
        })
        .break_value()
        .expect("`io` has a sender of this channel, so only an effect ends the loop");
    io.finish(state.reference(), code)
}

#[expect(clippy::print_stderr)]
fn perform(io: &mut ProxyIo<'_>, effect: ProxyEffect) -> ControlFlow<ExitCode> {
    let mut write_editor = |outgoing| match write(&mut io.stdout, outgoing) {
        Ok(()) => ControlFlow::Continue(()),
        Err(_) => ControlFlow::Break(ExitCode::SUCCESS),
    };
    match effect {
        ProxyEffect::WriteEditor(outgoing) => write_editor(outgoing),
        ProxyEffect::WriteDaemon(outgoing) => {
            let _ = io.daemon.sender.send(outgoing);
            ControlFlow::Continue(())
        }
        ProxyEffect::Reconnect => {
            io.daemon = spawn_connect(
                io.executable.clone(),
                io.args.id.config.clone(),
                io.events.clone(),
            );
            ControlFlow::Continue(())
        }
        ProxyEffect::Report(error) => {
            eprintln!("{error}");
            ControlFlow::Continue(())
        }
        ProxyEffect::CapabilitiesChanged(config) => {
            let warning =
                capabilities_changed(crate::executable_name().as_str(), config.reference());
            write_editor(Outgoing::Composed(warning))
        }
        ProxyEffect::Exit(code) => ControlFlow::Break(code),
    }
}

fn write(writer: &mut impl Write, outgoing: Outgoing) -> io::Result<()> {
    match outgoing {
        Outgoing::Forwarded(bytes) => {
            writer.write_all(bytes.as_slice())?;
            writer.flush()
        }
        Outgoing::Composed(message) => message.write(writer),
    }
}

fn capabilities_changed(executable: &str, config: &ConfigPath) -> Message {
    let executable = shell_argument(executable);
    let command = if cfg!(windows) {
        format!("In PowerShell, run `& {executable} restart --config")
    } else {
        format!("Run `{executable} restart --config")
    };
    let run = match config.path().as_path().to_str() {
        Some(path) => format!("{command} {}`", shell_argument(path)),
        None => format!("{command}` followed by the original config path"),
    };
    lsp_server::Notification::new(
        ShowMessage::METHOD.to_owned(),
        lsp_types::ShowMessageParams {
            typ: lsp_types::MessageType::WARNING,
            message: format!(
                "The Isograph daemon advertised different editor capabilities. {run}, then restart the language server."
            ),
        },
    )
    .to()
}

fn shell_argument(value: &str) -> String {
    if !value.is_empty()
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-._/".contains(&c))
    {
        return value.to_owned();
    }
    #[cfg(windows)]
    let escaped = value.chars().fold(String::new(), |mut result, c| {
        if matches!(c, '\'' | '\u{2018}'..='\u{201b}') {
            result.push('\'');
        }
        result.push(c);
        result
    });
    #[cfg(not(windows))]
    let escaped = value.replace('\'', "'\\''");
    format!("'{escaped}'")
}

#[cfg(test)]
mod tests {
    use std::io::{self, BufReader};
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::path::{Path, PathBuf};
    use std::process::ExitCode;
    use std::thread;

    use lsp_server::{Message, Notification, Request, RequestId, Response};
    use lsp_types::notification::{Exit, Initialized, Notification as _};
    use lsp_types::request::{Initialize, Request as _};
    use prelude::Postfix;
    use serde_json::json;

    use super::{DaemonWriter, ProxyIo, shell_argument, write_daemon};
    use crate::discover::config_path_for_test;
    use crate::lsp_frame::Frame;
    use crate::lsp_proxy::{Outgoing, ProxyEvent, ProxyState, StreamEvent, handle};
    use crate::{ConfigFlag, LspArgs};

    #[test]
    fn a_restart_command_quotes_a_path_with_shell_metacharacters() {
        let argument = shell_argument("/O'Brien’s project/$version");
        #[cfg(windows)]
        assert_eq!(argument, "'/O''Brien'’s project/$version'");
        #[cfg(not(windows))]
        assert_eq!(argument, "'/O'\\''Brien’s project/$version'");
    }

    #[cfg(unix)]
    #[test]
    fn the_warning_requests_the_original_config_path_when_the_filename_is_not_utf8() {
        use crate::discover::{ConfigPath, absolute_path_for_test};
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = absolute_path_for_test(OsStr::from_bytes(b"/project/\xff.json"));
        let config = ConfigPath::try_from(path).unwrap();
        let Message::Notification(warning) = super::capabilities_changed("isograph", &config)
        else {
            panic!("the warning is a notification");
        };
        assert_eq!(
            warning.params["message"],
            "The Isograph daemon advertised different editor capabilities. Run `isograph restart --config` followed by the original config path, then restart the language server."
        );
    }

    #[test]
    fn the_writer_flushes_queued_frames_before_the_proxy_exits() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let writer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (peer, _) = listener.accept().unwrap();
        let (sender, outgoing) = crossbeam::channel::unbounded();
        let (finished, completion) = crossbeam::channel::bounded(1);
        let worker = thread::spawn(move || {
            write_daemon(writer, outgoing).unwrap();
            finished.send(()).unwrap();
        });
        let io = ProxyIo {
            args: &LspArgs {
                id: ConfigFlag { config: None },
                stdio: true,
            },
            executable: PathBuf::new(),
            events: crossbeam::channel::unbounded().0,
            stdout: io::stdout(),
            daemon: DaemonWriter { sender, worker },
        };
        let id = RequestId::from(1);
        let mut state =
            ProxyState::new(config_path_for_test(Path::new(env!("CARGO_MANIFEST_DIR"))));
        handle(
            &mut state,
            ProxyEvent::Editor(StreamEvent::Message(Frame {
                bytes: Vec::new(),
                message: Request::new(
                    id.clone(),
                    Initialize::METHOD.to_owned(),
                    json!({ "capabilities": {} }),
                )
                .to(),
            })),
        );
        handle(
            &mut state,
            ProxyEvent::DaemonMessage(Frame {
                bytes: Vec::new(),
                message: Response::new_ok(id, json!({ "capabilities": {} })).to(),
            }),
        );
        for method in [Initialized::METHOD, Exit::METHOD] {
            let message = Notification::new(method.to_owned(), ()).to::<Message>();
            io.daemon.sender.send(Outgoing::Composed(message)).unwrap();
        }
        assert_eq!(
            io.finish(state.reference(), ExitCode::SUCCESS),
            ExitCode::SUCCESS
        );
        completion
            .try_recv()
            .expect("the writer finished before the proxy returned");
        let mut reader = BufReader::new(peer);
        for expected in [Initialized::METHOD, Exit::METHOD] {
            assert!(
                matches!(Message::read(&mut reader).unwrap(), Some(Message::Notification(notification)) if notification.method == expected)
            );
        }
        assert!(Message::read(&mut reader).unwrap().is_none());
    }
}
