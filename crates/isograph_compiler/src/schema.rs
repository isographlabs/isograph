use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    DefinitionLocation, DescriptionValue, Diagnostic, DiagnosticResult, EntityName, LoadableText,
    RelativePathToSourceFile, SelectableName, VariantName,
};
use intern::string_key::Intern;
use iso_types::{EntityType, IsoType};
use isograph_parser::{
    EntityBody, EntityDeclaration, IsoLiteralItem, MissingBody, RecordKeyDeclaration,
    SelectableDeclaration, VariantDeclaration, canonical_entity_name, canonical_type,
    items_that_parsed,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::{Span, WithSpan};

use crate::declaration::{resolve_wrapper, unknown_entity_message};
use crate::declaration_index::{
    declaration_index, field_names, field_names_in_literals, field_owners,
};
use crate::directive_set::written_description;
use crate::entity_definition::{
    KeySignature, declared_type, entity_definitions, variant_candidate, variant_payload,
    variants_for_entity,
};
use crate::field_declaration::{field_definition, field_function, field_type, selected_type};
use crate::resolve_selection::{
    SelectedField, definitions_of_field, field_key, first_field_parents, selected_field,
};
use crate::selectable_definition::{
    SelectableDefinition, SelectableDefinitionId, SelectableFunction, definitions_in_item,
    written_name,
};
use crate::validation::SelectableKey;
use crate::{
    ClientId, CompilationProfile, FieldOwner, HostLanguage, IsographDb, LiteralId, iso_literal,
    iso_literal_start, parsed_iso_literal,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub parent_entity: EntityName,
    pub key: SelectableKey,
    pub description: Option<DescriptionValue>,
    pub kind: SelectableKind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectableKind {
    Opaque,
    To(Option<EntityName>),
}

impl Selectable {
    pub fn target_entity(&self) -> Option<EntityName> {
        match self.kind {
            SelectableKind::Opaque => None,
            SelectableKind::To(target) => target,
        }
    }
}

pub type LiteralContextOf<TProfile> =
    <<TProfile as CompilationProfile>::HostLanguage as HostLanguage>::LiteralContext;

pub fn name_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: Span,
) -> Option<DefinitionLocation> {
    DefinitionLocation::of_name(literal.path, iso_literal_start(db, literal)?, name).wrap_some()
}

/// The location of each definition of `name`, the first definition first.
pub fn entity_definition_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = DefinitionLocation> {
    entity_definitions(db, client, name)
        .filter_map(|literal| name_location(db, literal.id, literal.item.name.location))
}

/// The location of each definition in a literal, the first one first.
pub fn selectable_definition_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> impl Iterator<Item = DefinitionLocation> {
    definitions_of_field(db, client, key)
        .into_iter()
        .filter_map(|id| match id {
            SelectableDefinitionId::Plugin(_) => None,
            SelectableDefinitionId::Literal(literal) => literal.wrap_some(),
        })
        .flat_map(move |literal| selectable_name_locations(db, literal, key.selectable))
}

/// The locations of `name` where `literal` defines a selectable with this name.
pub(crate) fn selectable_name_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: SelectableName,
) -> impl Iterator<Item = DefinitionLocation> {
    literal_item(db, literal)
        .into_iter()
        .flat_map(|source| definitions_in_item(source.item))
        .filter(move |definition| definition.item.name() == name)
        .filter_map(move |definition| name_location(db, literal, definition.location))
}

/// The definitions of the variant `name` of `entity`, whose variants are those
/// of its first definition.
pub fn variant_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: VariantName,
) -> impl Iterator<Item = DefinitionLocation> {
    let literal = entity_definitions(db, client, entity).next();
    literal.into_iter().flat_map(move |literal| {
        variants(literal.item, name)
            .filter_map(move |variant| name_location(db, literal.id, variant.name.location))
    })
}

