# Types for absolute and relative paths

```rust
// from crates/common_lang_types/src/paths.rs
pub struct AbsolutePath(PathBuf);
pub struct CurrentWorkingDirectory(StringKey); // the absolute config directory
pub struct RelativePathToSourceFile(StringKey); // relative to the config directory
pub struct RelativePathToArtifactFolder(StringKey); // relative to the config directory
pub struct ArtifactFolder(AbsolutePath); // the absolute `__isograph` folder
pub struct ArtifactPath(StringKey); // relative to `ArtifactFolder`
// from crates/isograph_cli/src/discover.rs
pub struct ConfigPath { path: AbsolutePath, directory: CurrentWorkingDirectory }
pub struct PortFilePath(PathBuf);
```

Only `AbsolutePath`, `ConfigPath` and `PortFilePath` are new. Every field is private. A `PortFilePath` comes only from `discover::port_file`, and every other type is checked when a value is built. `CurrentWorkingDirectory` joins only the two kinds of path that are relative to it, and `ArtifactFolder` joins only an `ArtifactPath`.

`std::fs::read(path)` with a `RelativePathToSourceFile` compiles today. It looks for the file in the folder where the daemon process started, and not in the folder of the config. Afterwards it does not compile, and `std::fs::read(directory.join(path).as_path())` does.

## What the user sees

- `"output_directory": "../generated"` and `"output_directory": "src/../gen"` work. Today no file is generated as soon as an artifact imports a source file.
- An absolute `output_directory` is an error of the config, in `isograph compile`, `isograph errors` and `isograph start`:

  ```text
  error: /project/isograph.config.json: The config is not valid: `output_directory` is `/project/out`, but it must be relative to the folder of the config: the path is absolute
  ```

- `"output_directory": "./src"` generates the same files as `"src"`.
- If the folder of the config is not UTF-8, the command says so. Today the daemon writes the error to its log and exits.
- `isograph send` with an event that holds a relative path fails to parse. Today the daemon drops the event and writes a line to its log.

## Bugs

The line numbers are those of commit 31bd758b4. Each bug in the first two lists was reproduced with the `isograph` binary of that commit on macOS.

The steps below fix these:

- `crates/isograph_compiler/src/project_config.rs:44` stores an absolute `output_directory` as a `RelativePathToArtifactFolder`. `isograph compile` exits with status 2 and prints "The source file `src/a.ts` has no relative path from the artifact folder `/project/out/__isograph`". `isograph errors` prints `0 errors`. Step 1 fixes this.
- `crates/typescript_artifacts/src/project.rs:70` computes an import from two relative paths. `pathdiff::diff_paths` returns `None` when the folder starts with `..` or contains it, so `../generated` and `src/../gen` fail in the same way, and `isograph errors` prints `0 errors`. Step 1 fixes `src/../gen` and step 4 fixes `../generated`.
- The same line with `./src` generates the import `../../../src/../../a` where `src` generates `../../../../a`. Both name the same file, but the text of the artifact depends on how the config writes the folder. Step 1 fixes this.

The steps do not fix these. In both, one path to a file contains a link and the other does not, and both paths are absolute:

- `crates/isograph_cli/src/adapter.rs:436` computes the key of an open file from the editor's URI. The config directory has no links, and the URI can have one. If the editor opens the project through a link, the key of `src/a.ts` starts with `..`, the globs exclude it, and the editor shows no diagnostics. The same happens on macOS if the URI has a folder name in another letter case than the disk. `handle` does not read the disk, so it cannot resolve the link. The fix belongs in the thread that reads the editor's messages and needs its own doc.
- `crates/isograph_cli/src/watch.rs:391` removes the path that the watcher reports, and `watch.rs:491` stores a file under the path without links. After the link `src/shared.ts` to a file outside the project is deleted, `isograph errors` still reports the errors of that file until `isograph compile` runs. The compiler has skipped links since then, as [file-watcher.md](file-watcher.md) describes, so this can no longer occur.

These follow from reading the code and were not run:

- On Windows, a file on another drive than the config gets its absolute path as its `RelativePathToSourceFile`, because `diff_paths` returns that path. Step 6 fixes this. The editor then gets no answers for such a file.
- On Windows, the SWC plugin parses `C:\proj\src\a.ts` with the rules of Unix, because it runs as WebAssembly. It finds no parent folder. The plugin does not use `common_lang_types`, and the steps do not change it.

These mix-ups compile today and cause no bug yet. They do not compile afterwards:

- `rescan` takes `config_directory: &Path, config_path: &Path`, and `visit_source_paths` takes the same two in the opposite order.
- `daemon::run(config_path: PathBuf, port_path: PathBuf, ..)` and `wait_until_listening(port_path: &Path, lock: &Path, ..)` accept swapped arguments.
- `scan` takes `BTreeMap<PathBuf, SourceFileEvent>` with relative paths. An absolute key replaces the config directory in the `join`, so the file is read, but `complete_subtrees` never matches a key of the database.
- `errors.rs` computes a path relative to the folder of the command and gets a `RelativePathToSourceFile`.
- `remove_empty_ancestors(folder: &Path, file: &Path)` and `is_in_artifact_folder(path: &Path, config_directory: &Path)` accept swapped arguments.
- `"/tmp/a.ts".intern().to::<RelativePathToSourceFile>()` and `serde` build a key without a check.

## Types

`paths.rs` is one module, so that no other code can build a value without the check. `ArtifactPath` moves there from `isograph_compiler/src/artifacts.rs` without a change, and `ArtifactFolder` moves from `isograph_cli/src/state.rs`. `isograph_compiler` exports both, so the imports of its users stay.

### AbsolutePath

```rust
// from crates/common_lang_types/src/paths.rs
/// An absolute path without `.` and `..`. A folder in it can be a link.
#[derive(
    Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
#[serde(try_from = "PathBuf")]
pub struct AbsolutePath(PathBuf);

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{} is not an absolute path", .0.display())]
pub struct NotAbsoluteError(pub PathBuf);

impl TryFrom<PathBuf> for AbsolutePath {
    type Error = NotAbsoluteError;

    /// Resolves `.` and `..` from the text of the path, without the disk.
    fn try_from(path: PathBuf) -> Result<Self, Self::Error> {
        if path.is_absolute() {
            AbsolutePath(normalize_lexically(path.as_path())).wrap_ok()
        } else {
            NotAbsoluteError(path).wrap_err()
        }
    }
}

impl AbsolutePath {
    /// Resolves every link of `path`. A relative `path` starts at the current
    /// directory of the process. On Windows the result is `C:\...` and not
    /// `\\?\C:\...`, unless only the second form can name the file.
    pub fn canonicalize(path: &Path) -> io::Result<Self> {
        dunce::canonicalize(path).map(Self)
    }

    pub fn as_path(&self) -> &Path {
        self.0.as_path()
    }

    pub fn parent(&self) -> Option<Self> {
        self.0.parent().map(|parent| Self(parent.to_owned()))
    }

    /// The path of an entry of this folder.
    pub fn entry(&self, entry: &DirEntry) -> Self {
        AbsolutePath(self.0.join(entry.file_name()))
    }

    /// Fails if the two paths are on different Windows drives.
    pub fn relative_to(&self, folder: &AbsolutePath) -> Result<PathBuf, NotDiffableError> {
        pathdiff::diff_paths(
            without_windows_verbatim_prefix(self.as_path()),
            without_windows_verbatim_prefix(folder.as_path()),
        )
        // For another drive, `diff_paths` returns the absolute path.
        .filter(|relative| relative.is_relative())
        .ok_or(NotDiffableError)
    }
}
```

`AbsolutePath` does not implement `AsRef<Path>`. With it, `folder.join(absolute)` would compile and drop `folder`. A call into `std::fs`, `notify` or `url` takes `path.as_path()`.

`canonicalize` is the only constructor that reads the disk. `without_windows_verbatim_prefix` moves from `location.rs` without a change.

### The config directory and what is relative to it

