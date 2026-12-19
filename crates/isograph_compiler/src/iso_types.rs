use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName, SelectionName,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{
    ArgumentListError, Declarations, Field, FieldName, Fields, IsoType, Scope, SelectionError,
    TypeKind, ValidatedDeclarations, ValidatedFields, validate_declarations,
};
use isograph_parser::{
    IsoLiteralItem, Selection, SelectionSet, items_that_parsed, written_entity_declaration,
    written_field_declaration, written_selection,
};
use nonempty::NonEmpty;
use pico_macros::memo;
use prelude::Postfix;

use crate::schema::source_iso_literal_items;
use crate::validation::{
    SelectableKey, SelectionSetOnFieldWithoutTargetError, UnknownSelectableError,
    header_unsupported_syntax,
};
use crate::{ClientId, CompilationProfile, IsoLiteralStartIndex, IsographDb, field_declaration};

/// Every `entity`, `struct` and `enum` literal that parsed, in source
/// order, validated.
#[memo]
pub fn iso_declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> IsoDeclarations {
    let mut named = BTreeSet::new();
    let mut sources = Vec::new();
    let mut declarations = Vec::new();
    let mut invalid_names = Vec::new();
    source_iso_literal_items(db, client).for_each(|source_item| match source_item.item {
        IsoLiteralItem::Entity(declaration) => {
            let name = declaration.name.item.0;
            let first = named.insert(name);
            match written_entity_declaration(declaration) {
                Some(written) => {
                    sources.push(LiteralSource {
                        path: source_item.path,
                        literal_start: source_item.literal_start,
                    });
                    declarations.push(written);
                }
                None if first => invalid_names.push(iso_entity_name(name)),
                None => {}
            }
        }
        IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => {}
    });
    IsoDeclarations {
        sources,
        validated: validate_declarations(declarations.as_slice(), invalid_names.as_slice()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoDeclarations {
    /// The literal of each declaration, at the index that `iso_types` uses.
    pub sources: Vec<LiteralSource>,
    pub validated: ValidatedDeclarations,
}

/// Every `field` literal that parsed, in source order, validated against
/// `iso_declarations`. A field whose header did not convert, or holds
/// syntax that Isograph does not check yet, is a field with an error.
#[memo]
pub fn iso_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> IsoFields {
    let mut sources = Vec::new();
    let mut fields = Vec::new();
    let mut invalid_names = Vec::new();
    source_iso_literal_items(db, client).for_each(|source_item| match source_item.item {
        IsoLiteralItem::Selectable(declaration) => {
            let written = match header_unsupported_syntax(declaration).next() {
                Some(_) => None,
                None => written_field_declaration(declaration),
            };
            match written {
                Some(written) => {
                    sources.push(LiteralSource {
                        path: source_item.path,
                        literal_start: source_item.literal_start,
                    });
                    fields.push(written);
                }
                None => invalid_names.push(FieldName(declaration.name.item.0.lookup().to_owned())),
            }
        }
        IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => {}
    });
    IsoFields {
        sources,
        validated: iso_declarations(db, client)
            .validated
            .declarations
            .validate_fields(fields.as_slice(), invalid_names.as_slice()),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoFields {
    /// The literal of each field, at the index that `iso_types` uses.
    pub sources: Vec<LiteralSource>,
    pub validated: ValidatedFields,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LiteralSource {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
}

/// The resolution of each selection of the field's declaration selection
/// set, and each error of its arguments. `None` when the field has no
/// selection set.
#[memo]
pub fn field_selection_checks<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<Option<SelectionChecks>> {
    let declaration = field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    )
    .as_ref()
    .ok_or_else(|| Diagnostic::new(UnknownSelectableError(field).to_string(), None))?;
    let validated = declared_iso_field(db, client, field)?;
    let check = SelectionCheckContext {
        declarations: iso_declarations(db, client)
            .validated
            .declarations
            .reference(),
        fields: iso_fields(db, client).validated.fields.reference(),
        scope: validated.scope(),
    };
    declaration
        .declaration
        .selection_set
        .as_ref()
        .map(|selection_set| {
            check.selection_checks(validated.parent(), selection_set.item.reference())
        })
        .wrap_ok()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The declaration of field `{0}` has an error.")]
pub struct InvalidFieldError(pub SelectableKey);

/// The first selection of each alias of a selection set, by alias, with
/// the field that it resolves to or each error of its resolution. A
/// selection with type arguments, or whose name or arguments did not parse,
/// has no entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionChecks(
    pub BTreeMap<SelectionName, Result<SelectionResolution, NonEmpty<SelectionError>>>,
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionResolution {
    pub field: SelectableKey,
    /// Each error of the selection's arguments against the field's
    /// parameters.
    pub argument_errors: Vec<ArgumentListError>,
    /// `None` when the selection has no selection set. `Err` when it has
    /// one and its field has no `to`.
    pub selection_set: Option<Result<SelectionChecks, SelectionSetOnFieldWithoutTargetError>>,
}

/// The field of the first declaration of `field`. `Err` when no literal
/// declares it or when that declaration has an error.
pub fn declared_iso_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> DiagnosticResult<&Field> {
    let declaration = field_declaration(
        db,
        client,
        EntityNameAndSelectableName {
            parent_entity_name: field.entity,
            selectable_name: field.selectable,
        },
    )
    .as_ref()
    .ok_or_else(|| Diagnostic::new(UnknownSelectableError(field).to_string(), None))?;
    iso_field(
        db,
        client,
        LiteralSource {
            path: declaration.path,
            literal_start: declaration.literal_start,
        },
    )
    .ok_or_else(|| Diagnostic::new(InvalidFieldError(field).to_string(), None))
}

/// The field of the declaration in `source`. `None` when the declaration
/// has an error.
pub fn iso_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
) -> Option<&Field> {
    let fields = iso_fields(db, client);
    let index = fields
        .sources
        .iter()
        .position(|candidate| candidate.dereference() == source)?;
    fields.validated.fields.field(index)
}

/// The key of `field`: the name that its parent is written with, and its
/// name.
pub fn field_key(field: &Field) -> SelectableKey {
    SelectableKey {
        entity: written_name(field.parent()),
        selectable: field.name().0.as_str().intern().to::<SelectableName>(),
    }
}

/// The name that `type_` is written with, without its type arguments.
pub fn written_name(type_: &IsoType) -> EntityName {
    let name = match type_.kind() {
        TypeKind::String => "String",
        TypeKind::Number => "Number",
        TypeKind::Boolean => "Boolean",
        TypeKind::Array(_) => "Array",
        TypeKind::Entity(entity) => entity.name().0.as_str(),
        TypeKind::Parameter(parameter) => parameter.0.as_str(),
    };
    name.intern().to()
}

/// The name of a declaration as `iso_types` names it.
pub fn iso_entity_name(name: EntityName) -> iso_types::EntityName {
    iso_types::EntityName(name.lookup().to_owned())
}

struct SelectionCheckContext<'a> {
    declarations: &'a Declarations,
    fields: &'a Fields,
    scope: Scope,
}

impl SelectionCheckContext<'_> {
    fn selection_checks(&self, record: &IsoType, selection_set: &SelectionSet) -> SelectionChecks {
        SelectionChecks(
            items_that_parsed(selection_set.0.reference())
                .map(|selection| selection.item.reference())
                .filter(|selection| selection.type_arguments.is_none())
                .filter_map(|selection| {
                    let written = written_selection(selection)?;
                    (
                        selection_alias(selection),
                        self.selection_check(record, selection, written),
                    )
                        .wrap_some()
                })
                .fold(BTreeMap::new(), |mut checks, (alias, check)| {
                    checks.entry(alias).or_insert(check);
                    checks
                }),
        )
    }

    fn selection_check(
        &self,
        record: &IsoType,
        selection: &Selection,
        written: iso_types::Selection,
    ) -> Result<SelectionResolution, NonEmpty<SelectionError>> {
        let resolved = self.fields.resolve_selection(
            self.declarations,
            self.scope.reference(),
            record,
            &written,
        )?;
        let field = self
            .fields
            .field(resolved.field)
            .ok_or_else(|| NonEmpty::new(SelectionError::InvalidField(written.field.clone())))?;
        let key = field_key(field);
        SelectionResolution {
            field: key,
            argument_errors: self.declarations.check_arguments(
                self.scope.reference(),
                resolved.parameters.as_slice(),
                written.arguments.as_slice(),
            ),
            selection_set: selection.selection_set.as_ref().map(|nested| {
                match resolved.record.as_ref() {
                    Some(nested_record) => self
                        .selection_checks(nested_record, nested.item.reference())
                        .wrap_ok(),
                    None => SelectionSetOnFieldWithoutTargetError(key).wrap_err(),
                }
            }),
        }
        .wrap_ok()
    }
}

/// The name under which the reader reads the value of `selection`.
pub(crate) fn selection_alias(selection: &Selection) -> SelectionName {
    selection
        .reader_alias
        .as_ref()
        .unwrap_or(selection.name.reference())
        .item
        .0
}
