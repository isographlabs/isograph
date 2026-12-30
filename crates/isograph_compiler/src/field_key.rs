use std::cmp::Ordering;

use common_lang_types::{EntityName, SelectableName};
use intern::InternId;
use iso_types::{IsoType, ParentKey, ParentKeyId, parent_key};
use isograph_parser::{SelectableDeclaration, canonical_type};
use prelude::Postfix;
use serde::{Serialize, Serializer};

use crate::field_declaration::field_parent;
use crate::{ClientId, CompilationProfile, IsographDb};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize)]
pub struct SelectableKey {
    #[serde(serialize_with = "serialize_parent")]
    parent: ParentKeyId,
    pub selectable: SelectableName,
}

/// Serializes the parent, not its number, which can differ between two runs.
#[expect(
    clippy::trivially_copy_pass_by_ref,
    reason = "serde passes a reference to the field"
)]
fn serialize_parent<S: Serializer>(parent: &ParentKeyId, serializer: S) -> Result<S::Ok, S::Error> {
    parent.get().serialize(serializer)
}

pub(crate) fn field_key(selectable: SelectableName, parent: &IsoType) -> SelectableKey {
    SelectableKey {
        parent: ParentKeyId::intern(parent_key(parent)),
        selectable,
    }
}

/// The parent and the name of a field as a definition writes them, like
/// `Edge<T>.node`.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub struct WrittenFieldName(String);

impl From<&SelectableDeclaration> for WrittenFieldName {
    fn from(declaration: &SelectableDeclaration) -> Self {
        let parent = canonical_type(declaration.parent_type.item.reference());
        Self(format!("{parent}.{}", declaration.name.item.0))
    }
}

/// The name that the first definition of `field` writes. The name of a field
/// that nothing defines has no type arguments.
pub fn written_field_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> WrittenFieldName {
    let name = field.selectable;
    WrittenFieldName(match field_parent(db, client, field) {
        Ok(parent) => format!("{parent}.{name}"),
        Err(_) => format!("{}.{name}", field.entity()),
    })
}

/// The name of `selected` in an error of `declaration`, which declares `field`.
/// A second declaration of a field can write other type parameters than the
/// first.
pub(crate) fn field_name_in_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    declaration: &SelectableDeclaration,
    selected: SelectableKey,
) -> WrittenFieldName {
    if selected == field {
        declaration.to()
    } else {
        written_field_name(db, client, selected)
    }
}

impl SelectableKey {
    pub fn entity(self) -> FieldOwner {
        match self.parent() {
            ParentKey::Entity(entity) => FieldOwner::Entity(entity.name()),
            ParentKey::Position(_) => FieldOwner::EveryType,
        }
    }

    pub fn parent(self) -> &'static ParentKey {
        self.parent.get()
    }

    pub fn bare(entity: EntityName, selectable: SelectableName) -> Self {
        Self {
            parent: ParentKeyId::intern(ParentKey::bare(entity)),
            selectable,
        }
    }
}

impl Ord for SelectableKey {
    fn cmp(&self, other: &Self) -> Ordering {
        self.entity()
            .cmp(other.entity().reference())
            .then_with(|| self.selectable.cmp(other.selectable.reference()))
            .then_with(|| self.parent().cmp(other.parent()))
    }
}

impl PartialOrd for SelectableKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum FieldOwner {
    #[display("{_0}")]
    Entity(EntityName),
    #[display("every_type")]
    EveryType,
}

impl From<&IsoType> for FieldOwner {
    fn from(parent: &IsoType) -> Self {
        match parent {
            IsoType::Entity(entity) => Self::Entity(entity.name()),
            IsoType::Parameter(_) => Self::EveryType,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use pico_macros::memo;
    use prelude::Postfix;

    use super::{SelectableKey, written_field_name};
    use crate::test_profile::{CLIENT, db_with, key, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb};

    static NAME_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn name_text<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
    ) -> String {
        NAME_READS.fetch_add(1, Ordering::SeqCst);
        written_field_name(db, client, field).to_string()
    }

    #[test]
    fn only_an_edit_of_the_name_looks_it_up_again() {
        let mut db = db_with(&[("src/a.ts", "iso(`field Root.a { }`)")]);
        let field = key("Root", "a");
        assert_eq!(name_text(db.reference(), CLIENT, field), "Root.a");
        for (path, contents) in [
            ("src/a.ts", "iso(`field Root.a { b }`)"),
            ("src/b.ts", "iso(`field String.a`)"),
        ] {
            db.insert_disk_file(source_path(path), contents.to_owned());
            assert_eq!(name_text(db.reference(), CLIENT, field), "Root.a");
            assert_eq!(NAME_READS.load(Ordering::SeqCst), 1, "{contents}");
        }
    }
}
