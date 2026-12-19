use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile, SelectionName, VariableName,
};
use intern::string_key::Intern;
use iso_types::{Declarations, Value};
use iso_types_typescript::{JavaScriptValue, javascript_value};
use isograph_parser::{
    IsoLiteralItem, SelectableDeclaration, Selection, SelectionSet, every_item, written_selection,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::iso_types::{
    SelectionChecks, SelectionResolution, field_selection_checks, field_source,
};
use crate::schema::{LiteralContextOf, source_iso_literal_item};
use crate::validation::{
    SelectableKey, UnknownSelectableError, UnparsedSelectionError, UnresolvedSelectionError,
};
use crate::{ClientId, CompilationProfile, IsoLiteralStartIndex, IsographDb, iso_declarations};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration<TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub context: TLiteralContext,
    pub declaration: SelectableDeclaration,
}

#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<FieldDeclaration<LiteralContextOf<TProfile>>> {
    let source_item = source_iso_literal_item(db, client, field_source(db, client, field)?)?;
    match source_item.item {
        IsoLiteralItem::Selectable(declaration) => FieldDeclaration {
            path: source_item.path,
            literal_start: source_item.literal_start,
            context: source_item.context.clone(),
            declaration: declaration.clone(),
        }
        .wrap_some(),
        IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
    }
}

pub fn field_declaration_diagnostic(field: SelectableKey) -> Diagnostic {
    Diagnostic::new(UnknownSelectableError(field).to_string(), None)
}

/// A map from the alias of each selection to the selection. The alias is the
/// name under which the reader reads the value: the alias that the selection
/// writes, or else its name. The names of the selections have not been checked
/// against the schema.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelectionSet<TVariable>(pub BTreeMap<SelectionName, ReaderSelection<TVariable>>);

/// Two selection sets are compared pair by pair, alias first, and two
/// selections are compared field by field, in the order in which the fields are
/// declared here. A change of that order changes the order of the selection
/// sets under a field with `to`, and so the generated files.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ReaderSelection<TVariable> {
    /// The field that the selection resolves to.
    pub name: SelectableKey,
    pub arguments: Vec<ArgumentValue<TVariable>>,
    pub selection_set: Option<ReaderSelectionSet<TVariable>>,
}

/// A value that a selection passes, as the JavaScript value of its type.
pub type ArgumentValue<TVariable> = JavaScriptValue<TVariable>;

/// A position in the arguments of the entrypoint whose plan holds the
/// variable.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PlanVariable(pub usize);

/// One argument definition of a field, in the position of its declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArgumentDefinition {
    pub name: VariableName,
    pub type_: EntityName,
}

/// Returns each argument definition of `field`, in the order of the
/// declaration. `Err` when the field is not defined or when a definition did
/// not parse.
#[memo]
pub fn field_argument_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Vec<ArgumentDefinition>> {
    field_declaration(db, client, field)
        .as_ref()
        .ok_or_else(|| field_declaration_diagnostic(field))?
        .declaration
        .variable_definitions
        .as_ref()
        .map_or_else(
            || Vec::new().wrap_ok(),
            |list| every_item(list.item.slots.reference()),
        )
        .map_err(|_| {
            Diagnostic::new(
                format!("An argument definition of `{field}` did not parse."),
                None,
            )
        })?
        .into_iter()
        .map(|definition| ArgumentDefinition {
            name: definition.item.name.item.0,
            type_: definition.item.type_.item.name.item.0,
        })
        .collect::<Vec<_>>()
        .wrap_ok()
}

/// Each selection holds the field that `field_selection_checks` resolved it
/// to.
#[memo]
pub fn selectable_reader_selection_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
    let declarations = iso_declarations(db, client)
        .validated
        .declarations
        .reference();
    let selection_set = field_declaration(db, client, field)
        .as_ref()
        .ok_or_else(|| field_declaration_diagnostic(field))?
        .declaration
        .selection_set
        .as_ref();
    let checks = field_selection_checks(db, client, field).clone_err()?;
    selection_set
        .zip(checks.as_ref())
        .map(|(selection_set, checks)| {
            reader_selection_set(declarations, checks, selection_set.item.reference()).map_err(
                |error| {
                    Diagnostic::new(
                        match error {
                            ReaderSelectionSetError::Unparsed => {
                                UnparsedSelectionError(field).to_string()
                            }
                            ReaderSelectionSetError::Unresolved => {
                                UnresolvedSelectionError(field).to_string()
                            }
                        },
                        None,
                    )
                },
            )
        })
        .transpose()
}