pub(crate) fn declared_keys(
    declaration: &EntityDeclaration,
) -> impl Iterator<Item = &RecordKeyDeclaration> {
    declaration
        .body
        .iter()
        .flatten()
        .filter_map(|body| match body.item.reference() {
            EntityBody::Record(record) => record.wrap_some(),
            EntityBody::Wrapper(_) | EntityBody::Enum(_) => None,
        })
        .flat_map(|record| items_that_parsed(record.0.reference()))
        .map(|entry| entry.item.reference())
}

fn variants(
    declaration: &EntityDeclaration,
    name: VariantName,
) -> impl Iterator<Item = &VariantDeclaration> {
    declaration
        .body
        .iter()
        .flatten()
        .filter_map(|body| match body.item.reference() {
            EntityBody::Enum(variants) => variants.wrap_some(),
            EntityBody::Record(_) | EntityBody::Wrapper(_) => None,
        })
        .flat_map(|list| items_that_parsed(list.0.reference()))
        .map(|variant| variant.item.reference())
        .filter(move |variant| variant.name.item.0 == name)
}

/// The variant with the type arguments of `record` in its payload. The payload
/// is as it is written when it has an error.
fn variant_on_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType,
    variant: &VariantCandidate,
) -> CompletionCandidate<VariantName> {
    let candidate = variant.candidate.reference();
    let payload = variant
        .payload
        .and_then(|()| variant_payload(db, client, record, candidate.name).ok());
    CompletionCandidate {
        detail: payload
            .map(|ty| ty.to_string())
            .or_else(|| candidate.detail.clone()),
        ..candidate.clone()
    }
}

/// The enum, the payload and the description of a variant, as the editor shows
/// them. The types have the type arguments of `record`.
pub fn variant_signature<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType,
    name: VariantName,
) -> Option<(String, Option<String>, Option<DescriptionValue>)> {
    let variant = variant_candidate(db, client, record.name(), name).as_ref()?;
    let candidate = variant_on_record(db, client, record, variant);
    (record.to_string(), candidate.detail, candidate.description).wrap_some()
}

pub fn variant_signature_of_declaration(
    parent: &EntityDeclaration,
    variant: &VariantDeclaration,
) -> (String, Option<String>, Option<DescriptionValue>) {
    let payload = variant.payload.as_ref();
    (
        canonical_entity_name(parent),
        payload.and_then(|payload| {
            resolve_wrapper(payload.item.reference(), &|annotation| {
                canonical_type(annotation.item.reference()).wrap_some()
            })
        }),
        written_description(variant.directive_set.as_ref()),
    )
}

pub fn key_signature_of_declaration(
    parent: &EntityDeclaration,
    key: &RecordKeyDeclaration,
) -> KeySignature {
    KeySignature {
        parent: canonical_entity_name(parent),
        type_: canonical_type(key.type_.item.reference()).wrap_some(),
        description: written_description(key.directive_set.as_ref()),
    }
}

/// The key of the member `name` of the struct `entity`, which may not declare
/// it.
pub fn member_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: SelectableName,
) -> SelectableKey {
    declared_type(db, client, entity).as_ref().map_or_else(
        || SelectableKey::bare(entity, name),
        |parent| field_key(name, IsoType::Entity(parent.clone()).reference()),
    )
}

pub(crate) fn unknown_entity_diagnostic(entity: EntityName) -> Diagnostic {
    Diagnostic::new(unknown_entity_message(entity), None)
}

#[memo]
pub fn selectable_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Selectable> {
    field_definition(db, client, key).map(|definition| selectable_of_declaration(key, definition))
}

#[memo]
pub fn selectable_kind<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<SelectableKind> {
    selectable_named(db, client, key)
        .clone_err()
        .map(|selectable| selectable.kind)
}

/// Each text of a top-level `fn`.
#[memo]
pub fn loadable_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<LoadableText> {
    declaration_index(db, client)
        .loadables
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference()))
        .map(|source| loadable_text(source.text))
        .collect()
}

pub fn loadable_text(iso_literal_text: &str) -> LoadableText {
    iso_literal_text
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .intern()
        .to()
}

