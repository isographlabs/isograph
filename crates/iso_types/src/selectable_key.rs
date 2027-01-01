use std::cmp::Ordering;

use intern::InternId;
use prelude::Postfix;

use crate::{
    EntityName, FieldType, IsoType, ParentKey, ParentKeyId, SelectableName, parent_key, record_key,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SelectableKey {
    parent: ParentKeyId,
    pub selectable: SelectableName,
}

pub fn field_key(selectable: SelectableName, parent: &IsoType) -> SelectableKey {
    SelectableKey {
        parent: ParentKeyId::intern(parent_key(parent)),
        selectable,
    }
}

/// The key of the field on the most specific parent that matches `record`.
pub fn field_key_on_record(selectable: SelectableName, record: &FieldType) -> SelectableKey {
    SelectableKey {
        parent: ParentKeyId::intern(record_key(record)),
        selectable,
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

#[expect(clippy::non_canonical_partial_ord_impl)]
impl PartialOrd for SelectableKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.cmp(other).wrap_some()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum FieldOwner {
    #[display("{_0}")]
    Entity(EntityName),
    #[display("every_type")]
    EveryType,
}

impl FieldOwner {
    /// `None` for a `_`, because no field is on a `_`.
    pub fn of_record(record: &FieldType) -> Option<Self> {
        match record {
            FieldType::Entity(entity) => Self::Entity(entity.name()).wrap_some(),
            FieldType::Parameter(_) => Self::EveryType.wrap_some(),
            FieldType::Opaque(_) => None,
        }
    }
}

impl From<&IsoType> for FieldOwner {
    fn from(parent: &IsoType) -> Self {
        match parent {
            IsoType::Entity(entity) => Self::Entity(entity.name()),
            IsoType::Parameter(_) => Self::EveryType,
        }
    }
}