```rust
// from crates/common_lang_types/src/paths.rs
/// The absolute path of the folder that holds the config file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CurrentWorkingDirectory(StringKey);

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("the config directory is not UTF-8")]
pub struct ConfigDirectoryNotUtf8;

impl TryFrom<&AbsolutePath> for CurrentWorkingDirectory {
    type Error = ConfigDirectoryNotUtf8;

    fn try_from(path: &AbsolutePath) -> Result<Self, Self::Error> {
        let text = path.as_path().to_str().ok_or(ConfigDirectoryNotUtf8)?;
        CurrentWorkingDirectory(text.intern()).wrap_ok()
    }
}

impl From<CurrentWorkingDirectory> for AbsolutePath {
    fn from(directory: CurrentWorkingDirectory) -> Self {
        AbsolutePath(PathBuf::from(directory.0.lookup()))
    }
}

impl CurrentWorkingDirectory {
    pub fn as_path(self) -> &'static Path {
        Path::new(self.0.lookup())
    }

    pub fn join(self, path: RelativePathToSourceFile) -> AbsolutePath {
        self.join_text(path.0)
    }

    pub fn join_artifact_folder(self, folder: RelativePathToArtifactFolder) -> ArtifactFolder {
        ArtifactFolder(self.join_text(folder.0))
    }

    fn join_text(self, relative: StringKey) -> AbsolutePath {
        let joined = self.as_path().join(relative.lookup());
        AbsolutePath(normalize_lexically(joined.as_path()))
    }
}
```

The `Singleton` and `Source` impls move from `string_key_types.rs` without a change.

```rust
// from crates/common_lang_types/src/paths.rs
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum RelativePathError {
    #[error("the path has no form relative to the working directory")]
    NotDiffable,
    #[error("the relative path is not UTF-8")]
    NotUtf8,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("the two paths are on different drives")]
pub struct NotDiffableError;

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum InvalidRelativePathError {
    #[error("the path is absolute")]
    NotRelative,
    #[error("the path is not UTF-8")]
    NotUtf8,
}

/// The path of a source file, or of a folder that can hold source files,
/// relative to the config directory. It has no `.`, and `..` only at the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelativePathToSourceFile(StringKey);

impl TryFrom<&Path> for RelativePathToSourceFile {
    type Error = InvalidRelativePathError;

    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        interned_relative_path(path).map(Self)
    }
}

impl Lookup for RelativePathToSourceFile {
    fn lookup(self) -> &'static str {
        self.0.lookup()
    }
}

impl fmt::Display for RelativePathToSourceFile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.lookup())
    }
}

impl RelativePathToSourceFile {
    /// The empty path, which names the config directory itself.
    pub fn config_directory() -> Self {
        RelativePathToSourceFile("".intern())
    }

    /// This path, then each folder above it. The last one is the config
    /// directory, or a folder above it for a path that starts with `..`.
    pub fn ancestors(self) -> impl Iterator<Item = Self> {
        Path::new(self.lookup())
            .ancestors()
            .filter_map(Path::to_str)
            .map(|path| RelativePathToSourceFile(path.intern()))
    }
}

/// The path of the `__isograph` folder relative to the config directory. It has
/// no `.`, and `..` only at the start.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RelativePathToArtifactFolder(StringKey);

impl TryFrom<&Path> for RelativePathToArtifactFolder {
    type Error = InvalidRelativePathError;

    fn try_from(path: &Path) -> Result<Self, Self::Error> {
        interned_relative_path(path).map(Self)
    }
}

impl Lookup for RelativePathToArtifactFolder {
    fn lookup(self) -> &'static str {
        self.0.lookup()
    }
}

impl fmt::Display for RelativePathToArtifactFolder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.lookup())
    }
}
```

The three types leave `string_key_newtype!`. They lose what the macro generates and this file does not: `From<StringKey>`, `unchecked_conversion`, the `serde` impls, the comparison with `&'static str` and `AsRef<Path>`. The code uses only the first and the last of these for the three types. Code that needs a `Path` writes `Path::new(path.lookup())`.

`RelativePathToSourceFile` also names folders, as in `IsographDb::remove_disk_files_from_path` today. No code depends on the difference, and an entry of the watcher can be either.

```rust
// from crates/common_lang_types/src/paths.rs
pub fn relative_path_from_absolute_and_working_directory(
    current_working_directory: CurrentWorkingDirectory,
    absolute_path: &AbsolutePath,
) -> Result<RelativePathToSourceFile, RelativePathError> {
    let relative = absolute_path
        .relative_to(AbsolutePath::from(current_working_directory).reference())
        .map_err(|NotDiffableError| RelativePathError::NotDiffable)?;
    interned(relative.as_path())
        .map(RelativePathToSourceFile)
        .ok_or(RelativePathError::NotUtf8)
}

fn interned_relative_path(path: &Path) -> Result<StringKey, InvalidRelativePathError> {
    if path
        .components()
        .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
    {
        return InvalidRelativePathError::NotRelative.wrap_err();
    }
    interned(path).ok_or(InvalidRelativePathError::NotUtf8)
}

/// `None` when the path is not UTF-8.
fn interned(path: &Path) -> Option<StringKey> {
    normalize_lexically(path).to_str().map(Intern::intern)
}

/// A `..` at the start of a relative path stays.
fn normalize_lexically(path: &Path) -> PathBuf {
    path.components()
        .fold(PathBuf::new(), |mut normalized, component| {
            match component {
                Component::CurDir => {}
                Component::ParentDir => match normalized.components().next_back() {
                    Some(Component::Normal(_)) => {
                        normalized.pop();
                    }
                    Some(Component::ParentDir) | None => normalized.push(component),
                    // The root is its own parent.
                    Some(Component::RootDir | Component::Prefix(_) | Component::CurDir) => {}
                },
                Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
                    normalized.push(component);
                }
            }
            normalized
        })
}
```

### The artifact folder

```rust
// from crates/common_lang_types/src/paths.rs
/// The absolute path of `<output_directory>/__isograph`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArtifactFolder(AbsolutePath);

impl ArtifactFolder {
    pub fn as_absolute_path(&self) -> &AbsolutePath {
        self.0.reference()
    }

    pub fn as_path(&self) -> &Path {
        self.0.as_path()
    }

    pub fn join(&self, path: ArtifactPath) -> AbsolutePath {
        AbsolutePath(
            path.as_str()
                .split('/')
                .fold(self.as_path().to_owned(), |joined, segment| {
                    joined.join(segment)
                }),
        )
    }
}
```

### Joins

- `CurrentWorkingDirectory::join(RelativePathToSourceFile)` returns an `AbsolutePath`.
- `CurrentWorkingDirectory::join_artifact_folder(RelativePathToArtifactFolder)` returns an `ArtifactFolder`.
- `ArtifactFolder::join(ArtifactPath)` returns an `AbsolutePath`.
- `AbsolutePath::entry(&DirEntry)` returns the `AbsolutePath` of a child found by `read_dir`.
- `AbsolutePath::relative_to(&AbsolutePath)` returns a `PathBuf`, which is only for text: the import of a source file and the path in a printed error.

There is no other way to join two of these types.

### Where a path enters the program

- `--config` and the current directory go through `AbsolutePath::canonicalize` and `ConfigPath::try_from` in `discover::config_path`. `ConfigFlag.config` and `SendArgs.file` stay `PathBuf`, because the user can write both kinds.
- `output_directory` goes through `RelativePathToArtifactFolder::try_from` in `CompilerConfig::parse`. `IsographProjectConfig.output_directory` stays `PathBuf`.
- A path from `notify` goes through `AbsolutePath::try_from` in `categorize_and_filter_events`. A path that is not absolute is skipped.
- A path from `read_dir` goes through `AbsolutePath::entry`.
- An editor's URI goes through `AbsolutePath::try_from` in `adapter::file_path`. The error is `UriPathError::NotAFileUri`.
- `DiskFileChanged.path`, `FolderRemoved.path` and `CompilerErrorReport.path` arrive over the socket. `#[serde(try_from = "PathBuf")]` rejects a relative path. The JSON does not change.
- The port file holds a port, a process id and a build id, and no path. Its format does not change. Its own path comes from `discover::port_file`.

A `PathBuf` that is only printed, such as `ConfigNotReadable.path` and `PathError.path`, stays a `PathBuf`. `HostLanguage` and `IsoSourceKind::of_path` read only the extension and stay `&Path`.

### Why these are not from a library