/// The fields whose function the project writes. Only these have generated
/// files.
#[memo]
pub fn declared_field_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableKey> {
    field_owners(db, client)
        .iter()
        .copied()
        .flat_map(|owner| {
            field_names_in_literals(db, client, owner)
                .iter()
                .copied()
                .flat_map(move |name| {
                    first_field_parents(db, client, owner, name)
                        .map(move |parent| field_key(name, parent))
                })
        })
        .filter(|key| {
            field_function(db, client, key.dereference())
                .as_ref()
                .is_ok_and(|function| *function == SelectableFunction::Attached)
        })
        .collect()
}

#[memo]
pub fn embedded_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, EntityKeyword> {
    entity_names(db, client)
        .iter()
        .filter_map(|name| {
            let embedded = entity_definitions(db, client, name.dereference())
                .find(|literal| literal_context(db, literal.id).is_some())?;
            (name.dereference(), keyword_of_declaration(embedded.item)).wrap_some()
        })
        .collect()
}

#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName> {
    let names = declaration_index(db, client).entities.keys();
    names.copied().collect()
}

pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> DiagnosticResult<Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)>> {
    entity_definitions(db, client, name)
        .next()
        .map(|literal| literal_context(db, literal.id))
        .ok_or_else(|| unknown_entity_diagnostic(name))
}

/// `None` when no host file contains the literal.
pub fn literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)> {
    let source = iso_literal(db, literal).as_ref()?;
    (literal.path, source.context.as_ref()?).wrap_some()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum EntityKeyword {
    Entity,
    Struct,
    Enum,
}

pub fn keyword_of_declaration(declaration: &EntityDeclaration) -> EntityKeyword {
    match declaration.body.as_ref() {
        None => EntityKeyword::Entity,
        Some(Err(MissingBody::Struct)) => EntityKeyword::Struct,
        Some(Err(MissingBody::Enum)) => EntityKeyword::Enum,
        Some(Ok(body)) => match body.item.reference() {
            EntityBody::Wrapper(_) | EntityBody::Record(_) => EntityKeyword::Struct,
            EntityBody::Enum(_) => EntityKeyword::Enum,
        },
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletionCandidate<Name = SelectableName> {
    pub name: Name,
    pub description: Option<DescriptionValue>,
    pub detail: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VariantCandidate {
    pub candidate: CompletionCandidate<VariantName>,
    /// `None` when the variant declares no payload.
    pub payload: Option<()>,
}

/// The variants of the enum of `record`. The payloads have its type arguments.
pub fn variants_for_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &EntityType,
) -> Vec<CompletionCandidate<VariantName>> {
    variants_for_entity(db, client, record.name())
        .iter()
        .map(|variant| variant_on_record(db, client, record, variant))
        .collect()
}

/// The fields that a selection on `record` can name, by name.
pub(crate) fn fields_of_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
) -> impl Iterator<Item = SelectedField> {
    [record.to(), FieldOwner::EveryType]
        .into_iter()
        .flat_map(|owner| field_names(db, client, owner))
        .copied()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter_map(move |name| selected_field(db, client, record, name))
}

#[memo]
pub fn selectables_for_record<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: IsoType,
) -> Vec<CompletionCandidate> {
    fields_of_record(db, client, record.reference())
        .filter_map(|selected| {
            let selectable = selectable_named(db, client, selected.field).as_ref().ok()?;
            let declared = || field_type(db, client, selected.field).clone()?.ok();
            // The declared type when it depends on type arguments that the
            // selection has to write.
            let detail = selected_type(db, client, selected.reference())
                .and_then(Result::ok)
                .or_else(declared)
                .map(|ty| ty.to_string())
                .or_else(|| selectable.target_entity().map(|name| name.to_string()));
            CompletionCandidate {
                name: selected.field.selectable,
                description: selectable.description,
                detail,
            }
            .wrap_some()
        })
        .collect()
}

pub(crate) type EntityLiteral<'db> = SourceIsoLiteralItem<'db, &'db EntityDeclaration>;
pub(crate) type FieldLiteral<'db> = SourceIsoLiteralItem<'db, &'db SelectableDeclaration>;

pub(crate) struct SourceIsoLiteralItem<'db, TItem = &'db IsoLiteralItem> {
    pub id: LiteralId,
    pub text: &'db str,
    pub item: TItem,
}

/// The definition has the location of its name.
pub(crate) type SelectableLiteral<'db> =
    SourceIsoLiteralItem<'db, WithSpan<SelectableDefinition<'db>>>;

impl<'db> SourceIsoLiteralItem<'db> {
    pub(crate) fn entity(self) -> Option<EntityLiteral<'db>> {
        let IsoLiteralItem::Entity(item) = self.item else {
            return None;
        };
        SourceIsoLiteralItem {
            id: self.id,
            text: self.text,
            item,
        }
        .wrap_some()
    }

    pub(crate) fn field(self) -> Option<FieldLiteral<'db>> {
        let IsoLiteralItem::Selectable(item) = self.item else {
            return None;
        };
        SourceIsoLiteralItem {
            id: self.id,
            text: self.text,
            item,
        }
        .wrap_some()
    }

    pub(crate) fn selectable(self, name: SelectableName) -> Option<SelectableLiteral<'db>> {
        SourceIsoLiteralItem {
            id: self.id,
            text: self.text,
            item: definitions_in_item(self.item)
                .find(|definition| definition.item.name() == name)?,
        }
        .wrap_some()
    }
}

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    id: LiteralId,
) -> Option<SourceIsoLiteralItem<'_>> {
    let source = iso_literal(db, id).as_ref()?;
    let parsed = parsed_iso_literal(db, source.iso_literal_text.clone());
    SourceIsoLiteralItem {
        id,
        text: source.iso_literal_text.as_str(),
        item: parsed.declaration()?,
    }
    .wrap_some()
}

