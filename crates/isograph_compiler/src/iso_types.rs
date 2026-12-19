use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    CanonicalTypeArguments, Diagnostic, DiagnosticResult, EntityName, RelativePathToSourceFile,
    SelectableName, SelectionName,
};
use intern::Lookup;
use intern::string_key::Intern;
use iso_types::{
    ArgumentListError, Declarations, Field, FieldName, Fields, IsoType, ParentKey, ParentKeyKind,
    ResolvedSelection, Scope, SelectionError, TypeError, TypeKind, ValidatedDeclarations,
    ValidatedFields, validate_declarations,
};
use isograph_parser::{
    EntrypointDeclaration, IsoLiteralItem, SelectableDeclaration, Selection, SelectionSet,
    items_that_parsed, written_entity_declaration, written_entrypoint, written_field_declaration,
    written_selection,
};
use nonempty::NonEmpty;
use pico_macros::memo;
use prelude::Postfix;

use crate::schema::source_iso_literal_items;
use crate::validation::{
    FieldOwner, ParentPattern, SelectableKey, SelectionSetOnFieldWithoutTargetError,
    UnknownSelectableError,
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
/// `iso_declarations`. A field whose header did not convert is a field with
/// an error.
#[memo]
pub fn iso_fields<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> IsoFields {
    let mut sources = Vec::new();
    let mut fields = Vec::new();
    let mut invalid_names = Vec::new();
    source_iso_literal_items(db, client).for_each(|source_item| match source_item.item {
        IsoLiteralItem::Selectable(declaration) => match written_field_declaration(declaration) {
            Some(written) => {
                sources.push(LiteralSource {
                    path: source_item.path,
                    literal_start: source_item.literal_start,
                });
                fields.push(written);
            }
            None => invalid_names.push(FieldName(declaration.name.item.0.lookup().to_owned())),
        },
        IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => {}
    });
    let validated = iso_declarations(db, client)
        .validated
        .declarations
        .validate_fields(fields.as_slice(), invalid_names.as_slice());
    let keys = (0..fields.len())
        .filter_map(|index| {
            validated
                .fields
                .field(index)
                .map(|field| (field_key(field), index))
        })
        .collect();
    IsoFields {
        sources,
        validated,
        keys,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoFields {
    /// The literal of each field, at the index that `iso_types` uses.
    pub sources: Vec<LiteralSource>,
    pub validated: ValidatedFields,
    /// The index of each field without an error, by its key.
    pub keys: BTreeMap<SelectableKey, usize>,
}

/// The literal that declares the field of `key`.
pub(crate) fn field_source<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<LiteralSource> {
    let fields = iso_fields(db, client);
    fields
        .sources
        .get(fields.keys.get(key.reference())?.dereference())
        .copied()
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
    let declaration = field_declaration(db, client, field)
        .as_ref()
        .ok_or_else(|| Diagnostic::new(UnknownSelectableError(field).to_string(), None))?;
    let validated = declared_iso_field(db, client, field)?;
    selection_checks_of(db, client, validated, declaration.declaration.reference()).wrap_ok()
}

/// The field of `declaration`, a field declaration in any literal, validated
/// alone against `iso_declarations`. `None` when its header does not
/// resolve.
fn declaration_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
) -> Option<Field> {
    iso_declarations(db, client)
        .validated
        .declarations
        .validate_fields(
            written_field_declaration(declaration)?
                .wrap_vec()
                .as_slice(),
            &[],
        )
        .fields
        .field(0)
        .cloned()
}

/// The selection checks of the selection set of `declaration`, with the
/// field that `declaration_field` validates. `None` when that field does not
/// exist or the declaration has no selection set.
pub(crate) fn declaration_selection_checks<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
) -> Option<SelectionChecks> {
    selection_checks_of(
        db,
        client,
        declaration_field(db, client, declaration)?.reference(),
        declaration,
    )
}

/// Calls `visit` with the first selection of each alias of `selection_set`,
/// at any depth, that `checks`, the selection checks of `selection_set`,
/// resolve, and with its resolution.
pub(crate) fn for_each_resolved_selection<'a>(
    checks: &'a SelectionChecks,
    selection_set: &'a SelectionSet,
    visit: &mut impl FnMut(&'a Selection, &'a SelectionResolution),
) {
    let mut seen = BTreeSet::new();
    items_that_parsed(selection_set.0.reference())
        .map(|selection| selection.item.reference())
        .filter(|selection| seen.insert(selection_alias(selection)))
        .for_each(|selection| {
            let Some(Ok(resolution)) = checks.0.get(selection_alias(selection).reference()) else {
                return;
            };
            visit(selection, resolution);
            if let (Some(nested), Some(Ok(nested_checks))) = (
                selection.selection_set.as_ref(),
                resolution.selection_set.as_ref(),
            ) {
                for_each_resolved_selection(nested_checks, nested.item.reference(), visit);
            }
        });
}

fn selection_checks_of<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: &Field,
    declaration: &SelectableDeclaration,
) -> Option<SelectionChecks> {
    let check = SelectionCheckContext {
        declarations: iso_declarations(db, client)
            .validated
            .declarations
            .reference(),
        fields: iso_fields(db, client).validated.fields.reference(),
        scope: field.scope(),
    };
    declaration
        .selection_set
        .as_ref()
        .map(|selection_set| check.selection_checks(field.parent(), selection_set.item.reference()))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("The declaration of field `{0}` has an error.")]
