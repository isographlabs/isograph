use std::collections::BTreeMap;

use common_lang_types::{
    ArtifactPath, CurrentWorkingDirectory, Diagnostic, FileSpan, PluginFile, PluginName,
    ProvidedDeclarations, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_config::RelativePathToArtifactFolder;
use pico_macros::memo;
use prelude::Postfix;

use crate::built_ins_file::{BUILT_INS, TEXT, built_in_entity_names, path_in_artifact_folder};
use crate::configured_plugins::configured_plugin;
use crate::provided_iso_text::provided_iso_text;
use crate::{
    ClientId, CompilationProfile, IsographDb, artifact_folder, built_ins_file, configured_plugins,
    file_contents,
};

/// Who has the text of an iso file that the author does not write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TextProvider {
    Compiler,
    Plugin(PluginName),
}

/// `built_ins.iso`, and `<name>.iso` for each plugin that the config names. The
/// files do not have to exist. The default artifact folder is used if the
/// config is not valid. Empty if the database has no config directory.
#[memo]
pub(crate) fn provided_texts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> BTreeMap<RelativePathToSourceFile, TextProvider> {
    let Some(config_directory) = db.get_singleton::<CurrentWorkingDirectory>() else {
        return BTreeMap::new();
    };
    let config_directory = config_directory.dereference();
    let folder = artifact_folder(db).clone().unwrap_or_else(|_| {
        config_directory.join_artifact_folder(RelativePathToArtifactFolder::default().reference())
    });
    std::iter::once((BUILT_INS, TextProvider::Compiler))
        .chain(
            configured_plugins(db)
                .iter()
                .map(|configured| (configured.plugin.0, TextProvider::Plugin(configured.plugin))),
        )
        .filter_map(|(name, provider)| {
            let path = relative_path_from_absolute_and_working_directory(
                config_directory,
                folder.join(path_in_artifact_folder(name)).reference(),
            )
            .ok()?;
            (path, provider).wrap_some()
        })
        .collect()
}

/// The paths of `provided_texts` without those of a plugin that
/// `declarations_of_plugin` does not call.
#[memo]
pub(crate) fn provided_text_paths<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> Vec<RelativePathToSourceFile> {
    provided_texts(db)
        .iter()
        .filter(|(_, provider)| match provider {
            TextProvider::Compiler => true,
            TextProvider::Plugin(plugin) => {
                declarations_of_plugin(db, client, plugin.dereference()).is_some()
            }
        })
        .map(|(path, _)| path.dereference())
        .collect()
}

pub(crate) fn provided_text<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    provider: TextProvider,
) -> Option<String> {
    match provider {
        TextProvider::Compiler => TEXT.to_owned().wrap_some(),
        TextProvider::Plugin(plugin) => {
            let provided = declarations_of_plugin(db, client, plugin).as_ref()?;
            provided_iso_text(plugin, provided).wrap_some()
        }
    }
}

/// `None` if the config does not name the plugin, or if an error of the config
/// or of a file prevents the call.
#[memo]
pub(crate) fn declarations_of_plugin<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: PluginName,
) -> Option<ProvidedDeclarations> {
    let plugin = db.plugins().iter().find(|plugin| plugin.name == name)?;
    let configured = configured_plugin(db, name).as_ref()?;
    let files = configured
        .files
        .iter()
        .map(|path| {
            let path = path.dereference();
            let contents = file_contents(db, client, path).as_deref()?;
            PluginFile { path, contents }.wrap_some()
        })
        .collect::<Option<Vec<_>>>()?;
    (plugin.declarations)(
        configured.config.reference(),
        files.as_slice(),
        built_in_entity_names(db),
    )
    .wrap_some()
}

/// Each file of `provided_texts`, without a plugin that reports an error. The
/// errors of the literals of a project do not change these files.
pub fn provided_files<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<ArtifactPath, String> {
    let of_plugins = provided_texts(db).iter().filter_map(|(path, provider)| {
        let TextProvider::Plugin(plugin) = provider else {
            return None;
        };
        let provided = declarations_of_plugin(db, client, plugin.dereference()).as_ref()?;
        if !provided.errors.is_empty() {
            return None;
        }
        let text = file_contents(db, client, path.dereference()).clone()?;
        (path_in_artifact_folder(plugin.0), text).wrap_some()
    });
    std::iter::once(built_ins_file())
        .chain(of_plugins)
        .collect()
}

