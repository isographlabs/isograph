mod declarations;
mod iso_text;
mod names;
mod provided_declarations;
mod schema;
#[cfg(test)]
mod tests;

use std::collections::BTreeSet;

use common_lang_types::{DefinitionLocation, EntityName, FileSpan, RelativePathToSourceFile};
use line_index::LineIndex;
use prelude::Postfix;

use crate::declarations::{DeclarationReader, Declarations};
use crate::names::EntityNames;
pub use crate::provided_declarations::{LibraryFunction, ProvidedDeclarations};
use crate::schema::read_schema;

const HEADER: &str = "\
// The Isograph compiler generated this file. Do not edit it.
// The compiler replaces it.
// It declares the types and the fields of a GraphQL schema.
";

/// Returns what the GraphQL schema `text` declares. `path` is the file of the
/// schema. No type of the schema gets a name of `built_in_entities`.
pub fn declarations_of_schema(
    path: RelativePathToSourceFile,
    text: &str,
    built_in_entities: &BTreeSet<EntityName>,
) -> ProvidedDeclarations {
    let mut errors = Vec::new();
    let schema = read_schema(text, &mut errors);
    let types = schema.reachable_types();
    let types_of_schema = schema.types.keys().chain(schema.unparsed_types.reference());
    let names = EntityNames::new(types_of_schema.copied(), built_in_entities);
    let Declarations { texts, functions } = DeclarationReader {
        path,
        index: LineIndex::new(text),
        schema: &schema,
        names,
        errors: &mut errors,
        declarations: Declarations::default(),
    }
    .read(types.as_slice());
    errors.sort_by_key(|error| error.location);
    ProvidedDeclarations {
        iso_text: texts
            .into_values()
            .fold(HEADER.to_owned(), |iso_text, declaration| {
                iso_text + "\n" + declaration.as_str() + "\n"
            }),
        functions,
        errors: errors
            .into_iter()
            .map(|error| {
                error.map_location(|span| DefinitionLocation {
                    path,
                    span: FileSpan(span),
                })
            })
            .collect(),
    }
}
