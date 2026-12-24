use common_lang_types::{DiagnosticResult, EntityName, SelectableName, ValueKeyName};
use intern::string_key::Intern;
use iso_types::{IsoType, ParentKeyKind, match_parent};
use iso_value_check::{ConstructorShape, MemberNames};
use isograph_parser::{RecordKeyDeclaration, TypeAnnotation, items_that_parsed};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::declaration::{constructor_shape, invalid_type};
use crate::resolve_selection::{SelectedField, field_key, field_of_key};
use crate::schema::{declared_entity_type, key_declaration};
use crate::{
    ClientId, CompilationProfile, EntityMember, IsographDb, MemberName, MemberType, SelectableKey,
    entity_names, member_type,
};

/// The records that a selection of a member of a struct reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemberRecords {
    /// The value of the member.
    Value,
    /// Each item of the list that is the value of the member.
    Items,
}

/// The struct `entity` with its own type parameters, like `Edge<T>`. `None`
/// when `entity` is not a struct with the member `name`. `Err` when an error in
/// the declaration of `entity` leaves this open.
#[memo]
fn struct_with_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: SelectableName,
) -> Result<Option<IsoType>, ()> {
    let declared = constructor_shape(db, client, entity)
        .as_ref()
        .map_err(|_| ())?;
    let ConstructorShape::Record(members) = declared.shape.reference() else {
        return None.wrap_ok();
    };
    let key = name.unchecked_conversion::<ValueKeyName>();
    match members {
        MemberNames::Complete(names) if !names.contains_key(key.reference()) => None.wrap_ok(),
        MemberNames::Incomplete(names) if !names.contains_key(key.reference()) => ().wrap_err(),
        MemberNames::Complete(_) | MemberNames::Incomplete(_) => {
            declared_entity_type(entity, declared.type_parameters.as_ref())
                .map(IsoType::Entity)
                .wrap_ok()
        }
    }
}

/// The member `name` of the struct that `record` is, and the types that the
/// type parameters of the struct stand for. `Err` when an error in the
/// declaration of the struct leaves open whether it has the member.
pub(crate) fn selected_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    record: &IsoType,
    name: SelectableName,
) -> Result<Option<SelectedField>, ()> {
    let Some(entity) = record.entity_name() else {
        return None.wrap_ok();
    };
    let parent = struct_with_member(db, client, entity, name).clone_err()?;
    parent
        .as_ref()
        .and_then(|parent| {
            let bindings = match_parent(parent, record)?;
            (field_key(name, parent), bindings).wrap_some()
        })
        .wrap_ok()
}

/// The struct, like `Edge<T>`, with the member that `key` names. `None` when a
/// field has the key.
pub(crate) fn struct_of_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<&IsoType> {
    if field_of_key(db, client, key).is_some() {
        return None;
    }
    let ParentKeyKind::General(entity) = key.parent().kind() else {
        return None;
    };
    struct_with_member(db, client, entity, key.selectable)
        .as_ref()
        .ok()?
        .as_ref()
}

/// The name of the struct with the member that `key` names. `None` when a field
/// has the key.
pub fn member_of_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<EntityName> {
    struct_of_key(db, client, key)?.entity_name()
}

/// `None` for a variant, and for a member of an entity whose declaration has an
/// error.
pub fn key_of_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    member: EntityMember,
) -> Option<SelectableKey> {
    let MemberName::Key(name) = member.member else {
        return None;
    };
    let name = name.unchecked_conversion();
    let parent = struct_with_member(db, client, member.entity, name)
        .as_ref()
        .ok()?
        .as_ref()?;
    field_key(name, parent).wrap_some()
}

/// The structs with a member called `name` that a record of the type `parent`
/// can be.
pub fn overlapping_members<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: &IsoType,
    name: SelectableName,
) -> impl Iterator<Item = EntityName> {
    let entity = parent.entity_name();
    let every_entity = entity
        .is_none()
        .to_option()
        .map(|()| entity_names(db, client));
    entity
        .into_iter()
        .chain(every_entity.into_iter().flatten().copied())
        .filter(move |entity| {
            matches!(
                struct_with_member(db, client, entity.dereference(), name),
                Ok(Some(_))
            )
        })
}

/// The struct with the member that `key` names, and the declaration of that
/// member.
pub(crate) fn declaration_of_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<(EntityName, &RecordKeyDeclaration)> {
    let entity = member_of_key(db, client, key)?;
    let (_, declaration) =
        key_declaration(db, client, entity, key.selectable.unchecked_conversion())?;
    (entity, declaration).wrap_some()
}

