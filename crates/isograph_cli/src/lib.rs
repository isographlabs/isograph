use std::marker::PhantomData;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser};
use freddie_cli::{App, Instance};
use freddie_single_instance::Pid;
use isograph_compiler::{CompilationProfile, Plugins};
use prelude::Postfix;

mod adapter;
#[cfg(test)]
mod cli_test_profile;
mod compile;
mod config_path;
mod daemon;
mod deletable_folder;
mod diagnostics;
mod diagram;
mod discover;
#[cfg(test)]
mod disk_change_tests;
mod effect;
mod errors;
mod event;
mod excerpt;
mod format;
mod garbage_collection_timer;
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
mod start;
mod state;
mod timer;
mod tokens;
mod watch;
mod write_artifacts;
mod write_file;

#[expect(clippy::print_stderr)]
pub fn run<TProfile: CompilationProfile>(plugins: Plugins<TProfile>) -> ExitCode {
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
        CliVerb::Lifecycle(verb) => {
            crate::start::run::<TProfile>(verb, matches.reference(), plugins)
        }
        CliVerb::Compile(id) => errors::compile(id.reference()),
        CliVerb::Errors(args) => errors::run(args.reference()),
        CliVerb::Graph(args) => graph::run(args.reference()),
        CliVerb::Format(args) => format::run::<TProfile>(args),
        CliVerb::Tokens(args) => tokens::run::<TProfile::HostLanguage>(args.reference()),
        CliVerb::ConfigPath(id) => config_path::run(id.reference()),
        CliVerb::Lsp(args) => lsp_stdio::run::<TProfile>(args.reference()),
    }
}

const PROGRAM_NAME: &str = "isograph";

/// `current_exe` is not used, because on Linux its path ends in ` (deleted)`
/// after a new build has replaced the file.
fn executable_name() -> String {
    std::env::args_os()
        .next()
        .map(PathBuf::from)
        .and_then(|path| path.file_stem()?.to_str().map(str::to_owned))
        .unwrap_or_else(|| PROGRAM_NAME.to_owned())
}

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

    /// Read a text from stdin and print the tokens of its iso literals as JSON,
    /// for a syntax highlighter. Needs no config.
    Tokens(tokens::TokensArgs),

    /// Print the canonical isograph config path.
    ConfigPath(ConfigFlag),

    /// Speak LSP on stdio with the daemon for this config. Without a config,
    /// open files have colors, folding and, in Markdown, syntax errors.
    Lsp(LspArgs),
}

impl<TProfile: CompilationProfile> CliVerb<TProfile> {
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
            Self::Graph(args) => args.id.reference(),
            Self::Compile(id) | Self::ConfigPath(id) => id,
            Self::Tokens(_) => return None,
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
struct ConfigFlag {
    /// Path to the Isograph config. Without this flag, lsp searches upward
    /// from each file's folder for isograph.config.json, .js, or .ts.
    /// Other commands search upward from the current directory.
    #[arg(long)]
    pub config: Option<std::path::PathBuf>,
}

struct Isograph<TProfile>(PhantomData<TProfile>);

impl<TProfile: CompilationProfile> App for Isograph<TProfile> {
    type Id = ConfigFlag;
    type DaemonArgs = freddie_cli::NoArgs;
    type Context = Plugins<TProfile>;

    const NAME: &'static str = PROGRAM_NAME;

    fn instance(id: &ConfigFlag) -> Result<Instance, Box<dyn std::error::Error + Send + Sync>> {
        let (_, instance) = discover::instance_for_config_path(id.config.as_deref())?;
        let level = match std::env::var("ISOGRAPH_LOG_LEVEL").as_deref() {
            Ok("debug") => tracing::Level::DEBUG,
            _ => tracing::Level::INFO,
        };
        freddie_cli::with_file_level(instance, level).wrap_ok()
    }

    fn wait_until_ready(
        instance: &Instance,
        pid: Pid,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let port_path = discover::port_file(instance.lock_file());
        start::wait_until_listening(port_path.reference(), instance.lock_file(), pid)?;
        ().wrap_ok()
    }

    fn run_daemon(plugins: Self::Context, id: &ConfigFlag, _args: &freddie_cli::NoArgs) {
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
        crate::daemon::run::<TProfile>(path, port_path, plugins);
    }

    #[cfg(windows)]
    fn ask_to_quit(instance: &Instance) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        post_quit(instance)
    }
}

#[cfg(windows)]
fn post_quit(instance: &Instance) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let port_file = discover::read_port(discover::port_file(instance.lock_file()).reference())?;
    let stream = discover::connect_to(port_file.reference())?;
    stream.set_read_timeout(std::time::Duration::from_secs(5).wrap_some())?;
    stream.set_write_timeout(std::time::Duration::from_secs(5).wrap_some())?;
    lsp_client::notify(stream, event::InternalEvent::Quit)?;
    ().wrap_ok()
}
