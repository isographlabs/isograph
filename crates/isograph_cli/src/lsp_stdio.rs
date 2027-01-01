use std::collections::BTreeMap;
use std::convert::Infallible;
use std::io::{self, BufRead, BufReader, Write};
use std::net::{Shutdown, TcpStream};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::Instant;

use crossbeam::channel::{Receiver, Sender, TryRecvError};
use isograph_compiler::CompilationProfile;
use lsp_server::Message;
use lsp_types::notification::{DidOpenTextDocument, Notification, ShowMessage};
use prelude::Postfix;
use serde::Deserialize;

use crate::LspArgs;
use crate::daemon::connect_without_config;
use crate::discover::{ConfigPath, config_for_document};
use crate::lsp_client::{DaemonConnection, DaemonProcess, connect, current_exe};
use crate::lsp_frame::Frame;
use crate::lsp_proxy::{
    ConnectionId, DaemonClosedEvent, DaemonMessageEvent, OpenEvent, Outgoing, ProxyEffect,
    ProxyEvent, ProxyState, ReconnectFailedEvent, StreamEvent, handle,
};

struct ProxyIo {
    /// After a rebuild replaces the file, Linux appends ` (deleted)` to the
    /// path of this process's executable.
    executable: PathBuf,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    in_process: TcpStream,
    daemons: BTreeMap<ConfigPath, DaemonWriter>,
}

struct DaemonWriter {
    active: Sender<Infallible>,
    sender: Sender<Outgoing>,
    worker: thread::JoinHandle<()>,
}

impl ProxyIo {
    fn finish(self, state: &ProxyState, code: ExitCode) -> ExitCode {
        let workers = self
            .daemons
            .into_iter()
            .filter_map(|(config, writer)| {
                drop(writer.active);
                drop(writer.sender);
                state
                    .is_connected(&config)
                    .to_option()
                    .map(|()| writer.worker)
            })
            .collect::<Vec<_>>();
        for worker in workers {
            let _ = worker.join();
        }
        code
    }
}

#[expect(clippy::print_stderr)]
pub fn run<TProfile: CompilationProfile>(args: &LspArgs) -> ExitCode {
    let executable = match current_exe() {
        Ok(path) => path,
        Err(error) => {
            eprintln!("{error}");
            return error.exit_code();
        }
    };
    let in_process = std::env::current_dir()
        .and_then(connect_without_config::<TProfile>)
        .and_then(|writer| (writer.try_clone()?, writer).wrap_ok());
    let (reader, writer) = match in_process {
        Ok(streams) => streams,
        Err(error) => {
            eprintln!("{error}");
            return ExitCode::FAILURE;
        }
    };
    let (events, received) = crossbeam::channel::unbounded();
    let server_events = events.clone();
    thread::spawn(move || {
        read_stream(BufReader::new(reader), |event| {
            server_events.send(ProxyEvent::InProcess(event)).is_ok()
        });
    });
    let flag = args.id.config.clone();
    let editor_events = events.clone();
    thread::spawn(move || {
        read_stream(io::stdin().lock(), |event| {
            editor_events
                .send(editor_event(event, flag.as_deref()))
                .is_ok()
        });
    });
    run_event_loop(
        &received,
        ProxyIo {
            executable,
            events,
            stdout: io::stdout(),
            in_process: writer,
            daemons: BTreeMap::new(),
        },
    )
}

fn editor_event(event: StreamEvent, flag: Option<&Path>) -> ProxyEvent {
    if let StreamEvent::Message(frame) = event {
        if let Message::Notification(notification) = &frame.message
            && notification.method == DidOpenTextDocument::METHOD
            && let Ok(params) =
                lsp_types::DidOpenTextDocumentParams::deserialize(&notification.params)
        {
            let item = params.text_document;
            let config = config_for_document(&item.uri, flag);
            return ProxyEvent::Open(OpenEvent {
                frame,
                item,
                config,
            });
        }
        return ProxyEvent::Editor(StreamEvent::Message(frame));
    }
    ProxyEvent::Editor(event)
}

fn spawn_daemon_reader(
    stream: TcpStream,
    process: DaemonProcess,
    id: ConnectionId,
    active: Receiver<Infallible>,
    events: Sender<ProxyEvent>,
) {
    thread::spawn(move || {
        read_stream(BufReader::new(stream), |event| {
            let error = match event {
                StreamEvent::Message(frame) => {
                    return events
                        .send(ProxyEvent::DaemonMessage(DaemonMessageEvent {
                            id: id.clone(),
                            frame,
                        }))
                        .is_ok();
                }
                StreamEvent::Ended => None,
                StreamEvent::Failed(error) => error.wrap_some(),
            };
            if matches!(active.try_recv(), Err(TryRecvError::Disconnected)) {
                return true;
            }
            events
                .send(ProxyEvent::DaemonClosed(DaemonClosedEvent {
                    id: id.clone(),
                    exit: process.exit(),
                    error,
                }))
                .is_ok()
        });
    });
}

fn spawn_connect(
    executable: PathBuf,
    id: ConnectionId,
    events: Sender<ProxyEvent>,
) -> DaemonWriter {
    let (sender, outgoing) = crossbeam::channel::unbounded();
    let (active, still_active) = crossbeam::channel::unbounded();
    let worker = thread::spawn(move || {
        match connect(executable.as_path(), id.config.path().as_path().wrap_some()) {
            Ok(DaemonConnection {
                to_daemon,
                from_daemon,
                process,
            }) => {
                spawn_daemon_reader(from_daemon, process, id, still_active, events);
                let _ = write_daemon(to_daemon, outgoing);
            }
            Err(error) => {
                let failed = ReconnectFailedEvent {
                    id,
                    at: Instant::now(),
                    error,
                };
                let _ = events.send(ProxyEvent::ReconnectFailed(failed));
            }
        }
    });
    DaemonWriter {
        active,
        sender,
        worker,
    }
}

