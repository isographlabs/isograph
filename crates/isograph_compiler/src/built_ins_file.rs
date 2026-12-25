use std::collections::BTreeMap;
use std::fmt::Display;
use std::path::Path;

use common_lang_types::{
    ArtifactPath, DescriptionValue, DiagnosticResult, EntityName, IsoLiteralStartIndex,
};
use iso_types::{BUILT_INS, NamedEntity, Payload, Shape, written_payload};
use isograph_config::ISOGRAPH_FOLDER;
use isograph_parser::{
    EntityDeclaration, IsoLiteralItem, LineEnding, ParsedIsoLiteral, StandaloneItem,
    format_standalone_declaration, parse_iso_literal, standalone_items,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::schema::keyword_of_shape;
use crate::{CompilationProfile, IsographDb, parsed_iso_literal};

const FILE_NAME: &str = "built_ins.iso";

const HEADER: &str = "\
// Isograph generated this file. Do not edit it, because Isograph replaces it.
// These are the entities that every project has without a declaration.
";

/// The generated file that declares the built-in entities.
pub fn built_ins_file() -> DiagnosticResult<(ArtifactPath, String)> {
    let path = ArtifactPath::try_from(FILE_NAME.to_owned())?;
    (path, built_ins_text()).wrap_ok()
}

/// The declaration of a built-in entity in the text of `built_ins_file`, and
/// where it starts. The parser finds it, so its spans always fit the text.
pub(crate) fn built_in_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    name: EntityName,
) -> Option<(IsoLiteralStartIndex, &EntityDeclaration)> {
    let (start, text) = built_in_literals(db).get(name.reference())?;
    let declaration = entity_declaration(parsed_iso_literal(db, text.clone()))?;
    (start.dereference(), declaration).wrap_some()
}

#[memo]
fn built_in_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
) -> BTreeMap<EntityName, (IsoLiteralStartIndex, String)> {
    let text = built_ins_text();
    standalone_items(text.as_str())
        .filter_map(|item| match item {
            StandaloneItem::Declaration(range) => {
                let literal = text[range.clone()].to_owned();
                let declaration = entity_declaration(parsed_iso_literal(db, literal.clone()))?;
                let start = IsoLiteralStartIndex(range.start);
                (declaration.name.item.0, (start, literal)).wrap_some()
            }
            StandaloneItem::Comment(_) => None,
        })
        .collect()
}

fn entity_declaration(parsed: &ParsedIsoLiteral) -> Option<&EntityDeclaration> {
    match parsed.item.as_ref().ok()?.item.item.item.reference() {
        IsoLiteralItem::Entity(declaration) => declaration.wrap_some(),
        IsoLiteralItem::Loadable(_) | IsoLiteralItem::Selectable(_) => None,
    }
}

/// Whether `path` names the generated file, also in the artifact folder of an
/// earlier config or of another project.
pub(crate) fn is_built_ins_file(path: &Path) -> bool {
    path.ends_with(Path::new(ISOGRAPH_FOLDER).join(FILE_NAME))
}

fn built_ins_text() -> String {
    let mut entries = BUILT_INS.iter().collect::<Vec<_>>();
    entries.sort_by_key(|entry| entry.name);
    let declarations = entries.into_iter().map(|entry| {
        let entity = entry.entity.reference();
        let declaration = declaration_text(entry.name, entry.description, entity);
        format!("\n{declaration}\n")
    });
    std::iter::once(HEADER.to_owned())
        .chain(declarations)
        .collect()
}

fn declaration_text(
    name: EntityName,
    description: DescriptionValue,
    entity: &NamedEntity,
) -> String {
    let mut text = format!("{} {name}", keyword_of_shape(entity.shape.reference()));
    if !entity.type_parameters.is_empty() {
        push_list(&mut text, ['<', '>'], entity.type_parameters.iter());
    }
    if let Shape::Struct(Payload::Wrapper(ty)) = entity.shape.reference() {
        text.push_str(format!("({ty})").as_str());
    }
    text.push_str(format!(" @description(\"{description}\")").as_str());
    match entity.shape.reference() {
        Shape::Opaque | Shape::Struct(Payload::Wrapper(_)) => {}
        Shape::Struct(Payload::Record(keys)) => {
            let keys = keys.iter().map(|(key, ty)| format!("{key}: {ty}"));
            push_list(&mut text, ['{', '}'], keys);
        }
        Shape::Enum(variants) => {
            let variants = variants
                .iter()
                .map(|(name, payload)| match written_payload(payload) {
                    Some(ty) => format!("{name}({ty})"),
                    None => name.to_string(),
                });
            push_list(&mut text, ['{', '}'], variants);
        }
    }
    let tokens = parse_iso_literal(text.as_str()).tokens;
    format_standalone_declaration(text.as_str(), tokens.as_slice(), LineEnding::Lf)
}

