use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{ClientId, CompilationProfile, FileOffset, IsographDb, file_contents};
use line_index::LineIndex;
use pico_macros::memo;
use prelude::Postfix;

use crate::markdown::{comment_tokens, document_iso_literals};

/// The index of the document text from its start through the end of the last
/// iso literal or comment of a `.iso` file. An edit after it leaves the index
/// equal.
#[memo]
pub fn iso_literal_line_index<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<LineIndex> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    let contents = file_contents(db, client, path).as_ref()?;
    let literal = literals.last().map(|last| last.span().0);
    let comment = comment_tokens(db, client, path)
        .as_ref()?
        .last()
        .map(|token| {
            token
                .location
                .expect("a comment is in the text of its file")
        });
    let end = literal
        .into_iter()
        .chain(comment)
        .map(|last| last.as_usize_range().end)
        .max()
        .unwrap_or(0);
    LineIndex::new(&contents[..end]).wrap_some()
}

pub(crate) fn byte_offset_at_lsp_position<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    position: lsp_types::Position,
) -> Option<FileOffset> {
    iso_literal_line_index(db, client, path)
        .as_ref()?
        .byte_offset(position)
}

#[cfg(test)]
mod tests {
    use common_lang_types::RelativePathToSourceFile;
    use isograph_compiler::ClientId;
    use line_index::LineIndex;
    use prelude::Postfix;

    use super::iso_literal_line_index;
    use crate::test_profile::{db_with, source_path};

    fn client() -> ClientId {
        ClientId(1)
    }

    fn path() -> RelativePathToSourceFile {
        source_path("src/a.ts")
    }

    fn index_through(contents: &str, interior: &str) -> LineIndex {
        let end = contents
            .find(interior)
            .expect("the fixture contains the interior")
            + interior.len();
        LineIndex::new(&contents[..end])
    }

    #[test]
    fn missing_disk_file_has_no_iso_literal_line_index() {
        let db = db_with(&[]);
        assert!(iso_literal_line_index(db.reference(), client(), path()).is_none());
    }

    #[test]
    fn file_with_no_iso_has_the_index_of_empty_text() {
        let mut db = db_with(&[]);
        db.insert_disk_file(path(), "export const Foo = 1;".to_owned());
        assert_eq!(
            iso_literal_line_index(db.reference(), client(), path()),
            LineIndex::new("").wrap_some().reference()
        );
    }

    #[test]
    fn iso_literal_line_index_stops_at_the_interior_end() {
        let mut db = db_with(&[]);
        let contents = "export const Home = iso(`fn() => HomeRoute`);\nconst y = 1;\n";
        db.insert_disk_file(path(), contents.to_owned());
        assert_eq!(
            iso_literal_line_index(db.reference(), client(), path()),
            index_through(contents, "fn() => HomeRoute")
                .wrap_some()
                .reference()
        );
    }

    #[test]
    fn two_literals_stop_at_the_second_interior_end() {
        let mut db = db_with(&[]);
        let contents = "iso(`fn() => A`)\niso(`fn() => B`)\nconst y = 1;\n";
        db.insert_disk_file(path(), contents.to_owned());
        assert_eq!(
            iso_literal_line_index(db.reference(), client(), path()),
            index_through(contents, "fn() => B").wrap_some().reference()
        );
    }

    #[test]
    fn append_after_the_last_literal_keeps_iso_literal_line_index() {
        let mut db = db_with(&[]);
        let contents = "export const Home = iso(`fn() => HomeRoute`)";
        db.insert_disk_file(path(), contents.to_owned());
        let before = iso_literal_line_index(db.reference(), client(), path()).clone();
        db.insert_disk_file(path(), contents.to_owned() + "\nconst y = 1;\n");
        assert_eq!(
            iso_literal_line_index(db.reference(), client(), path()),
            before.reference()
        );
    }

    #[test]
    fn remove_disk_file_clears_iso_literal_line_index() {
        let mut db = db_with(&[]);
        db.insert_disk_file(path(), "iso(`fn() => HomeRoute`)".to_owned());
        assert!(iso_literal_line_index(db.reference(), client(), path()).is_some());
        db.remove_disk_file(path());
        assert!(iso_literal_line_index(db.reference(), client(), path()).is_none());
    }
}