`std::path::absolute` returns a `PathBuf`. `camino` checks only that a path is UTF-8. `typed-path` tells Unix paths from Windows paths. `relative-path` has no base folder and accepts `/a`. `path_abs` turns a relative path into an absolute one instead of rejecting it. `AbsPathBuf` of rust-analyzer (`ra_ap_paths`) is the closest, but its `join` accepts any path, it panics on a relative path, and it has no stable release. None of them records which folder a relative path belongs to, which is the mix-up behind most of the list above. `dunce` and `pathdiff` stay in use inside `paths.rs`.

Upstream has the same pair of types without checks. `external isograph/crates/common_lang_types/src/absolute_and_relative_path.rs:6` holds the absolute path as a `PathBuf`. The checked constructor follows `ArtifactPath` (`crates/isograph_compiler/src/artifacts.rs`).

### Tests

A test builds a value with the same constructors as production code. Each test module that needs many keys has one function, next to `TestProfile`:

```rust
// from crates/isograph_compiler/src/test_profile.rs
pub(crate) fn source_path(path: &str) -> RelativePathToSourceFile {
    RelativePathToSourceFile::try_from(Path::new(path)).expect("the test path is relative")
}
```

The existing helpers `intern_path`, `path` and `interned` keep their names and get this body.

```rust
// from crates/isograph_cli/src/discover.rs
#[cfg(test)]
pub(crate) fn config_path_for_test(directory: &Path) -> ConfigPath {
    AbsolutePath::try_from(directory.join("isograph.config.json"))
        .map(|path| ConfigPath::try_from(path).expect("the directory is UTF-8"))
        .expect("the directory is absolute")
}
```

## Steps

Each step is one PR that builds and passes the tests. Steps 2, 3 and 4 each depend on the step before them. Step 5 depends on step 3, step 6 on step 5, step 7 on step 6, and step 9 on step 7. Step 8 needs only step 2.

The diffs are from a working version of all steps together. They leave out imports and tests.

### Step 1: the output directory is checked

Not behavior-preserving. `paths.rs` starts with `RelativePathToArtifactFolder`, `InvalidRelativePathError` and the private functions `interned_relative_path`, `interned` and `normalize_lexically`.

```diff
// from crates/isograph_compiler/src/project_config.rs
             .map_err(|error| Diagnostic::new(format!("The config is not valid: {error}"), None))?;
+        let artifact_folder = config
+            .output_directory
+            .map(|directory| {
+                RelativePathToArtifactFolder::try_from(directory.join(ISOGRAPH_FOLDER).as_path())
+                    .map_err(|error| {
+                        Diagnostic::new(
+                            format!(
+                                "The config is not valid: `output_directory` is `{}`, but it must be relative to the folder of the config: {error}",
+                                directory.display()
+                            ),
+                            None,
+                        )
+                    })
+            })
+            .transpose()?;
         CompilerConfig {
             source_files: config.source_files,
-            artifact_folder: config.output_directory.map(|directory| {
-                directory
-                    .join(ISOGRAPH_FOLDER)
-                    .to_string_lossy()
-                    .intern()
-                    .to()
-            }),
+            artifact_folder,
         }
```

```diff
// from crates/isograph_compiler/src/project_globs.rs
 pub struct ProjectGlobs {
-    pub source_files: Globs,
-    /// This is `<output_directory>/__isograph`, or `__isograph` when the config
-    /// has no `output_directory`.
-    artifact_folder: PathBuf,
+    source_files: Globs,
+    /// `None` when the config has no `output_directory`.
+    artifact_folder: Option<RelativePathToArtifactFolder>,
 }

             source_files: Globs::parse(config.source_files.as_slice())?,
-            artifact_folder: config
-                .artifact_folder
-                .as_ref()
-                .map_or(Path::new(ISOGRAPH_FOLDER), AsRef::as_ref)
-                .to_owned(),
+            artifact_folder: config.artifact_folder,
         }
```

`source_files` stays public until step 7. `should_include_source_file` compares `relative` with `self.artifact_folder.map_or(ISOGRAPH_FOLDER, Lookup::lookup)`, and the workaround `strip_prefix(".")` goes.

Tests: an absolute `output_directory` is an error of `CompilerConfig::parse`. `./src` and `lib/../src` give the same `artifact_folder` as `src`.

### Step 2: the config path

Behavior-preserving, except that a config directory that is not UTF-8 is an error of the command. This step adds `AbsolutePath` with `TryFrom<PathBuf>`, `canonicalize`, `as_path` and `parent`, adds `ConfigPath`, and turns `CurrentWorkingDirectory` into a checked type.

```rust
// from crates/isograph_cli/src/discover.rs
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
```

```diff
// from crates/isograph_cli/src/discover.rs
     NotFound(ConfigNotFound),
+    #[error("the config cannot be at {}: {}", .0.path.as_path().display(), .0.error)]
+    InvalidPath(InvalidConfigPath),
     #[error("could not read the current directory: {}", .0.source)]

 /// it is `C:\...` and not `\\?\C:\...`, which Node cannot run a script from.
-pub fn config_path(flag: Option<&Path>) -> Result<PathBuf, DiscoverError> {
+pub fn config_path(flag: Option<&Path>) -> Result<ConfigPath, DiscoverError> {
     let named = match flag {

     };
-    dunce::canonicalize(named.reference()).map_err(|source| {
+    let path = AbsolutePath::canonicalize(named.as_path()).map_err(|source| {
         DiscoverError::ConfigNotReadable(ConfigNotReadable {

         })
-    })
+    })?;
+    ConfigPath::try_from(path.clone())
+        .map_err(|error| DiscoverError::InvalidPath(InvalidConfigPath { path, error }))
 }

 /// Reads the config file, or runs it if it is a script.
-pub(crate) fn read_config(path: &Path) -> ConfigFile {
-    config_json(path).map_or_else(
+pub(crate) fn read_config(config: &ConfigPath) -> ConfigFile {
+    config_json(config).map_or_else(
         |error| ConfigFile::Unreadable(error.to_string()),


-pub fn instance_for_config_path(flag: Option<&Path>) -> Result<(PathBuf, Instance), DiscoverError> {
+pub fn instance_for_config_path(
+    flag: Option<&Path>,
+) -> Result<(ConfigPath, Instance), DiscoverError> {
     let config_path = config_path(flag)?;

         slug(config_path.reference()),
-        config_path.display().to_string(),
+        config_path.path().as_path().display().to_string(),
     )?;


-fn slug(config: &Path) -> String {
+fn slug(config: &ConfigPath) -> String {
     let mut hasher = DefaultHasher::new();
-    config.hash(&mut hasher);
+    config.path().hash(&mut hasher);
     format!("isograph-{:016x}", hasher.finish())

 /// with a JavaScript runtime.
-pub fn config_json(path: &Path) -> Result<String, LoadError> {
+pub fn config_json(config: &ConfigPath) -> Result<String, LoadError> {
+    let path = config.path().as_path();
     match syntax(path) {

             })?;
-            run_js(executor.reference(), path)
+            run_js(executor.reference(), config)
         }


-fn run_js(executor: &Executor, path: &Path) -> Result<String, LoadError> {
+fn run_js(executor: &Executor, config: &ConfigPath) -> Result<String, LoadError> {
+    let path = config.path().as_path();
     let mut command = Command::new(executor.program.reference());
-    if let Some(directory) = path.parent() {
-        command.current_dir(directory);
-    }
+    command.current_dir(config.directory().as_path());
     command.args(executor.prefix.reference());
```

`load_project(&Path)` becomes `load_project(&ConfigPath)` in the same way. `config_path::run`, `same_build::check`, `lsp_client::connect` and `format::format_project` receive the `ConfigPath` from `config_path` or `instance_for_config_path` and print `config.path().as_path()`. `DifferentBuild.config` becomes a `ConfigPath`.

The daemon gets the directory from the `ConfigPath`. This removes two `expect` calls on `parent()`, the error branch of `serve`, `state::ConfigDirectoryNotUtf8` and `FormatError::NoConfigDirectory`.

```diff
// from crates/isograph_cli/src/daemon.rs
     };
-    let config_directory = config_path
-        .parent()
-        .expect("a config file path has a parent directory")
-        .to_owned();
-    let mut state = match IsographState::<TProfile>::new(config_path.clone()) {
-        Ok(state) => state,
-        Err(error) => {
-            tracing::error!(%error, "could not create the state");
-            return;
-        }
-    };
+    let mut state = IsographState::<TProfile>::new(config_path.clone());

```

