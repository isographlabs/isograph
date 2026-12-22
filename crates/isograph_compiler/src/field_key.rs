use std::cmp::Ordering;

use common_lang_types::{EntityName, SelectableName};
use intern::InternId;
use iso_types::{IsoType, ParentKey, ParentKeyId, parent_key};
use prelude::Postfix;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, derive_more::Display)]
#[display("{}.{}", self.parent(), selectable)]
pub struct SelectableKey {
    parent: ParentKeyId,
    pub selectable: SelectableName,
}

pub(crate) fn field_key(selectable: SelectableName, parent: &IsoType) -> SelectableKey {
    SelectableKey {
        parent: ParentKeyId::intern(parent_key(parent)),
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

impl PartialOrd for SelectableKey {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, derive_more::Display)]
pub enum FieldOwner {
    #[display("{_0}")]
    Entity(EntityName),
    #[display("$any")]
    EveryType,
}

impl FieldOwner {
    pub fn of(ty: &IsoType) -> Self {
        match ty {
            IsoType::Entity(entity) => Self::Entity(entity.name()),
            IsoType::Parameter(_) => Self::EveryType,
        }
    }
}
