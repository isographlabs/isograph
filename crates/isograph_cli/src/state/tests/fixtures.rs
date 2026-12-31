use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use prelude::Postfix;

/// Compares the outputs of each case in the folder `kind` with the
/// `*.expected` files of the case. `outputs` returns the text of each of these
/// files by its name without `.expected`.
pub(super) fn check_fixtures(
    kind: &str,
    mut outputs: impl FnMut(&Path) -> BTreeMap<String, String>,
) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(kind);
    let mut changed = Vec::new();
    let mut cases = fs::read_dir(root)
        .expect("the fixture root exists")
        .map(|entry| entry.expect("the fixture entry is readable").path())
        .filter(|path| path.is_dir())
        .collect::<Vec<_>>();
    assert!(!cases.is_empty());
    cases.sort();
    let update = std::env::var("UPDATE_ISOGRAPH_LSP_FIXTURES").is_ok_and(|value| value == "1");
    for case in cases {
        let actual = outputs(case.as_path());
        let mut expected = files(case.as_path(), ".expected");
        // A Vitest test in `demos/pets` writes `run.expected`.
        expected.remove("run");
        for name in actual
            .keys()
            .chain(expected.keys())
            .collect::<BTreeSet<_>>()
        {
            let text = actual.get(name);
            if text == expected.get(name) {
                continue;
            }
            let path = case.join(format!("{name}.expected"));
            if !update {
                changed.push(path.display().to_string());
            } else if let Some(text) = text {
                let folder = path.parent().expect("a file is in a folder");
                fs::create_dir_all(folder).expect("the fixture directory is writable");
                fs::write(path, text).expect("the fixture directory is writable");
            } else {
                fs::remove_file(path).expect("the fixture directory is writable");
            }
        }
    }
    assert!(
        changed.is_empty(),
        "Fixtures changed. Run scripts/regenerate-lsp-fixtures.sh and review the diff.\n{}",
        changed.join("\n")
    );
}

/// The texts of the files of `case` that end with `suffix`, keyed by path
/// without `suffix`.
pub(super) fn files(case: &Path, suffix: &str) -> BTreeMap<String, String> {
    read_folder(case)
        .into_iter()
        .filter_map(|(path, contents)| {
            let path = path.strip_suffix(suffix)?.to_owned();
            let text = String::from_utf8(contents).expect("the file is UTF-8");
            (path, text).wrap_some()
        })
        .collect()
}

/// The files at every depth of `folder`, keyed by their path from `folder` with
/// `/` between the names.
pub(super) fn read_folder(folder: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut folders = (String::new(), folder.to_owned()).wrap_vec();
    while let Some((prefix, folder)) = folders.pop() {
        for entry in fs::read_dir(folder).expect("the folder is readable") {
            let entry = entry.expect("the folder is readable");
            let name = entry.file_name();
            let path = format!("{prefix}{}", name.to_str().expect("the name is UTF-8"));
            if entry.path().is_dir() {
                folders.push((path + "/", entry.path()));
            } else {
                let contents = fs::read(entry.path()).expect("the file is readable");
                files.insert(path, contents);
            }
        }
    }
    files
}