```diff
// from crates/isograph_cli/src/state.rs

-#[derive(Debug, thiserror::Error)]
-#[error("the config directory is not UTF-8")]
-pub(crate) struct ConfigDirectoryNotUtf8;
-
 pub struct IsographState<TProfile: CompilationProfile> {

     pub(crate) artifact_write_count: ArtifactWriteCount,
-    config_path: PathBuf,
+    config_path: ConfigPath,
 }

 impl<TProfile: CompilationProfile> IsographState<TProfile> {
-    pub(crate) fn new(config_path: PathBuf) -> Result<Self, ConfigDirectoryNotUtf8> {
-        let cwd = config_path
-            .parent()
-            .expect("a config file path has a parent directory")
-            .to_str()
-            .ok_or(ConfigDirectoryNotUtf8)?
-            .intern()
-            .to::<CurrentWorkingDirectory>();
+    pub(crate) fn new(config_path: ConfigPath) -> Self {
         let mut db = IsographDb::default();
-        db.set(cwd);
+        db.set(config_path.directory());
         let mut client_ids = ClientIdSource::default();

         }
-        .wrap_ok()
     }
```

In `watch.rs` every parameter `config_path: &Path` becomes `config_path: &ConfigPath`, every parameter `config_directory: &Path` becomes `config_directory: CurrentWorkingDirectory`, and `rescan` and `visit_source_paths` lose `config_directory`, because `config_path` has it. The functions of `ProjectGlobs` still take `&Path` and get `.as_path()`.

```diff
// from crates/isograph_cli/src/watch.rs
     disk_tx: UnboundedSender<DiskRequest>,
-    config_directory: &Path,
+    config_directory: CurrentWorkingDirectory,
 ) -> Result<Option<Watcher>, WatchError> {

     disk_tx: UnboundedSender<DiskRequest>,
-    config_directory: &Path,
+    config_directory: CurrentWorkingDirectory,
 ) -> Result<Watcher, WatchError> {

     debouncer
-        .watch(config_directory, RecursiveMode::Recursive)
+        .watch(config_directory.as_path(), RecursiveMode::Recursive)
         .map_err(|source| {
             WatchError::Watch(WatchRoot {
-                path: config_directory.to_owned(),
+                path: config_directory.as_path().to_owned(),
                 source,

 /// Loading the config can cause access events, which are not edits.
-pub(crate) fn config_edit(events: &[DebouncedEvent], config_path: &Path) -> bool {
+pub(crate) fn config_edit(events: &[DebouncedEvent], config_path: &ConfigPath) -> bool {
     events.iter().any(|event| {

             || (!matches!(event.kind, EventKind::Access(_))
-                && event.paths.iter().any(|path| path == config_path))
+                && event
+                    .paths
+                    .iter()
+                    .any(|path| path == config_path.path().as_path()))
     })

     filesystem: Filesystem,
-    config_path: &Path,
+    config_path: &ConfigPath,
     on_unreadable: impl FnMut(UnreadableFileError),

     filesystem: Filesystem,
-    config_path: &Path,
+    config_path: &ConfigPath,
 ) -> Result<(ConfigChangedEvent, DiagnosticResult<ProjectGlobs>), ReadProjectError> {

 fn scan_project<TProfile: CompilationProfile>(
-    config_path: &Path,
+    config_path: &ConfigPath,
     globs: &ProjectGlobs,
```

`CompileInput.config_path` becomes `&'a ConfigPath`.

Test: `a_non_utf8_config_directory_is_a_startup_error` calls `ConfigPath::try_from`.

### Step 3: the artifact folder and the URIs

Behavior-preserving. `ArtifactPath` and `ArtifactFolder` move to `paths.rs`, and `CurrentWorkingDirectory` gets `join` and `join_artifact_folder`. `write_artifacts::file_path` becomes `ArtifactFolder::join`.

```diff
// from crates/isograph_cli/src/state.rs

-/// The absolute path of `<output_directory>/__isograph`.
-#[derive(Clone, Debug, PartialEq, Eq)]
-pub struct ArtifactFolder(pub std::path::PathBuf);
-
 /// The files under the artifact folder and their text. The daemon reads them

     let folder = compiler_config(db).as_ref().ok()?.artifact_folder?;
-    let directory = db.get_singleton::<CurrentWorkingDirectory>()?;
-    ArtifactFolder(Path::new(directory.lookup()).join(folder.lookup())).wrap_some()
+    db.get_singleton::<CurrentWorkingDirectory>()?
+        .join_artifact_folder(folder)
+        .wrap_some()
 }
```

```diff
// from crates/isograph_cli/src/write_artifacts.rs
     let mut files = BTreeMap::new();
-    let Err(error) = read_files_under(folder.0.reference(), "", &mut files) else {
+    let Err(error) = read_files_under(folder.as_path(), "", &mut files) else {
         return ArtifactFolderRead::Files(ArtifactFiles(files));

     // This does not follow links.
-    if let Err(source) = std::fs::remove_dir_all(folder.0.reference())
+    if let Err(source) = std::fs::remove_dir_all(folder.as_path())
         && source.kind() != io::ErrorKind::NotFound
     {
-        panic!("could not delete {}: {source}", folder.0.display());
+        panic!("could not delete {}: {source}", folder.as_path().display());
     }

     changes.deletes.iter().try_for_each(|path| {
-        let file = file_path(folder, path.dereference());
-        if let Err(source) = std::fs::remove_file(file.reference())
+        let file = folder.join(path.dereference());
+        if let Err(source) = std::fs::remove_file(file.as_path())
             && source.kind() != io::ErrorKind::NotFound
         {
-            return WriteArtifactsError::Remove(PathError { path: file, source }).wrap_err();
+            return WriteArtifactsError::Remove(PathError {
+                path: file.as_path().to_owned(),
+                source,
+            })
+            .wrap_err();
         }
-        remove_empty_ancestors(folder.0.reference(), file.reference());
+        remove_empty_ancestors(folder, file.reference());
         ().wrap_ok()

     changes.writes.iter().try_for_each(|(path, text)| {
-        let file = file_path(folder, path.dereference());
+        let file = folder.join(path.dereference());
         write_artifact(file.reference(), text)
-            .inspect_err(|_| remove_empty_ancestors(folder.0.reference(), file.reference()))
+            .inspect_err(|_| remove_empty_ancestors(folder, file.reference()))
     })


-fn write_artifact(file: &Path, text: &str) -> Result<(), WriteArtifactsError> {
-    if let Some(parent) = file.parent() {
+fn write_artifact(file: &AbsolutePath, text: &str) -> Result<(), WriteArtifactsError> {
+    if let Some(parent) = file.as_path().parent() {
         std::fs::create_dir_all(parent).map_err(|source| {

     crate::write_file::stage_file(file, text)
-        .and_then(|temp| temp.persist(file).map_err(io::Error::from))
+        .and_then(|temp| temp.persist(file.as_path()).map_err(io::Error::from))
         .map_err(|source| {
             WriteArtifactsError::Write(PathError {
-                path: file.to_owned(),
+                path: file.as_path().to_owned(),
                 source,


-fn file_path(folder: &ArtifactFolder, path: ArtifactPath) -> PathBuf {
-    path.as_str()
-        .split('/')
-        .fold(folder.0.clone(), |joined, segment| joined.join(segment))
-}
-
 /// Removes each empty folder between `file` and `folder`, innermost first.
-fn remove_empty_ancestors(folder: &Path, file: &Path) {
-    file.ancestors()
+fn remove_empty_ancestors(folder: &ArtifactFolder, file: &AbsolutePath) {
+    let folder = folder.as_path();
+    file.as_path()
+        .ancestors()
         .skip(1)
```

`read_files_under` stays on `&Path`, because it reads any entry of the folder, including one that is not an artifact.