/// The errors that the plugins found in their files.
#[memo]
pub fn plugin_file_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<RelativePathToSourceFile, Vec<Diagnostic<FileSpan>>> {
    configured_plugins(db)
        .iter()
        .filter_map(|configured| declarations_of_plugin(db, client, configured.plugin).as_ref())
        .flat_map(|provided| provided.errors.as_slice())
        .fold(BTreeMap::<_, Vec<_>>::new(), |mut errors, error| {
            errors
                .entry(error.location.path)
                .or_default()
                .push(error.clone().map_location(|location| location.span));
            errors
        })
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{LibraryName, Plugin, PluginName, ProvidedDeclarations};
    use intern::Lookup;
    use pico::Database;
    use prelude::Postfix;

    use super::{declarations_of_plugin, plugin_file_errors, provided_texts};
    use crate::test_profile::{
        CLIENT, FILES, TestProfile, config_directory, db_with, empty_struct, file, source_path,
    };
    use crate::{
        ClientId, ConfigFile, ConfigText, IsographDb, compiler_errors_in_file, source_file_paths,
    };

    #[test]
    fn the_path_is_in_the_artifact_folder_or_in_the_default_one() {
        let mut db = db_with(&[]);
        for (config, path) in [
            (r#"{"source_files":[]}"#, "__isograph/sources/built_ins.iso"),
            (
                r#"{"source_files":[],"output_directory":"../proj/src"}"#,
                "src/__isograph/sources/built_ins.iso",
            ),
            (
                r#"{"source_files":[],"output_directory":"../other"}"#,
                "../other/__isograph/sources/built_ins.iso",
            ),
            ("{}", "__isograph/sources/built_ins.iso"),
        ] {
            db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
            assert!(
                provided_texts(db.reference())
                    .keys()
                    .eq([source_path(path).reference()]),
                "{config}"
            );
        }
    }

    fn db_with_plugin(shapes: &str) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::new(&[FILES]);
        db.set(config_directory());
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{ "source_files": ["src/**"], "plugins": { "files": ["shapes.txt"] } }"#.to_owned(),
        )));
        db.insert_disk_file(source_path("shapes.txt"), shapes.to_owned());
        db
    }

    #[test]
    fn a_literal_can_name_what_a_plugin_declares() {
        const USE: &str = "src/a.ts";
        const EDITOR: ClientId = ClientId(CLIENT.0 + 1);
        let mut db = db_with_plugin("Shape");
        db.insert_disk_file(
            source_path(USE),
            file(&["struct Drawing { circle: Circle }"]),
        );
        db.set_editor_buffer(EDITOR, source_path("shapes.txt"), "Shape Circle".to_owned());
        let messages = |client| {
            compiler_errors_in_file(db.reference(), client, source_path(USE))
                .clone()
                .expect("the file exists")
                .expect("the file has a text")
                .iter()
                .map(|error| error.message.lookup())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            messages(CLIENT),
            "Entity `Circle` is not defined.".wrap_vec()
        );
        assert_eq!(messages(EDITOR), Vec::<&str>::new());
    }

    #[test]
    fn a_plugin_receives_the_names_of_the_built_in_entities() {
        const NAMES: Plugin = Plugin {
            name: PluginName("names"),
            library: LibraryName("names"),
            files: |_| Vec::new().wrap_ok(),
            declarations: |_, _, built_ins| ProvidedDeclarations {
                entities: built_ins
                    .iter()
                    .map(|name| empty_struct(name.lookup()))
                    .collect(),
                ..Default::default()
            },
        };
        let mut db = IsographDb::<TestProfile>::new(&[NAMES]);
        db.set(config_directory());
        db.set(ConfigFile::Readable(ConfigText::Json(
            r#"{ "source_files": [], "plugins": { "names": null } }"#.to_owned(),
        )));
        let provided = declarations_of_plugin(db.reference(), CLIENT, NAMES.name)
            .as_ref()
            .expect("the config names the plugin");
        for name in ["Array", "Option", "Root", "String"] {
            assert!(
                provided.entities.contains(empty_struct(name).reference()),
                "{name}"
            );
        }
    }

    #[test]
    fn an_edit_of_the_section_of_another_plugin_does_not_call_a_plugin_again() {
        static CALLS: AtomicUsize = AtomicUsize::new(0);
        const COUNTED: Plugin = Plugin {
            name: PluginName("counted"),
            library: LibraryName("counted"),
            files: |_| Vec::new().wrap_ok(),
            declarations: |_, _, _| {
                CALLS.fetch_add(1, Ordering::Relaxed);
                ProvidedDeclarations::default()
            },
        };
        let mut db = IsographDb::<TestProfile>::new(&[COUNTED, FILES]);
        db.set(config_directory());
        for other in ["[]", r#"["a.txt"]"#, "{}"] {
            db.set(ConfigFile::Readable(ConfigText::Json(format!(
                r#"{{ "source_files": [], "plugins": {{ "counted": null, "files": {other} }} }}"#
            ))));
            source_file_paths(db.reference(), CLIENT);
        }
        assert_eq!(CALLS.load(Ordering::Relaxed), 1);
    }

    #[test]
    fn a_plugin_without_its_file_has_no_source_file() {
        let mut db = db_with_plugin("Shape");
        let path = source_path("__isograph/sources/files.iso");
        assert!(source_file_paths(db.reference(), CLIENT).contains(path.reference()));
        db.remove_disk_file(source_path("shapes.txt"));
        assert!(!source_file_paths(db.reference(), CLIENT).contains(path.reference()));
        assert!(plugin_file_errors(db.reference(), CLIENT).is_empty());
    }
}