/// Why a selection set has no reader selection set.
enum ReaderSelectionSetError {
    /// A selection, at any depth, did not parse.
    Unparsed,
    /// A selection, at any depth, does not resolve to a field.
    Unresolved,
}

/// `checks` are the selection checks of `selection_set`.
fn reader_selection_set(
    declarations: &Declarations,
    checks: &SelectionChecks,
    selection_set: &SelectionSet,
) -> Result<ReaderSelectionSet<VariableName>, ReaderSelectionSetError> {
    selection_set
        .0
        .iter()
        .try_fold(BTreeMap::new(), |mut selections, slot| {
            let selection = slot
                .item
                .as_ref()
                .map_err(|_| ReaderSelectionSetError::Unparsed)?
                .item
                .item
                .reference();
            let alias = selection
                .reader_alias
                .as_ref()
                .map_or(selection.name.item.0, |alias| alias.item.0);
            if let Entry::Vacant(entry) = selections.entry(alias) {
                let written =
                    written_selection(selection).ok_or(ReaderSelectionSetError::Unparsed)?;
                let resolution = checks
                    .0
                    .get(alias.reference())
                    .and_then(|check| check.as_ref().ok())
                    .ok_or(ReaderSelectionSetError::Unresolved)?;
                entry.insert(reader_selection(
                    declarations,
                    resolution,
                    written.arguments.as_slice(),
                    selection,
                )?);
            }
            selections.wrap_ok()
        })
        .map(ReaderSelectionSet)
}