pub struct InvalidFieldError(pub SelectableKey);

/// The first selection of each alias of a selection set, by alias, with
/// the field that it resolves to or each error of its resolution. A
/// selection whose name, type arguments or arguments did not parse has no
/// entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionChecks(
    pub BTreeMap<SelectionName, Result<SelectionResolution, NonEmpty<SelectionError>>>,
);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectionResolution {
    pub field: SelectableKey,
    pub resolved: ResolvedSelection,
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
    let fields = iso_fields(db, client);
    let index = fields
        .keys
        .get(field.reference())
        .ok_or_else(|| Diagnostic::new(UnknownSelectableError(field).to_string(), None))?;
    fields
        .validated
        .fields
        .field(index.dereference())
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

/// The key of `field`, from `Field::parent_key`.
pub fn field_key(field: &Field) -> SelectableKey {
    let (entity, parent) = match field.parent_key().kind() {
        ParentKeyKind::EveryType => (FieldOwner::EveryType, ParentPattern::General),
        ParentKeyKind::General(name) => (
            FieldOwner::Entity(name.intern().to()),
            ParentPattern::General,
        ),
        ParentKeyKind::Specific(specific) => (
            FieldOwner::Entity(specific.name.intern().to()),
            ParentPattern::Specific(canonical_type_arguments(specific.arguments)),
        ),
    };
    SelectableKey {
        entity,
        selectable: field.name().0.as_str().intern().to::<SelectableName>(),
        parent,
    }
}

/// Each of `arguments` as `$` and its name, then its own arguments, where a
/// parent type parameter is named `$` and its position: `$Cursor` for
/// `Option<Cursor>` and `$$0$$0` for `Result<T, T>`.
fn canonical_type_arguments(arguments: &[ParentKey]) -> CanonicalTypeArguments {
    arguments
        .iter()
        .fold(String::new(), push_canonical_type)
        .intern()
        .to()
}

fn push_canonical_type(mut text: String, type_: &ParentKey) -> String {
    text.push('$');
    let arguments = match type_ {
        ParentKey::String => {
            text.push_str("String");
            [].as_slice()
        }
        ParentKey::Number => {
            text.push_str("Number");
            [].as_slice()
        }
        ParentKey::Boolean => {
            text.push_str("Boolean");
            [].as_slice()
        }
        ParentKey::Array(item) => {
            text.push_str("Array");
            std::slice::from_ref(item.as_ref())
        }
        ParentKey::Entity(entity) => {
            text.push_str(entity.name.0.as_str());
            entity.arguments.as_slice()
        }
        ParentKey::Position(position) => {
            text.push('$');
            text.push_str(position.to_string().as_str());
            [].as_slice()
        }
    };
    arguments.iter().fold(text, push_canonical_type)
}

/// The owner of the fields on a record of type `type_`: its outermost name,
/// or `$any` for a type parameter.
pub fn record_owner(type_: &IsoType) -> FieldOwner {
    match type_.kind() {
        TypeKind::Parameter(_) => FieldOwner::EveryType,
        TypeKind::String
        | TypeKind::Number
        | TypeKind::Boolean
        | TypeKind::Array(_)
        | TypeKind::Entity(_) => FieldOwner::Entity(written_name(type_)),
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
            resolved,
        }
        .wrap_ok()
    }
}

/// An entrypoint: its record type, the field that it names on that type,
/// and the type arguments of that field, those of the parent type
/// parameters and then its own, as `ResolvedSelection::type_arguments`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EntrypointKey {
    pub record: IsoType,
    pub field: SelectableKey,
    pub type_arguments: Vec<IsoType>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EntrypointError {
    /// The record type does not resolve.
    Record(NonEmpty<TypeError>),
    /// The field does not resolve on the record type.
    Selection(NonEmpty<SelectionError>),
}

/// The entrypoint that `declaration` declares, resolved with
/// `Declarations::resolve_type` and `Fields::resolve_selection`. `None` when
/// its header has a parse error.
pub(crate) fn entrypoint_resolution<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntrypointDeclaration,
) -> Option<Result<EntrypointKey, EntrypointError>> {
    let (written_record, selection) = written_entrypoint(declaration)?;
    let declarations = iso_declarations(db, client)
        .validated
        .declarations
        .reference();
    let fields = iso_fields(db, client).validated.fields.reference();
    let scope = Scope::default();
    let resolve = || {
        let record = declarations
            .resolve_type(scope.reference(), written_record.reference())
            .map_err(EntrypointError::Record)?;
        let resolved = fields
            .resolve_selection(
                declarations,
                scope.reference(),
                record.reference(),
                &selection,
            )
            .map_err(EntrypointError::Selection)?;
        let field = fields.field(resolved.field).ok_or_else(|| {
            EntrypointError::Selection(NonEmpty::new(SelectionError::InvalidField(
                selection.field.clone(),
            )))
        })?;
        EntrypointKey {
            record,
            field: field_key(field),
            type_arguments: resolved.type_arguments,
        }
        .wrap_ok()
    };
    resolve().wrap_some()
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
