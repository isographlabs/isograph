use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hash;
use std::marker::PhantomData;

use common_lang_types::{
    Diagnostic, DiagnosticResult, RelativePathToArtifactFolder, RelativePathToSourceFile,
};
use pico::{Database, SourceId, Storage};
use pico_macros::{Db, Singleton, Source, memo};
use prelude::Postfix;

use crate::{CompilationProfile, IncludeFile};

#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ClientId(pub u64);

#[derive(Debug, Db)]
pub struct IsographDb<TProfile: CompilationProfile> {
    storage: Storage<Self>,
    #[tracked]
    disk_file_map: DiskFileMap,
    #[tracked]
    editor_buffer_map: EditorBufferMap,
    #[tracked]
    source_path_map: SourcePathMap,
    phantom_data: PhantomData<TProfile>,
}

impl<TProfile: CompilationProfile> Default for IsographDb<TProfile> {
    fn default() -> Self {
        Self {
            storage: Storage::default(),
            disk_file_map: DiskFileMap::default(),
            editor_buffer_map: EditorBufferMap::default(),
            source_path_map: SourcePathMap::default(),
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
    pub contents: String,
}

#[derive(Debug, Default)]
pub struct SourcePathMap {
    pub disk: BTreeSet<RelativePathToSourceFile>,
    pub editor_buffers: BTreeSet<EditorBufferKey>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileMembership {
    pub source_file: IncludeFile,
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
#[memo]
pub fn file_contents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<String> {
    match db.try_get(EditorBuffer::id_for_key(
        EditorBufferKey { client, path }.reference(),
    )) {
        Some(editor_buffer) => editor_buffer.contents.clone().wrap_some(),
        None => db
            .try_get(DiskFile::id_for_key(path.reference()))
            .map(|disk_file| disk_file.contents.clone()),
    }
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

#[derive(Clone, Debug, PartialEq, Eq, Singleton)]
pub struct CompilerConfig {
    /// The patterns are relative to the config file's directory.
    pub source_files: Vec<String>,
    /// The folder is relative to the config file's directory. It is `None` when
    /// the config has no `output_directory`.
    pub artifact_folder: Option<RelativePathToArtifactFolder>,
}

#[memo]
pub fn artifact_folder<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> DiagnosticResult<RelativePathToArtifactFolder> {
    db.get_singleton::<CompilerConfig>()
        .ok_or_else(|| Diagnostic::new("The database has no config.".to_owned(), None))?
        .artifact_folder
        .ok_or_else(|| Diagnostic::new("The config has no `output_directory`.".to_owned(), None))
}

/// Returns the source file paths on disk and the paths of `client`'s editor
/// buffers.
#[memo]
pub fn source_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<RelativePathToSourceFile> {
    let view = db.get_source_path_map();
    let map = view.tracked();
    map.disk
        .iter()
        .copied()
        .chain(
            map.editor_buffers
                .iter()
                .filter(|key| key.client == client)
                .map(|key| key.path),
        )
        .collect()
}

impl<TProfile: CompilationProfile> IsographDb<TProfile> {
    pub fn open_editor_buffer(
        &mut self,
        client: ClientId,
        path: RelativePathToSourceFile,
        membership: FileMembership,
        language: DocumentLanguage,
        contents: String,
    ) {
        let key = EditorBufferKey { client, path };
        self.set(EditorBufferLanguage { key, language });
        self.set_editor_buffer(client, path, membership, contents);
    }

    pub fn set_editor_buffer(
        &mut self,
        client: ClientId,
        path: RelativePathToSourceFile,
        membership: FileMembership,
        contents: String,
    ) {
        let key = EditorBufferKey { client, path };
        let editor_buffer_id = self.set(EditorBuffer { key, contents });
        if matches!(membership.source_file, IncludeFile::Include)
            && !self
                .get_source_path_map()
                .untracked()
                .editor_buffers
                .contains(key.reference())
        {
            self.get_source_path_map_mut()
                .tracked()
                .editor_buffers
                .insert(key);
        }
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
        if self
            .get_source_path_map()
            .untracked()
            .editor_buffers
            .contains(key.reference())
        {
            self.get_source_path_map_mut()
                .tracked()
                .editor_buffers
                .remove(key.reference());
        }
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
        if self
            .get_source_path_map()
            .untracked()
            .editor_buffers
            .iter()
            .any(is_client)
        {
            self.get_source_path_map_mut()
                .tracked()
                .editor_buffers
                .retain(|key| !is_client(key));
        }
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
        self.get_source_path_map()
            .tracked()
            .editor_buffers
            .iter()
            .filter(|key| key.client == client)
            .map(|key| key.path)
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

    pub fn insert_disk_file(
        &mut self,
        path: RelativePathToSourceFile,
        membership: FileMembership,
        contents: String,
    ) {
        let source_id = self.set(DiskFile { path, contents });
        self.get_disk_file_map_mut()
            .tracked()
            .0
            .insert(path, source_id);
        if matches!(membership.source_file, IncludeFile::Include)
            && !self
                .get_source_path_map()
                .untracked()
                .disk
                .contains(path.reference())
        {
            self.get_source_path_map_mut().tracked().disk.insert(path);
        }
    }

    /// Reclassifies every known file and buffer after the source globs change.
    pub fn update_memberships(
        &mut self,
        membership: impl Fn(RelativePathToSourceFile) -> FileMembership,
    ) {
        let is_source_file = |path: RelativePathToSourceFile| {
            matches!(membership(path).source_file, IncludeFile::Include)
        };
        let source_path_map = SourcePathMap {
            disk: self
                .get_disk_file_map()
                .untracked()
                .0
                .keys()
                .copied()
                .filter(|path| is_source_file(path.dereference()))
                .collect(),
            editor_buffers: self
                .get_editor_buffer_map()
                .untracked()
                .0
                .keys()
                .copied()
                .filter(|key| is_source_file(key.path))
                .collect(),
        };
        *self.get_source_path_map_mut().tracked() = source_path_map;
    }

    pub fn remove_disk_file(&mut self, path: RelativePathToSourceFile) {
        if let Some(source_id) = self
            .get_disk_file_map_mut()
            .tracked()
            .0
            .remove(path.reference())
        {
            self.remove(source_id);
        }
        if self
            .get_source_path_map()
            .untracked()
            .disk
            .contains(path.reference())
        {
            self.get_source_path_map_mut()
                .tracked()
                .disk
                .remove(path.reference());
        }
    }

    pub fn remove_disk_files_from_path(&mut self, path: RelativePathToSourceFile) {
        let in_folder = |key: &RelativePathToSourceFile| key.as_ref().starts_with(path.as_ref());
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
        if self
            .get_source_path_map()
            .untracked()
            .disk
            .iter()
            .any(in_folder)
        {
            self.get_source_path_map_mut()
                .tracked()
                .disk
                .retain(|key| !in_folder(key));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, HashSet};

    use common_lang_types::{Diagnostic, RelativePathToArtifactFolder, RelativePathToSourceFile};
    use intern::string_key::Intern;
    use pico::Database;
    use prelude::Postfix;

    use super::{
        ClientId, CompilerConfig, EditorBufferKey, FileMembership, IsographDb, artifact_folder,
        file_contents, source_file_paths,
    };
    use crate::IncludeFile;
    use crate::test_profile::{SOURCE_FILE, TestProfile};

    const OTHER_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Skip,
    };

    fn intern_path(s: &str) -> RelativePathToSourceFile {
        s.intern().to()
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
        state.insert_disk_file(path, SOURCE_FILE, String::new());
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
        state.insert_disk_file(a, SOURCE_FILE, "a".to_owned());
        state.insert_disk_file(b, SOURCE_FILE, "b".to_owned());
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
        state.insert_disk_file(from, SOURCE_FILE, "export const a = 1;\n".to_owned());
        state.remove_disk_file(from);
        state.insert_disk_file(to, SOURCE_FILE, "export const a = 1;\n".to_owned());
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
        state.insert_disk_file(path, SOURCE_FILE, "empty".to_owned());
        assert_eq!(
            read(state.reference(), ClientId(1), path),
            "empty".to_owned().wrap_some()
        );
        state.remove_disk_file(path);
        assert!(read(state.reference(), ClientId(1), path).is_none());
    }

    #[test]
    fn unnormalized_relative_paths_are_two_entries() {
        let mut state = IsographDb::<TestProfile>::default();
        let a = intern_path("src/a.ts");
        let b = intern_path("src/./a.ts");
        state.insert_disk_file(a, SOURCE_FILE, "a".to_owned());
        state.insert_disk_file(b, SOURCE_FILE, "b".to_owned());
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
    fn remove_disk_files_from_path_does_not_treat_a_filename_prefix_as_a_directory() {
        let mut state = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        state.insert_disk_file(path, SOURCE_FILE, "a".to_owned());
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
        state.insert_disk_file(path, SOURCE_FILE, "a".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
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
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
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
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "first".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "first".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".to_owned().wrap_some()
        );
    }

    #[test]
    fn two_clients_with_one_path_open_each_read_their_own() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "one".to_owned());
        db.set_editor_buffer(ClientId(2), path, SOURCE_FILE, "two".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, String::new());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            String::new().wrap_some()
        );
    }

    #[test]
    fn a_disk_change_while_open_does_not_change_the_buffer_read() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        db.insert_disk_file(path, SOURCE_FILE, "disk changed".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        db.insert_disk_file(path, SOURCE_FILE, "disk changed".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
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
        db.insert_disk_file(a, SOURCE_FILE, "disk a".to_owned());
        db.insert_disk_file(b, SOURCE_FILE, "disk b".to_owned());
        db.set_editor_buffer(ClientId(1), a, SOURCE_FILE, "one a".to_owned());
        db.set_editor_buffer(ClientId(1), b, SOURCE_FILE, "one b".to_owned());
        db.set_editor_buffer(ClientId(2), a, SOURCE_FILE, "two a".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(2), path, SOURCE_FILE, "two".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn read_disk_then_open_then_close_then_remove_disk() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "open".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open again".to_owned());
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
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(2), path, SOURCE_FILE, "two".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
    }

    #[test]
    fn read_before_first_editor_buffer_write_sees_the_later_open() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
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
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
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
        db.insert_disk_file(on_disk, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), opened, SOURCE_FILE, "open".to_owned());
        let assert_reads = |db: &IsographDb<TestProfile>| {
            assert_eq!(read(db, ClientId(1), missing), None);
            assert_eq!(
                read(db, ClientId(1), on_disk),
                "disk".to_owned().wrap_some()
            );
            assert_eq!(read(db, ClientId(1), opened), "open".to_owned().wrap_some());
        };
        assert_reads(db.reference());
        db.set_editor_buffer(ClientId(1), other, SOURCE_FILE, "other".to_owned());
        assert_reads(db.reference());
        db.set_editor_buffer(ClientId(2), missing, SOURCE_FILE, "two".to_owned());
        db.set_editor_buffer(ClientId(2), on_disk, SOURCE_FILE, "two".to_owned());
        assert_reads(db.reference());
        db.set_editor_buffer(ClientId(1), other, SOURCE_FILE, "other edited".to_owned());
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
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "open".to_owned());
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
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "first".to_owned());
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "second".to_owned());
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
        db.insert_disk_file(present, SOURCE_FILE, "present".to_owned());
        let assert_reads = |db: &IsographDb<TestProfile>| {
            assert_eq!(read(db, ClientId(1), missing), None);
            assert_eq!(
                read(db, ClientId(1), present),
                "present".to_owned().wrap_some()
            );
        };
        assert_reads(db.reference());
        db.insert_disk_file(other, SOURCE_FILE, "other".to_owned());
        assert_reads(db.reference());
        db.insert_disk_file(other, SOURCE_FILE, "other changed".to_owned());
        assert_reads(db.reference());
        db.remove_disk_file(other);
        assert_reads(db.reference());
    }

    #[test]
    fn removing_a_read_disk_file_reads_none() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "disk".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk".to_owned().wrap_some()
        );
        db.remove_disk_file(path);
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.insert_disk_file(path, SOURCE_FILE, "disk again".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk again".to_owned().wrap_some()
        );
    }

    fn source_disk_paths(db: &IsographDb<TestProfile>) -> Vec<RelativePathToSourceFile> {
        db.get_source_path_map()
            .untracked()
            .disk
            .iter()
            .copied()
            .collect()
    }

    fn source_editor_buffer_keys(db: &IsographDb<TestProfile>) -> Vec<EditorBufferKey> {
        db.get_source_path_map()
            .untracked()
            .editor_buffers
            .iter()
            .copied()
            .collect()
    }

    #[test]
    fn a_source_disk_file_is_read_and_listed() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "a".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "a".to_owned().wrap_some()
        );
        assert_eq!(source_disk_paths(db.reference()), path.wrap_vec());
    }

    #[test]
    fn a_disk_file_that_is_not_a_source_file_is_read_and_not_listed() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("other/a.txt");
        db.insert_disk_file(path, OTHER_FILE, "a".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "a".to_owned().wrap_some()
        );
        assert_eq!(
            source_disk_paths(db.reference()),
            Vec::<RelativePathToSourceFile>::new()
        );
    }

    #[test]
    fn a_second_insert_of_a_listed_path_lists_it_once_and_reads_the_second_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "first".to_owned());
        db.insert_disk_file(path, SOURCE_FILE, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".to_owned().wrap_some()
        );
        assert_eq!(source_disk_paths(db.reference()), path.wrap_vec());
        assert_eq!(disk_file_paths(db.reference()), HashSet::from([path]));
    }

    #[test]
    fn remove_disk_file_removes_the_text_and_the_listing() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, "a".to_owned());
        db.remove_disk_file(path);
        assert!(read(db.reference(), ClientId(1), path).is_none());
        assert_eq!(
            source_disk_paths(db.reference()),
            Vec::<RelativePathToSourceFile>::new()
        );
    }

    #[test]
    fn remove_disk_files_from_path_removes_listed_descendants_only() {
        let mut db = IsographDb::<TestProfile>::default();
        let inside = intern_path("src/a.ts");
        let outside = intern_path("src2/b.ts");
        db.insert_disk_file(inside, SOURCE_FILE, "a".to_owned());
        db.insert_disk_file(outside, SOURCE_FILE, "b".to_owned());
        db.remove_disk_files_from_path(intern_path("src"));
        assert!(read(db.reference(), ClientId(1), inside).is_none());
        assert_eq!(
            read(db.reference(), ClientId(1), outside),
            "b".to_owned().wrap_some()
        );
        assert_eq!(source_disk_paths(db.reference()), outside.wrap_vec());
    }

    #[test]
    fn source_file_paths_tracks_editor_only_files_per_client() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        let (first, second) = (ClientId(1), ClientId(2));
        assert!(source_file_paths(db.reference(), first).is_empty());
        db.set_editor_buffer(first, path, SOURCE_FILE, String::new());
        assert!(source_file_paths(db.reference(), first).contains(path.reference()));
        assert!(source_file_paths(db.reference(), second).is_empty());

        db.set_editor_buffer(second, path, SOURCE_FILE, String::new());
        db.remove_editor_buffer(first, path);
        assert!(source_file_paths(db.reference(), first).is_empty());
        assert!(source_file_paths(db.reference(), second).contains(path.reference()));
    }

    #[test]
    fn an_editor_buffer_of_a_source_file_is_listed_and_dropped_on_close() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "a".to_owned());
        assert_eq!(
            source_editor_buffer_keys(db.reference()),
            EditorBufferKey {
                client: ClientId(1),
                path,
            }
            .wrap_vec()
        );
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(
            source_editor_buffer_keys(db.reference()),
            Vec::<EditorBufferKey>::new()
        );
    }

    #[test]
    fn remove_editor_buffers_of_client_drops_that_clients_listed_keys_only() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, SOURCE_FILE, "a".to_owned());
        db.set_editor_buffer(ClientId(2), path, SOURCE_FILE, "a".to_owned());
        db.remove_editor_buffers_of_client(ClientId(1));
        assert_eq!(
            source_editor_buffer_keys(db.reference()),
            EditorBufferKey {
                client: ClientId(2),
                path,
            }
            .wrap_vec()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_a_buffer_that_is_not_a_source_file() {
        let mut db = IsographDb::<TestProfile>::default();
        db.set_editor_buffer(
            ClientId(1),
            intern_path("other/a.ts"),
            OTHER_FILE,
            "one".to_owned(),
        );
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
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(intern_path("src/a.ts"), SOURCE_FILE, "disk".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::new()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_lists_a_path_on_disk_and_open_once() {
        let mut db = IsographDb::<TestProfile>::default();
        let a = intern_path("src/a.ts");
        db.insert_disk_file(a, SOURCE_FILE, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), a, SOURCE_FILE, "one".to_owned());
        db.set_editor_buffer(ClientId(1), a, SOURCE_FILE, "two".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::from([a])
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_another_clients_editor_buffer_path() {
        let mut db = IsographDb::<TestProfile>::default();
        let a = intern_path("src/a.ts");
        let b = intern_path("src/b.ts");
        db.set_editor_buffer(ClientId(1), a, SOURCE_FILE, "one".to_owned());
        db.set_editor_buffer(ClientId(2), b, SOURCE_FILE, "two".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::from([a])
        );
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(2)),
            BTreeSet::from([b])
        );
    }

    fn config(artifact_folder: Option<RelativePathToArtifactFolder>) -> CompilerConfig {
        CompilerConfig {
            source_files: "src/**".to_owned().wrap_vec(),
            artifact_folder,
        }
    }

    #[test]
    fn artifact_folder_of_a_database_without_a_config_is_an_error() {
        let db = IsographDb::<TestProfile>::default();
        assert_eq!(
            artifact_folder(db.reference()),
            Diagnostic::new("The database has no config.".to_owned(), None)
                .wrap_err()
                .reference()
        );
    }

    #[test]
    fn artifact_folder_of_a_config_without_an_artifact_folder_is_an_error() {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(config(None));
        assert_eq!(
            artifact_folder(db.reference()),
            Diagnostic::new("The config has no `output_directory`.".to_owned(), None)
                .wrap_err()
                .reference()
        );
    }

    #[test]
    fn artifact_folder_returns_the_artifact_folder_of_the_config() {
        let mut db = IsographDb::<TestProfile>::default();
        let folder = "src/__isograph"
            .intern()
            .to::<RelativePathToArtifactFolder>();
        db.set(config(folder.wrap_some()));
        assert_eq!(
            artifact_folder(db.reference()),
            folder.wrap_ok().reference()
        );
    }
}
