use common_lang_types::{
    ArgumentName, Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName, SelectionName,
};
use isograph_parser::{
    IsoLiteralItem, SelectableDeclaration, Selection, SelectionSet, UnparsedChunkItems, every_item,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::schema::{
    DefinitionsError, LiteralContextOf, source_iso_literal_items, unique_definition,
};
use crate::validation::{
    DuplicateDefinitionError, SelectableKey, UnknownSelectableError, UnparsedSelectionError,
};
use crate::{ClientId, CompilationProfile, IsographDb};

/// The one `field` declaration of a client field or pointer, with its source file and its
/// literal's host-language context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration<TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub context: TLiteralContext,
    pub declaration: SelectableDeclaration,
}

/// The declaration of `field` in the source files `client` reads.
#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> Result<FieldDeclaration<LiteralContextOf<TProfile>>, DefinitionsError> {
    let EntityNameAndSelectableName {
        parent_entity_name,
        selectable_name,
    } = field;
    let declarations =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
                == parent_entity_name
                && declaration.name.item.0 == selectable_name)
                .to_option()
                .map(|()| FieldDeclaration {
                    path: source_item.path,
                    context: source_item.context.clone(),
                    declaration: declaration.clone(),
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        });
    unique_definition(declarations)
}

pub fn field_declaration_diagnostic(
    field: EntityNameAndSelectableName,
    error: DefinitionsError,
) -> Diagnostic {
    let key = SelectableKey {
        entity: field.parent_entity_name,
        selectable: field.selectable_name,
    };
    Diagnostic::new(
        match error {
            DefinitionsError::Undefined => UnknownSelectableError(key).to_string(),
            DefinitionsError::Duplicated => DuplicateDefinitionError::Selectable(key).to_string(),
        },
        None,
    )
}

/// A selection set as one reader wrote it, in written order, without spans. No selection in
/// it has been looked up. Two readers wrote the same selection set when these are equal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelectionSet(pub Vec<ReaderSelection>);

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ReaderSelection {
    /// The name the reader reads the value under.
    pub alias: SelectionName,
    /// The name of the selected selectable on the entity the selection set selects on.
    pub name: SelectableName,
    pub arguments: Vec<ArgumentName>,
    /// `None`: the selection has no braces.
    pub selection_set: Option<ReaderSelectionSet>,
}

/// The braces of `field entity.selectable` as written. `None`: the declaration has no
/// braces. `Err` when the field is not defined exactly once, and when a selection inside
/// the braces did not parse.
#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Option<ReaderSelectionSet>> {
    let field = EntityNameAndSelectableName {
        parent_entity_name: entity,
        selectable_name: selectable,
    };
    field_declaration(db, client, field)
        .as_ref()
        .map_err(|error| field_declaration_diagnostic(field, error.dereference()))?
        .declaration
        .selection_set
        .as_ref()
        .map(|selection_set| reader_selection_set(selection_set.item.reference()))
        .transpose()
        .map_err(|_| {
            Diagnostic::new(
                UnparsedSelectionError(SelectableKey { entity, selectable }).to_string(),
                None,
            )
        })
}

fn reader_selection_set(
    selection_set: &SelectionSet,
) -> Result<ReaderSelectionSet, &UnparsedChunkItems> {
    selection_set
        .0
        .iter()
        .map(|slot| reader_selection(slot.item.as_ref()?.item.item.reference()))
        .collect::<Result<Vec<_>, _>>()
        .map(ReaderSelectionSet)
}

