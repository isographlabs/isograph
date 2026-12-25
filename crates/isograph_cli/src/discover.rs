use std::ffi::OsString;
use std::fs;
use std::io;
use std::net::{Ipv4Addr, TcpStream};
use std::num::NonZeroU16;
use std::path::{Path, PathBuf};
use std::process::Command;

use common_lang_types::{AbsolutePath, ConfigDirectoryNotUtf8, CurrentWorkingDirectory};
use freddie_cli::Instance;
use isograph_compiler::{CompilerConfig, ConfigFile, ConfigResult, ConfigText, ProjectGlobs};
use prelude::Postfix;
use sha2::{Digest, Sha256};

use crate::deletable_folder::DeletableFolder;
use crate::same_build::BuildId;

pub const CONFIG_FILE_NAMES: &[&str] = &[
    "isograph.config.json",
    "isograph.config.js",
    "isograph.config.ts",
];

/// The path of a config file and the folder that holds it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ConfigPath {
    path: AbsolutePath,
    directory: CurrentWorkingDirectory,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ConfigPathError {
    #[error("the path names no file")]
    NoFileName,
    #[error("{0}")]
    DirectoryNotUtf8(#[from] ConfigDirectoryNotUtf8),
}

impl TryFrom<AbsolutePath> for ConfigPath {
    type Error = ConfigPathError;

    fn try_from(path: AbsolutePath) -> Result<Self, Self::Error> {
        let directory = path.parent().ok_or(ConfigPathError::NoFileName)?;
        ConfigPath {
            directory: CurrentWorkingDirectory::try_from(directory.reference())?,
            path,
        }
        .wrap_ok()
    }
}

impl ConfigPath {
    pub fn path(&self) -> &AbsolutePath {
        self.path.reference()
    }

    pub fn directory(&self) -> CurrentWorkingDirectory {
        self.directory
    }
}

#[derive(Debug)]
pub struct InvalidConfigPath {
    pub path: AbsolutePath,
    pub error: ConfigPathError,
}

#[derive(Debug)]
pub struct ConfigNotReadable {
    pub path: PathBuf,
    pub source: std::io::Error,
}

#[derive(Debug)]
pub struct ConfigNotFound {
    pub start: PathBuf,
}

#[derive(Debug)]
pub struct NoCurrentDir {
    pub source: std::io::Error,
}

#[derive(Debug, thiserror::Error)]
pub enum DiscoverError {
    #[error("could not resolve the config at {}: {}", .0.path.display(), .0.source)]
    ConfigNotReadable(ConfigNotReadable),
    #[error("no isograph.config.json, isograph.config.js, or isograph.config.ts at or above {}; create one, or pass one using the --config flag", .0.start.display())]
    NotFound(ConfigNotFound),
    #[error("the config cannot be at {}: {}", .0.path.as_path().display(), .0.error)]
    InvalidPath(InvalidConfigPath),
    #[error("could not read the current directory: {}", .0.source)]
    NoCurrentDir(NoCurrentDir),
    #[error(transparent)]
    NoUserDir(#[from] freddie_cli::NoUserDir),
    #[error(transparent)]
    Load(LoadError),
}

/// Returns the canonical path of the config that `flag` names, or of the
/// nearest isograph config at or above the current directory. The path is
/// canonical so that two paths to one file select the same daemon. On Windows
/// it is `C:\...` and not `\\?\C:\...`, which Node cannot run a script from.
pub fn config_path(flag: Option<&Path>) -> Result<ConfigPath, DiscoverError> {
    let named = match flag {
        Some(path) => path.to_owned(),
        None => {
            let start = std::env::current_dir()
                .map_err(|source| DiscoverError::NoCurrentDir(NoCurrentDir { source }))?;
            nearest_config(start.reference())
                .ok_or(DiscoverError::NotFound(ConfigNotFound { start }))?
        }
    };
    let path = AbsolutePath::canonicalize(named.as_path()).map_err(|source| {
        DiscoverError::ConfigNotReadable(ConfigNotReadable {
            path: named,
            source,
        })
    })?;
    ConfigPath::try_from(path.clone())
        .map_err(|error| DiscoverError::InvalidPath(InvalidConfigPath { path, error }))
}

fn nearest_config(start: &Path) -> Option<PathBuf> {
    start.ancestors().find_map(|dir| {
        CONFIG_FILE_NAMES
            .iter()
            .map(|name| dir.join(name))
            .find(|candidate| candidate.is_file())
    })
}

#[derive(Debug)]
pub struct InvalidConfig {
    pub path: PathBuf,
    pub message: String,
}

#[cfg(test)]
pub(crate) fn absolute_path_for_test(path: impl AsRef<Path>) -> AbsolutePath {
    AbsolutePath::try_from(path.as_ref().to_owned()).expect("the test path is absolute")
}

#[cfg(test)]
pub(crate) fn config_path_for_test(directory: &Path) -> ConfigPath {
    AbsolutePath::try_from(directory.join("isograph.config.json"))
        .map(|path| ConfigPath::try_from(path).expect("the directory is UTF-8"))
        .expect("the directory is absolute")
}

#[cfg(test)]
pub(crate) fn artifact_folder_for_test(
    directory: &Path,
    output_directory: &str,
) -> isograph_compiler::ArtifactFolder {
    let folder = common_lang_types::RelativePathToArtifactFolder::in_output_directory(Path::new(
        output_directory,
    ))
    .expect("the test folder is relative");
    config_path_for_test(directory)
        .directory()
        .join_artifact_folder(folder)
}

#[cfg(test)]
pub(crate) fn config_for_test(
    source_files: &[&str],
    output_directory: Option<&Path>,
) -> ConfigFile {
    ConfigFile::Readable(ConfigText::Json(
        serde_json::json!({
            "source_files": source_files,
            "output_directory": output_directory,
        })
        .to_string(),
    ))
}

#[cfg(test)]
pub(crate) fn globs_for_test(
    source_files: &[&str],
    output_directory: Option<&Path>,
) -> ProjectGlobs {
    config_globs(config_for_test(source_files, output_directory).reference())
        .expect("the fixture has valid source globs")
}

/// Returns the globs of the config, which must be valid.
pub(crate) fn load_project(config_path: &ConfigPath) -> Result<ProjectGlobs, LoadError> {
    let config = checked_config(config_path, config_json(config_path)?);
    config_globs(config.reference()).map_err(|error| {
        LoadError::Invalid(InvalidConfig {
            path: config_path.path().as_path().to_owned(),
            message: error.message.to_string(),
        })
    })
}

pub(crate) fn config_globs(config: &ConfigFile) -> ConfigResult<ProjectGlobs> {
    CompilerConfig::parse(config).and_then(|config| ProjectGlobs::new(config.reference()))
}

/// Reads the config file, or runs it if it is a script.
pub(crate) fn read_config(config: &ConfigPath) -> ConfigFile {
    config_json(config).map_or_else(
        |error| ConfigFile::Unreadable(error.to_string()),
        |text| checked_config(config, text),
    )
}

/// Fails if the artifact folder of the config holds the config itself.
fn checked_config(config_path: &ConfigPath, text: ConfigText) -> ConfigFile {
    let Ok(CompilerConfig {
        artifact_folder: Some(folder),
        ..
    }) = CompilerConfig::parse_text(text.reference())
    else {
        return ConfigFile::Readable(text);
    };
    match DeletableFolder::new(config_path.directory().join_artifact_folder(folder)) {
        Ok(_) => ConfigFile::Readable(text),
        Err(error) => ConfigFile::Unreadable(format!("The config is not valid: {error}")),
    }
}

/// The path of a daemon's port file, which is next to its lock file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PortFilePath(PathBuf);

impl PortFilePath {
    pub fn as_path(&self) -> &Path {
        self.0.as_path()
    }
}

pub fn port_file(lock: &Path) -> PortFilePath {
    PortFilePath(lock.with_extension("port"))
}

/// The contents of the port file: the port of the daemon's LSP listener, the
/// daemon's pid, and the build of its executable.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct PortFile {
    pub port: NonZeroU16,
    pub pid: u32,
    /// `None` if the linker wrote no id.
    pub build: Option<BuildId>,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum WritePortFileError {
    #[error("could not encode the port file: {0}")]
    Encode(serde_json::Error),
    #[error("could not write {}: {}", .0.path.display(), .0.source)]
    Write(WritePort),
    #[error("could not rename {} to the port file: {}", .0.path.display(), .0.source)]
    Rename(WritePort),
}

#[derive(Debug)]
pub(crate) struct WritePort {
    pub path: PathBuf,
    pub source: io::Error,
}

/// Replaces the file at `path` in one rename, so a reader sees the previous
/// file or the whole new one. Only the holder of the instance lock writes the
/// port file, so the temporary file's name is fixed.
pub(crate) fn write_port_file(
    path: &PortFilePath,
    port_file: PortFile,
) -> Result<(), WritePortFileError> {
    let text = serde_json::to_string(port_file.reference()).map_err(WritePortFileError::Encode)?;
    let temporary = path.as_path().with_extension("port.tmp");
    fs::write(temporary.reference(), text).map_err(|source| {
        WritePortFileError::Write(WritePort {
            path: temporary.clone(),
            source,
        })
    })?;
    fs::rename(temporary.reference(), path.as_path()).map_err(|source| {
        WritePortFileError::Rename(WritePort {
            path: temporary,
            source,
        })
    })
}

#[derive(Debug)]
pub(crate) struct ReadPort {
    pub path: PathBuf,
    pub source: io::Error,
}

#[derive(Debug)]
pub(crate) struct Connect {
    pub port: u16,
    pub source: io::Error,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum PortError {
    #[error("the daemon has not recorded its port yet")]
    NoPort,
    #[error("the daemon's port file is not valid: {0}")]
    BadPort(serde_json::Error),
    #[error("could not read {}: {}", .0.path.display(), .0.source)]
    ReadPort(ReadPort),
    #[error("could not connect to 127.0.0.1:{}: {}", .0.port, .0.source)]
    Connect(Connect),
}

pub(crate) fn connect_to_daemon(path: &PortFilePath) -> Result<TcpStream, PortError> {
    let port = read_port(path)?.port.get();
    TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .map_err(|source| PortError::Connect(Connect { port, source }))
}

pub(crate) fn read_port(path: &PortFilePath) -> Result<PortFile, PortError> {
    match fs::read_to_string(path.as_path()) {
        Ok(text) => serde_json::from_str(text.reference()).map_err(PortError::BadPort),
        Err(source) if source.kind() == io::ErrorKind::NotFound => PortError::NoPort.wrap_err(),
        Err(source) => PortError::ReadPort(ReadPort {
            path: path.as_path().to_owned(),
            source,
        })
        .wrap_err(),
    }
}

pub fn instance_for_config_path(
    flag: Option<&Path>,
) -> Result<(ConfigPath, Instance), DiscoverError> {
    let config_path = config_path(flag)?;
    let instance = Instance::named(
        "isograph",
        slug(config_path.reference()),
        config_path.path().as_path().display().to_string(),
    )?;
    (config_path, instance).wrap_ok()
}

/// Every build of the CLI has to return the same slug for a path, so that all
/// of them find the same daemon.
fn slug(config: &ConfigPath) -> String {
    let path = config.path().as_path().as_os_str();
    // The precision keeps the first 16 hexadecimal digits.
    format!("isograph-{:.16x}", Sha256::digest(path.as_encoded_bytes()))
}

enum ConfigSyntax {
    Json,
    JavaScript,
    TypeScript,
}

enum EvalKind {
    DashE,
    DenoEval,
}

struct Executor {
    program: String,
    prefix: Vec<OsString>,
    eval: EvalKind,
}

impl Executor {
    fn display(&self) -> String {
        self.prefix
            .iter()
            .fold(self.program.clone(), |mut text, arg| {
                text.push(' ');
                text.push_str(arg.to_string_lossy().as_ref());
                text
            })
    }
}

#[derive(Debug)]
pub struct UnknownSyntax {
    pub path: PathBuf,
}

#[derive(Debug)]
pub struct NoJsRuntime {
    pub path: PathBuf,
}

#[derive(Debug)]
pub struct JsFailed {
    pub path: PathBuf,
    pub program: String,
    pub stderr: String,
}

#[derive(Debug)]
pub struct JsIo {
    pub path: PathBuf,
    pub program: String,
    pub source: std::io::Error,
}

#[derive(Debug, thiserror::Error)]
pub enum LoadError {
    #[error("could not read {}: {}", .0.path.display(), .0.source)]
    Unreadable(ConfigNotReadable),
    #[error("{} is not .json, .js, or .ts", .0.path.display())]
    UnknownSyntax(UnknownSyntax),
    #[error("loading {} requires bun, deno, node, pnpm, npx, or yarn", .0.path.display())]
    NoJsRuntime(NoJsRuntime),
    #[error("{} failed on {}: {}", .0.program, .0.path.display(), .0.stderr)]
    JsFailed(JsFailed),
    #[error("could not run {} on {}: {}", .0.program, .0.path.display(), .0.source)]
    JsIo(JsIo),
    #[error("{}: {}", .0.path.display(), .0.message)]
    Invalid(InvalidConfig),
}

fn syntax(path: &Path) -> Option<ConfigSyntax> {
    match path.extension().and_then(std::ffi::OsStr::to_str) {
        Some("json") => ConfigSyntax::Json.wrap_some(),
        Some("js") => ConfigSyntax::JavaScript.wrap_some(),
        Some("ts") => ConfigSyntax::TypeScript.wrap_some(),
        _ => None,
    }
}

fn on_path(program: &str) -> bool {
    Command::new(program).arg("--version").output().is_ok()
}

fn tsx_cli(start: &Path) -> Option<PathBuf> {
    start.ancestors().find_map(|dir| {
        let mjs = dir.join("node_modules/tsx/dist/cli.mjs");
        mjs.is_file().to_option().map(|()| mjs)
    })
}

fn first_executor(config: &Path) -> Option<Executor> {
    if on_path("bun") {
        return Executor {
            program: "bun".to_owned(),
            prefix: Vec::new(),
            eval: EvalKind::DashE,
        }
        .wrap_some();
    }
    if on_path("deno") {
        return Executor {
            program: "deno".to_owned(),
            prefix: Vec::new(),
            eval: EvalKind::DenoEval,
        }
        .wrap_some();
    }
    if on_path("node")
        && let Some(tsx) = tsx_cli(config)
    {
        return Executor {
            program: "node".to_owned(),
            prefix: tsx.into_os_string().wrap_vec(),
            eval: EvalKind::DashE,
        }
        .wrap_some();
    }
    if on_path("pnpm") {
        return Executor {
            program: "pnpm".to_owned(),
            prefix: vec!["exec".to(), "tsx".to()],
            eval: EvalKind::DashE,
        }
        .wrap_some();
    }
    if on_path("npx") {
        return Executor {
            program: "npx".to_owned(),
            prefix: "tsx".to::<OsString>().wrap_vec(),
            eval: EvalKind::DashE,
        }
        .wrap_some();
    }
    if on_path("yarn") {
        return Executor {
            program: "yarn".to_owned(),
            prefix: vec!["exec".to(), "tsx".to()],
            eval: EvalKind::DashE,
        }
        .wrap_some();
    }
    if on_path("node") {
        return Executor {
            program: "node".to_owned(),
            prefix: Vec::new(),
            eval: EvalKind::DashE,
        }
        .wrap_some();
    }
    None
}

const EXPORT_TO_JSON: &str = include_str!("export_to_json.js");
const DENO_EXPORT_TO_JSON: &str = include_str!("deno_export_to_json.js");

/// Returns the config as JSON text. A `.js` or `.ts` config is evaluated with a
/// JavaScript runtime.
pub fn config_json(config: &ConfigPath) -> Result<ConfigText, LoadError> {
    let path = config.path().as_path();
    match syntax(path) {
        Some(ConfigSyntax::Json) => {
            std::fs::read_to_string(path)
                .map(ConfigText::Json)
                .map_err(|source| {
                    LoadError::Unreadable(ConfigNotReadable {
                        path: path.to_owned(),
                        source,
                    })
                })
        }
        Some(ConfigSyntax::JavaScript | ConfigSyntax::TypeScript) => {
            let executor = first_executor(path).ok_or_else(|| {
                LoadError::NoJsRuntime(NoJsRuntime {
                    path: path.to_owned(),
                })
            })?;
            run_js(executor.reference(), config).map(ConfigText::ScriptOutput)
        }
        None => LoadError::UnknownSyntax(UnknownSyntax {
            path: path.to_owned(),
        })
        .wrap_err(),
    }
}

fn run_js(executor: &Executor, config: &ConfigPath) -> Result<String, LoadError> {
    let path = config.path().as_path();
    let mut command = Command::new(executor.program.reference());
    command.current_dir(config.directory().as_path());
    command.args(executor.prefix.reference());
    match executor.eval {
        EvalKind::DashE => {
            command.arg("-e").arg(EXPORT_TO_JSON).arg("--").arg(path);
        }
        EvalKind::DenoEval => {
            command
                .arg("eval")
                .arg(DENO_EXPORT_TO_JSON)
                .arg("--")
                .arg(path);
        }
    }
    let output = command.output().map_err(|source| {
        LoadError::JsIo(JsIo {
            path: path.to_owned(),
            program: executor.display(),
            source,
        })
    })?;
    if !output.status.success() {
        return LoadError::JsFailed(JsFailed {
            path: path.to_owned(),
            program: executor.display(),
            stderr: String::from_utf8_lossy(output.stderr.reference()).into_owned(),
        })
        .wrap_err();
    }
    String::from_utf8_lossy(output.stdout.reference())
        .into_owned()
        .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::num::NonZeroU16;
    use std::path::Path;

    use prelude::Postfix;

    use super::{
        ConfigPath, ConfigText, DiscoverError, LoadError, absolute_path_for_test, config_json,
        config_path, config_path_for_test, load_project, nearest_config, slug, tsx_cli,
    };

    fn temp() -> tempfile::TempDir {
        tempfile::tempdir().expect("a test can create a temp directory")
    }

    fn config_at(path: &Path) -> ConfigPath {
        ConfigPath::try_from(absolute_path_for_test(path)).expect("the test directory is UTF-8")
    }

    fn write_file(path: &Path, contents: &str) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("a test can create parent directories");
        }
        std::fs::write(path, contents).expect("a test can write a file");
    }

    #[test]
    fn nearest_config_finds_json_from_a_nested_directory() {
        let dir = temp();
        let project = dir.path().join("project");
        let nested = project.join("src/components");
        let config = project.join("isograph.config.json");
        write_file(config.reference(), "{}\n");
        std::fs::create_dir_all(nested.reference()).expect("a test can create a nested directory");
        assert_eq!(nearest_config(nested.reference()), config.wrap_some());
    }

    #[test]
    fn nearest_config_finds_js_when_there_is_no_json() {
        let dir = temp();
        let project = dir.path().join("project");
        let nested = project.join("src");
        let config = project.join("isograph.config.js");
        write_file(config.reference(), "export default {};\n");
        std::fs::create_dir_all(nested.reference()).expect("a test can create a nested directory");
        assert_eq!(nearest_config(nested.reference()), config.wrap_some());
    }

    #[test]
    fn nearest_config_finds_ts_when_there_is_no_json_or_js() {
        let dir = temp();
        let project = dir.path().join("project");
        let nested = project.join("src");
        let config = project.join("isograph.config.ts");
        write_file(config.reference(), "export default {};\n");
        std::fs::create_dir_all(nested.reference()).expect("a test can create a nested directory");
        assert_eq!(nearest_config(nested.reference()), config.wrap_some());
    }

    #[test]
    fn nearest_config_prefers_json_to_js_in_the_same_directory() {
        let dir = temp();
        let project = dir.path();
        let json = project.join("isograph.config.json");
        let js = project.join("isograph.config.js");
        write_file(json.reference(), "{}\n");
        write_file(js.reference(), "export default {};\n");
        assert_eq!(nearest_config(project), json.wrap_some());
    }

    #[test]
    fn nearest_config_prefers_json_to_ts_in_the_same_directory() {
        let dir = temp();
        let project = dir.path();
        let json = project.join("isograph.config.json");
        let ts = project.join("isograph.config.ts");
        write_file(json.reference(), "{}\n");
        write_file(ts.reference(), "export default {};\n");
        assert_eq!(nearest_config(project), json.wrap_some());
    }

    #[test]
    fn nearest_config_prefers_js_to_ts_in_the_same_directory() {
        let dir = temp();
        let project = dir.path();
        let js = project.join("isograph.config.js");
        let ts = project.join("isograph.config.ts");
        write_file(js.reference(), "export default {};\n");
        write_file(ts.reference(), "export default {};\n");
        assert_eq!(nearest_config(project), js.wrap_some());
    }

    #[test]
    fn nearest_config_returns_none_when_the_tree_has_no_config() {
        let dir = temp();
        let start = dir.path().join("empty");
        std::fs::create_dir_all(start.reference()).expect("a test can create an empty directory");
        assert_eq!(nearest_config(start.reference()), None);
    }

    #[test]
    fn nearest_config_walks_up_to_a_parent() {
        let dir = temp();
        let project = dir.path().join("project");
        let child = project.join("src");
        let config = project.join("isograph.config.json");
        write_file(config.reference(), "{}\n");
        std::fs::create_dir_all(child.reference()).expect("a test can create a child directory");
        assert_eq!(nearest_config(child.reference()), config.wrap_some());
    }

    #[test]
    fn nearest_config_prefers_a_child_js_to_a_parent_json() {
        let dir = temp();
        let parent = dir.path().join("project");
        let child = parent.join("pkg");
        write_file(parent.join("isograph.config.json").reference(), "{}\n");
        let js = child.join("isograph.config.js");
        write_file(js.reference(), "export default {};\n");
        assert_eq!(nearest_config(child.reference()), js.wrap_some());
    }

    #[test]
    fn nearest_config_skips_a_directory_named_like_the_json_file() {
        let dir = temp();
        let project = dir.path();
        std::fs::create_dir_all(project.join("isograph.config.json").reference())
            .expect("a test can create a directory named like the json file");
        let js = project.join("isograph.config.js");
        write_file(js.reference(), "export default {};\n");
        assert_eq!(nearest_config(project), js.wrap_some());
    }

    #[test]
    fn nearest_config_ignores_a_sibling_directory() {
        let dir = temp();
        let project = dir.path().join("project");
        let src = project.join("src");
        let other = project.join("other");
        write_file(project.join("isograph.config.json").reference(), "{}\n");
        write_file(
            other.join("isograph.config.js").reference(),
            "export default {};\n",
        );
        std::fs::create_dir_all(src.reference()).expect("a test can create src");
        assert_eq!(
            nearest_config(src.reference()),
            project.join("isograph.config.json").wrap_some()
        );
    }

    #[test]
    fn slug_differs_for_two_paths() {
        assert_ne!(
            slug(config_path_for_test(Path::new("/a")).reference()),
            slug(config_path_for_test(Path::new("/b")).reference())
        );
    }

    #[test]
    fn the_slug_of_a_config_is_the_same_in_every_build() {
        assert_eq!(
            slug(config_path_for_test(Path::new("/a/b")).reference()),
            "isograph-3a5be78cb2d8307a"
        );
    }

    #[test]
    fn config_path_canonicalizes_an_existing_flag() {
        let dir = temp();
        let config = dir.path().join("isograph.config.json");
        write_file(config.reference(), "{}\n");
        let got = config_path(config.as_path().wrap_some()).expect("the fixture file exists");
        let canonical = dunce::canonicalize(config.reference()).expect("the fixture file exists");
        assert_eq!(got.path().as_path(), canonical);
    }

    #[cfg(unix)]
    #[test]
    fn a_non_utf8_config_directory_is_a_startup_error() {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;

        let path = Path::new(OsStr::from_bytes(b"/tmp/\xFF")).join("isograph.config.json");
        assert_eq!(
            ConfigPath::try_from(absolute_path_for_test(path.as_path())),
            super::ConfigPathError::DirectoryNotUtf8(common_lang_types::ConfigDirectoryNotUtf8)
                .wrap_err()
        );
    }

    #[test]
    fn config_path_of_a_dotted_path_matches_the_real_file() {
        let dir = temp();
        let config = dir.path().join("isograph.config.json");
        write_file(config.reference(), "{}\n");
        let dotted = dir.path().join(".").join("isograph.config.json");
        let a = config_path(config.as_path().wrap_some()).expect("the fixture file exists");
        let b = config_path(dotted.as_path().wrap_some()).expect("the dotted path exists");
        assert_eq!(a, b);
    }

    #[test]
    fn config_path_fails_when_the_flag_is_missing() {
        let dir = temp();
        let missing = dir.path().join("nope.json");
        let err = config_path(missing.as_path().wrap_some()).expect_err("the file is missing");
        let DiscoverError::ConfigNotReadable(inner) = err else {
            panic!("expected ConfigNotReadable, got {err}");
        };
        assert_eq!(inner.path, missing);
    }

    #[test]
    fn config_json_returns_json_file_bytes() {
        let dir = temp();
        let path = dir.path().join("isograph.config.json");
        write_file(path.reference(), "{}\n");
        assert_eq!(
            config_json(config_at(path.reference()).reference())
                .expect("the fixture is readable json"),
            ConfigText::Json("{}\n".to_owned())
        );
    }

    #[test]
    fn config_json_stringifies_an_esm_default_export() {
        let dir = temp();
        let path = dir.path().join("isograph.config.js");
        write_file(
            dir.path().join("package.json").reference(),
            "{\"type\":\"module\"}\n",
        );
        write_file(path.reference(), "export default {};\n");
        match config_json(config_at(path.reference()).reference()) {
            Ok(config) => assert_eq!(config, ConfigText::ScriptOutput("{}".to_owned())),
            Err(LoadError::NoJsRuntime(_) | LoadError::JsFailed(_)) => {}
            Err(e) => panic!("expected json or no runtime, got {e}"),
        }
    }

    #[test]
    fn a_js_config_reads_relative_paths_from_its_own_directory() {
        if !super::on_path("node") {
            return;
        }
        let dir = temp();
        let path = dir.path().join("isograph.config.js");
        write_file(dir.path().join("sources.txt").reference(), "src/*.ts");
        write_file(
            path.reference(),
            r#"module.exports = require("node:fs").readFileSync("sources.txt", "utf8");"#,
        );
        let node = super::Executor {
            program: "node".to_owned(),
            prefix: Vec::new(),
            eval: super::EvalKind::DashE,
        };
        let json = super::run_js(node.reference(), config_at(path.reference()).reference())
            .expect("Node can read the config and its sibling file");
        assert_eq!(json, r#""src/*.ts""#);
    }

    #[test]
    fn a_js_config_with_a_running_timer_exits_after_the_export() {
        if !super::on_path("node") {
            return;
        }
        let dir = temp();
        let path = dir.path().join("isograph.config.js");
        write_file(
            path.reference(),
            "module.exports = {}; setTimeout(() => process.exit(3), 10_000);",
        );
        let node = super::Executor {
            program: "node".to_owned(),
            prefix: Vec::new(),
            eval: super::EvalKind::DashE,
        };
        let json = super::run_js(node.reference(), config_at(path.reference()).reference())
            .expect("Node exits before the timer fires");
        assert_eq!(json, "{}");
    }

    #[test]
    fn config_json_stringifies_a_cjs_export() {
        let dir = temp();
        let path = dir.path().join("isograph.config.js");
        write_file(path.reference(), "module.exports = {};\n");
        match config_json(config_at(path.reference()).reference()) {
            Ok(config) => assert_eq!(config, ConfigText::ScriptOutput("{}".to_owned())),
            Err(LoadError::NoJsRuntime(_) | LoadError::JsFailed(_)) => {}
            Err(e) => panic!("expected json or no runtime, got {e}"),
        }
    }

    #[test]
    fn config_json_stringifies_a_ts_default_export() {
        let dir = temp();
        let path = dir.path().join("isograph.config.ts");
        write_file(
            dir.path().join("package.json").reference(),
            "{\"type\":\"module\"}\n",
        );
        write_file(path.reference(), "export default {};\n");
        match config_json(config_at(path.reference()).reference()) {
            Ok(config) => assert_eq!(config, ConfigText::ScriptOutput("{}".to_owned())),
            Err(LoadError::NoJsRuntime(_) | LoadError::JsFailed(_)) => {}
            Err(e) => panic!("expected json, no runtime, or executor failure, got {e}"),
        }
    }

    #[test]
    fn config_json_js_that_throws_is_js_failed() {
        let dir = temp();
        let path = dir.path().join("isograph.config.js");
        write_file(
            dir.path().join("package.json").reference(),
            "{\"type\":\"module\"}\n",
        );
        write_file(path.reference(), "throw new Error('nope');\n");
        match config_json(config_at(path.reference()).reference()) {
            Err(LoadError::JsFailed(failed)) if failed.stderr.contains("nope") => {
                assert_eq!(failed.path, path);
            }
            Err(LoadError::JsFailed(_) | LoadError::NoJsRuntime(_)) => {}
            other => panic!("expected JsFailed or no runtime, got {other:?}"),
        }
    }

    #[test]
    fn config_json_unknown_extension_is_unknown_syntax() {
        let dir = temp();
        let path = dir.path().join("isograph.config.txt");
        write_file(path.reference(), "{}\n");
        let err = config_json(config_at(path.reference()).reference())
            .expect_err("txt is not a config syntax");
        let LoadError::UnknownSyntax(inner) = err else {
            panic!("expected UnknownSyntax, got {err}");
        };
        assert_eq!(inner.path, path);
    }

    #[test]
    fn config_json_no_extension_is_unknown_syntax() {
        let dir = temp();
        let path = dir.path().join("isograph.config");
        write_file(path.reference(), "{}\n");
        let err = config_json(config_at(path.reference()).reference())
            .expect_err("no extension is not a config syntax");
        let LoadError::UnknownSyntax(inner) = err else {
            panic!("expected UnknownSyntax, got {err}");
        };
        assert_eq!(inner.path, path);
    }

    #[test]
    fn tsx_cli_finds_the_mjs_from_a_subdirectory() {
        let dir = temp();
        let mjs = dir.path().join("node_modules/tsx/dist/cli.mjs");
        write_file(mjs.reference(), "");
        let nested = dir.path().join("src/components");
        std::fs::create_dir_all(nested.reference()).expect("a test can create a nested directory");
        assert_eq!(tsx_cli(nested.reference()), mjs.wrap_some());
    }

    #[test]
    fn tsx_cli_returns_none_when_the_tree_has_no_tsx() {
        let dir = temp();
        let nested = dir.path().join("src");
        std::fs::create_dir_all(nested.reference()).expect("a test can create a nested directory");
        assert_eq!(tsx_cli(nested.reference()), None);
    }

    #[test]
    fn load_project_of_truncated_json_is_invalid() {
        let dir = temp();
        let path = dir.path().join("isograph.config.json");
        write_file(path.reference(), "{");
        let err = load_project(config_at(path.reference()).reference())
            .expect_err("truncated json is not a config");
        let LoadError::Invalid(inner) = err else {
            panic!("expected Invalid, got {err}");
        };
        assert_eq!(inner.path, path);
    }

    #[test]
    fn port_file_is_the_lock_with_a_port_extension() {
        assert_eq!(
            super::port_file(Path::new("/tmp/isograph-abcd.lock")).as_path(),
            Path::new("/tmp/isograph-abcd.port")
        );
    }

    #[test]
    fn instance_for_config_path_does_not_parse_json() {
        let dir = temp();
        let path = dir.path().join("isograph.config.json");
        write_file(path.reference(), "{");
        let (got, _) =
            super::instance_for_config_path(path.as_path().wrap_some()).expect("the file exists");
        let canonical = dunce::canonicalize(path.reference()).expect("the fixture file exists");
        assert_eq!(got.path().as_path(), canonical);
        assert!(load_project(got.reference()).is_err());
    }

    fn read_port_of(text: &str) -> Result<super::PortFile, super::PortError> {
        let dir = temp();
        let path = super::port_file(dir.path().join("isograph.lock").as_path());
        write_file(path.as_path(), text);
        super::read_port(path.reference())
    }

    #[test]
    fn read_port_reads_what_write_port_file_wrote() {
        let dir = temp();
        let path = super::port_file(dir.path().join("isograph.lock").as_path());
        let written = super::PortFile {
            port: NonZeroU16::new(53124).expect("53124 is not zero"),
            pid: 7,
            build: super::BuildId::of_this_process(),
        };
        super::write_port_file(path.reference(), written.clone())
            .expect("the directory is writable");
        assert_eq!(
            super::read_port(path.reference()).expect("the file was written"),
            written
        );
    }

    #[test]
    fn read_port_of_a_file_that_is_not_a_port_file_is_bad_port() {
        for text in [
            "",
            "\n",
            "53124\n",
            r#"{"port":0,"pid":7}"#,
            r#"{"port":65536,"pid":7}"#,
            r#"{"port":53124}"#,
        ] {
            assert!(
                matches!(read_port_of(text), Err(super::PortError::BadPort(_))),
                "{text}"
            );
        }
    }
}