fn write_daemon(mut writer: TcpStream, outgoing: Receiver<Outgoing>) -> io::Result<()> {
    let written = outgoing
        .into_iter()
        .try_for_each(|message| write(&mut writer, message));
    let closed = writer.shutdown(Shutdown::Both);
    written.and(closed)
}

fn read_stream(mut reader: impl BufRead, send: impl Fn(StreamEvent) -> bool) {
    let end = loop {
        match Frame::read(&mut reader) {
            Ok(Some(frame)) => {
                if !send(StreamEvent::Message(frame)) {
                    return;
                }
            }
            Ok(None) => break StreamEvent::Ended,
            Err(error) => break StreamEvent::Failed(error),
        }
    };
    send(end);
}

fn run_event_loop(received: &Receiver<ProxyEvent>, mut io: ProxyIo) -> ExitCode {
    let mut state = ProxyState::default();
    let code = received
        .iter()
        .try_for_each(|event| {
            handle(&mut state, event)
                .into_iter()
                .try_for_each(|effect| perform(&mut io, effect))
        })
        .break_value()
        .expect("the proxy owns a sender, so only an effect ends the loop");
    io.finish(&state, code)
}

#[expect(clippy::print_stderr)]
fn perform(io: &mut ProxyIo, effect: ProxyEffect) -> ControlFlow<ExitCode> {
    let mut write_editor = |outgoing| match write(&mut io.stdout, outgoing) {
        Ok(()) => ControlFlow::Continue(()),
        Err(_) => ControlFlow::Break(ExitCode::SUCCESS),
    };
    match effect {
        ProxyEffect::WriteEditor(outgoing) => write_editor(outgoing),
        ProxyEffect::WriteInProcess(outgoing) => match write(&mut io.in_process, outgoing) {
            Ok(()) => ControlFlow::Continue(()),
            Err(error) => {
                eprintln!("{error}");
                ControlFlow::Break(ExitCode::FAILURE)
            }
        },
        ProxyEffect::WriteDaemon(effect) => {
            let _ = io.daemons[&effect.config].sender.send(effect.outgoing);
            ControlFlow::Continue(())
        }
        ProxyEffect::Connect(id) => {
            io.daemons.insert(
                id.config.clone(),
                spawn_connect(io.executable.clone(), id, io.events.clone()),
            );
            ControlFlow::Continue(())
        }
        ProxyEffect::Disconnect(config) => {
            io.daemons.remove(&config);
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
    use std::collections::BTreeMap;
    use std::io::{self, BufReader, ErrorKind, Read};
    use std::net::{Ipv4Addr, TcpListener, TcpStream};
    use std::path::{Path, PathBuf};
    use std::process::ExitCode;
    use std::thread;
    use std::time::Duration;

    use lsp_server::{Message, Notification};
    use lsp_types::notification::{DidCloseTextDocument, Initialized, Notification as _};
    use prelude::Postfix;

    use super::{DaemonWriter, ProxyIo, shell_argument, write_daemon};
    use crate::discover::config_path_for_test;
    use crate::lsp_proxy::{Outgoing, ProxyState};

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
    fn the_proxy_waits_for_the_connected_writer_to_flush_and_close_the_readers_socket() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let writer = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let mut reader_socket = writer.try_clone().unwrap();
        let (peer, _) = listener.accept().unwrap();
        for socket in [&reader_socket, &peer] {
            socket
                .set_read_timeout(Duration::from_secs(5).wrap_some())
                .unwrap();
        }
        let (sender, outgoing) = crossbeam::channel::unbounded();
        let (finished, completion) = crossbeam::channel::bounded(1);
        let worker = thread::spawn(move || {
            write_daemon(writer, outgoing).unwrap();
            finished.send(()).unwrap();
        });
        for method in [Initialized::METHOD, DidCloseTextDocument::METHOD] {
            sender
                .send(Outgoing::Composed(
                    Notification::new(method.to_owned(), ()).to(),
                ))
                .unwrap();
        }
        let config = config_path_for_test(Path::new(env!("CARGO_MANIFEST_DIR")));
        let state = ProxyState::with_connected_daemon(&config);
        let daemon = DaemonWriter {
            active: crossbeam::channel::unbounded().0,
            sender,
            worker,
        };
        let io = ProxyIo {
            executable: PathBuf::new(),
            events: crossbeam::channel::unbounded().0,
            stdout: io::stdout(),
            in_process: reader_socket.try_clone().unwrap(),
            daemons: BTreeMap::from([(config, daemon)]),
        };
        assert_eq!(io.finish(&state, ExitCode::SUCCESS), ExitCode::SUCCESS);
        completion
            .try_recv()
            .expect("the writer finished before the proxy returned");
        let mut peer = BufReader::new(peer);
        for expected in [Initialized::METHOD, DidCloseTextDocument::METHOD] {
            assert!(
                matches!(Message::read(&mut peer).unwrap(), Some(Message::Notification(notification)) if notification.method == expected)
            );
        }
        assert!(Message::read(&mut peer).unwrap().is_none());
        match reader_socket.read(&mut [0]) {
            Ok(count) => assert_eq!(count, 0),
            Err(error) => assert!(!matches!(
                error.kind(),
                ErrorKind::WouldBlock | ErrorKind::TimedOut
            )),
        }
    }
}
