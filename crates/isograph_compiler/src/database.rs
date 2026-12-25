use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hash;
use std::marker::PhantomData;
use std::path::Path;

use common_lang_types::{
    ClientId, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, RelativePathToSourceFile,
};
use intern::Lookup;
use pico::{Database, SourceId, Storage};
use pico_macros::{Db, Source, memo};
use prelude::Postfix;

use crate::{CompilationProfile, IncludeFile, project_globs};

#[derive(Debug, Db)]
pub struct IsographDb<TProfile: CompilationProfile> {
    storage: Storage<Self>,
    #[tracked]
    disk_file_map: DiskFileMap,
    #[tracked]
    editor_buffer_map: EditorBufferMap,
    phantom_data: PhantomData<TProfile>,
}

impl<TProfile: CompilationProfile> Default for IsographDb<TProfile> {
    fn default() -> Self {
        Self {
            storage: Storage::default(),
            disk_file_map: DiskFileMap::default(),
            editor_buffer_map: EditorBufferMap::default(),
            phantom_data: PhantomData,
        }
    }
}

#[derive(Debug, Default)]
pub struct DiskFileMap(pub BTreeMap<RelativePathToSourceFile, SourceId<DiskFile>>);

#[derive(Debug, Clone, PartialEq, Eq, Source)]
pub struct DiskFile {
    #[key]
    pub path: RelativePathToSourceFile,
    /// The text, or the error of the last attempt to read it.
    pub contents: DiagnosticResult<String>,
}

#[derive(Debug, Default)]
pub struct EditorBufferMap(pub BTreeMap<EditorBufferKey, SourceId<EditorBuffer>>);

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct EditorBufferKey {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
}

#[derive(Debug, Clone, PartialEq, Eq, Source)]
pub struct EditorBuffer {
    #[key]
    pub key: EditorBufferKey,
    pub contents: String,
}

/// The language of a document, by the `languageId` of its `didOpen`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocumentLanguage {
    Markdown,
    HostLanguage,
}

#[derive(Debug, Clone, PartialEq, Eq, Source)]
pub struct EditorBufferLanguage {
    #[key]
    pub key: EditorBufferKey,
    pub language: DocumentLanguage,
}

/// Returns `client`'s editor buffer of `path` when there is one, and otherwise
/// the file on disk.
fn read_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Result<&str, &Diagnostic>> {
    match db.try_get(EditorBuffer::id_for_key(
        EditorBufferKey { client, path }.reference(),
    )) {
        Some(editor_buffer) => editor_buffer.contents.as_str().wrap_ok().wrap_some(),
        None => db
            .try_get(DiskFile::id_for_key(path.reference()))
            .map(|disk_file| disk_file.contents.as_deref()),
    }
}

/// Returns the text of `path` as `client` reads it.
#[memo]
pub fn file_contents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<String> {
    read_file(db, client, path)?.ok().map(str::to_owned)
}

/// Returns why `client` cannot read `path`.
#[memo]
pub fn file_read_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Diagnostic> {
    read_file(db, client, path)?.err().cloned()
}

/// Returns the language of `client`'s editor buffer of `path`, and
/// `HostLanguage` when `client` has no buffer of `path`.
#[memo]
pub fn document_language<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> DocumentLanguage {
    db.try_get(EditorBufferLanguage::id_for_key(
        EditorBufferKey { client, path }.reference(),
    ))
    .map_or(DocumentLanguage::HostLanguage, |buffer_language| {
        buffer_language.language
    })
}

/// Returns the source file paths on disk and the paths of `client`'s editor
/// buffers.
#[memo]
pub fn source_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<RelativePathToSourceFile> {
    let disk_files = db.get_disk_file_map();
    let on_disk = disk_files.tracked().0.keys().copied();
    match (
        project_globs(db),
        db.get_singleton::<CurrentWorkingDirectory>(),
    ) {
        (Ok(globs), Some(config_directory)) => on_disk
            .chain(db.all_editor_buffer_paths_of_client(client))
            .filter(|path| {
                matches!(
                    globs.should_include_source_file::<TProfile>(
                        path.dereference(),
                        config_directory.dereference()
                    ),
                    IncludeFile::Include
                )
            })
            .collect(),
        // The files on disk were read with the last valid config.
        (Err(_), _) | (_, None) => on_disk.collect(),
    }
}

