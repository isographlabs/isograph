use std::collections::{BTreeMap, BTreeSet};
use std::hash::Hash;
use std::marker::PhantomData;
use std::path::Path;

use common_lang_types::{
    ClientId, CurrentWorkingDirectory, Diagnostic, DiagnosticResult, Plugin,
    RelativePathToSourceFile,
};
use intern::Lookup;
use pico::{Database, SourceId, Storage};
use pico_macros::{Db, Source, memo};
use prelude::Postfix;

use crate::project_globs::can_hold_literals;
use crate::provided_texts::{provided_text, provided_text_paths, provided_texts};
use crate::{CompilationProfile, IncludeFile, project_globs};

#[derive(Debug, Db)]
pub struct IsographDb<TProfile: CompilationProfile> {
    storage: Storage<Self>,
    #[tracked]
    disk_file_map: DiskFileMap,
    #[tracked]
    editor_buffer_map: EditorBufferMap,
    /// A memo can read this field, although Pico does not track it, because
    /// its value never changes after the database is created.
    plugins: &'static [Plugin],
    phantom_data: PhantomData<TProfile>,
}

/// A database without plugins.
impl<TProfile: CompilationProfile> Default for IsographDb<TProfile> {
    fn default() -> Self {
        Self::new(&[])
    }
}

impl<TProfile: CompilationProfile> IsographDb<TProfile> {
    pub fn new(plugins: &'static [Plugin]) -> Self {
        Self {
            storage: Storage::default(),
            disk_file_map: DiskFileMap::default(),
            editor_buffer_map: EditorBufferMap::default(),
            plugins,
            phantom_data: PhantomData,
        }
    }

