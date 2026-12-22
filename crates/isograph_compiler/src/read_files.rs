use std::{
    fs::{self, DirEntry},
    io,
    path::{Path, PathBuf},
};

use common_lang_types::{
    CurrentWorkingDirectory, LocationFreeDiagnosticResult, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_config::ISOGRAPH_FOLDER;
use prelude::Postfix;

use crate::write_artifacts::unable_to_do_something_at_path_diagnostic;

pub fn read_files_in_folder(
    folder: &Path,
    current_working_directory: CurrentWorkingDirectory,
) -> LocationFreeDiagnosticResult<Vec<(RelativePathToSourceFile, String)>> {
    read_dir_recursive(folder)?
        .into_iter()
        .filter(|p| is_javascript_source_file(p))
        .filter(|p| {
            !p.to_str()
                .expect("Expected path to be stringable")
                .contains("__isograph")
        })
        .map(|path| read_file(path, current_working_directory))
        .collect()
}

/// Whether the path has an extension of a file that can contain iso literals.
/// Other files in the project, such as editor swap files (`.Foo.tsx.swp`),
/// are not source files and must not be read.
pub fn is_javascript_source_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|x| x.to_str()),
        Some("ts") | Some("tsx") | Some("js") | Some("jsx")
    )
}

fn read_file(
    path: PathBuf,
    current_working_directory: CurrentWorkingDirectory,
) -> LocationFreeDiagnosticResult<(RelativePathToSourceFile, String)> {
    let contents = source_text(&path, std::fs::read(&path))?;
    let relative_path =
        relative_path_from_absolute_and_working_directory(current_working_directory, &path);
    (relative_path, contents).wrap_ok()
}

pub fn source_text(
    path: &PathBuf,
    bytes: io::Result<Vec<u8>>,
) -> LocationFreeDiagnosticResult<String> {
    let contents = bytes.map_err(|e| {
        unable_to_do_something_at_path_diagnostic(path, &e.to_string(), "read file")
    })?;
    String::from_utf8(contents).map_err(|e| {
        unable_to_do_something_at_path_diagnostic(path, &e.to_string(), "convert file to utf8")
    })
}

fn read_dir_recursive(root_js_path: &Path) -> LocationFreeDiagnosticResult<Vec<PathBuf>> {
    let mut paths = vec![];

    visit_dirs_skipping_isograph(root_js_path, &mut |dir_entry| {
        paths.push(dir_entry.path());
    })
    .map_err(|e| {
        unable_to_do_something_at_path_diagnostic(
            &root_js_path.to_path_buf(),
            &e.to_string(),
            "traverse directory",
        )
    })?;

    Ok(paths)
}

// Thanks https://doc.rust-lang.org/stable/std/fs/fn.read_dir.html
fn visit_dirs_skipping_isograph(dir: &Path, cb: &mut dyn FnMut(&DirEntry)) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            if !dir.ends_with(ISOGRAPH_FOLDER) {
                visit_dirs_skipping_isograph(&path, cb)?;
            }
        } else {
            cb(&entry);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn javascript_and_typescript_files_are_source_files() {
        for name in [
            "a.ts",
            "a.tsx",
            "a.js",
            "a.jsx",
            "src/components/UserLink.tsx",
        ] {
            assert!(is_javascript_source_file(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn other_files_are_not_source_files() {
        for name in [
            ".UserLink.tsx.swp",
            "UserLink.tsx~",
            "UserLink.tsx.orig",
            "package.json",
            "README.md",
            "image.png",
            "Makefile",
            "src/components",
        ] {
            assert!(!is_javascript_source_file(Path::new(name)), "{name}");
        }
    }
}
