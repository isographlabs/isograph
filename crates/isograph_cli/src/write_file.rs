use std::io::{self, Write};
use std::path::Path;

use prelude::Postfix;
use tempfile::{NamedTempFile, TempPath};

/// A sibling file can replace the destination with a single rename.
pub(crate) fn stage_file(path: &Path, text: &str) -> io::Result<TempPath> {
    let directory = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let (mut temp, permissions) = match path.metadata() {
        Ok(metadata) => {
            let permissions = metadata.permissions();
            if permissions.readonly() {
                return io::ErrorKind::PermissionDenied.to::<io::Error>().wrap_err();
            }
            (NamedTempFile::new_in(directory)?, permissions.wrap_some())
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => (new_file(directory)?, None),
        Err(error) => return error.wrap_err(),
    };
    temp.write_all(text.as_bytes())?;
    if let Some(permissions) = permissions {
        temp.as_file().set_permissions(permissions)?;
    }
    temp.into_temp_path().wrap_ok()
}

#[cfg(unix)]
fn new_file(directory: &Path) -> io::Result<NamedTempFile> {
    use std::os::unix::fs::PermissionsExt;

    // New artifacts use the same mode and umask as std::fs::write.
    tempfile::Builder::new()
        .permissions(std::fs::Permissions::from_mode(0o666))
        .tempfile_in(directory)
}

#[cfg(not(unix))]
fn new_file(directory: &Path) -> io::Result<NamedTempFile> {
    NamedTempFile::new_in(directory)
}