/// Writes a comma after each item. The formatter decides which of them stay.
fn push_list(
    text: &mut String,
    [open, close]: [char; 2],
    items: impl Iterator<Item = impl Display>,
) {
    text.push(open);
    items.for_each(|item| text.push_str(format!("{item},").as_str()));
    text.push(close);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::{BUILT_INS, NamedEntity, Payload, Shape, string_type};
    use prelude::Postfix;

    use super::{built_in_declaration, built_ins_file, declaration_text};
    use crate::test_profile::{CLIENT, db_with};
    use crate::{
        Definition, entity_definition_locations, variant_definitions, written_description,
    };

    #[test]
    fn the_file_declares_every_built_in_entity_in_the_order_of_their_names() {
        let (path, text) = built_ins_file().expect("the name of the file is a path");
        assert_eq!(path.as_str(), "built_ins.iso");
        assert_eq!(text, EXPECTED);
    }

    const EXPECTED: &str = r#"// Isograph generated this file. Do not edit it, because Isograph replaces it.
// These are the entities that every project has without a declaration.

entity Array<T> @description("The built-in list of items of type `T`.")

entity Boolean @description("The built-in type of `true` and `false`.")

enum Never @description(
  "The built-in enum without variants, which has no values."
) {
}

entity Number @description("The built-in number type, an IEEE double.")

enum Option<T> @description("The built-in enum of `Some(T)` and `None`.") {
  None
  Some(T)
}

enum Result<T, E> @description("The built-in enum of `Ok(T)` and `Err(E)`.") {
  Err(E)
  Ok(T)
}

entity Root @description(
  "The built-in entity where an application starts. Each `fn` literal loads a field of `Root`."
)

entity String @description("The built-in type of text.")

entity Unit @description(
  "The built-in type with one value, the payload of a variant that declares none."
)
"#;

    #[test]
    fn every_built_in_entity_and_variant_is_defined_where_the_file_names_it() {
        let db = db_with(&[]);
        let (_, text) = built_ins_file().expect("the name of the file is a path");
        let assert_names = |definition, name: &str| {
            let Some(Definition::BuiltIn(span)) = definition else {
                panic!("the first definition of {name} is built in");
            };
            assert_eq!(&text[span.0.as_usize_range()], name);
        };
        for entry in BUILT_INS.iter() {
            let mut entities = entity_definition_locations(db.reference(), CLIENT, entry.name);
            assert_names(entities.next(), entry.name.lookup());
            if let Shape::Enum(variants) = entry.entity.shape.reference() {
                for &name in variants.keys() {
                    let mut variants =
                        variant_definitions(db.reference(), CLIENT, entry.name, name);
                    assert_names(variants.next(), name.lookup());
                }
            }
        }
    }

    #[test]
    fn the_file_has_the_whole_description_of_every_built_in_entity() {
        let db = db_with(&[]);
        for entry in BUILT_INS.iter() {
            let (_, declaration) = built_in_declaration(db.reference(), entry.name)
                .expect("the file declares every built-in entity");
            assert_eq!(
                written_description(declaration.directive_set.as_ref()),
                entry.description.wrap_some()
            );
        }
    }

    fn struct_text(payload: Payload) -> String {
        let entity = NamedEntity {
            type_parameters: Box::default(),
            shape: Shape::Struct(payload),
        };
        declaration_text(
            "Page".intern().to(),
            "A page.".intern().to(),
            entity.reference(),
        )
    }

    #[test]
    fn a_struct_is_written_with_its_type_or_its_keys() {
        assert_eq!(
            struct_text(Payload::Wrapper(string_type())),
            "struct Page(String) @description(\"A page.\")"
        );
        assert_eq!(
            struct_text(Payload::Record(BTreeMap::from([
                ("after".intern().to(), string_type()),
                ("title".intern().to(), string_type()),
            ]))),
            "struct Page @description(\"A page.\") {\n  after: String\n  title: String\n}"
        );
    }
}
