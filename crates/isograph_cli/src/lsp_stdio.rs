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
use lsp_types::notification::{Exit, Notification};
use lsp_types::request::{Formatting, GotoDefinition, References, Request, WillSaveWaitUntil};
use prelude::Postfix;

use crate::LspArgs;
use crate::daemon::connect_without_config;
use crate::discover::DiscoverError;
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
    daemon: TcpStream,
}

#[expect(clippy::print_stderr)]
pub fn run<TProfile: CompilationProfile>(args: &LspArgs) -> ExitCode {
    let connected = current_exe()
        .map_err(ConnectError::NotConnected)
        .and_then(|executable| {
            let connection = connect(executable.as_path(), args.id.config.as_deref())?;
            (executable, connection).wrap_ok()
        });
    let (executable, connection) = match connected {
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
    let (events, received) = crossbeam::channel::unbounded();
    let editor_events = events.clone();
    thread::spawn(move || {
        read_stream(
            io::stdin().lock(),
            ProxyEvent::Editor,
            editor_events.reference(),
        );
    });
    spawn_daemon_reader(connection.from_daemon, connection.process, events.clone());
    run_event_loop(
        received.reference(),
        ProxyIo {
            args,
            executable,
            events,
            stdout: io::stdout(),
            daemon: connection.to_daemon,
        },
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
fn run_event_loop(received: &Receiver<ProxyEvent>, mut io: ProxyIo<'_>) -> ExitCode {
    let mut state = ProxyState::default();
    received
        .iter()
        .try_for_each(|event| {
            handle(&mut state, event)
                .into_iter()
                .try_for_each(|effect| perform(&mut io, effect))
        })
        .break_value()
        .expect("`io` has a sender of this channel, so only an effect ends the loop")
}

#[expect(clippy::print_stderr)]
fn perform(io: &mut ProxyIo<'_>, effect: ProxyEffect) -> ControlFlow<ExitCode> {
    match effect {
        ProxyEffect::WriteEditor(outgoing) => match write(&mut io.stdout, outgoing) {
            Ok(()) => ControlFlow::Continue(()),
            Err(_) => ControlFlow::Break(ExitCode::SUCCESS),
        },
        ProxyEffect::WriteDaemon(outgoing) => {
            // A failed write means the connection closed, and the daemon reader
            // reports the close.
            let _ = write(&mut io.daemon, outgoing);
            ControlFlow::Continue(())
        }
        ProxyEffect::Reconnect => {
            match connect(io.executable.as_path(), io.args.id.config.as_deref()) {
                Ok(DaemonConnection {
                    to_daemon,
                    from_daemon,
                    process,
                }) => {
                    spawn_daemon_reader(from_daemon, process, io.events.clone());
                    io.daemon = to_daemon;
                }
                Err(error) => {
                    let failed = ReconnectFailedEvent {
                        at: Instant::now(),
                        error,
                    };
                    let _ = io.events.send(ProxyEvent::ReconnectFailed(failed));
                }
            }
            ControlFlow::Continue(())
        }
        ProxyEffect::Report(error) => {
            eprintln!("{error}");
            ControlFlow::Continue(())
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
