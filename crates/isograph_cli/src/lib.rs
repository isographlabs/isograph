use std::marker::PhantomData;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser};
use freddie_cli::{App, Instance};
use freddie_single_instance::Pid;
use isograph_compiler::CompilationProfile;
use prelude::Postfix;

mod adapter;
mod compile;
mod config_path;
mod daemon;
mod deletable_folder;
mod diagnostics;
mod diagram;
mod discover;
mod effect;
mod errors;
mod event;
mod excerpt;
mod format;
mod garbage_collection;
mod graph;
mod graphviz;
mod lsp_client;
mod lsp_frame;
mod lsp_notification_dispatch;
mod lsp_proxy;
mod lsp_request_dispatch;
mod lsp_socket;
mod lsp_stdio;
mod lsp_without_daemon;
mod mermaid;
mod same_build;
mod send;
mod start;
mod state;
#[cfg(test)]
mod test_profile;
mod timer;
mod watch;
mod write_artifacts;
mod write_file;

#[expect(clippy::print_stderr)]
pub fn run<TProfile: CompilationProfile>() -> ExitCode {
    // The arguments are parsed first, so `--help` prints and a bad flag exits
    // before the lock is taken. The matches are kept next to the parsed `Cli`
    // because `run_lifecycle_verb` reads the arguments as written from the
    // matches and forwards them to the daemon that it spawns.
    let matches = Cli::<TProfile>::command().get_matches();
    let cli = Cli::<TProfile>::from_arg_matches(matches.reference())
        .expect("the derived type matches the command it derived");

    let verb = cli.verb.unwrap_or_else(|| {
        CliVerb::Lifecycle(freddie_cli::verb_for_bare_invocation::<Isograph<TProfile>>())
    });
    if let Some(id) = verb.config_of_required_build()
        && let Err(error) = same_build::check(id)
    {
        eprintln!("{error}");
        return ExitCode::from(2);
    }

    match verb {
        CliVerb::Lifecycle(verb) => match verb {
            freddie_cli::Verb::Start(_) | freddie_cli::Verb::Restart(_) => {
                crate::start::run::<TProfile>(verb, matches.reference())
            }
            verb => {
                freddie_cli::run_lifecycle_verb::<Isograph<TProfile>>(verb, matches.reference())
            }
        },
        CliVerb::Compile(id) => errors::compile(id.reference()),
        CliVerb::Errors(args) => errors::run(args.reference()),
        CliVerb::Graph(args) => graph::run(args.reference()),
        CliVerb::Format(args) => format::run::<TProfile>(args),
        CliVerb::Send(args) => send::run(args.reference()),
        CliVerb::ConfigPath(id) => config_path::run(id.reference()),
        CliVerb::Lsp(args) => lsp_stdio::run(args.reference()),
    }
}

/// The name of the executable and of the folder of its logs.
const PROGRAM_NAME: &str = "isograph";

#[derive(Parser)]
#[command(name = PROGRAM_NAME, version, about = "The isograph compiler.", long_about = None)]
struct Cli<TProfile: CompilationProfile> {
    #[command(subcommand)]
    verb: Option<CliVerb<TProfile>>,
}

#[derive(clap::Subcommand)]
enum CliVerb<TProfile: CompilationProfile> {
    #[command(flatten)]
    Lifecycle(freddie_cli::Verb<Isograph<TProfile>>),

    /// Compile the files on disk and write the generated artifacts. Starts the
    /// daemon if needed.
    Compile(ConfigFlag),

    /// Print compiler errors for files on disk. Starts the daemon if needed.
    Errors(errors::ErrorsArgs),

    /// Print a diagram of what the top-level `fn` literals reach. Starts the
    /// daemon if needed.
    Graph(graph::GraphArgs),

    /// Format iso literals in configured source files on disk.
    Format(format::FormatArgs),

    /// Encode one IsographEvent as an LSP notification to the running daemon.
    #[command(hide = true)]
    Send(SendArgs),

    /// Print the canonical isograph config path.
    ConfigPath(ConfigFlag),

    /// Speak LSP on stdio with the daemon for this config.
    Lsp(LspArgs),
}