impl<TProfile: CompilationProfile> IsographDb<TProfile> {
    pub fn open_editor_buffer(
        &mut self,
        client: ClientId,
        path: RelativePathToSourceFile,
        language: DocumentLanguage,
        contents: String,
    ) {
        let key = EditorBufferKey { client, path };
        self.set(EditorBufferLanguage { key, language });
        self.set_editor_buffer(client, path, contents);
    }

    pub fn set_editor_buffer(
        &mut self,
        client: ClientId,
        path: RelativePathToSourceFile,
        contents: String,
    ) {
        let key = EditorBufferKey { client, path };
        let editor_buffer_id = self.set(EditorBuffer { key, contents });
        if self
            .get_editor_buffer_map()
            .untracked()
            .0
            .contains_key(key.reference())
        {
            return;
        }
        self.get_editor_buffer_map_mut()
            .tracked()
            .0
            .insert(key, editor_buffer_id);
    }

    pub fn remove_editor_buffer(&mut self, client: ClientId, path: RelativePathToSourceFile) {
        let key = EditorBufferKey { client, path };
        self.remove(EditorBufferLanguage::id_for_key(key.reference()));
        let Some(editor_buffer_id) = self
            .get_editor_buffer_map()
            .untracked()
            .0
            .get(key.reference())
            .copied()
        else {
            return;
        };
        self.get_editor_buffer_map_mut()
            .tracked()
            .0
            .remove(key.reference());
        self.remove(editor_buffer_id);
    }

    pub fn remove_editor_buffers_of_client(&mut self, client: ClientId) {
        let is_client = |key: &EditorBufferKey| key.client == client;
        if !self
            .get_editor_buffer_map()
            .untracked()
            .0
            .keys()
            .any(is_client)
        {
            return;
        }
        let editor_buffers = self
            .get_editor_buffer_map_mut()
            .tracked()
            .0
            .extract_if(.., |key, _| is_client(key))
            .collect::<Vec<(EditorBufferKey, SourceId<EditorBuffer>)>>();
        for (key, editor_buffer_id) in editor_buffers {
            self.remove(EditorBufferLanguage::id_for_key(key.reference()));
            self.remove(editor_buffer_id);
        }
    }

    pub fn editor_buffer_paths_of_client(
        &self,
        client: ClientId,
    ) -> BTreeSet<RelativePathToSourceFile> {
        source_file_paths(self, client)
            .intersection(self.all_editor_buffer_paths_of_client(client).reference())
            .copied()
            .collect()
    }

    /// Returns every path that `client` has an editor buffer of, whether or not
    /// the path is a source file.
    pub fn all_editor_buffer_paths_of_client(
        &self,
        client: ClientId,
    ) -> BTreeSet<RelativePathToSourceFile> {
        self.get_editor_buffer_map()
            .tracked()
            .0
            .keys()
            .filter(|key| key.client == client)
            .map(|key| key.path)
            .collect()
    }

    pub fn insert_disk_file(&mut self, path: RelativePathToSourceFile, contents: String) {
        self.set_disk_file(path, contents.wrap_ok());
    }

    pub fn set_disk_file(
        &mut self,
        path: RelativePathToSourceFile,
        contents: DiagnosticResult<String>,
    ) {
        let source_id = self.set(DiskFile { path, contents });
        if self
            .get_disk_file_map()
            .untracked()
            .0
            .contains_key(path.reference())
        {
            return;
        }
        self.get_disk_file_map_mut()
            .tracked()
            .0
            .insert(path, source_id);
    }

