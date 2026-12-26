use std::path::Path;

use common_lang_types::ArtifactPath;
use isograph_config::ISOGRAPH_FOLDER;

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
    let path = ArtifactPath::try_from(FILE_NAME.to_owned())
        .expect("the name of a file is the path of an artifact");
    (path, TEXT.to_owned())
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
    use prelude::Postfix;

    use super::TEXT;
    use crate::directive_set::readonly_directive_of;
    use crate::entity_definition::{
        PayloadSource, built_in_body, declared_body, declared_type_parameters,
    };
    use crate::written_description;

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
    fn the_declarations_in_the_file_are_formatted() {
        for (text, parsed) in declarations() {
            assert_eq!(
                format_standalone_declaration(text, parsed.tokens.as_slice(), LineEnding::Lf),
                text
            );
        }
    }
}