/// The type of the records that a selection of a member reads, when `declared`
/// is the type of the member as the struct writes it.
pub(crate) fn records_annotation(declared: &TypeAnnotation) -> Option<&TypeAnnotation> {
    if declared.name.item.0 != array() {
        return declared.wrap_some();
    }
    let list = declared.arguments.as_ref()?.as_ref().ok()?;
    items_that_parsed(list.item.0.reference())
        .next()
        .map(|item| item.item.reference())
}

fn array() -> EntityName {
    "Array".intern().to()
}

/// `None` when the type of the member `name` of the struct `entity` has an
/// error.
pub(crate) fn declared_member_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: SelectableName,
) -> Option<&IsoType> {
    let member = EntityMember {
        entity,
        member: MemberName::Key(name.unchecked_conversion()),
    };
    match member_type(db, client, member) {
        Some((_, MemberType::Key((_, declared)))) => declared.wrap_some(),
        Some((_, MemberType::Variant(_))) | None => None,
    }
}

/// The records that a selection of the member `name` of the struct `entity`
/// reads, and their type.
pub(crate) fn records_of_member<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    name: SelectableName,
) -> DiagnosticResult<(MemberRecords, &IsoType)> {
    let declared = declared_member_type(db, client, entity, name).ok_or_else(invalid_type)?;
    if let IsoType::Entity(entity) = declared
        && entity.name() == array()
        && let [item] = entity.arguments()
    {
        return (MemberRecords::Items, item).wrap_ok();
    }
    (MemberRecords::Value, declared).wrap_ok()
}

/// `None` when `key` does not name a member of a struct. `Err` when the type of
/// the member has an error.
#[memo]
pub fn member_records<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> DiagnosticResult<Option<MemberRecords>> {
    let Some(entity) = member_of_key(db, client, key) else {
        return None.wrap_ok();
    };
    let (records, _) = records_of_member(db, client, entity, key.selectable)?;
    records.wrap_some().wrap_ok()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use intern::string_key::Intern;
    use iso_types::root_type;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{MemberRecords, member_records};
    use crate::resolve_selection::selected_field;
    use crate::test_profile::{CLIENT, db_with, key, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb, field_target};

    static READS: AtomicUsize = AtomicUsize::new(0);

    /// Reads what the plan of `{ term { number } }` reads about the members.
    #[memo]
    fn selected_members<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
    ) -> Option<MemberRecords> {
        READS.fetch_add(1, Ordering::SeqCst);
        let (term, _) = selected_field(db, client, root_type().reference(), "term".intern().to())?;
        let record = field_target(db, client, term).as_ref().ok()?.as_ref()?;
        let (number, _) = selected_field(db, client, record, "number".intern().to())?;
        member_records(db, client, number)
            .as_ref()
            .ok()?
            .dereference()
    }

    #[test]
    fn a_reader_of_a_member_runs_again_only_when_the_struct_loses_it() {
        let mut db = db_with(&[
            ("src/root.ts", "iso(`field Root.term to Term`)"),
            ("src/term.ts", "iso(`struct Term { number: Number }`)"),
        ]);
        for source in [
            "iso(`struct Term { number: Number }`)",
            "iso(`struct Term { number: Number \"\"\"The first is 1.\"\"\" }`)",
            "iso(`struct Term { number: String }`)",
            "iso(`struct Term { start: Number, number: String }`)",
        ] {
            db.insert_disk_file(source_path("src/term.ts"), source.to_owned());
            assert_eq!(
                selected_members(db.reference(), CLIENT),
                &MemberRecords::Value.wrap_some()
            );
            assert_eq!(READS.load(Ordering::SeqCst), 1, "{source}");
        }
        db.insert_disk_file(
            source_path("src/term.ts"),
            "iso(`struct Term { start: Number }`)".to_owned(),
        );
        assert_eq!(selected_members(db.reference(), CLIENT), &None);
        assert_eq!(READS.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn a_member_of_a_list_type_has_one_record_for_each_item() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`struct Terms { all: Array<Array<Number>> }`)",
        )]);
        let all = key("Terms", "all");
        assert_eq!(
            member_records(db.reference(), CLIENT, all),
            &MemberRecords::Items.wrap_some().wrap_ok()
        );
        assert_eq!(
            field_target(db.reference(), CLIENT, all)
                .as_ref()
                .map(|target| target.as_ref().map(ToString::to_string)),
            Ok("Array<Number>".to_owned().wrap_some())
        );
    }
}
