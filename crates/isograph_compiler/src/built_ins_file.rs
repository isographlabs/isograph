use std::fmt::Display;
use std::path::Path;

use common_lang_types::{ArtifactPath, DescriptionValue, DiagnosticResult, EntityName};
use iso_types::{BUILT_INS, NamedEntity, Payload, Shape, written_payload};
use isograph_config::ISOGRAPH_FOLDER;
use isograph_parser::{LineEnding, format_standalone_declaration, parse_iso_literal};
use prelude::Postfix;

use crate::schema::keyword_of_shape;

const FILE_NAME: &str = "built_ins.iso";

const HEADER: &str = "\
// The Isograph compiler generated this file. Do not edit it.
// The compiler replaces it.
// It declares the entities that every project has.
";

/// The generated file that declares the built-in entities.
pub fn built_ins_file() -> DiagnosticResult<(ArtifactPath, String)> {
    let path = ArtifactPath::try_from(FILE_NAME.to_owned())?;
    (path, built_ins_text()).wrap_ok()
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

    use intern::string_key::Intern;
    use iso_types::{NamedEntity, Payload, Shape, string_type};
    use prelude::Postfix;

    use super::{built_ins_file, declaration_text};

    #[test]
    fn the_file_declares_every_built_in_entity_in_the_order_of_their_names() {
        let (path, text) = built_ins_file().expect("the name of the file is a path");
        assert_eq!(path.as_str(), "built_ins.iso");
        assert_eq!(text, EXPECTED);
    }

    const EXPECTED: &str = r#"// The Isograph compiler generated this file. Do not edit it.
// The compiler replaces it.
// It declares the entities that every project has.

entity Array<T> @description("A list. Every item has the type `T`.")

entity Boolean @description("`true` or `false`.")

enum Never @description("An enum without variants. It has no values.") {
}

entity Number @description("A 64-bit floating-point number.")

enum Option<T> @description(
  "A value that can be missing. It is `Some` with a value of type `T`, or `None`."
) {
  None
  Some(T)
}

enum Result<T, E> @description(
  "The result of an operation that can fail. It is `Ok` with a value of type `T`, or `Err` with an error of type `E`."
) {
  Err(E)
  Ok(T)
}

entity Root @description(
  "The start of an application. A `fn` literal selects a field of `Root`."
)

entity String @description("A piece of text.")

entity Unit @description(
  "A type with only one value. A variant that declares no type, such as `None`, holds this value."
)
"#;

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