```diff
// from crates/isograph_cli/src/adapter.rs

-/// Joins `path` onto the config directory and resolves `.` and `..` lexically.
 pub(crate) fn absolute_path<TProfile: CompilationProfile>(

     path: RelativePathToSourceFile,
-) -> Result<PathBuf, MissingWorkingDirectory> {
-    let cwd = db
-        .get_singleton::<CurrentWorkingDirectory>()
-        .ok_or(MissingWorkingDirectory)?
-        .dereference();
-    normalize_lexically(Path::new(cwd.lookup()).join(path.lookup()).as_path()).wrap_ok()
+) -> Result<AbsolutePath, MissingWorkingDirectory> {
+    db.get_singleton::<CurrentWorkingDirectory>()
+        .ok_or(MissingWorkingDirectory)
+        .map(|directory| directory.join(path))
 }

         .map_err(|MissingWorkingDirectory| PathUriError::MissingWorkingDirectory)?;
-    file_uri(absolute.as_path())
+    file_uri(absolute.reference())
 }

 ) -> Option<lsp_types::Uri> {
-    let ArtifactFolder(folder) = artifact_folder(db)?;
-    file_uri(normalize_lexically(folder.join(path.as_str()).as_path()).as_path()).ok()
+    file_uri(artifact_folder(db)?.join(path).reference()).ok()
 }

-fn file_uri(absolute: &Path) -> Result<lsp_types::Uri, PathUriError> {
-    let url = url::Url::from_file_path(absolute).map_err(|()| PathUriError::NotAbsolute)?;
+fn file_uri(absolute: &AbsolutePath) -> Result<lsp_types::Uri, PathUriError> {
+    let url =
+        url::Url::from_file_path(absolute.as_path()).map_err(|()| PathUriError::NotAbsolute)?;
     url.as_str()


-fn normalize_lexically(path: &Path) -> PathBuf {
-    path.components()
-        .fold(PathBuf::new(), |mut normalized, component| {
-            match component {
-                Component::CurDir => {}
-                Component::ParentDir => {
-                    normalized.pop();
-                }
-                Component::Prefix(_) | Component::RootDir | Component::Normal(_) => {
-                    normalized.push(component);
-                }
-            }
-            normalized
-        })
-}
-
-fn file_path(uri: &lsp_types::Uri) -> Result<PathBuf, UriPathError> {
+fn file_path(uri: &lsp_types::Uri) -> Result<AbsolutePath, UriPathError> {
     url::Url::parse(uri.as_str())?
         .to_file_path()
+        .and_then(|path| AbsolutePath::try_from(path).map_err(drop))
         .map_err(|()| UriPathError::NotAFileUri)
```

`relative_from_uri` passes `absolute.as_path()` until step 6.

### Step 4: imports are computed from absolute paths

Not behavior-preserving. `output_directory` can be outside the config directory. This step adds `AbsolutePath::relative_to` and `NotDiffableError`.

```diff
// from crates/typescript_artifacts/src/project.rs
 ) -> DiagnosticResult<String> {
-    let artifact_folder = artifact_folder(db).clone_err()?;
-    let source = Path::new(path.lookup()).with_extension("");
-    pathdiff::diff_paths(source.as_path(), Path::new(artifact_folder.lookup()))
-        .map(|relative| relative.to_string_lossy().replace('\\', "/"))
-        .ok_or_else(|| {
+    let artifact_folder = artifact_folder(db).clone_err()?.dereference();
+    let directory = db
+        .get_singleton::<CurrentWorkingDirectory>()
+        .ok_or_else(|| Diagnostic::new("The database has no config directory.".to_owned(), None))?;
+    directory
+        .join(path)
+        .relative_to(directory.join_artifact_folder(artifact_folder).as_absolute_path())
+        .map(|relative| {
+            relative
+                .with_extension("")
+                .to_string_lossy()
+                .replace('\\', "/")
+        })
+        .map_err(|error| {
             Diagnostic::new(
                 format!(
-                    "The source file `{path}` has no relative path from the artifact folder `{artifact_folder}`."
+                    "The source file `{path}` has no relative path from the artifact folder `{artifact_folder}`: {error}."
                 ),
```

With `"output_directory": "../generated"` in the folder `proj`, the import of `src/a.ts` is `../../../../../proj/src/a`. The generated text contains the name of the config's folder, which no relative path from there can avoid.

Tests: `sources()` in `tests/generate_artifacts.rs` sets a `CurrentWorkingDirectory`. `a_source_file_with_no_path_from_the_artifact_folder_is_an_error` becomes `an_output_directory_outside_the_config_directory_is_supported`.

### Step 5: the scan and the walk

Behavior-preserving. `RelativePathToSourceFile` gets `config_directory` and `ancestors`, and `AbsolutePath` gets `entry`.

```diff
// from crates/isograph_cli/src/event.rs
     /// unlisted files disappeared.
-    pub complete_subtrees: BTreeSet<PathBuf>,
+    pub complete_subtrees: BTreeSet<RelativePathToSourceFile>,
     /// A file we could list but not read has no new text.
```

```diff
// from crates/isograph_cli/src/state.rs
                     && path
-                        .as_ref()
                         .ancestors()
-                        .any(|ancestor| roots.contains(ancestor))
+                        .any(|ancestor| roots.contains(ancestor.reference()))
             })
```