    pub fn plugins(&self) -> &'static [Plugin] {
        self.plugins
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

/// Returns the text of `path` as `client` reads it. A path of `provided_texts`
/// has the text of its provider.
#[memo]
pub fn file_contents<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<String> {
    match provided_texts(db).get(path.reference()) {
        Some(provider) => provided_text(db, client, provider.dereference()),
        None => read_file(db, client, path)?.ok().map(str::to_owned),
    }
}

/// Returns why `client` cannot read `path`.
#[memo]
pub fn file_read_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Diagnostic> {
    if provided_texts(db).contains_key(path.reference()) {
        return None;
    }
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

/// Returns the source file paths on disk, the paths of `client`'s editor
/// buffers and the paths of `provided_text_paths`.
#[memo]
pub fn source_file_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<RelativePathToSourceFile> {
    let disk_files = db.get_disk_file_map();
    let on_disk = disk_files.tracked().0.keys().copied();
    let mut paths = match (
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
            .collect::<BTreeSet<_>>(),
        // The files on disk were read with the last valid config. Some of them
        // can be files of plugins.
        (Err(_), _) | (_, None) => on_disk
            .filter(|path| {
                matches!(
                    can_hold_literals::<TProfile>(Path::new(path.lookup())),
                    IncludeFile::Include
                )
            })
            .collect(),
    };
    paths.extend(provided_text_paths(db, client));
    paths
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
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::RelativePathToSourceFile;
    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{ClientId, IsographDb, file_contents, source_file_paths};
    use crate::provided_texts::provided_texts;
    use crate::test_profile::{TestProfile, config_directory, source_path};
    use crate::{ConfigFile, ConfigText};

    /// The source files without those of `provided_texts`.
    fn project_file_paths(
        db: &IsographDb<TestProfile>,
        client: ClientId,
    ) -> BTreeSet<RelativePathToSourceFile> {
        let mut paths = source_file_paths(db, client).clone();
        paths.retain(|path| !provided_texts(db).contains_key(path));
        paths
    }

    fn read(
        db: &IsographDb<TestProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> Option<&str> {
        file_contents(db, client, path).as_deref()
    }

    #[test]
    fn a_second_set_editor_buffer_of_the_same_key_replaces_the_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "first".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), path), "first".wrap_some());
        db.set_editor_buffer(ClientId(1), path, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".wrap_some()
        );
    }

    #[test]
    fn an_empty_buffer_is_read_and_not_disk() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, String::new());
        assert_eq!(read(db.reference(), ClientId(1), path), "".wrap_some());
    }

    #[test]
    fn a_disk_change_while_open_does_not_change_the_buffer_read() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), path), "open".wrap_some());
        db.insert_disk_file(path, "disk changed".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), path), "open".wrap_some());
        assert_eq!(
            read(db.reference(), ClientId(2), path),
            "disk changed".wrap_some()
        );
    }

    #[test]
    fn remove_editor_buffer_falls_back_to_the_current_disk_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), path), "open".wrap_some());
        db.insert_disk_file(path, "disk changed".to_owned());
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "disk changed".wrap_some()
        );
    }

    #[test]
    fn remove_editor_buffer_of_a_key_never_opened_leaves_every_read_unchanged() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        let other = source_path("src/b.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        db.remove_editor_buffer(ClientId(1), other);
        db.remove_editor_buffer(ClientId(2), path);
        assert_eq!(read(db.reference(), ClientId(1), path), "open".wrap_some());
        assert_eq!(read(db.reference(), ClientId(2), path), "disk".wrap_some());
        assert_eq!(read(db.reference(), ClientId(1), other), None);
    }

    #[test]
    fn remove_editor_buffers_of_client_leaves_another_clients_buffers() {
        let mut db = IsographDb::<TestProfile>::default();
        let a = source_path("src/a.ts");
        let b = source_path("src/b.ts");
        db.set_editor_buffer(ClientId(1), a, "one a".to_owned());
        db.set_editor_buffer(ClientId(1), b, "one b".to_owned());
        db.set_editor_buffer(ClientId(2), a, "two a".to_owned());
        db.remove_editor_buffers_of_client(ClientId(1));
        assert_eq!(read(db.reference(), ClientId(1), a), None);
        assert_eq!(read(db.reference(), ClientId(1), b), None);
        assert_eq!(read(db.reference(), ClientId(2), a), "two a".wrap_some());
    }

    #[test]
    fn remove_disk_file_of_a_path_open_in_one_client() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(read(db.reference(), ClientId(2), path), "disk".wrap_some());
        db.remove_disk_file(path);
        assert_eq!(read(db.reference(), ClientId(1), path), "open".wrap_some());
        assert_eq!(read(db.reference(), ClientId(2), path), None);
    }

    #[test]
    fn missing_then_present_on_disk_is_read() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.insert_disk_file(path, "disk".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), path), "disk".wrap_some());
    }

    #[test]
    fn read_before_first_editor_buffer_write_sees_the_later_open() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "disk".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), path), "disk".wrap_some());
        db.set_editor_buffer(ClientId(1), path, "open".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), path), "open".wrap_some());
    }

    #[test]
    fn reopening_a_closed_file_reads_the_new_buffer() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "first".to_owned());
        db.remove_editor_buffer(ClientId(1), path);
        assert_eq!(read(db.reference(), ClientId(1), path), None);
        db.set_editor_buffer(ClientId(1), path, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".wrap_some()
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
        let source = source_path("src/a.ts");
        let other = source_path("other/a.txt");
        db.insert_disk_file(source, String::new());
        db.insert_disk_file(other, "a".to_owned());
        assert_eq!(read(db.reference(), ClientId(1), other), "a".wrap_some());
        assert_eq!(
            project_file_paths(db.reference(), ClientId(1)),
            BTreeSet::from([source])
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
            project_file_paths(db.reference(), ClientId(1)),
            BTreeSet::new()
        );
    }

    #[test]
    fn a_second_insert_of_a_path_replaces_the_text() {
        let mut db = IsographDb::<TestProfile>::default();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "first".to_owned());
        db.insert_disk_file(path, "second".to_owned());
        assert_eq!(
            read(db.reference(), ClientId(1), path),
            "second".wrap_some()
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
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, "first".to_owned());
        assert_eq!(disk_file_count(db.reference()), &1);
        db.insert_disk_file(path, "second".to_owned());
        assert_eq!(disk_file_count(db.reference()), &1);
        assert_eq!(DISK_FILE_COUNT_RUNS.load(Ordering::SeqCst), 1);

        db.insert_disk_file(source_path("src/b.ts"), String::new());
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
        db.insert_disk_file(source_path("src/a.ts"), String::new());
        has_disk_files(db.reference());
        db.remove_disk_file(source_path("src/b.ts"));
        has_disk_files(db.reference());
        assert_eq!(DISK_FILES_READER_RUNS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn new_globs_change_the_source_files_without_a_new_scan() {
        let mut db = IsographDb::<TestProfile>::default();
        db.set(config_directory());
        let a = source_path("src/a.ts");
        let b = source_path("src/b.ts");
        db.insert_disk_file(a, String::new());
        db.insert_disk_file(b, String::new());
        for (globs, path) in [(r#"["src/a.ts"]"#, a), (r#"["src/b.ts"]"#, b)] {
            db.set(source_files(globs));
            assert_eq!(
                project_file_paths(db.reference(), ClientId(1)),
                BTreeSet::from([path])
            );
        }
    }

    #[test]
    fn an_invalid_config_keeps_the_files_on_disk_as_source_files() {
        let mut db = db_with_source_files_in_src();
        let path = source_path("src/a.ts");
        db.insert_disk_file(path, String::new());
        for invalid in ["{}", r#"{"source_files":["["]}"#] {
            db.set(ConfigFile::Readable(ConfigText::Json(invalid.to_owned())));
            assert_eq!(
                project_file_paths(db.reference(), ClientId(1)),
                BTreeSet::from([path]),
                "{invalid}"
            );
        }
    }

    #[test]
    fn an_invalid_config_drops_an_editor_buffer_without_a_file_on_disk() {
        let mut db = db_with_source_files_in_src();
        let client = ClientId(1);
        db.set_editor_buffer(client, source_path("src/a.ts"), String::new());
        assert!(!project_file_paths(db.reference(), client).is_empty());
        db.set(ConfigFile::Readable(ConfigText::Json("{}".to_owned())));
        assert!(project_file_paths(db.reference(), client).is_empty());
        assert!(db.editor_buffer_paths_of_client(client).is_empty());
    }

    #[test]
    fn source_file_paths_tracks_editor_only_files_per_client() {
        let mut db = db_with_source_files_in_src();
        let path = source_path("src/a.ts");
        let (first, second) = (ClientId(1), ClientId(2));
        assert!(project_file_paths(db.reference(), first).is_empty());
        db.set_editor_buffer(first, path, String::new());
        assert!(project_file_paths(db.reference(), first).contains(path.reference()));
        assert!(project_file_paths(db.reference(), second).is_empty());

        db.set_editor_buffer(second, path, String::new());
        db.remove_editor_buffer(first, path);
        assert!(project_file_paths(db.reference(), first).is_empty());
        assert!(project_file_paths(db.reference(), second).contains(path.reference()));
    }

    #[test]
    fn remove_editor_buffers_of_client_drops_that_clients_source_files_only() {
        let mut db = db_with_source_files_in_src();
        let path = source_path("src/a.ts");
        db.set_editor_buffer(ClientId(1), path, "a".to_owned());
        db.set_editor_buffer(ClientId(2), path, "a".to_owned());
        db.remove_editor_buffers_of_client(ClientId(1));
        assert!(project_file_paths(db.reference(), ClientId(1)).is_empty());
        assert_eq!(
            project_file_paths(db.reference(), ClientId(2)),
            BTreeSet::from([path])
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_a_buffer_that_is_not_a_source_file() {
        let mut db = db_with_source_files_in_src();
        db.set_editor_buffer(ClientId(1), source_path("other/a.ts"), "one".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::new()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_disk_only_paths() {
        let mut db = db_with_source_files_in_src();
        db.insert_disk_file(source_path("src/a.ts"), "disk".to_owned());
        assert_eq!(
            db.editor_buffer_paths_of_client(ClientId(1)),
            BTreeSet::new()
        );
    }

    #[test]
    fn editor_buffer_paths_of_client_excludes_another_clients_editor_buffer_path() {
        let mut db = db_with_source_files_in_src();
        let a = source_path("src/a.ts");
        let b = source_path("src/b.ts");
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
