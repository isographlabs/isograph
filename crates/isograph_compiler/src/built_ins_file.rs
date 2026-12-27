use std::collections::BTreeSet;
use std::path::Path;

use common_lang_types::{ArtifactPath, EntityName};
use isograph_config::ISOGRAPH_FOLDER;
use isograph_parser::{StandaloneItem, standalone_items};
use pico_macros::memo;
use prelude::Postfix;

use crate::{CompilationProfile, IsographDb, parsed_iso_literal};

/// The name of the file without its extension.
pub const BUILT_INS: &str = "built_ins";

/// The folder in the artifact folder whose files are source files.
const SOURCES_FOLDER: &str = "sources";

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
    (path_in_artifact_folder(BUILT_INS), TEXT.to_owned())
}

/// The names of the entities that `built_ins.iso` declares.
#[memo]
pub(crate) fn built_in_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> BTreeSet<EntityName> {
    standalone_items(TEXT)
        .filter_map(|item| match item {
            StandaloneItem::Declaration(range) => {
                let parsed = parsed_iso_literal(db, TEXT[range].to_owned());
                parsed.entity()?.name.item.0.wrap_some()
            }
            StandaloneItem::Comment(_) => None,
        })
        .collect()
}

/// The path of the file `<name>.iso` of the sources folder.
pub(crate) fn path_in_artifact_folder(name: &str) -> ArtifactPath {
    ArtifactPath::try_from(format!("{SOURCES_FOLDER}/{name}.iso"))
        .expect("the name of a file in a folder is the path of an artifact")
}

/// Whether `path` is in the sources folder of an artifact folder, also of an
/// earlier config or of another project.
pub(crate) fn is_in_sources_folder(path: &Path) -> bool {
    let sources = Path::new(ISOGRAPH_FOLDER).join(SOURCES_FOLDER);
    path.ancestors()
        .skip(1)
        .any(|folder| folder.ends_with(sources.as_path()))
}

#[cfg(test)]
mod tests {
    use indexmap::set::Slice;
    use intern::string_key::Intern;
    use iso_types::{ARRAY, BOOLEAN, NUMBER, OPTION, ROOT, SOURCE_POSITION, STRING, UNIT};
    use isograph_parser::{
        LineEnding, ParsedIsoLiteral, StandaloneItem, format_standalone_declaration,
        parse_iso_literal, standalone_items,
    };
    use prelude::Postfix;

    use super::TEXT;
    use crate::directive_set::read_only_declaration;
    use crate::test_profile::{CLIENT, db_with, source_path};
    use crate::{compiler_errors_in_file, file_contents, named_type_parameters};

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
    }

    #[test]
    fn the_entities_that_the_compiler_names_are_declared() {
        let db = db_with(&[]);
        let parameter_count =
            |name| named_type_parameters(db.reference(), CLIENT, name).map(Slice::len);
        let names = [STRING, NUMBER, BOOLEAN, SOURCE_POSITION].map(|name| name.intern().to());
        for name in names.into_iter().chain([*ROOT, *UNIT]) {
            assert_eq!(parameter_count(name), 0.wrap_some(), "{name}");
        }
        assert_eq!(parameter_count(*ARRAY), 1.wrap_some());
        assert_eq!(parameter_count(OPTION.intern().to()), 1.wrap_some());
    }

    #[test]
    fn an_edit_of_the_copy_does_not_change_the_text() {
        let path = source_path("__isograph/sources/built_ins.iso");
        let mut db = db_with(&[("__isograph/sources/built_ins.iso", "on disk")]);
        db.set_editor_buffer(CLIENT, path, "in the editor".to_owned());
        assert_eq!(
            file_contents(db.reference(), CLIENT, path).as_deref(),
            TEXT.wrap_some()
        );
    }

    #[test]
    fn the_declarations_have_no_errors_next_to_entities_called_like_their_type_parameters() {
        let db = db_with(&[("src/a.ts", "iso(`entity E`) iso(`entity T`)")]);
        for path in ["__isograph/sources/built_ins.iso", "src/a.ts"] {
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