impl<TProfile: CompilationProfile> CliVerb<TProfile> {
    /// The config of a command that first checks the build of the running
    /// daemon. `None` for a command that works with a daemon of any build, or
    /// that runs another command which makes this check.
    fn config_of_required_build(&self) -> Option<&ConfigFlag> {
        let id = match self {
            Self::Lifecycle(verb) => match verb {
                freddie_cli::Verb::Start(args) => args.id.reference(),
                freddie_cli::Verb::Logs(args) => args.id.reference(),
                // The instance lock already prevents a second daemon.
                freddie_cli::Verb::Daemon(_)
                | freddie_cli::Verb::Restart(_)
                | freddie_cli::Verb::Status(_)
                | freddie_cli::Verb::Stop(_) => return None,
            },
            Self::Errors(args) => args.id.reference(),
            Self::Format(args) => args.id.reference(),
            Self::Send(args) => args.id.reference(),
            Self::Graph(args) => args.id.reference(),
            Self::Compile(id) | Self::ConfigPath(id) => id,
            // The `isograph start` that it runs reports another build, and the
            // editor shows that error.
            Self::Lsp(_) => return None,
        };
        id.wrap_some()
    }
}

#[derive(clap::Args, Debug)]
struct LspArgs {
    #[command(flatten)]
    pub id: ConfigFlag,

    /// Ignored. `--stdio` is the LSP specification's flag for the stdio
    /// transport, which this command always uses.
    #[arg(long, hide = true)]
    pub stdio: bool,
}

#[derive(clap::Args, Debug)]
struct SendArgs {
    #[command(flatten)]
    pub id: ConfigFlag,

    /// JSON frame to send.
    #[arg(long)]
    pub file: std::path::PathBuf,
}

#[derive(clap::Args, Debug)]
struct ConfigFlag {
    /// Path to the isograph config. When absent, the nearest
    /// isograph.config.json, .js, or .ts at or above the current directory.
    #[arg(long)]
    pub config: Option<std::path::PathBuf>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, clap::ValueEnum)]
enum Filesystem {
    Watch,
    Injected,
}

#[derive(clap::Args, Debug)]
struct IsographArgs {
    /// How filesystem facts arrive. `watch` observes the OS. `injected` only
    /// accepts events.
    #[arg(long, value_enum, default_value_t = Filesystem::Watch)]
    pub filesystem: Filesystem,
}

struct Isograph<TProfile>(PhantomData<TProfile>);

impl<TProfile: CompilationProfile> App for Isograph<TProfile> {
    type Id = ConfigFlag;
    type DaemonArgs = IsographArgs;

    const NAME: &'static str = PROGRAM_NAME;

    fn instance(id: &ConfigFlag) -> Result<Instance, Box<dyn std::error::Error + Send + Sync>> {
        let (_, instance) = discover::instance_for_config_path(id.config.as_deref())?;
        instance.wrap_ok()
    }

    fn wait_until_ready(
        instance: &Instance,
        pid: Pid,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let port_path = discover::port_file(instance.lock_file());
        start::wait_until_listening(port_path.reference(), instance.lock_file(), pid)?;
        ().wrap_ok()
    }

    fn run_daemon(id: &ConfigFlag, args: &IsographArgs) {
        let (path, instance) = match discover::instance_for_config_path(id.config.as_deref()) {
            Ok(pair) => pair,
            Err(e) => {
                tracing::error!(
                    error = %e,
                    "the config went away between naming this daemon and starting it"
                );
                return;
            }
        };
        let port_path = discover::port_file(instance.lock_file());
        let _ = std::fs::remove_file(port_path.as_path());
        crate::daemon::run::<TProfile>(path, port_path, args.filesystem);
    }

    #[cfg(windows)]
    fn ask_to_quit(instance: &Instance) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        post_quit(instance)
    }
}

#[cfg(windows)]
fn post_quit(instance: &Instance) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let stream =
        crate::discover::connect_to_daemon(&crate::discover::port_file(instance.lock_file()))?;
    stream.set_read_timeout(std::time::Duration::from_secs(5).wrap_some())?;
    stream.set_write_timeout(std::time::Duration::from_secs(5).wrap_some())?;
    crate::send::notify(stream, crate::event::InternalEvent::Quit)?;
    ().wrap_ok()
}
