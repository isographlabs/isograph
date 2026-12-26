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
        let expected = files(case.as_path(), ".expected");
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

/// The texts of the files of `case` that end with `suffix`, keyed by file name
/// without `suffix`.
pub(super) fn files(case: &Path, suffix: &str) -> BTreeMap<String, String> {
    fs::read_dir(case)
        .expect("the fixture exists")
        .filter_map(|entry| {
            let path = entry.expect("the file is readable").path();
            let name = path.file_name()?.to_str()?.strip_suffix(suffix)?;
            let text = fs::read_to_string(path.as_path()).expect("the file is UTF-8");
            (name.to_owned(), text).wrap_some()
        })
        .collect::<BTreeMap<_, _>>()
}
