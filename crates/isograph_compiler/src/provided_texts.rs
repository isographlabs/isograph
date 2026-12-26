use std::collections::BTreeMap;

use common_lang_types::{
    ArtifactPath, CurrentWorkingDirectory, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_config::RelativePathToArtifactFolder;
use pico_macros::memo;
use prelude::Postfix;

use crate::{CompilationProfile, IsographDb, artifact_folder, built_ins_file};

/// The generated iso files, which the compiler also writes for a project with
/// errors.
pub fn provided_files() -> BTreeMap<ArtifactPath, String> {
    BTreeMap::from([built_ins_file()])
}

/// The text of each file of `provided_files` by its path in the project. The
/// files do not have to exist. The default artifact folder is used if the
/// config is not valid. Empty if the database has no config directory.
#[memo]
pub(crate) fn provided_texts<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> BTreeMap<RelativePathToSourceFile, String> {
    let Some(config_directory) = db.get_singleton::<CurrentWorkingDirectory>() else {
        return BTreeMap::new();
    };
    let config_directory = config_directory.dereference();
    let folder = artifact_folder(db).clone().unwrap_or_else(|_| {
        config_directory.join_artifact_folder(RelativePathToArtifactFolder::default().reference())
    });
    provided_files()
        .into_iter()
        .filter_map(|(path, text)| {
            let path = relative_path_from_absolute_and_working_directory(
                config_directory,
                folder.join(path).reference(),
            )
            .ok()?;
            (path, text).wrap_some()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use pico::Database;
    use prelude::Postfix;

    use super::provided_texts;
    use crate::test_profile::{db_with, source_path};
    use crate::{ConfigFile, ConfigText};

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
}