    pub fn remove_disk_file(&mut self, path: RelativePathToSourceFile) {
        let Some(source_id) = self
            .get_disk_file_map()
            .untracked()
            .0
            .get(path.reference())
            .copied()
        else {
            return;
        };
        self.get_disk_file_map_mut()
            .tracked()
            .0
            .remove(path.reference());
        self.remove(source_id);
    }

    pub fn remove_disk_files_from_path(&mut self, path: RelativePathToSourceFile) {
        let in_folder =
            |key: &RelativePathToSourceFile| Path::new(key.lookup()).starts_with(path.lookup());
        if !self.get_disk_file_map().untracked().0.keys().any(in_folder) {
            return;
        }
        let ids = self
            .get_disk_file_map_mut()
            .tracked()
            .0
            .extract_if(.., |key, _| in_folder(key))
            .map(|(_, source_id)| source_id)
            .collect::<Vec<_>>();
        for source_id in ids {
            self.remove(source_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashSet};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::RelativePathToSourceFile;
    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{ClientId, EditorBufferKey, IsographDb, file_contents, source_file_paths};
    use crate::test_profile::{TestProfile, config_directory, source_path};
    use crate::{ConfigFile, ConfigText};

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        source_path(s)
    }

    fn disk_file_paths(db: &IsographDb<TestProfile>) -> HashSet<RelativePathToSourceFile> {
        db.get_disk_file_map()
            .untracked()
            .0
            .keys()
            .copied()
            .collect()
    }

    #[test]
    fn an_empty_string_is_stored() {
        let mut state = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        state.insert_disk_file(path, String::new());
        assert_eq!(
            read(state.reference(), ClientId(1), path),
            String::new().wrap_some()
        );
    }

    #[test]
    fn two_paths_are_two_entries() {
        let mut state = IsographDb::<TestProfile>::default();
        let a = intern_path("src/a.ts");
        let b = intern_path("src/b.ts");
        state.insert_disk_file(a, "a".to_owned());
        state.insert_disk_file(b, "b".to_owned());
        assert_eq!(
            read(state.reference(), ClientId(1), a),
            "a".to_owned().wrap_some()
        );
        assert_eq!(
            read(state.reference(), ClientId(1), b),
            "b".to_owned().wrap_some()
        );
        assert_eq!(disk_file_paths(state.reference()), HashSet::from([a, b]));
    }

    #[test]
    fn absent_of_a_never_present_path_is_a_noop() {
        let mut state = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        state.remove_disk_file(path);
        assert!(read(state.reference(), ClientId(1), path).is_none());
        assert!(state.get_disk_file_map().untracked().0.is_empty());
    }

    #[test]
    fn absent_then_present_on_different_paths_is_a_move() {
        let mut state = IsographDb::<TestProfile>::default();
        let from = intern_path("src/a.ts");
        let to = intern_path("src/b.ts");
        state.insert_disk_file(from, "export const a = 1;\n".to_owned());
        state.remove_disk_file(from);
        state.insert_disk_file(to, "export const a = 1;\n".to_owned());
        assert!(read(state.reference(), ClientId(1), from).is_none());
        assert_eq!(
            read(state.reference(), ClientId(1), to),
            "export const a = 1;\n".to_owned().wrap_some()
        );
    }

    #[test]
    fn an_empty_relative_path_is_a_map_key() {
        let mut state = IsographDb::<TestProfile>::default();
        let path = intern_path("");
        state.insert_disk_file(path, "empty".to_owned());
        assert_eq!(
            read(state.reference(), ClientId(1), path),
            "empty".to_owned().wrap_some()
        );
        state.remove_disk_file(path);
        assert!(read(state.reference(), ClientId(1), path).is_none());
    }

    #[test]
    fn remove_disk_files_from_path_does_not_treat_a_filename_prefix_as_a_directory() {
        let mut state = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        state.insert_disk_file(path, "a".to_owned());
        state.remove_disk_files_from_path(intern_path("src/a.ts.bak"));
        assert_eq!(
            read(state.reference(), ClientId(1), path),
            "a".to_owned().wrap_some()
        );
    }

    #[test]
    fn remove_disk_files_from_path_of_the_empty_relative_path_removes_every_file() {
        let mut state = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        state.insert_disk_file(path, "a".to_owned());
        state.remove_disk_files_from_path(intern_path(""));
        assert!(read(state.reference(), ClientId(1), path).is_none());
    }

    fn read(
        db: &IsographDb<TestProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Option<String> {
        file_contents(db, client, path).clone()
    }

    #[test]
    fn file_contents_with_no_disk_file_and_no_buffer_is_none() {
        let db = IsographDb::<TestProfile>::default();
        assert_eq!(
            read(db.reference(), ClientId(1), intern_path("src/a.ts")),
            None
        );
    }

    #[test]
    fn an_editor_buffer_wins_over_disk_for_its_client_only() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(2), path),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn an_editor_buffer_without_a_disk_file_is_read_by_its_client_only() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        assert_eq!(read(db.reference(), ClientId(2), path), None);
    }

