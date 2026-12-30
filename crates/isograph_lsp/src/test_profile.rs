use std::path::PathBuf;

use common_lang_types::{
    AbsolutePath, ConstExportName, CurrentWorkingDirectory, Diagnostic, FileSpan,
    RelativePathToSourceFile, SelectableName, relative_path_from_absolute_and_working_directory,
};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_compiler::{
    ClientId, CompilationProfile, ConfigFile, ConfigText, EmptyDirectiveSet, Field, FieldOwner,
    FieldParameter, IsographDb, ParameterSource, Plugin, SelectableDeclarationDirectiveSet,
    root_type, string_type,
};
use isograph_extract_typescript::TypeScriptHostLanguage;
use pico::Database;
use prelude::Postfix;
use typescript_artifacts::TypeScriptArtifact;

use crate::hover_for_position;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

pub(crate) fn client() -> ClientId {
    ClientId(1)
}

pub(crate) fn config_directory() -> CurrentWorkingDirectory {
    let directory =
        AbsolutePath::try_from(PathBuf::from("/tmp/proj")).expect("the test path is absolute");
    CurrentWorkingDirectory::try_from(directory.reference()).expect("the test path is UTF-8")
}

pub(crate) fn source_path(path: &str) -> RelativePathToSourceFile {
    let directory = config_directory();
    let path =
        AbsolutePath::try_from(directory.as_path().join(path)).expect("the test path is absolute");
    relative_path_from_absolute_and_working_directory(directory, path.reference())
        .expect("the test path is UTF-8")
}

pub(crate) fn hover_text(
    db: &IsographDb<TestProfile>,
    file: &str,
    position: lsp_types::Position,
) -> Option<String> {
    let hover = hover_for_position(db, client(), source_path(file), position, |_| None)?;
    match hover.contents {
        lsp_types::HoverContents::Markup(markup) => markup.value.wrap_some(),
        contents => panic!("expected markup contents, got {contents:?}"),
    }
}

pub(crate) fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::default();
    set_files(&mut db, files);
    db
}

fn set_files(db: &mut IsographDb<TestProfile>, files: &[(&str, &str)]) {
    db.set(config_directory());
    for (file, contents) in files {
        db.insert_disk_file(source_path(file), contents.dereference().to_owned());
    }
}

/// The plugin `silly` defines the field
/// `Root.silly(text: String) to String`.
#[derive(Debug)]
struct SillyPlugin;

impl Plugin<TypeScriptHostLanguage> for SillyPlugin {
    const NAME: &'static str = "silly";

    type Config = ();

    fn files((): &()) -> Vec<PathBuf> {
        Vec::new()
    }

    fn field<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        _: FieldOwner,
        name: SelectableName,
    ) -> Option<Field> {
        (name.lookup() == "silly").to_option().map(|()| Field {
            parent: root_type(),
            parameters: FieldParameter {
                name: "text".intern().to(),
                type_: string_type(),
                source: ParameterSource::Caller,
            }
            .wrap_vec(),
            target: string_type().wrap_some(),
            directive_set: SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
            function: name.unchecked_conversion(),
        })
    }

    fn field_names<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        _: FieldOwner,
    ) -> Vec<SelectableName> {
        Vec::new()
    }

    fn artifact<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        _: ConstExportName,
    ) -> Option<TypeScriptArtifact> {
        None
    }

    fn errors<TProfile: CompilationProfile<HostLanguage = TypeScriptHostLanguage>>(
        _: &IsographDb<TProfile>,
        _: ClientId,
        (): &(),
        _: RelativePathToSourceFile,
    ) -> Vec<Diagnostic<FileSpan>> {
        Vec::new()
    }
}

pub(crate) fn db_with_silly_plugin(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
    let mut db = IsographDb::<TestProfile>::new(&[&SillyPlugin]);
    set_files(&mut db, files);
    let config = r#"{ "source_files": ["src/**"], "plugins": { "silly": null } }"#;
    db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
    db
}
