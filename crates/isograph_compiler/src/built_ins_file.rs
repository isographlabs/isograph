use std::path::Path;

use common_lang_types::{
    ArtifactPath, CurrentWorkingDirectory, RelativePathToSourceFile,
    relative_path_from_absolute_and_working_directory,
};
use isograph_config::{ISOGRAPH_FOLDER, RelativePathToArtifactFolder};
use pico_macros::memo;
use prelude::Postfix;

use crate::{CompilationProfile, IsographDb, artifact_folder};

const FILE_NAME: &str = "built_ins.iso";

pub(crate) const TEXT: &str = concat!(
    "\
// The Isograph compiler generated this file. Do not edit it.
// The compiler replaces it.
// It declares the entities that every project has.

",
    include_str!("built_ins.iso")
);

/// The generated file that declares the built-in entities.
pub fn built_ins_file() -> (ArtifactPath, String) {
    (path_in_artifact_folder(), TEXT.to_owned())
}

fn path_in_artifact_folder() -> ArtifactPath {
    ArtifactPath::try_from(FILE_NAME.to_owned())
        .expect("the name of a file is the path of an artifact")
}

/// The path of the generated file, which does not have to exist. The default
/// artifact folder is used if the config is not valid. `None` if the database
/// has no config directory.
#[memo]
pub(crate) fn built_ins_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> Option<RelativePathToSourceFile> {
    let config_directory = db.get_singleton::<CurrentWorkingDirectory>()?.dereference();
    let folder = artifact_folder(db).clone().unwrap_or_else(|_| {
        config_directory.join_artifact_folder(RelativePathToArtifactFolder::default().reference())
    });
    relative_path_from_absolute_and_working_directory(
        config_directory,
        folder.join(path_in_artifact_folder()).reference(),
    )
    .ok()
}

/// Whether `path` names the generated file, also in the artifact folder of an
/// earlier config or of another project.
pub(crate) fn is_built_ins_file(path: &Path) -> bool {
    path.ends_with(Path::new(ISOGRAPH_FOLDER).join(FILE_NAME))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use iso_types::BUILT_INS;
    use isograph_parser::{
        LineEnding, ParsedIsoLiteral, StandaloneItem, format_standalone_declaration,
        parse_iso_literal, standalone_items,
    };
    use pico::Database;
    use prelude::Postfix;

    use super::{TEXT, built_ins_path};
    use crate::directive_set::read_only_declaration;
    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{
        ConfigFile, ConfigText, compiler_errors_in_file, entity_description, entity_host_shape,
        file_contents,
    };

    fn declarations() -> impl Iterator<Item = (&'static str, ParsedIsoLiteral)> {
        standalone_items(TEXT).filter_map(|item| match item {
            StandaloneItem::Declaration(range) => {
                let text = &TEXT[range];
                (text, parse_iso_literal(text)).wrap_some()
            }
            StandaloneItem::Comment(_) => None,
        })
    }

    #[test]
    fn the_file_declares_the_built_in_entities_in_the_order_of_their_names() {
        let names = declarations()
            .map(|(text, parsed)| {
                let declaration = read_only_declaration(parsed.reference())
                    .unwrap_or_else(|| panic!("the file declares only entities, and not {text}"));
                declaration.name.item.0
            })
            .collect::<Vec<_>>();
        assert!(names.is_sorted(), "{names:?}");
        assert_eq!(
            names.into_iter().collect::<BTreeSet<_>>(),
            BUILT_INS.iter().map(|entry| entry.name).collect()
        );
    }

    #[test]
    fn the_declarations_define_the_same_entities_as_the_list() {
        let db = db_with(&[]);
        for entry in BUILT_INS.iter() {
            assert_eq!(
                entity_host_shape(db.reference(), CLIENT, entry.name),
                entry.entity.clone().wrap_ok()
            );
            assert_eq!(
                entity_description(db.reference(), CLIENT, entry.name),
                entry.description.wrap_some()
            );
        }
    }

    #[test]
    fn the_path_is_in_the_artifact_folder_or_in_the_default_one() {
        let mut db = db_with(&[]);
        for (config, path) in [
            (r#"{"source_files":[]}"#, "__isograph/built_ins.iso"),
            (
                r#"{"source_files":[],"output_directory":"../proj/src"}"#,
                "src/__isograph/built_ins.iso",
            ),
            (
                r#"{"source_files":[],"output_directory":"../other"}"#,
                "../other/__isograph/built_ins.iso",
            ),
            ("{}", "__isograph/built_ins.iso"),
        ] {
            db.set(ConfigFile::Readable(ConfigText::Json(config.to_owned())));
            assert_eq!(
                built_ins_path(db.reference()).dereference(),
                source_path(path).wrap_some(),
                "{config}"
            );
        }
    }

    #[test]
    fn an_edit_of_the_copy_does_not_change_the_text() {
        let path = source_path("__isograph/built_ins.iso");
        let mut db = db_with(&[("__isograph/built_ins.iso", "on disk")]);
        db.set_editor_buffer(CLIENT, path, "in the editor".to_owned());
        assert_eq!(
            file_contents(db.reference(), CLIENT, path).as_deref(),
            TEXT.wrap_some()
        );
    }

    #[test]
    fn the_declarations_have_no_errors_next_to_entities_called_like_their_type_parameters() {
        let db = db_with(&[("src/a.ts", "iso(`entity E`) iso(`entity T`)")]);
        for path in ["__isograph/built_ins.iso", "src/a.ts"] {
            assert_eq!(
                compiler_errors_in_file(db.reference(), CLIENT, source_path(path)),
                &Vec::new().wrap_ok().wrap_some(),
                "{path}"
            );
        }
    }

    #[test]
    fn the_declarations_in_the_file_are_formatted() {
        for (text, parsed) in declarations() {
            assert_eq!(
                format_standalone_declaration(text, parsed.tokens.as_slice(), LineEnding::Lf),
                text
            );
        }
    }
}