fn selectable_of_declaration(
    key: SelectableKey,
    definition: SelectableDefinition<'_>,
) -> Selectable {
    Selectable {
        key,
        parent_entity: definition.parent_name(),
        description: definition.description(),
        kind: selectable_kind_of_declaration(definition),
    }
}

pub(crate) fn selectable_kind_of_declaration(
    definition: SelectableDefinition<'_>,
) -> SelectableKind {
    match definition {
        SelectableDefinition::Field(field) => match field.target_type.as_ref() {
            None => SelectableKind::Opaque,
            Some(target) => {
                SelectableKind::To(target.as_ref().ok().map(|target| target.item.name.item.0))
            }
        },
        SelectableDefinition::Member((_, member)) => {
            SelectableKind::To(member.type_.item.name.item.0.wrap_some())
        }
        SelectableDefinition::Plugin(field) => match field.target {
            None => SelectableKind::Opaque,
            Some(target) => SelectableKind::To(written_name(target).wrap_some()),
        },
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{Diagnostic, DiagnosticResult, EntityName};
    use indexmap::set::Slice;
    use intern::string_key::Intern;
    use iso_types::EntityType;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{
        EntityKeyword, SelectableKind, declared_field_keys, embedded_entity_names,
        entity_definition_locations, loadable_literals, loadable_text,
        selectable_definition_locations, selectable_kind,
    };
    use crate::declaration_index::definitions_of_entity;
    use crate::entity_definition::{id_member, named_type_head, variant_payload};
    use crate::test_profile::{CLIENT, DEMO, DEMO_LOADABLE, db_with, key, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb, entity_body};

    const KINDS: &str = "
        iso(`entity User`)
        iso(`field Root.plain`)
        iso(`field Root.user to User`)
    ";

    fn kind_of(selectable: &str) -> DiagnosticResult<SelectableKind> {
        let db = db_with(&[("src/a.ts", KINDS)]);
        let key = key("Root", selectable);
        selectable_kind(db.reference(), CLIENT, key).clone()
    }

    fn error(message: &str) -> Diagnostic {
        Diagnostic::new(message, None)
    }

    #[test]
    fn the_kind_of_a_field_is_what_follows_its_name() {
        assert_eq!(kind_of("plain"), SelectableKind::Opaque.wrap_ok());
        assert_eq!(
            kind_of("user"),
            SelectableKind::To("User".intern().to::<EntityName>().wrap_some()).wrap_ok()
        );
        assert_eq!(
            kind_of("missing"),
            error("Field `Root.missing` is not defined.").wrap_err()
        );
    }

    #[test]
    fn an_entity_that_no_source_file_defines_is_undefined() {
        for files in [vec![], ("src/a.ts", KINDS).wrap_vec()] {
            let db = db_with(files.reference());
            assert_eq!(
                entity_definition_locations(db.reference(), CLIENT, "Missing".intern().to()).next(),
                None,
                "{files:?}"
            );
        }
    }

    /// The path of the first definition of `name` and the paths of the later
    /// ones.
    fn entity_definition_paths(
        files: &[(&str, &str)],
        name: &str,
    ) -> Option<(String, Vec<String>)> {
        let db = db_with(files);
        let mut paths = entity_definition_locations(db.reference(), CLIENT, name.intern().to())
            .map(|location| location.path.to_string());
        (paths.next()?, paths.collect()).wrap_some()
    }

    #[test]
    fn an_unclosed_standalone_body_preserves_the_next_definition_location() {
        let text = "enum State {\n  Open @description(\"été\")\nstruct Cursor(String)";
        let db = db_with(&[("types.iso", text)]);
        let definition =
            entity_definition_locations(db.reference(), CLIENT, "Cursor".intern().to())
                .next()
                .expect("the file declares Cursor after the unclosed enum");
        assert_eq!(&text[definition.span.0.as_usize_range()], "Cursor");
    }

    #[test]
    fn an_opaque_entity_with_an_unparsed_directive_has_only_the_parse_error() {
        let db = db_with(&[("types.iso", "entity User @")]);
        let errors =
            crate::compiler_errors_in_file(db.reference(), CLIENT, source_path("types.iso"))
                .as_ref()
                .expect("the fixture includes types.iso")
                .as_deref()
                .expect("the file has text");
        let messages = errors.iter().map(|error| error.message).collect::<Vec<_>>();
        assert_eq!(
            messages,
            ["Expected identifier (e.g. 'x' or 'Foo'), found nothing more."]
        );
    }

    #[test]
    fn a_standalone_opaque_entity_reports_its_keyword_and_defines_its_name() {
        let path = source_path("types.iso");
        for (text, name) in [
            ("struct Cursor(String)\nentity User", "User"),
            ("struct Cursor(String)\nentity User @readonly", "User"),
            ("struct Cursor(String)\nentity String", "String"),
        ] {
            let db = db_with(&[("types.iso", text)]);
            let keywords = crate::iso_literal_validation_errors_in_file(
                db.reference(),
                CLIENT,
                path,
            )
            .as_deref()
            .expect("the fixture includes types.iso")
            .iter()
            .filter(|error| {
                error.message
                    == "An opaque entity needs a host type. Declare it in an embedded iso call."
            })
            .map(|error| &text[error.location.0.as_usize_range()])
            .collect::<Vec<_>>();
            assert_eq!(keywords, ["entity"], "{text}");
            let definitions = definitions_of_entity(db.reference(), CLIENT, name.intern().to())
                .iter()
                .filter_map(|definition| definition.literal())
                .filter(|literal| literal.path == path)
                .count();
            assert_eq!(definitions, 1, "{text}");
        }
    }

    #[test]
    fn the_definitions_of_an_entity_in_one_file_are_in_position_order() {
        let text = "iso(`entity User`) iso(`entity User`)";
        let db = db_with(&[("src/a.ts", text)]);
        let definitions = entity_definition_locations(db.reference(), CLIENT, "User".intern().to());
        assert_eq!(
            definitions
                .map(|location| location.span.0.start as usize)
                .collect::<Vec<_>>(),
            vec![
                text.find("User").expect("the test writes User"),
                text.rfind("User").expect("the test writes User"),
            ]
        );
    }

    #[test]
    fn the_definitions_of_an_entity_in_several_files_are_in_path_order() {
        assert_eq!(
            entity_definition_paths(
                &[
                    ("src/c.ts", KINDS),
                    ("src/b.ts", "iso(`entity User`)"),
                    ("src/a.ts", KINDS),
                ],
                "User"
            ),
            (
                "src/a.ts".to_owned(),
                vec!["src/b.ts".to_owned(), "src/c.ts".to_owned()]
            )
                .wrap_some()
        );
    }

    #[test]
    fn a_selectable_that_no_source_file_defines_is_undefined() {
        for files in [vec![], ("src/a.ts", KINDS).wrap_vec()] {
            let db = db_with(files.reference());
            let key = key("Root", "missing");
            assert_eq!(
                selectable_definition_locations(db.reference(), CLIENT, key).next(),
                None,
                "{files:?}"
            );
        }
    }

    #[test]
    fn a_field_with_an_unparsed_target_keeps_its_name() {
        let db = db_with(&[("src/a.ts", "iso(`field Root.a to`)")]);
        let key = key("Root", "a");
        assert_eq!(
            selectable_kind(db.reference(), CLIENT, key),
            SelectableKind::To(None).wrap_ok().reference()
        );
    }

    #[test]
    fn the_first_definition_of_a_selectable_is_the_first_in_path_order() {
        let db = db_with(&[
            ("src/b.ts", "iso(`field Root.plain to Root`)"),
            ("src/a.ts", KINDS),
        ]);
        let key = key("Root", "plain");
        assert_eq!(
            selectable_definition_locations(db.reference(), CLIENT, key)
                .map(|location| location.path.to_string())
                .collect::<Vec<_>>(),
            ["src/a.ts", "src/b.ts"]
        );
        assert_eq!(
            selectable_kind(db.reference(), CLIENT, key),
            SelectableKind::Opaque.wrap_ok().reference()
        );
    }

    #[test]
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_LOADABLE)]);
        let entities = embedded_entity_names(db.reference(), CLIENT);
        for entity in ["President", "Int", "Name"] {
            assert!(
                entities.contains_key(entity.intern().to::<EntityName>().reference()),
                "{entity}"
            );
        }
        let fields = declared_field_keys(db.reference(), CLIENT);
        for field in [key("Root", "HomePage"), key("String", "uppercase")] {
            assert!(fields.contains(field.reference()), "{}", field.selectable);
        }
        assert_eq!(
            loadable_literals(db.reference(), CLIENT),
            &BTreeSet::from([loadable_text("fn() => HomePage")])
        );
    }

    #[test]
    fn the_text_of_a_loadable_has_lf_line_ends() {
        let db = db_with(&[
            ("src/lf.ts", "iso(`\nfn() => HomePage`)"),
            ("src/crlf.ts", "iso(`\r\nfn() => HomePage`)"),
            ("src/cr.ts", "iso(`\rfn() => HomePage`)"),
        ]);
        assert_eq!(
            loadable_literals(db.reference(), CLIENT),
            &BTreeSet::from([loadable_text("\nfn() => HomePage")])
        );
    }

    #[test]
    fn a_literal_written_in_two_files_is_one_name_or_key() {
        let db = db_with(&[
            (
                "src/a.ts",
                "iso(`entity User`) iso(`field User.name`) iso(`field Root.user to User`)",
            ),
            (
                "src/b.ts",
                "iso(`entity User`) iso(`field Root.user to User`)",
            ),
        ]);
        assert_eq!(
            embedded_entity_names(db.reference(), CLIENT),
            &BTreeMap::from([("User".intern().to::<EntityName>(), EntityKeyword::Entity)])
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::from([key("Root", "user"), key("User", "name")])
        );
    }

    #[test]
    fn the_keyword_of_an_embedded_entity_is_not_the_one_of_an_earlier_iso_file() {
        let db = db_with(&[
            ("src/a.iso", "struct User(Number)"),
            ("src/b.ts", "iso(`entity User`)"),
        ]);
        assert_eq!(
            embedded_entity_names(db.reference(), CLIENT),
            &BTreeMap::from([("User".intern().to::<EntityName>(), EntityKeyword::Entity)])
        );
    }

    #[test]
    fn an_empty_project_has_three_empty_sets() {
        let db = db_with(&[]);
        assert_eq!(
            embedded_entity_names(db.reference(), CLIENT),
            &BTreeMap::new()
        );
        assert_eq!(
            declared_field_keys(db.reference(), CLIENT),
            &BTreeSet::new()
        );
        assert_eq!(loadable_literals(db.reference(), CLIENT), &BTreeSet::new());
    }

    static TYPE_READS: AtomicUsize = AtomicUsize::new(0);
    static VARIANT_READS: AtomicUsize = AtomicUsize::new(0);
    static PAYLOAD_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn names_type<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> bool {
        TYPE_READS.fetch_add(1, Ordering::SeqCst);
        named_type_head(db, client, name).is_some()
    }

    #[memo]
    fn names_variants<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> bool {
        VARIANT_READS.fetch_add(1, Ordering::SeqCst);
        entity_body(db, client, name).is_some()
    }

    #[memo]
    fn has_payload<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> bool {
        PAYLOAD_READS.fetch_add(1, Ordering::SeqCst);
        let record = EntityType::declared(name, Slice::new());
        variant_payload(db, client, record.reference(), "Guest".intern().to()).is_ok()
    }

    #[test]
    fn a_reader_of_an_entity_runs_again_only_after_a_change_of_what_it_reads() {
        let name = "User".intern().to::<EntityName>();
        let mut db = db_with(&[]);
        for (text, expected) in [
            ("enum User { Guest(String) }", [1, 1, 1]),
            (
                "enum User @description(\"Someone.\") { Guest(String) }",
                [1, 1, 1],
            ),
            ("enum User { Guest(Number) }", [1, 1, 2]),
            ("enum User { Guest(Number), Member }", [1, 2, 2]),
            ("enum User<T> { Guest(Number), Member }", [2, 2, 3]),
        ] {
            db.insert_disk_file(source_path("src/a.iso"), text.to_owned());
            names_type(db.reference(), CLIENT, name);
            names_variants(db.reference(), CLIENT, name);
            has_payload(db.reference(), CLIENT, name);
            let runs = [
                TYPE_READS.reference(),
                VARIANT_READS.reference(),
                PAYLOAD_READS.reference(),
            ]
            .map(|reads| reads.load(Ordering::SeqCst));
            assert_eq!(runs, expected, "{text}");
        }
    }

    static ENTITY_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn entity_exists<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: EntityName,
    ) -> bool {
        ENTITY_READS.fetch_add(1, Ordering::SeqCst);
        entity_body(db, client, name).is_some()
    }

    #[test]
    fn a_reader_of_an_entity_does_not_run_after_its_literal_moves() {
        let name = "User".intern().to::<EntityName>();
        let mut db = db_with(&[("src/a.ts", "iso(`entity User`)")]);
        entity_exists(db.reference(), CLIENT, name);
        db.insert_disk_file(source_path("src/a.ts"), "\niso(`entity User`)".to_owned());
        entity_exists(db.reference(), CLIENT, name);
        assert_eq!(ENTITY_READS.load(Ordering::SeqCst), 1);
    }

    static ID_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn has_id<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        entity: EntityName,
    ) -> bool {
        ID_READS.fetch_add(1, Ordering::SeqCst);
        matches!(id_member(db, client, entity), Ok(Some(_)))
    }

    #[test]
    fn a_reader_of_the_id_does_not_run_after_another_key_changes() {
        let user = "User".intern().to::<EntityName>();
        let mut db = db_with(&[(
            "src/a.ts",
            "iso(`struct User { id: Number @id, age: Number }`)",
        )]);
        assert!(has_id(db.reference(), CLIENT, user));
        db.insert_disk_file(
            source_path("src/a.ts"),
            "iso(`struct User { id: Number @id, name: String }`)".to_owned(),
        );
        assert!(has_id(db.reference(), CLIENT, user));
        assert_eq!(ID_READS.load(Ordering::SeqCst), 1);
    }
}