```diff
// from crates/isograph_cli/src/watch.rs
 ) -> DiskScanEvent {
-    let scan = scan::<TProfile>(
-        config_path,
-        globs,
-        BTreeMap::from([(PathBuf::new(), SourceFileEvent::Rescan)]),
-        on_unreadable,
-    );
+    let scan = scan::<TProfile>(config_path, globs, whole_project(), on_unreadable);
     info!(n = scan.files.len(), "scan finished");


-fn config_directory(config_path: &Path) -> &Path {
-    config_path
-        .parent()
-        .expect("a config file path has a parent directory")
+fn whole_project() -> BTreeMap<RelativePathToSourceFile, SourceFileEvent> {
+    BTreeMap::from([(
+        RelativePathToSourceFile::config_directory(),
+        SourceFileEvent::Rescan,
+    )])
 }

-/// Reads what changed at the paths of `changes`, which are relative to the
-/// config directory.
+/// Reads what changed at the paths of `changes`.
 pub(crate) fn scan<TProfile: CompilationProfile>(
-    config_path: &Path,
+    config_path: &ConfigPath,
     globs: &ProjectGlobs,
-    changes: BTreeMap<PathBuf, SourceFileEvent>,
+    changes: BTreeMap<RelativePathToSourceFile, SourceFileEvent>,
     mut on_unreadable: impl FnMut(UnreadableFileError),
 ) -> DiskScanEvent {
-    let config_directory = config_directory(config_path);
     let mut scan = DiskScanEvent::default();

             .skip(1)
-            .any(|parent| scan.complete_subtrees.contains(parent))
+            .any(|parent| scan.complete_subtrees.contains(parent.reference()))
         {

             &mut scan,
-            config_directory,
             config_path,
             globs,
-            path.reference(),
+            path,
             action,

     globs: &ProjectGlobs,
-    config_path: &Path,
-) -> Option<BTreeMap<PathBuf, SourceFileEvent>> {
-    let directory = config_path.parent()?;
+    config_path: &ConfigPath,
+) -> Option<BTreeMap<RelativePathToSourceFile, SourceFileEvent>> {
+    let directory = config_path.directory();
     if events.iter().any(|event| event.need_rescan()) {
-        return BTreeMap::from([(PathBuf::new(), SourceFileEvent::Rescan)]).wrap_some();
+        return whole_project().wrap_some();
     }

         for path in &event.paths {
-            let Ok(relative) = path.strip_prefix(directory) else {
+            let Ok(path) = AbsolutePath::try_from(path.clone()) else {
                 continue;
             };
-            if path == config_path
-                || path.to_str().is_none()
-                || globs.is_in_artifact_folder(path, directory)
+            if path == *config_path.path()
+                || !path.as_path().starts_with(directory.as_path())
+                || globs.is_in_artifact_folder(path.reference(), directory)
             {

             }
+            let Ok(relative) =
+                relative_path_from_absolute_and_working_directory(directory, path.reference())
+            else {
+                continue;
+            };
             match event.kind {

                 | EventKind::Modify(ModifyKind::Name(_) | ModifyKind::Any) => {
-                    changes.insert(relative.to_owned(), SourceFileEvent::Rescan);
+                    changes.insert(relative, SourceFileEvent::Rescan);
                 }
                 EventKind::Modify(ModifyKind::Data(_)) => {
-                    if !globs.source_files.contains(relative) {
+                    if !globs.matches_source_files(path.reference(), directory) {
                         continue;
                     }
-                    changes
-                        .entry(relative.to_owned())
-                        .or_insert(SourceFileEvent::ReadFile);
+                    changes.entry(relative).or_insert(SourceFileEvent::ReadFile);
                 }


-/// Visits the source paths in `folder`, which is `config_directory` or a folder
-/// in it.
+/// Visits the source paths in `folder`, which is the config directory or a
+/// folder in it.
 pub(crate) fn visit_source_paths(
-    config_path: &Path,
-    config_directory: &Path,
-    folder: &Path,
+    config_path: &ConfigPath,
+    folder: &AbsolutePath,
     globs: &ProjectGlobs,
     symlinks: Symlinks,
-    mut visit: impl FnMut(Result<PathBuf, ReadFileError>),
+    mut visit: impl FnMut(Result<AbsolutePath, ReadFileError>),
 ) {
+    let config_directory = config_path.directory();
     visit_files(folder, config_directory, globs, symlinks, &mut |result| {
         let path = match result {
-            Ok(entry) => entry.path(),
+            Ok(path) => path,
             Err(error) => return visit(error.wrap_err()),
         };
-        if path != config_path
+        if path != *config_path.path()
             && !globs.is_in_artifact_folder(path.reference(), config_directory)
-            && path
-                .strip_prefix(config_directory)
-                .is_ok_and(|relative| globs.source_files.contains(relative))
+            && globs.matches_source_files(path.reference(), config_directory)
         {

 fn visit_files(
-    dir: &Path,
-    config_directory: &Path,
+    dir: &AbsolutePath,
+    config_directory: CurrentWorkingDirectory,
     globs: &ProjectGlobs,
     symlinks: Symlinks,
-    visit: &mut dyn FnMut(Result<std::fs::DirEntry, ReadFileError>),
+    visit: &mut dyn FnMut(Result<AbsolutePath, ReadFileError>),
 ) {

     }
-    let walked = match dir.canonicalize() {
+    let walked = match dir.as_path().canonicalize() {
         Ok(canonical) => WalkedDirectory {

 fn visit_directory(
-    dir: &Path,
+    dir: &AbsolutePath,
     walked: &WalkedDirectory<'_>,
-    config_directory: &Path,
+    config_directory: CurrentWorkingDirectory,
     globs: &ProjectGlobs,
     symlinks: Symlinks,
-    visit: &mut dyn FnMut(Result<std::fs::DirEntry, ReadFileError>),
+    visit: &mut dyn FnMut(Result<AbsolutePath, ReadFileError>),
 ) {
-    let entries = match std::fs::read_dir(dir) {
+    let entries = match std::fs::read_dir(dir.as_path()) {
         Ok(entries) => entries,

         };
-        let path = entry.path();
-        if matches!(symlinks, Symlinks::Skip) && path.is_symlink() {
+        let path = dir.entry(entry.reference());
+        if matches!(symlinks, Symlinks::Skip) && path.as_path().is_symlink() {
             return;

         // `is_dir` fails in a folder that can be listed but not searched.
-        let is_folder = entry.file_type().is_ok_and(|kind| kind.is_dir()) || path.is_dir();
+        let is_folder =
+            entry.file_type().is_ok_and(|kind| kind.is_dir()) || path.as_path().is_dir();
         if !is_folder {
-            return visit(entry.wrap_ok());
+            return visit(path.wrap_ok());
         }

         }
-        let canonical = if path.is_symlink() {
-            match path.canonicalize() {
+        let canonical = if path.as_path().is_symlink() {
+            match path.as_path().canonicalize() {
                 Ok(target) => target,

     scan: &mut DiskScanEvent,
-    config_directory: &Path,
-    config_path: &Path,
+    config_path: &ConfigPath,
     globs: &ProjectGlobs,
-    relative: &Path,
+    relative: RelativePathToSourceFile,
     action: SourceFileEvent,

 ) {
+    let config_directory = config_path.directory();
     let path = config_directory.join(relative);
     if matches!(action, SourceFileEvent::Rescan) {
-        scan.complete_subtrees.insert(relative.to_owned());
+        scan.complete_subtrees.insert(relative);
     }
-    let mut read = |entry: Result<PathBuf, ReadFileError>| {
+    let mut read = |entry: Result<AbsolutePath, ReadFileError>| {
         let file = entry.and_then(|file| {
-            if file == config_path {
+            if file == *config_path.path() {
                 return None.wrap_ok();

             Ok(Some(file)) => {
-                debug!(path = %file.path.display(), bytes = file.text.len(), "disk present");
+                debug!(path = %file.path.as_path().display(), bytes = file.text.len(), "disk present");
                 scan.files.push((file.relative, file.text.wrap_some()));

                 if matches!(action, SourceFileEvent::ReadFile) {
-                    scan.complete_subtrees.insert(relative.to_owned());
+                    scan.complete_subtrees.insert(relative);
                 }

             Err(ReadFileError::Unreadable(error)) => {
-                if !error.path.is_file() {
-                    scan.complete_subtrees.remove(relative);
-                } else if let Some(file) = relative_path(config_directory, error.path.reference()) {
+                if !error.path.as_path().is_file() {
+                    scan.complete_subtrees.remove(relative.reference());
+                } else if let Ok(file) = relative_path_from_absolute_and_working_directory(
+                    config_directory,
+                    error.path.reference(),
+                ) {
                     scan.files.push((file, None));

     };
-    if matches!(action, SourceFileEvent::Rescan) && path.is_dir() {
-        visit_source_paths(
-            config_path,
-            config_directory,
-            path.reference(),
-            globs,
-            Symlinks::Follow,
-            read,
-        );
+    if matches!(action, SourceFileEvent::Rescan) && path.as_path().is_dir() {
+        visit_source_paths(config_path, path.reference(), globs, Symlinks::Follow, read);
     } else {

 pub(crate) enum ReadFileError {
-    #[error("{} does not exist", .0.display())]
-    NotFound(PathBuf),
+    #[error("{} does not exist", .0.as_path().display())]
+    NotFound(AbsolutePath),
     #[error("{0}")]

 #[derive(Debug, thiserror::Error)]
-#[error("could not read {}: {error}", .path.display())]
+#[error("could not read {}: {error}", .path.as_path().display())]
 pub(crate) struct UnreadableFileError {
-    path: PathBuf,
+    path: AbsolutePath,
     error: std::io::Error,


-fn read_file_error(path: &Path, error: std::io::Error) -> ReadFileError {
+fn read_file_error(path: &AbsolutePath, error: std::io::Error) -> ReadFileError {
     match error.kind() {
-        std::io::ErrorKind::NotFound => ReadFileError::NotFound(path.to_owned()),
+        std::io::ErrorKind::NotFound => ReadFileError::NotFound(path.clone()),
         _ => ReadFileError::Unreadable(UnreadableFileError {
-            path: path.to_owned(),
+            path: path.clone(),
             error,

         error = %error.error,
-        path = %error.path.display(),
+        path = %error.path.as_path().display(),
         "could not read; keeping the last text read"

 pub(crate) fn read_source_file<TProfile: CompilationProfile>(
-    config_directory: &Path,
+    config_directory: CurrentWorkingDirectory,
     globs: &ProjectGlobs,
-    path: &Path,
+    path: &AbsolutePath,
 ) -> Result<Option<SourceFile>, ReadFileError> {
-    let path = dunce::canonicalize(path).map_err(|error| read_file_error(path, error))?;
-    let metadata = std::fs::metadata(path.reference())
+    let path =
+        AbsolutePath::canonicalize(path.as_path()).map_err(|error| read_file_error(path, error))?;
+    let metadata = std::fs::metadata(path.as_path())
         .map_err(|error| read_file_error(path.reference(), error))?;

     }
-    if path.to_str().is_none() {
-        // `relative_path` returns only UTF-8 paths.
-        let included = path.strip_prefix(config_directory).is_ok_and(|relative| {
-            matches!(
-                globs.should_include_source_file::<TProfile>(relative),
-                IncludeFile::Include
-            )
-        });
-        if !included {
-            return None.wrap_ok();
-        }
-        let error = std::io::Error::new(std::io::ErrorKind::InvalidData, "the path is not UTF-8");
-        return read_file_error(path.reference(), error).wrap_err();
+    if path.as_path().to_str().is_none() {
+        // A key in the database is UTF-8.
+        return match globs.should_include_file::<TProfile>(path.reference(), config_directory) {
+            IncludeFile::Skip => None.wrap_ok(),
+            IncludeFile::Include => {
+                let error =
+                    std::io::Error::new(std::io::ErrorKind::InvalidData, "the path is not UTF-8");
+                read_file_error(path.reference(), error).wrap_err()
+            }
+        };
     }
-    let Some(relative) = relative_path(config_directory, path.reference()) else {
+    let Ok(relative) =
+        relative_path_from_absolute_and_working_directory(config_directory, path.reference())
+    else {
         return None.wrap_ok();
```

