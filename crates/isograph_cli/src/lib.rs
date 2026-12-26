use std::collections::BTreeSet;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches, Parser};
use common_lang_types::Plugin;
use freddie_cli::{App, Instance};
use freddie_single_instance::Pid;
use isograph_compiler::{BUILT_INS, CompilationProfile, PluginOf};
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
mod start;
mod state;
#[cfg(test)]
mod test_profile;
mod timer;
mod watch;
mod write_artifacts;
mod write_file;

/// Runs the command line of a compiler with these plugins. Panics if two of
/// them have one name, or if one is called `built_ins`.
#[expect(clippy::print_stderr)]
pub fn run<TProfile: CompilationProfile>(plugins: &'static [PluginOf<TProfile>]) -> ExitCode {
    assert_valid_names(plugins);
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
                crate::start::run::<TProfile>(verb, matches.reference(), plugins)
            }
            verb => freddie_cli::run_lifecycle_verb::<Isograph<TProfile>>(
                verb,
                matches.reference(),
                plugins,
            ),
        },
        CliVerb::Compile(id) => errors::compile(id.reference()),
        CliVerb::Errors(args) => errors::run(args.reference()),
        CliVerb::Graph(args) => graph::run(args.reference()),
        CliVerb::Format(args) => format::run::<TProfile>(args),
        CliVerb::ConfigPath(id) => config_path::run(id.reference()),
        CliVerb::Lsp(args) => lsp_stdio::run(args.reference()),
    }
}

/// Some file systems ignore case, and each name is the name of a file.
fn assert_valid_names<TLibrary>(plugins: &[Plugin<TLibrary>]) {
    let mut names = BTreeSet::new();
    for plugin in plugins {
        assert!(
            plugin.name.0.to_lowercase() != BUILT_INS,
            "A plugin cannot have the name `{BUILT_INS}`, because the compiler provides \
             `{BUILT_INS}.iso`."
        );
        assert!(
            names.insert(plugin.name.0.to_lowercase()),
            "Two plugins have the name `{}`. Uppercase and lowercase letters count as the same.",
            plugin.name
        );
    }
}

/// The name of the program in its help, and of the folder of its logs.
const PROGRAM_NAME: &str = "isograph";

/// The name under which the executable was started, for a message that names a
/// command. On Linux, `current_exe` ends in ` (deleted)` after a rebuild.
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
struct ConfigFlag {
    /// Path to the isograph config. When absent, the nearest
    /// isograph.config.json, .js, or .ts at or above the current directory.
    #[arg(long)]
    pub config: Option<std::path::PathBuf>,
}

struct Isograph<TProfile>(PhantomData<TProfile>);

impl<TProfile: CompilationProfile> App for Isograph<TProfile> {
    type Id = ConfigFlag;
    type DaemonArgs = freddie_cli::NoArgs;
    type Context = &'static [PluginOf<TProfile>];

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

#[cfg(test)]
mod tests {
    use common_lang_types::{Plugin, PluginName};
    use prelude::Postfix;

    use super::assert_valid_names;

    #[test]
    #[should_panic(expected = "Two plugins have the name `GraphQL`.")]
    fn two_plugins_with_one_name_are_a_panic() {
        assert_valid_names(&[plugin("graphql"), plugin("GraphQL")]);
    }

    #[test]
    #[should_panic(expected = "A plugin cannot have the name `built_ins`")]
    fn a_plugin_with_the_name_of_the_built_ins_is_a_panic() {
        assert_valid_names(&[plugin("Built_Ins")]);
    }

    fn plugin(name: &'static str) -> Plugin<()> {
        Plugin {
            name: PluginName(name),
            library: (),
            files: |_| Vec::new().wrap_ok(),
            declarations: |_, _, _| Default::default(),
        }
    }
}
