use std::io::{self, BufRead, BufReader, Write};
use std::net::TcpStream;
use std::ops::ControlFlow;
use std::process::{Command, ExitCode, ExitStatus, Stdio};
use std::thread;

use crossbeam::channel::{Receiver, Sender};
use prelude::Postfix;

use crate::LspArgs;
use crate::discover::DiscoverError;
use crate::lsp_frame::Frame;
use crate::lsp_proxy::{Outgoing, ProxyEffect, ProxyEvent, ProxyState, StreamEvent, handle};

#[derive(Debug, thiserror::Error)]
enum LspError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("could not find this executable: {0}")]
    CurrentExe(io::Error),
    #[error("could not spawn isograph start: {0}")]
    Spawn(io::Error),
    #[error("isograph start failed: {0}")]
    Start(ExitStatus),
    #[error("{0}")]
    Port(#[from] crate::discover::PortError),
    #[error("could not clone the stream: {0}")]
    Clone(io::Error),
}

/// The streams the proxy writes to, and what a reconnect needs.
struct ProxyIo<'a> {
    args: &'a LspArgs,
    events: Sender<ProxyEvent>,
    stdout: io::Stdout,
    daemon: TcpStream,
}

#[expect(clippy::print_stderr)]
pub fn run(args: &LspArgs) -> ExitCode {
    let (daemon, from_daemon) = match connect(args) {
        Ok(pair) => pair,
        Err(LspError::Start(status)) => return exit_from_status(status),
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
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
    spawn_daemon_reader(from_daemon, events.clone());
    run_event_loop(
        received.reference(),
        ProxyIo {
            args,
            events,
            stdout: io::stdout(),
            daemon,
        },
    )
}

/// Runs `isograph start` and connects to the daemon it reports. Returns the
/// stream to write to and the stream to read from.
fn connect(args: &LspArgs) -> Result<(TcpStream, TcpStream), LspError> {
    let status = start_daemon(args)?;
    if !status.success() {
        return LspError::Start(status).wrap_err();
    }
    connect_pair(args)
}

fn start_daemon(args: &LspArgs) -> Result<ExitStatus, LspError> {
    let _ = crate::discover::instance_for_config_path(args.id.config.as_deref())?;
    let exe = std::env::current_exe().map_err(LspError::CurrentExe)?;
    let mut command = Command::new(exe);
    command
        .arg("start")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::inherit());
    if let Some(config) = args.id.config.as_deref() {
        command.arg("--config").arg(config);
    }
    command.status().map_err(LspError::Spawn)
}

fn connect_pair(args: &LspArgs) -> Result<(TcpStream, TcpStream), LspError> {
    let (_, instance) = crate::discover::instance_for_config_path(args.id.config.as_deref())?;
    let stream =
        crate::discover::connect_to_daemon(&crate::discover::port_file(instance.lock_file()))?;
    let to_daemon = stream.try_clone().map_err(LspError::Clone)?;
    (to_daemon, stream).wrap_ok()
}

fn exit_from_status(status: ExitStatus) -> ExitCode {
    match status.code() {
        Some(code) => u8::try_from(code)
            .map(ExitCode::from)
            .unwrap_or(ExitCode::FAILURE),
        None => ExitCode::FAILURE,
    }
}

fn exit_code(error: &LspError) -> ExitCode {
    match error {
        LspError::Start(status) => exit_from_status(status.dereference()),
        LspError::Discover(_)
        | LspError::CurrentExe(_)
        | LspError::Spawn(_)
        | LspError::Port(_)
        | LspError::Clone(_) => ExitCode::FAILURE,
    }
}

fn spawn_daemon_reader(stream: TcpStream, events: Sender<ProxyEvent>) {
    thread::spawn(move || {
        read_stream(
            BufReader::new(stream),
            ProxyEvent::Daemon,
            events.reference(),
        );
    });
}

/// Sends each message read from `reader`, then `Ended` or `Failed`.
fn read_stream(
    mut reader: impl BufRead,
    event: fn(StreamEvent) -> ProxyEvent,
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

/// Every reader thread ends by sending `Ended` or `Failed`, and the editor's
/// `Ended` and `Failed` exit, so the channel does not close while this runs.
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
        .unwrap_or(ExitCode::SUCCESS)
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
        ProxyEffect::Reconnect => match connect(io.args) {
            Ok((daemon, from_daemon)) => {
                spawn_daemon_reader(from_daemon, io.events.clone());
                io.daemon = daemon;
                ControlFlow::Continue(())
            }
            Err(error) => {
                eprintln!("reconnecting to the isograph daemon: {error}");
                ControlFlow::Break(exit_code(error.reference()))
            }
        },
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