`relative_path_from_absolute_and_working_directory` takes `path.as_path()` until step 6. `SourceFile.path` becomes an `AbsolutePath`. `WalkedDirectory.canonical` stays a `PathBuf`, because it is compared only with other values of the same field.

```diff
// from crates/isograph_compiler/src/project_globs.rs

-    /// The folder is relative to the config's directory.
-    fn artifact_folder(&self) -> &Path {
-        self.artifact_folder.as_path()
-    }
-
-    pub fn is_in_artifact_folder(&self, path: &Path, config_directory: &Path) -> bool {
-        path.starts_with(config_directory.join(self.artifact_folder.reference()))
+    pub fn is_in_artifact_folder(
+        &self,
+        path: &AbsolutePath,
+        config_directory: CurrentWorkingDirectory,
+    ) -> bool {
+        match self.artifact_folder {
+            Some(folder) => path
+                .as_path()
+                .starts_with(config_directory.join_artifact_folder(folder).as_path()),
+            None => path
+                .as_path()
+                .starts_with(config_directory.as_path().join(ISOGRAPH_FOLDER)),
+        }
     }

-    /// `directory` is absolute.
-    pub fn directory_walk(&self, directory: &Path, config_directory: &Path) -> DirectoryWalk {
+    pub fn directory_walk(
+        &self,
+        directory: &AbsolutePath,
+        config_directory: CurrentWorkingDirectory,
+    ) -> DirectoryWalk {
         if self.is_in_artifact_folder(directory, config_directory) {

         }
-        let Ok(relative) = directory.strip_prefix(config_directory) else {
+        let Ok(relative) = directory.as_path().strip_prefix(config_directory.as_path()) else {
             return DirectoryWalk::Enter;


+    /// Whether a pattern of the config includes the path. A path outside the
+    /// config directory is not included.
+    pub fn matches_source_files(
+        &self,
+        path: &AbsolutePath,
+        config_directory: CurrentWorkingDirectory,
+    ) -> bool {
+        path.as_path()
+            .strip_prefix(config_directory.as_path())
+            .is_ok_and(|relative| self.source_files.contains(relative))
+    }
+
     pub fn should_include_source_file<TProfile: CompilationProfile>(
         &self,
-        relative: &Path,
+        path: RelativePathToSourceFile,
     ) -> IncludeFile {
-        let artifacts = self.artifact_folder();
-        if relative.starts_with(artifacts.strip_prefix(".").unwrap_or(artifacts))
-            || !self.source_files.contains(relative)
-        {
+        self.should_include::<TProfile>(Path::new(path.lookup()))
+    }
+
+    /// The same check for a path that is possibly not UTF-8.
+    pub fn should_include_file<TProfile: CompilationProfile>(
+        &self,
+        file: &AbsolutePath,
+        config_directory: CurrentWorkingDirectory,
+    ) -> IncludeFile {
+        match file.as_path().strip_prefix(config_directory.as_path()) {
+            Ok(relative) => self.should_include::<TProfile>(relative),
+            Err(_) => IncludeFile::Skip,
+        }
+    }
+
+    fn should_include<TProfile: CompilationProfile>(&self, relative: &Path) -> IncludeFile {
+        let artifact_folder = self.artifact_folder.map_or(ISOGRAPH_FOLDER, Lookup::lookup);
+        if relative.starts_with(artifact_folder) || !self.source_files.contains(relative) {
             return IncludeFile::Skip;
```

`should_include_source_file` takes `relative: &Path` until step 7. `should_include_file` exists for `read_source_file`, the one caller that has a path that is possibly not UTF-8.

```diff
// from crates/isograph_cli/src/write_file.rs
 /// A sibling file can replace the destination with a single rename.
-pub(crate) fn stage_file(path: &Path, text: &str) -> io::Result<TempPath> {
+pub(crate) fn stage_file(path: &AbsolutePath, text: &str) -> io::Result<TempPath> {
+    let path = path.as_path();
     let directory = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
```

```diff
// from crates/isograph_cli/src/format.rs
     let globs = discover::load_project(config_path.reference()).map_err(DiscoverError::Load)?;
-    let directory = config_path.parent().ok_or(FormatError::NoConfigDirectory)?;
+    let directory = config_path.directory();
     watch::visit_source_paths(
         config_path.reference(),
-        directory,
-        directory,
+        AbsolutePath::from(directory).reference(),
         globs.reference(),


-fn write_file(path: &Path, original: &str, formatted: &str) -> io::Result<()> {
+fn write_file(path: &AbsolutePath, original: &str, formatted: &str) -> io::Result<()> {
     let temp = crate::write_file::stage_file(path, formatted)?;
-    if std::fs::read_to_string(path)? != original {
+    if std::fs::read_to_string(path.as_path())? != original {
         return io::Error::other("the file changed during formatting").wrap_err();
     }
-    temp.persist(path)?;
+    temp.persist(path.as_path())?;
     ().wrap_ok()
```

### Step 6: socket events, reports and keys

Behavior-preserving on macOS and Linux, except for `isograph send` with a relative path. `relative_path_from_absolute_and_working_directory` moves to `paths.rs` and takes an `&AbsolutePath`.

```diff
// from crates/isograph_cli/src/event.rs
 pub struct DiskFileChanged {
-    pub path: PathBuf,
+    pub path: AbsolutePath,
     pub presence: Presence,

 pub struct FolderRemoved {
-    pub path: PathBuf,
+    pub path: AbsolutePath,
 }
```

```diff
// from crates/isograph_cli/src/compile.rs
     /// The path of a source file is the config directory joined with it.
-    pub path: PathBuf,
+    pub path: AbsolutePath,
     pub message: String,

         .map(|error| CompilerErrorReport {
-            path: input.config_path.to_owned(),
+            path: input.config_path.path().clone(),
             message: error.message.clone(),
```

```diff
// from crates/isograph_cli/src/state.rs
 #[derive(Clone, Debug, Eq, PartialEq, thiserror::Error)]
-#[error("{}: {error}", .path.display())]
+#[error("{}: {error}", .path.as_path().display())]
 struct DiskChangedPathError {
-    path: std::path::PathBuf,
+    path: AbsolutePath,
     error: RelativePathError,

     state: &IsographDb<impl CompilationProfile>,
-    absolute: &Path,
+    absolute: &AbsolutePath,
 ) -> Result<RelativePathToSourceFile, DiskChangedPathError> {

         DiskChangedPathError {
-            path: absolute.to_owned(),
+            path: absolute.clone(),
             error,
```

```diff
// from crates/isograph_cli/src/adapter.rs
         .dereference();
-    relative_path_from_absolute_and_working_directory(cwd, absolute.as_path())
+    relative_path_from_absolute_and_working_directory(cwd, absolute.reference())
         .map_err(UriPathError::Relative)

     match error {
-        UriPathError::InvalidUrl(_) | UriPathError::NotAFileUri => LSPRuntimeError::ExpectedError,
-        UriPathError::MissingWorkingDirectory | UriPathError::Relative(_) => {
+        UriPathError::InvalidUrl(_)
+        | UriPathError::NotAFileUri
+        | UriPathError::Relative(RelativePathError::NotDiffable) => LSPRuntimeError::ExpectedError,
+        UriPathError::MissingWorkingDirectory
+        | UriPathError::Relative(RelativePathError::NotUtf8) => {
             LSPRuntimeError::UnexpectedError(error.to_string())
```

A file on another Windows drive is an expected error, so the editor shows no message for it.