    #[test]
    fn a_second_set_editor_buffer_of_the_same_key_replaces_the_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "first".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "first".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".to_owned().wrap_some()
        );
    }

    #[test]
    fn two_clients_with_one_path_open_each_read_their_own() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "one".to_owned());
        db.set_editor_buffer(ClientId(2), path, "two".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "one".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(2), path),
            "two".to_owned().wrap_some()
        );
    }

    #[test]
    fn an_empty_buffer_is_read_and_not_disk() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, String::new());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            String::new().wrap_some()
        );
    }

    #[test]
    fn a_disk_change_while_open_does_not_change_the_buffer_read() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        db.insert_disk_file(path, "disk changed".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(2), path),
            "disk changed".to_owned().wrap_some()
        );
    }

    #[test]
    fn remove_editor_buffer_falls_back_to_the_current_disk_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        db.insert_disk_file(path, "disk changed".to_owned());
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk changed".to_owned().wrap_some()
        );
    }

    #[test]
    fn remove_editor_buffer_of_a_key_never_opened_leaves_every_read_unchanged() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let other = intern_path("src/b.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        db.remove_editor_buffer(ClientId(1), other);
        db.remove_editor_buffer(ClientId(2), path);
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(2), path),
            "disk".to_owned().wrap_some()
        );
        assert_eq!(read(db.reference(), ClientId(1), other), None);
    }

    #[test]
    fn remove_editor_buffers_of_client_leaves_another_clients_buffers() {
        let mut db = IsographDb::<TestProfile>::default();
        let a = intern_path("src/a.ts");
        let b = intern_path("src/b.ts");
        db.insert_disk_file(a, "disk a".to_owned());
        db.insert_disk_file(b, "disk b".to_owned());
        db.set_editor_buffer(ClientId(1), a, "one a".to_owned());
        db.set_editor_buffer(ClientId(1), b, "one b".to_owned());
        db.set_editor_buffer(ClientId(2), a, "two a".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), a),
            "one a".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(1), b),
            "one b".to_owned().wrap_some()
        );
        db.remove_editor_buffers_of_client(ClientId(1));
        assert_eq!(
            read(db.reference(), ClientId(1), a),
            "disk a".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(1), b),
            "disk b".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(2), a),
            "two a".to_owned().wrap_some()
        );
    }

    #[test]
    fn remove_editor_buffers_of_a_client_with_nothing_open_leaves_every_read_unchanged() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(2), path, "two".to_owned());
        db.remove_editor_buffers_of_client(ClientId(1));
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        assert_eq!(
            read(db.reference(), ClientId(2), path),
            "two".to_owned().wrap_some()
        );
        assert_eq!(
            db.get_editor_buffer_map()
                .untracked()
                .0
                .keys()
                .copied()
                .collect::<HashSet<_>>(),
            HashSet::from([EditorBufferKey {
                client: ClientId(2),
                path,
            }])
        );
    }

    #[test]
    fn remove_disk_file_of_a_path_open_in_one_client() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(2), path),
            "disk".to_owned().wrap_some()
        );
        db.remove_disk_file(path);
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        assert_eq!(read(db.reference(), ClientId(2), path), None);
    }

    #[test]
    fn missing_then_present_on_disk_is_read() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.insert_disk_file(path, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn read_disk_then_open_then_close_then_remove_disk() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, "open again".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open again".to_owned().wrap_some()
        );
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.remove_disk_file(path);
        assert_eq!(read(db.reference(), ClientId(1), path), None);
    }

    #[test]
    fn another_clients_open_does_not_change_a_disk_read() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(2), path, "two".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn read_before_first_editor_buffer_write_sees_the_later_open() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
    }

    #[test]
    fn a_read_of_a_missing_editor_buffer_without_a_disk_file_sees_the_later_open() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
    }

    #[test]
    fn an_unrelated_open_edit_and_close_leaves_reads_of_missing_and_present_files_unchanged() {
        let mut db = IsographDb::<TestProfile>::default();
        let missing = intern_path("src/missing.ts");
        let on_disk = intern_path("src/on_disk.ts");
        let opened = intern_path("src/opened.ts");
        let other = intern_path("src/other.ts");
        db.insert_disk_file(on_disk, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), opened, "open".to_owned());
        let assert_reads = |db: &IsographDb<TestProfile>| {
            assert_eq!(read(db, ClientId(1), missing), None);
            assert_eq!(
                read(db, ClientId(1), on_disk),
                "disk".to_owned().wrap_some()
            );
            assert_eq!(read(db, ClientId(1), opened), "open".to_owned().wrap_some());
        };
        assert_reads(db.reference());
        db.set_editor_buffer(ClientId(1), other, "other".to_owned());
        assert_reads(db.reference());
        db.set_editor_buffer(ClientId(2), missing, "two".to_owned());
        db.set_editor_buffer(ClientId(2), on_disk, "two".to_owned());
        assert_reads(db.reference());
        db.set_editor_buffer(ClientId(1), other, "other edited".to_owned());
        assert_reads(db.reference());
        db.remove_editor_buffer(ClientId(1), other);
        db.remove_editor_buffer(ClientId(2), missing);
        db.remove_editor_buffer(ClientId(2), on_disk);
        assert_reads(db.reference());
    }

    #[test]
    fn closing_a_read_editor_buffer_without_a_disk_file_reads_none() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(read(db.reference(), ClientId(1), path), None);
    }

    #[test]
    fn reopening_a_closed_file_reads_the_new_buffer() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "first".to_owned());
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.set_editor_buffer(ClientId(1), path, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".to_owned().wrap_some()
        );
    }

    #[test]
    fn an_unrelated_disk_insert_change_and_removal_leaves_reads_of_missing_and_present_files_unchanged()
     {
        let mut db = IsographDb::<TestProfile>::default();
        let missing = intern_path("src/missing.ts");
        let present = intern_path("src/present.ts");
        let other = intern_path("src/other.ts");
        db.insert_disk_file(present, "present".to_owned());
        let assert_reads = |db: &IsographDb<TestProfile>| {
            assert_eq!(read(db, ClientId(1), missing), None);
            assert_eq!(
                read(db, ClientId(1), present),
                "present".to_owned().wrap_some()
            );
        };
        assert_reads(db.reference());
        db.insert_disk_file(other, "other".to_owned());
        assert_reads(db.reference());
        db.insert_disk_file(other, "other changed".to_owned());
        assert_reads(db.reference());
        db.remove_disk_file(other);
        assert_reads(db.reference());
    }

    #[test]
    fn removing_a_read_disk_file_reads_none() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.remove_disk_file(path);
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.insert_disk_file(path, "disk again".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk again".to_owned().wrap_some()
        );
    }

    fn source_files(globs: &str) -> ConfigFile {
        ConfigFile::Readable(ConfigText::Json(format!(r#"{{"source_files":{globs}}}"#)))
    }

    fn db_with_source_files_in_src() -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(config_directory());
        db.set(source_files(r#"["src/**"]"#));
        db
    }

    #[test]
    fn a_disk_file_that_is_not_a_source_file_is_read_and_not_listed() {
        let mut db = db_with_source_files_in_src();
        let source = intern_path("src/a.ts");
        let other = intern_path("other/a.txt");
        db.insert_disk_file(source, String::new());
        db.insert_disk_file(other, "a".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), other),
            "a".to_owned().wrap_some()
        );
        assert_eq!(
            source_file_paths(db.reference(), ClientId(1)),
            BTreeSet::from([source]).reference()
        );
    }

    #[test]
    fn a_generated_file_is_not_a_source_file_if_the_output_directory_names_the_config_directory() {
        let mut db = db_with_source_files_in_src();
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{"source_files":["src/**"],"output_directory":"../proj/src"}"#.to_owned(),
        )));
        let on_disk = source_path("src/__isograph/iso.ts");
        let in_editor = source_path("src/__isograph/types.ts");
        db.insert_disk_file(on_disk, String::new());
        db.set_editor_buffer(ClientId(1), in_editor, String::new());
        assert_eq!(
            source_file_paths(db.reference(), ClientId(1)),
            BTreeSet::new().reference()
        );
    }

    #[test]
    fn a_second_insert_of_a_path_replaces_the_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "first".to_owned());
        db.insert_disk_file(path, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".to_owned().wrap_some()
        );
        assert_eq!(disk_file_paths(db.reference()), HashSet::from([path]));
    }

    #[test]
    fn remove_disk_files_from_path_removes_descendants_only() {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(source_files(r#"["**"]"#));
        let inside = intern_path("src/a.ts");
        let outside = intern_path("src2/b.ts");
        db.insert_disk_file(inside, "a".to_owned());
        db.insert_disk_file(outside, "b".to_owned());
        db.remove_disk_files_from_path(intern_path("src"));
        assert!(read(db.reference(), ClientId(1), inside).is_none());
        assert_eq!(
            read(db.reference(), ClientId(1), outside),
            "b".to_owned().wrap_some()
        );
        assert_eq!(
            source_file_paths(db.reference(), ClientId(1)),
            BTreeSet::from([outside]).reference()
        );
    }

    static DISK_FILE_COUNT_RUNS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn disk_file_count(db: &IsographDb<TestProfile>) -> usize {
        DISK_FILE_COUNT_RUNS.fetch_add(1, Ordering::SeqCst);
        db.get_disk_file_map().tracked().0.len()
    }

    #[test]
    fn an_edit_of_a_file_does_not_list_the_source_files_again() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, "first".to_owned());
        assert_eq!(disk_file_count(db.reference()), &1);
        db.insert_disk_file(path, "second".to_owned());
        assert_eq!(disk_file_count(db.reference()), &1);
        assert_eq!(DISK_FILE_COUNT_RUNS.load(Ordering::SeqCst), 1);

        db.insert_disk_file(intern_path("src/b.ts"), String::new());
        assert_eq!(disk_file_count(db.reference()), &2);
        assert_eq!(DISK_FILE_COUNT_RUNS.load(Ordering::SeqCst), 2);
    }

    static DISK_FILES_READER_RUNS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn has_disk_files(db: &IsographDb<TestProfile>) -> bool {
        DISK_FILES_READER_RUNS.fetch_add(1, Ordering::SeqCst);
        !db.get_disk_file_map().tracked().0.is_empty()
    }

    #[test]
    fn a_removal_of_an_unknown_path_does_not_list_the_source_files_again() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(intern_path("src/a.ts"), String::new());
        has_disk_files(db.reference());
        db.remove_disk_file(intern_path("src/b.ts"));
        db.remove_disk_files_from_path(intern_path("other"));
        has_disk_files(db.reference());
        assert_eq!(DISK_FILES_READER_RUNS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn new_globs_change_the_source_files_without_a_new_scan() {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(config_directory());
        let a = intern_path("src/a.ts");
        let b = intern_path("src/b.ts");
        db.insert_disk_file(a, String::new());
        db.insert_disk_file(b, String::new());
        for (globs, path) in [(r#"["src/a.ts"]"#, a), (r#"["src/b.ts"]"#, b)] {
            db.set(source_files(globs));
            assert_eq!(
                source_file_paths(db.reference(), ClientId(1)),
                BTreeSet::from([path]).reference()
            );
        }
    }

    #[test]
    fn an_invalid_config_keeps_the_files_on_disk_as_source_files() {
        let mut db = db_with_source_files_in_src();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, String::new());
        for invalid in ["{}", r#"{"source_files":["["]}"#] {
            db.set(ConfigFile::Readable(ConfigText::Json(invalid.to_owned())));
            assert_eq!(
                source_file_paths(db.reference(), ClientId(1)),
                BTreeSet::from([path]).reference(),
                "{invalid}"
            );
        }
    }

    #[test]
    fn an_invalid_config_drops_an_editor_buffer_without_a_file_on_disk() {
        let mut db = db_with_source_files_in_src();
        let client = ClientId(1);
        db.set_editor_buffer(client, intern_path("src/a.ts"), String::new());
        assert!(!source_file_paths(db.reference(), client).is_empty());
        db.set(ConfigFile::Readable(ConfigText::Json("{}".to_owned())));
        assert!(source_file_paths(db.reference(), client).is_empty());
        assert!(db.editor_buffer_paths_of_client(client).is_empty());
    }

    #[test]
    fn source_file_paths_tracks_editor_only_files_per_client() {
        let mut db = db_with_source_files_in_src();
        let path = intern_path("src/a.ts");
        let (first, second) = (ClientId(1), ClientId(2));
        assert!(source_file_paths(db.reference(), first).is_empty());
        db.set_editor_buffer(first, path, String::new());
        assert!(source_file_paths(db.reference(), first).contains(path.reference()));
        assert!(source_file_paths(db.reference(), second).is_empty());

        db.set_editor_buffer(second, path, String::new());
        db.remove_editor_buffer(first, path);
        assert!(source_file_paths(db.reference(), first).is_empty());
        assert!(source_file_paths(db.reference(), second).contains(path.reference()));
    }

    #[test]
    fn remove_editor_buffers_of_client_drops_that_clients_source_files_only() {
        let mut db = db_with_source_files_in_src();
        let path = intern_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "a".to_owned());
        db.set_editor_buffer(ClientId(2), path, "a".to_owned());
        db.remove_editor_buffers_of_client(ClientId(1));
        assert!(source_file_paths(db.reference(), ClientId(1)).is_empty());
        assert_eq!(
            source_file_paths(db.reference(), ClientId(2)),
            BTreeSet::from([path]).reference()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_a_buffer_that_is_not_a_source_file() {
        let mut db = db_with_source_files_in_src();
        db.set_editor_buffer(ClientId(1), intern_path("other/a.ts"), "one".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::new()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_of_an_empty_database_is_empty() {
        let db = IsographDb::<TestProfile>::default();
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::new()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_disk_only_paths() {
        let mut db = db_with_source_files_in_src();
        db.insert_disk_file(intern_path("src/a.ts"), "disk".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::new()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_lists_a_path_on_disk_and_open_once() {
        let mut db = db_with_source_files_in_src();
        let a = intern_path("src/a.ts");
        db.insert_disk_file(a, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), a, "one".to_owned());
        db.set_editor_buffer(ClientId(1), a, "two".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::from([a])
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_another_clients_editor_buffer_path() {
        let mut db = db_with_source_files_in_src();
        let a = intern_path("src/a.ts");
        let b = intern_path("src/b.ts");
        db.set_editor_buffer(ClientId(1), a, "one".to_owned());
        db.set_editor_buffer(ClientId(2), b, "two".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::from([a])
        );
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(2)),
            BTreeSet::from([b])
        );
    }
}
