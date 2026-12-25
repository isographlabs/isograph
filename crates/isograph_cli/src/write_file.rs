use std::io::{self, Write};
use std::path::Path;

use common_lang_types::AbsolutePath;
use prelude::Postfix;
use tempfile::{NamedTempFile, TempPath};

/// A sibling file can replace the destination with a single rename.
pub(crate) fn stage_file(path: &AbsolutePath, text: &str) -> io::Result<TempPath> {
    let path = path.as_path();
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

/// `TempPath::persist` fails on Windows if a reader has `path` open, and
/// `std::fs::rename` does not.
pub(crate) fn replace_file(temp: TempPath, path: &AbsolutePath) -> io::Result<()> {
    let staged = temp.keep()?;
    std::fs::rename(staged.reference(), path.as_path()).inspect_err(|_| {
        let _ = std::fs::remove_file(staged.reference());
    })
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

#[cfg(all(test, unix))]
mod tests {
    use std::os::unix::fs::PermissionsExt;
    use std::{fs, io};

    use prelude::Postfix;
    use tempfile::NamedTempFile;

    use super::{replace_file, stage_file};
    use crate::discover::absolute_path_for_test;

    #[test]
    fn staging_a_read_only_file_fails_and_leaves_its_contents_unchanged() -> io::Result<()> {
        let file = NamedTempFile::new()?;
        fs::write(file.path(), "old")?;
        fs::set_permissions(file.path(), fs::Permissions::from_mode(0o440))?;

        let error = stage_file(absolute_path_for_test(file.path()).reference(), "new")
            .expect_err("the file has no write bits");
        assert_eq!(error.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(fs::read_to_string(file.path())?, "old");
        ().wrap_ok()
    }

    #[test]
    fn replacing_a_writable_file_preserves_its_permissions() -> io::Result<()> {
        let file = NamedTempFile::new()?;
        fs::set_permissions(file.path(), fs::Permissions::from_mode(0o640))?;

        let path = absolute_path_for_test(file.path());
        replace_file(stage_file(path.reference(), "new")?, path.reference())?;
        assert_eq!(fs::read_to_string(file.path())?, "new");
        assert_eq!(
            fs::metadata(file.path())?.permissions().mode() & 0o7777,
            0o640
        );
        ().wrap_ok()
    }
}
