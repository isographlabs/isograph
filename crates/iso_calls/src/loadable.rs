use std::borrow::Cow;
use std::path::{Path, PathBuf};

use isograph_config::{IsographProjectConfig, normalize_lexically};
use prelude::Postfix;
use sha2::{Digest, Sha256};
use thiserror::Error;

/// The hash of the text between the backticks of a loadable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct LoadableHash(u64);

impl LoadableHash {
    pub fn of(raw: &str) -> Self {
        let text = raw.replace("\r\n", "\n").replace('\r', "\n");
        let hash = Sha256::digest(text)
            .iter()
            .take(8)
            .fold(0, |hash, byte| (hash << 8) | byte.dereference().to::<u64>());
        Self(hash)
    }

    /// The name of the folder that the compiler writes for the loadable.
    pub fn folder(self) -> String {
        format!("{:016x}", self.0)
    }

    /// The path of the generated file from the artifact folder.
    pub fn path_without_extension(self) -> String {
        format!("loadables/{}/loadable", self.folder())
    }

    /// The path of the generated file, for an import in the file
    /// `real_filepath`. `root_dir` is the directory of the config.
    pub fn import_path(
        self,
        real_filepath: &Path,
        config: &IsographProjectConfig,
        root_dir: &Path,
    ) -> Result<PathBuf, ArtifactPathUnavailable> {
        let real_filepath = with_slashes(real_filepath);
        let folder = real_filepath.parent().ok_or(ArtifactPathUnavailable)?;

        let artifact_folder = join_directory(root_dir, config.artifact_folder.as_path());
        let artifact_folder = with_slashes(artifact_folder.reference());

        let file_root = root(real_filepath.reference()).ok_or(ArtifactPathUnavailable)?;
        if root(artifact_folder.reference()) != file_root.wrap_some() {
            return ArtifactPathUnavailable.wrap_err();
        }

        let artifact_folder = normalize_lexically(artifact_folder.reference());
        let file_to_artifact_dir = pathdiff::diff_paths(artifact_folder, folder)
            .filter(|path| path.is_relative())
            .ok_or(ArtifactPathUnavailable)?;

        let file_to_artifact = PathBuf::from(format!(
            "{}/{}.ts",
            file_to_artifact_dir.display(),
            self.path_without_extension(),
        ));

        let file_to_artifact = if cfg!(target_os = "windows") {
            PathBuf::from(format!("{}", file_to_artifact.display()).replace('\\', "/"))
        } else {
            file_to_artifact
        };

        // A path that does not start with `../` would be a bare specifier.
        let file_to_artifact = if file_to_artifact.starts_with("..") {
            file_to_artifact
        } else {
            PathBuf::from(format!("./{}", file_to_artifact.display()))
        };

        file_to_artifact.wrap_ok()
    }
}

#[derive(Error, Debug)]
#[error(
    "Cannot compute the path from this file to the artifact of the function. root_dir and the file name must both be absolute."
)]
pub struct ArtifactPathUnavailable;

/// Replaces each `\` in an absolute Windows path, and writes its drive in
/// upper case. In WebAssembly, `Path` splits only at `/` and compares `c:` with
/// `C:` as two names, also on Windows.
fn with_slashes(path: &Path) -> Cow<'_, Path> {
    match path.as_os_str().as_encoded_bytes() {
        [drive, b':', b'\\' | b'/', ..] if drive.is_ascii_alphabetic() => {
            let mut path = path.to_string_lossy().replace('\\', "/");
            path[..1].make_ascii_uppercase();
            PathBuf::from(path).to()
        }
        [b'\\', b'\\', ..] => PathBuf::from(path.to_string_lossy().replace('\\', "/")).to(),
        _ => path.to(),
    }
}

/// `Path::join`, which in WebAssembly does not know that a directory such as
/// `D:\gen` is absolute.
fn join_directory(root_dir: &Path, directory: &Path) -> PathBuf {
    let directory = with_slashes(directory);
    match root(directory.reference()) {
        Some(_) => directory.into_owned(),
        None => root_dir.join(directory),
    }
}

/// Where an absolute path starts, after `with_slashes`.
#[derive(PartialEq)]
enum Root<'a> {
    Slash,
    Drive(u8),
    /// The names of the server and the share in `//server/share`.
    Share([Option<&'a [u8]>; 2]),
}

/// A relative path has no root, whatever `Path::is_absolute` says about it.
fn root(path: &Path) -> Option<Root<'_>> {
    match path.as_os_str().as_encoded_bytes() {
        [b'/', b'/', names @ ..] => {
            let mut names = names.split(|byte| *byte == b'/');
            Root::Share([names.next(), names.next()]).wrap_some()
        }
        [b'/', ..] => Root::Slash.wrap_some(),
        [drive, b':', b'/', ..] if drive.is_ascii_alphabetic() => {
            Root::Drive(drive.to_ascii_uppercase()).wrap_some()
        }
        _ => None,
    }
}