/// Each argument holds the JavaScript value of its type. An argument with
/// an error lowers too, and a project with an error has no artifacts.
fn reader_selection(
    declarations: &Declarations,
    resolution: &SelectionResolution,
    arguments: &[Value],
    selection: &Selection,
) -> Result<ReaderSelection<VariableName>, ReaderSelectionSetError> {
    ReaderSelection {
        name: resolution.field,
        arguments: arguments
            .iter()
            .map(|argument| {
                javascript_value(declarations, argument)
                    .map_variables(&mut |name| name.0.as_str().intern().to())
            })
            .collect(),
        selection_set: match selection
            .selection_set
            .as_ref()
            .zip(resolution.selection_set.as_ref())
        {
            Some((nested, Ok(nested_checks))) => {
                reader_selection_set(declarations, nested_checks, nested.item.reference())?
                    .wrap_some()
            }
            // A selection set under a field declared without `to` is not
            // read.
            Some((_, Err(_))) | None => None,
        },
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use common_lang_types::{Diagnostic, DiagnosticResult, VariableName};
    use intern::Lookup;
    use intern::string_key::Intern;
    use iso_types::RecordKey;
    use iso_types_typescript::{Kind, TypeScriptMemberKey};
    use prelude::Postfix;

    use super::{
        ArgumentDefinition, ArgumentValue, ReaderSelection, ReaderSelectionSet,
        field_argument_definitions, selectable_reader_selection_set,
    };
    use crate::test_profile::{DEMO, TestProfile, key};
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

    fn declaration_selection_set_of(
        db: &IsographDb<TestProfile>,
        field: SelectableKey,
    ) -> DiagnosticResult<Option<ReaderSelectionSet<VariableName>>> {
        selectable_reader_selection_set(db, CLIENT, field).clone()
    }

    fn argument_definitions_of(sources: &str) -> DiagnosticResult<Vec<ArgumentDefinition>> {
        let db = db_with(&[("src/a.ts", sources)]);
        let field = key("Query", "a");
        field_argument_definitions(db.reference(), CLIENT, field).clone()
    }

    #[test]
    fn the_argument_definitions_of_a_field_are_in_the_order_of_its_declaration() {
        assert_eq!(
            argument_definitions_of(
                "iso(`entity Query`) iso(`entity Int`) iso(`entity ID`) iso(`field Query.a(size: Int, ids: ID)`)"
            ),
            vec![
                ArgumentDefinition {
                    name: "size".intern().to(),
                    type_: "Int".intern().to(),
                },
                ArgumentDefinition {
                    name: "ids".intern().to(),
                    type_: "ID".intern().to(),
                },
            ]
            .wrap_ok()
        );
        assert_eq!(
            argument_definitions_of("iso(`entity Query`) iso(`field Query.a`)"),
            Ok(vec![])
        );
    }

    #[test]
    fn a_field_declared_without_a_selection_set_has_none() {
        let db = db_with(&[("src/HomePage.tsx", DEMO)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("President", "name")),
            None.wrap_ok()
        );
    }

    #[test]
    fn a_field_with_an_empty_selection_set_has_an_empty_reader_selection_set() {
        let sources = "iso(`entity Query`) iso(`field Query.Page {}`) iso(`entrypoint Query.Page`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "Page")),
            ReaderSelectionSet(BTreeMap::new()).wrap_some().wrap_ok()
        );
    }

    #[test]
    fn equal_selection_sets_at_two_positions_are_equal_reader_selection_sets() {
        let db = db_with(&[
            (
                "src/a.ts",
                "iso(`entity Query`) iso(`field Query.user to Query`) iso(`field Query.name`) iso(`field Query.other`) iso(`field Query.A { user { name }, other }`)",
            ),
            (
                "src/b.ts",
                "\n\n   iso(`field   Query.B   {\n  user { name },\n  other\n}`)",
            ),
        ]);
        let a = declaration_selection_set_of(db.reference(), key("Query", "A"));
        assert_eq!(
            a.as_ref().map(|selection_set| selection_set.is_some()),
            true.wrap_ok()
        );
        assert_eq!(
            a,
            declaration_selection_set_of(db.reference(), key("Query", "B"))
        );
    }

    #[test]
    fn a_selection_that_did_not_parse_at_any_depth_is_an_error() {
        for selection_set in [
            "{ 42 }",
            "{ user, 42 }",
            "{ user { 42 } }",
            "{ user { name { first, 42 } }, other }",
        ] {
            let sources = format!(
                "iso(`entity Query`) iso(`field Query.user to Query`) iso(`field Query.name to Query`) iso(`field Query.first`) iso(`field Query.other`) iso(`field Query.A {selection_set}`)"
            );
            let db = db_with(&[("src/a.ts", sources.as_str())]);
            assert_eq!(
                declaration_selection_set_of(db.reference(), key("Query", "A")),
                Diagnostic::new(
                    "A selection in the selection set of `Query.A` did not parse.".to_owned(),
                    None
                )
                .wrap_err(),
                "{selection_set}"
            );
        }
    }

    #[test]
    fn an_argument_that_did_not_parse_fails_the_selection_set_and_leftover_keeps_the_selection() {
        let sources = "iso(`entity Query`) iso(`field Query.user(n: Number)`) iso(`field Query.other`) iso(`field Query.A { user(: 1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "A")),
            Diagnostic::new(
                "A selection in the selection set of `Query.A` did not parse.".to_owned(),
                None,
            )
            .wrap_err()
        );
        let sources = "iso(`entity Query`) iso(`field Query.user(n: Number)`) iso(`field Query.other`) iso(`field Query.A { user(1), other extra }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "A")),
            ReaderSelectionSet(BTreeMap::from([
                (
                    "user".intern().to(),
                    ReaderSelection {
                        name: key("Query", "user"),
                        arguments: ArgumentValue::Number("1".to_owned()).wrap_vec(),
                        selection_set: None,
                    },
                ),
                (
                    "other".intern().to(),
                    ReaderSelection {
                        name: key("Query", "other"),
                        arguments: Vec::new(),
                        selection_set: None,
                    },
                ),
            ]))
            .wrap_some()
            .wrap_ok()
        );
    }

    /// Returns the arguments of the one selection of `field Query.A`, whose
    /// selection set is `selection_set`, beside the literals `declarations`.
    fn arguments_of(
        declarations: &str,
        selection_set: &str,
    ) -> DiagnosticResult<Vec<ArgumentValue<VariableName>>> {
        let sources = format!(
            "iso(`entity Query`) iso(`field Query.user(filter: Filter)`) {declarations} iso(`field Query.A {selection_set}`)"
        );
        let db = db_with(&[("src/a.ts", sources.as_str())]);
        declaration_selection_set_of(db.reference(), key("Query", "A")).map(|selection_set| {
            selection_set
                .expect("the fixture's field has a selection set")
                .0
                .into_values()
                .flat_map(|selection| selection.arguments)
                .collect::<Vec<_>>()
        })
    }

    #[test]
    fn the_entries_of_a_record_argument_are_in_the_order_of_its_declaration() {
        let declaration = "iso(`struct Filter { a: String, b: Number }`)";
        assert_eq!(
            arguments_of(declaration, "{ user(Filter { b: 2, a: after }) }"),
            arguments_of(declaration, "{ user(Filter { a: after, b: 2 }) }")
        );
        assert_eq!(
            arguments_of(declaration, "{ user(Filter { b: 2, a: after }) }"),
            ArgumentValue::Object(vec![
                (
                    TypeScriptMemberKey::Kind,
                    ArgumentValue::Kind(Kind {
                        entity: iso_types::EntityName("Filter".to_owned()),
                        variant: None,
                    })
                ),
                (
                    TypeScriptMemberKey::Named(RecordKey("a".to_owned())),
                    ArgumentValue::Variable("after".intern().to())
                ),
                (
                    TypeScriptMemberKey::Named(RecordKey("b".to_owned())),
                    ArgumentValue::Number("2".to_owned())
                ),
            ])
            .wrap_vec()
            .wrap_ok()
        );
    }

    fn aliases_and_names(selection_set: &str) -> Vec<(&'static str, &'static str)> {
        let sources = format!(
            "iso(`entity Query`) iso(`field Query.a`) iso(`field Query.b`) iso(`field Query.c`) iso(`field Query.A {selection_set}`)"
        );
        let db = db_with(&[("src/a.ts", sources.as_str())]);
        declaration_selection_set_of(db.reference(), key("Query", "A"))
            .expect("the fixture's selection set resolves")
            .expect("the fixture's field has a selection set")
            .0
            .iter()
            .map(|(alias, selection)| (alias.lookup(), selection.name.selectable.lookup()))
            .collect::<Vec<_>>()
    }

    #[test]
    fn selections_written_in_another_order_are_equal_reader_selection_sets() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`field Query.a to Query`) iso(`field Query.b`) iso(`field Query.c`) iso(`field Query.d`) iso(`field Query.A { b, a { d, c } }`) iso(`field Query.B { a { c, d }, b }`)",
        )]);
        let a = declaration_selection_set_of(db.reference(), key("Query", "A"));
        assert_eq!(
            a.as_ref().map(|selection_set| selection_set.is_some()),
            true.wrap_ok()
        );
        assert_eq!(
            a,
            declaration_selection_set_of(db.reference(), key("Query", "B"))
        );
    }

    #[test]
    fn selections_are_sorted_by_alias_before_name() {
        assert_eq!(
            aliases_and_names("{ z: a, y: b }"),
            [("y", "b"), ("z", "a")]
        );
    }

    #[test]
    fn two_selections_of_one_field_that_differ_only_in_alias_are_two_selections() {
        assert_eq!(aliases_and_names("{ x: a, a }"), [("a", "a"), ("x", "a")]);
    }

    #[test]
    fn the_first_selection_of_an_alias_is_used() {
        assert_eq!(aliases_and_names("{ a: b, a: c }"), [("a", "b")]);
    }

    #[test]
    fn a_later_selection_of_an_alias_is_not_read() {
        let sources =
            "iso(`entity Query`) iso(`field Query.a`) iso(`field Query.A { a, a { 42 } }`)";
        let db = db_with(&[("src/a.ts", sources)]);
        assert_eq!(
            declaration_selection_set_of(db.reference(), key("Query", "A")),
            ReaderSelectionSet(BTreeMap::from([(
                "a".intern().to(),
                ReaderSelection {
                    name: key("Query", "a"),
                    arguments: vec![],
                    selection_set: None,
                },
            )]))
            .wrap_some()
            .wrap_ok()
        );
    }
}
