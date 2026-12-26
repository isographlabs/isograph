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

const TEXT: &str = concat!(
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
    use std::collections::BTreeMap;

    use common_lang_types::VariantName;
    use iso_types::BUILT_INS;
    use iso_value_check::{ConstructorShape, MemberNames};
    use isograph_parser::{
        IsoLiteralItem, LineEnding, ParsedIsoLiteral, StandaloneItem,
        format_standalone_declaration, parse_iso_literal, standalone_items,
    };
    use pico::Database;
    use prelude::Postfix;

    use super::{TEXT, built_ins_path};
    use crate::directive_set::readonly_directive_of;
    use crate::entity_definition::{
        PayloadSource, built_in_body, declared_body, declared_type_parameters,
    };
    use crate::test_profile::{db_with, source_path};
    use crate::{ConfigFile, ConfigText, written_description};

    fn declarations() -> impl Iterator<Item = (&'static str, ParsedIsoLiteral)> {
        standalone_items(TEXT).filter_map(|item| match item {
            StandaloneItem::Declaration(range) => {
                let text = &TEXT[range];
                (text, parse_iso_literal(text)).wrap_some()
            }
            StandaloneItem::Comment(_) => None,
        })
    }

    /// The variants with their payloads, or `None` for an opaque entity.
    fn variants(
        shape: ConstructorShape<PayloadSource<'_>>,
    ) -> Option<BTreeMap<VariantName, Option<String>>> {
        match shape {
            ConstructorShape::Opaque => None,
            ConstructorShape::Enum(MemberNames::Complete(variants)) => variants
                .into_iter()
                .map(|(name, payload)| (name, payload.and_then(PayloadSource::written_type)))
                .collect::<BTreeMap<_, _>>()
                .wrap_some(),
            _ => panic!("a built-in entity is opaque or an enum"),
        }
    }

    #[test]
    fn the_file_declares_the_built_in_entities_in_the_order_of_their_names() {
        let declared = declarations()
            .map(|(text, parsed)| {
                assert_eq!(parsed.errors, [], "{text}");
                let Ok(IsoLiteralItem::Entity(declaration)) = parsed
                    .item
                    .as_ref()
                    .map(|slot| slot.item.item.item.reference())
                else {
                    panic!("the file declares only entities, and not {text}");
                };
                assert!(readonly_directive_of(declaration).is_some(), "{text}");
                (
                    declaration.name.item.0,
                    written_description(declaration.directive_set.as_ref()),
                    declared_type_parameters(declaration),
                    variants(declared_body(declaration).expect("the declaration parsed")),
                )
            })
            .collect::<Vec<_>>();
        let mut built_ins = BUILT_INS
            .iter()
            .map(|entry| {
                (
                    entry.name,
                    entry.description.wrap_some(),
                    entry.entity.type_parameters.clone().wrap_ok(),
                    variants(built_in_body(entry.entity.shape.reference())),
                )
            })
            .collect::<Vec<_>>();
        built_ins.sort_by_key(|(name, ..)| name.dereference());
        assert_eq!(declared, built_ins);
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
    fn the_declarations_in_the_file_are_formatted() {
        for (text, parsed) in declarations() {
            assert_eq!(
                format_standalone_declaration(text, parsed.tokens.as_slice(), LineEnding::Lf),
                text
            );
        }
    }
}