```diff
// from crates/isograph_cli/src/errors.rs

-fn current_dir() -> Result<PathBuf, ErrorsCommandError> {
+fn current_dir() -> Result<AbsolutePath, ErrorsCommandError> {
     std::env::current_dir()
-        .and_then(dunce::canonicalize)
+        .and_then(|directory| AbsolutePath::canonicalize(directory.as_path()))
         .map_err(ErrorsCommandError::CurrentDir)


-fn print_reports(reports: &[CompilerErrorReport], cwd: &Path) -> io::Result<()> {
+fn print_reports(reports: &[CompilerErrorReport], cwd: &AbsolutePath) -> io::Result<()> {
     write_reports(&mut anstream::stdout().lock(), reports, cwd)

     reports: &[CompilerErrorReport],
-    cwd: &Path,
+    cwd: &AbsolutePath,
 ) -> io::Result<()> {
     reports.iter().try_for_each(|report| {
-        let path = crate::watch::relative_path(cwd, report.path.as_path()).map_or_else(
-            || report.path.clone(),
-            |relative| relative.as_ref().to_owned(),
-        );
+        let path = report
+            .path
+            .relative_to(cwd)
+            .unwrap_or_else(|_| report.path.as_path().to_owned());
         let path = path.display();
```

`watch::relative_path` has no caller left and is deleted.

Tests: `disk_changed_of_a_relative_path_returns_no_effects_and_interns_nothing` is deleted, because the event cannot be built. `a_disk_changed_whose_path_is_rejected_does_not_arm_either_debounce` uses a path that is not UTF-8. A new test deserializes a `DiskFileChanged` with a relative path and expects an error.

### Step 7: `RelativePathToSourceFile` is checked

Behavior-preserving. The type moves to `paths.rs` and leaves the macro. Most of the PR is the change of the test helpers.

```diff
// from crates/isograph_compiler/src/isograph_database.rs
                 matches!(
-                    globs.should_include_source_file::<TProfile>(path.as_ref()),
+                    globs.should_include_source_file::<TProfile>(path.dereference()),
                     IncludeFile::Include

     pub fn remove_disk_files_from_path(&mut self, path: RelativePathToSourceFile) {
-        let in_folder = |key: &RelativePathToSourceFile| key.as_ref().starts_with(path.as_ref());
+        let in_folder =
+            |key: &RelativePathToSourceFile| Path::new(key.lookup()).starts_with(path.lookup());
         if !self.get_disk_file_map().untracked().0.keys().any(in_folder) {
```

```diff
// from crates/isograph_compiler/src/project_globs.rs
     pub fn should_include_source_file<TProfile: CompilationProfile>(
         &self,
-        relative: &Path,
+        path: RelativePathToSourceFile,
     ) -> IncludeFile {
```

```diff
// from crates/isograph_cli/src/watch.rs
     }
-    match globs.should_include_source_file::<TProfile>(relative.as_ref()) {
+    match globs.should_include_source_file::<TProfile>(relative) {
         IncludeFile::Skip => return None.wrap_ok(),
```

```diff
// from crates/isograph_cli/src/format.rs
             if !matches!(
-                relative.as_ref().components().next(),
+                Path::new(relative.lookup()).components().next(),
                 Some(Component::Normal(_))
             ) {
-                return report(format!("{} is outside the project", path.display()));
+                return report(format!(
+                    "{} is outside the project",
+                    path.as_path().display()
+                ));
             }
             let Ok(Some(formatted)) =
-                format_file::<TProfile>(path.reference(), contents.as_str(), report)
-                    .inspect_err(|error| report(format!("{}: {}", path.display(), error.message)))
+                format_file::<TProfile>(path.as_path(), contents.as_str(), report).inspect_err(
+                    |error| report(format!("{}: {}", path.as_path().display(), error.message)),
+                )
             else {
```

Test: `unnormalized_relative_paths_are_two_entries` is deleted, because `src/./a.ts` and `src/a.ts` are the same key. One new test checks the normalized text of `./src/./a.ts`, `src/../gen`, `a/../../gen` and the empty path, and the error for `/src`.

### Step 8: the path of the port file

Behavior-preserving.

```diff
// from crates/isograph_cli/src/discover.rs

-pub fn port_file(lock: &Path) -> PathBuf {
-    lock.with_extension("port")
+/// The path of a daemon's port file, which is next to its lock file.
+#[derive(Clone, Debug, PartialEq, Eq)]
+pub struct PortFilePath(PathBuf);
+
+impl PortFilePath {
+    pub fn as_path(&self) -> &Path {
+        self.0.as_path()
+    }
+}
+
+pub fn port_file(lock: &Path) -> PortFilePath {
+    PortFilePath(lock.with_extension("port"))
 }

 /// port file, so the temporary file's name is fixed.
-pub(crate) fn write_port_file(path: &Path, port_file: PortFile) -> Result<(), WritePortFileError> {
+pub(crate) fn write_port_file(
+    path: &PortFilePath,
+    port_file: PortFile,
+) -> Result<(), WritePortFileError> {
     let text = serde_json::to_string(port_file.reference()).map_err(WritePortFileError::Encode)?;
-    let temporary = path.with_extension("port.tmp");
+    let temporary = path.as_path().with_extension("port.tmp");
     fs::write(temporary.reference(), text).map_err(|source| {

     })?;
-    fs::rename(temporary.reference(), path).map_err(|source| {
+    fs::rename(temporary.reference(), path.as_path()).map_err(|source| {
         WritePortFileError::Rename(WritePort {


-pub(crate) fn connect_to_daemon(path: &Path) -> Result<TcpStream, PortError> {
+pub(crate) fn connect_to_daemon(path: &PortFilePath) -> Result<TcpStream, PortError> {
     let port = read_port(path)?.port.get();


-pub(crate) fn read_port(path: &Path) -> Result<PortFile, PortError> {
-    match fs::read_to_string(path) {
+pub(crate) fn read_port(path: &PortFilePath) -> Result<PortFile, PortError> {
+    match fs::read_to_string(path.as_path()) {
         Ok(text) => serde_json::from_str(text.reference()).map_err(PortError::BadPort),

         Err(source) => PortError::ReadPort(ReadPort {
-            path: path.to_owned(),
+            path: path.as_path().to_owned(),
             source,
```

```diff
// from crates/isograph_cli/src/start.rs
 pub(crate) fn wait_until_listening(
-    port_path: &Path,
+    port_path: &PortFilePath,
     lock: &Path,

     let directory = port_path
+        .as_path()
         .parent()
-        .ok_or_else(|| WaitError::NoDirectory(port_path.to_owned()))?;
+        .ok_or_else(|| WaitError::NoDirectory(port_path.as_path().to_owned()))?;
     let (event_tx, event_rx) = crossbeam::channel::unbounded();

     event: StartWaitEvent,
-    port_path: &Path,
+    port_path: &PortFilePath,
     lock: &Path,


-fn listening(port_path: &Path, lock: &Path, pid: Pid) -> Option<Result<(), WaitError>> {
+fn listening(port_path: &PortFilePath, lock: &Path, pid: Pid) -> Option<Result<(), WaitError>> {
     match freddie_single_instance::holder_at(lock) {
```

`daemon::run` and `daemon::serve` take `port_path: PortFilePath` instead of `port_path: PathBuf`. `run_daemon`, `same_build::check` and `send::run_inner` pass on the value that `port_file` returns.

### Step 9: `string_key_newtype!` has no `AsRef<Path>`

Behavior-preserving. After step 7 no key uses the impl. It lets `EntityName` and every other key pass for a path.

```diff
// from crates/string_key_newtype/src/lib.rs
         }
-
-        impl AsRef<std::path::Path> for $named {
-            fn as_ref(&self) -> &std::path::Path {
-                intern::Lookup::lookup(*self).as_ref()
-            }
-        }
     };
```

## The main branch

No step needs a counterpart on `main`. `isograph_config`, `crates/pico`, `crates/pico_macros` and `relay-crates` do not change, and the SWC plugin does not depend on `common_lang_types` on `i2`. On `main` the artifact folder is a canonical absolute path (`crates/isograph_config/src/compilation_options.rs:174`), so the bugs of steps 1 and 4 do not exist there. `RelativePathToSourceFile` is relative to the folder of the process there, and `relative_path_from_absolute_and_working_directory` has callers in the compiler, the language server, `isograph_config` and the fixture tests. Step 9 stays on `i2`, because the paths on `main` are still keys of the macro.

## Other docs

[multiple-configs.md](multiple-configs.md) and [lsp-nearest-config.md](lsp-nearest-config.md) declare `ConfigPath(pub PathBuf)`. The `ConfigPath` of step 2 takes its place. It has the same derives, so it can be the key of a `BTreeMap`.