fn reader_selection(selection: &Selection) -> Result<ReaderSelection, &UnparsedChunkItems> {
    ReaderSelection {
        alias: selection
            .reader_alias
            .as_ref()
            .map_or(selection.name.item.0, |alias| alias.item.0),
        name: selection.name.item.0.unchecked_conversion(),
        arguments: selection
            .arguments
            .as_ref()
            .map_or_else(
                || Vec::new().wrap_ok(),
                |arguments| every_item(arguments.item.0.reference()),
            )?
            .into_iter()
            .map(|argument| argument.item.name.item.0)
            .collect(),
        selection_set: selection
            .selection_set
            .as_ref()
            .map(|nested| reader_selection_set(nested.item.reference()))
            .transpose()?,
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{
        ArgumentName, Diagnostic, DiagnosticResult, EntityName, SelectableName,
    };
    use intern::string_key::Intern;
    use prelude::Postfix;

    use super::{ReaderSelection, ReaderSelectionSet, selectable_reader_selection_set};
    use crate::test_profile::{DEMO, TestProfile};
    use crate::validation::SelectableKey;
    use crate::{ClientId, FileMembership, IncludeFile, IsographDb};

    const CLIENT: ClientId = ClientId(1);

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (path, contents) in files {
            db.insert_disk_file(
                path.intern().to(),
                SOURCE_FILE,
                contents.dereference().to_owned(),
            );
        }
        db
    }

    fn key(entity: &str, selectable: &str) -> SelectableKey {
        SelectableKey {
            entity: entity.intern().to::<EntityName>(),
            selectable: selectable.intern().to::<SelectableName>(),
        }
    }

    /// The braces of `field`, as `selectable_reader_selection_set` returns them.
    fn braces_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> DiagnosticResult<Option<ReaderSelectionSet>> {
        selectable_reader_selection_set(db, CLIENT, field.entity, field.selectable).clone()
    }

    #[test]
    fn a_field_without_braces_has_no_selection_set() {
        let db = db_with(&[("src/HomePage.tsx", DEMO)]);
        assert_eq!(braces_of(db.reference(), key("User", "name")), Ok(None));
    }

    #[test]
    fn a_field_with_empty_braces_has_an_empty_selection_set() {
        let sources = "iso(`entity Query`) iso(`field Query.Page {}`) iso(`entrypoint Query.Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            braces_of(db.reference(), key("Query", "Page")),
            ReaderSelectionSet(Vec::new()).wrap_some().wrap_ok()
        );
    }

    #[test]
    fn equal_braces_at_two_positions_are_equal_selection_sets() {
        let db = db_with(&[
            (
                "src/a.ts",
                "iso(`entity Query`) iso(`field Query.A { user { name }, other }`)",
            ),
            (
                "src/b.ts",
                "\n\n   iso(`field   Query.B   {\n  user { name },\n  other\n}`)",
            ),
        ]);
        let a = braces_of(db.reference(), key("Query", "A"));
        assert_eq!(a.as_ref().map(|braces| braces.is_some()), Ok(true));
        assert_eq!(a, braces_of(db.reference(), key("Query", "B")));
    }

    #[test]
    fn a_selection_that_did_not_parse_at_any_depth_is_an_error() {
        for braces in [
            "{ 42 }",
            "{ user, 42 }",
            "{ user { 42 } }",
            "{ user { name { first, 42 } }, other }",
        ] {
            let sources = format!("iso(`entity Query`) iso(`field Query.A {braces}`)");
            let db = db_with(&[("src/a.ts", sources.as_str())]);
            assert_eq!(
                braces_of(db.reference(), key("Query", "A")),
                Diagnostic::new(
                    "A selection in the selection set of `Query.A` did not parse.".to_owned(),
                    None
                )
                .wrap_err(),
                "{braces}"
            );
        }
    }

    #[test]
    fn an_argument_that_did_not_parse_makes_the_braces_err_and_leftover_keeps_the_selection() {
        let sources = "iso(`entity Query`) iso(`field Query.A { user(id 1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            braces_of(db.reference(), key("Query", "A")),
            Diagnostic::new(
                "A selection in the selection set of `Query.A` did not parse.".to_owned(),
                None,
            )
            .wrap_err()
        );
        let sources = "iso(`entity Query`) iso(`field Query.A { user(id: 1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            braces_of(db.reference(), key("Query", "A")),
            ReaderSelectionSet(vec![
                ReaderSelection {
                    alias: "user".intern().to(),
                    name: "user".intern().to(),
                    arguments: "id".intern().to::<ArgumentName>().wrap_vec(),
                    selection_set: None,
                },
                ReaderSelection {
                    alias: "other".intern().to(),
                    name: "other".intern().to(),
                    arguments: Vec::new(),
                    selection_set: None,
                },
            ])
            .wrap_some()
            .wrap_ok()
        );
    }
}
