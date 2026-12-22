use std::{
    hash::{Hash, Hasher},
    marker::PhantomData,
};

use intern::InternId;
use prelude::Postfix;

use crate::{DatabaseDyn, DerivedNodeId, ParamId, dependency::NodeKind};

#[derive(Debug)]
pub struct MemoRef<T> {
    pub(crate) derived_node_id: DerivedNodeId,
    phantom: PhantomData<T>,
}

impl<T> Copy for MemoRef<T> {}

impl<T> Clone for MemoRef<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T> PartialEq for MemoRef<T> {
    fn eq(&self, other: &Self) -> bool {
        self.derived_node_id == other.derived_node_id
    }
}

impl<T> Eq for MemoRef<T> {}

impl<T> Hash for MemoRef<T> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.derived_node_id.hash(state);
    }
}

impl<T: 'static> MemoRef<T> {
    pub fn new(derived_node_id: DerivedNodeId) -> Self {
        Self {
            derived_node_id,
            phantom: PhantomData,
        }
    }

    pub fn lookup_tracked<'db>(&self, db: &'db dyn DatabaseDyn) -> &'db T {
        let storage = db.get_storage_dyn();
        let (value, revision) = storage
            .get_derived_node_value_and_revision(self.derived_node_id)
            .expect("Derived node not found. This is indicative of a bug in Pico.");
        storage.register_dependency_in_parent_memoized_fn(
            NodeKind::Derived(self.derived_node_id),
            revision.time_updated,
        );
        value
            .downcast_ref::<T>()
            .expect("Unexpected memoized value type. This is indicative of a bug in Pico.")
    }

    pub fn lookup<'db>(&self, db: &'db dyn DatabaseDyn) -> &'db T {
        let storage = db.get_storage_dyn();
        let (value, _) = storage
            .get_derived_node_value_and_revision(self.derived_node_id)
            .expect("Derived node not found. This is indicative of a bug in Pico.");
        value
            .downcast_ref::<T>()
            .expect("Unexpected memoized value type. This is indicative of a bug in Pico.")
    }
}

impl<T: 'static + Clone> MemoRef<T> {
    pub fn to_owned(&self, db: &dyn DatabaseDyn) -> T {
        self.lookup(db).clone()
    }
}

impl<T: 'static, E: Clone + 'static> MemoRef<Result<T, E>> {
    pub fn try_lookup<'db>(&self, db: &'db dyn DatabaseDyn) -> Result<&'db T, E> {
        self.lookup(db).as_ref().map_err(Clone::clone)
    }

    pub fn try_lookup_tracked<'db>(&self, db: &'db dyn DatabaseDyn) -> Result<&'db T, E> {
        self.lookup_tracked(db).as_ref().map_err(Clone::clone)
    }
}

impl<T> From<MemoRef<T>> for ParamId {
    fn from(val: MemoRef<T>) -> Self {
        let idx: u64 = val.derived_node_id.index().to();
        ParamId::from(idx)
    }
}
