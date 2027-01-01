use std::{any::Any, borrow::Cow, collections::HashMap, hash::Hash, num::NonZeroUsize};

use crate::{
    InnerFn, MemoRef, Singleton,
    dependency::{Dependency, DependencyStack, NodeKind},
    dyn_eq::DynEq,
    epoch::Epoch,
    index::Index,
    interned_ids::{Key, ParamId},
    macro_fns::{hash, init_param_vec},
    source::{Source, SourceId, SourceNode},
};
use boxcar::Vec as BoxcarVec;
use dashmap::{DashMap, Entry};
use lru::LruCache;
use prelude::Postfix;

use crate::derived_node::{DerivedNode, DerivedNodeId, DerivedNodeRevision};

pub trait DatabaseDyn {
    fn get_storage_dyn(&self) -> &dyn StorageDyn;
}
pub trait Database: DatabaseDyn + Sized {
    fn get_storage(&self) -> &Storage<Self>;
    fn get<T: 'static>(&self, id: SourceId<T>) -> &T;
    /// Records a dependency on this source ID even when the source is absent.
    fn try_get<T: 'static>(&self, id: SourceId<T>) -> Option<&T> {
        self.get_storage().try_get(id)
    }
    /// Because `T` is a `Singleton`, unlike `get` this does not require `id: SourceId<T>`
    fn get_singleton<T: 'static + Singleton>(&self) -> Option<&T>;
    fn intern_value<T: Clone + Hash + DynEq + 'static>(&self, value: T) -> MemoRef<T>;
    /// The database clones the borrowed value only on first insertion.
    fn intern_ref<T: Clone + Hash + DynEq + 'static>(&self, value: &T) -> MemoRef<T>;
    fn set<T: Source + DynEq>(&mut self, source: T) -> SourceId<T>;
    fn remove<T>(&mut self, id: SourceId<T>);
    fn remove_singleton<T: Singleton + 'static>(&mut self);
    fn run_garbage_collection(&mut self);
}

pub trait StorageDyn {
    fn get_derived_node_value_and_revision(
        &self,
        id: DerivedNodeId,
    ) -> Option<(&dyn Any, DerivedNodeRevision)>;

    fn register_dependency_in_parent_memoized_fn(&self, node: NodeKind, time_updated: Epoch);
}

#[derive(Debug)]
pub struct Storage<Db: Database> {
    pub(crate) dependency_stack: DependencyStack,
    pub(crate) internal: InternalStorage<Db>,
    pub(crate) top_level_calls: BoxcarVec<DerivedNodeId>,
    pub(crate) top_level_call_lru_cache: LruCache<DerivedNodeId, ()>,
    pub(crate) retained_calls: DashMap<DerivedNodeId, usize>,
}

impl<Db: Database> StorageDyn for Storage<Db> {
    fn get_derived_node_value_and_revision(
        &self,
        id: DerivedNodeId,
    ) -> Option<(&dyn Any, DerivedNodeRevision)> {
        self.internal
            .get_derived_node_and_revision(id)
            .map(|(node, revision)| (node.value.as_ref().as_any(), revision))
    }

    fn register_dependency_in_parent_memoized_fn(&self, node: NodeKind, time_updated: Epoch) {
        Storage::register_dependency_in_parent_memoized_fn(self, node, time_updated);
    }
}

#[derive(Debug)]
pub(crate) struct InternalStorage<Db: Database> {
    pub(crate) param_id_to_index: DashMap<ParamId, Index<ParamId>>,
    pub(crate) derived_node_id_to_revision: DashMap<DerivedNodeId, DerivedNodeRevision>,

    pub(crate) derived_nodes: BoxcarVec<DerivedNode<Db>>,
    pub(crate) derived_node_dependencies: BoxcarVec<Vec<Dependency>>,
    pub(crate) source_nodes: HashMap<Key, SourceNode>,
    pub(crate) params: BoxcarVec<Box<dyn Any>>,
    pub(crate) current_epoch: Epoch,
}

static DEFAULT_CAPACITY: usize = 10_000;

impl<Db: Database> Storage<Db> {
    pub fn new() -> Self {
        Storage::new_with_capacity(DEFAULT_CAPACITY.try_into().unwrap())
    }

    pub fn new_with_capacity(capacity: NonZeroUsize) -> Self {
        Self {
            dependency_stack: DependencyStack::new(),
            internal: InternalStorage {
                param_id_to_index: DashMap::new(),
                derived_node_id_to_revision: DashMap::new(),
                source_nodes: HashMap::new(),

                derived_nodes: BoxcarVec::new(),
                derived_node_dependencies: BoxcarVec::new(),
                params: BoxcarVec::new(),

                current_epoch: Epoch::new(),
            },
            top_level_calls: BoxcarVec::new(),
            top_level_call_lru_cache: LruCache::new(capacity),
            retained_calls: DashMap::new(),
        }
    }

    pub(crate) fn register_dependency_in_parent_memoized_fn(
        &self,
        node: NodeKind,
        time_updated: Epoch,
    ) {
        self.dependency_stack.push_if_not_empty(
            Dependency {
                node_to: node,
                time_verified_or_updated: self.internal.current_epoch,
            },
            time_updated,
        );
    }

    pub fn get<T: 'static>(&self, id: SourceId<T>) -> &T {
        self.try_get(id).expect(
            "Source node not found in database. SourceId should not be used after the corresponding source node is removed.",
        )
    }

    pub fn get_singleton<T: 'static + Singleton>(&self) -> Option<&T> {
        self.try_get(T::get_singleton_key().to())
    }

    pub fn try_get<T: 'static>(&self, id: SourceId<T>) -> Option<&T> {
        let key = id.key;
        let (value, time_updated) = self.internal.source_value_and_epoch(key);
        self.register_dependency_in_parent_memoized_fn(NodeKind::Source(key), time_updated);
        value.map(|value| {
            value
                .as_any()
                .downcast_ref::<T>()
                .expect("unexpected struct type. This is indicative of a bug in Pico.")
        })
    }

    /// As long as a memoized function is not currently being invoked
    /// modify the database by setting a source
    /// Increment the current epoch if it is a new and different item
    pub fn set<T: Source + DynEq>(&mut self, source: T) -> SourceId<T> {
        self.assert_empty_dependency_stack();
        let source_id = SourceId::new(&source);
        self.internal.set_source(source, source_id);
        source_id
    }

    pub fn remove<T>(&mut self, id: SourceId<T>) {
        self.assert_empty_dependency_stack();
        self.internal.remove_source(id);
    }

    pub fn remove_singleton<T: Singleton + 'static>(&mut self) {
        self.assert_empty_dependency_stack();
        self.internal
            .remove_source::<T>(T::get_singleton_key().to());
    }

    pub fn run_garbage_collection(&mut self) {
        self.assert_empty_dependency_stack();

        let top_level_function_calls = std::mem::take(&mut self.top_level_calls);

        for derived_node_id in top_level_function_calls {
            self.top_level_call_lru_cache.put(derived_node_id, ());
        }

        // Retain the queries in the LRU cache and the queries that are permanently retained,
        // and everything reachable from them.
        //
        // If we have a functon f(input) -> X, then input changed values, and f(input) -> Y,
        // then the X node is inaccessible and will be garbage collected.
        let retained_derived_node_ids = self
            .top_level_call_lru_cache
            .iter()
            .map(|(k, _v)| *k)
            .chain(self.retained_calls.iter().map(|ref_multi| *ref_multi.key()));

        self.internal
            .run_garbage_collection(retained_derived_node_ids);
    }

    fn assert_empty_dependency_stack(&self) {
        assert!(
            self.dependency_stack.is_empty(),
            "Cannot modify database while a memoized function is being invoked."
        );
    }
}

impl<Db: Database> InternalStorage<Db> {
    pub(crate) fn get_param(&self, param_id: ParamId) -> Option<&Box<dyn Any>> {
        let index = self.param_id_to_index.get(&param_id)?;
        self.params
            .get(index.idx)
            .expect("indexes should always be valid. This is indicative of a bug in Pico.")
            .wrap_some()
    }

    pub(crate) fn get_derived_node(
        &self,
        derived_node_id: DerivedNodeId,
    ) -> Option<&DerivedNode<Db>> {
        self.get_derived_node_and_revision(derived_node_id)
            .map(|(node, _)| node)
    }

    pub(crate) fn get_derived_node_from_derived_node_revision(
        &self,
        revision: &DerivedNodeRevision,
    ) -> &DerivedNode<Db> {
        self.derived_nodes
            .get(revision.node_index.idx)
            .expect("Indexes should always be valid. This is indicative of a bug in Pico.")
    }

    pub(crate) fn get_derived_node_and_revision(
        &self,
        derived_node_id: DerivedNodeId,
    ) -> Option<(&DerivedNode<Db>, DerivedNodeRevision)> {
        let revision = *self.derived_node_id_to_revision.get(&derived_node_id)?;

        let node = self.get_derived_node_from_derived_node_revision(&revision);

        (node, revision).wrap_some()
    }

    pub(crate) fn get_dependencies(
        &self,
        derived_node_id: DerivedNodeId,
    ) -> Option<&Vec<Dependency>> {
        let revision = *self.derived_node_id_to_revision.get(&derived_node_id)?;
        self.derived_node_dependencies
            .get(revision.dependency_index.idx)
    }

    pub(crate) fn insert_dependencies(&self, dependencies: Vec<Dependency>) -> Index<Dependency> {
        Index::new(self.derived_node_dependencies.push(dependencies))
    }

    pub(crate) fn node_verified_in_current_epoch(&self, derived_node_id: DerivedNodeId) -> bool {
        self.derived_node_id_to_revision
            .get(&derived_node_id)
            .map(|rev| rev.time_verified == self.current_epoch)
            .unwrap()
    }

    pub(crate) fn verify_derived_node(&self, derived_node_id: DerivedNodeId) {
        let mut rev = self
            .derived_node_id_to_revision
            .get_mut(&derived_node_id)
            .unwrap();
        rev.time_verified = self.current_epoch;
    }

    pub(crate) fn get_derived_node_revision(
        &self,
        derived_node_id: DerivedNodeId,
    ) -> Option<DerivedNodeRevision> {
        self.derived_node_id_to_revision
            .get(&derived_node_id)
            .map(|rev| *rev)
    }

    pub(crate) fn insert_derived_node_revision(
        &self,
        derived_node_id: DerivedNodeId,
        time_updated: Epoch,
        time_verified: Epoch,
        node_index: Index<DerivedNodeId>,
        dependency_index: Index<Dependency>,
    ) {
        self.derived_node_id_to_revision.insert(
            derived_node_id,
            DerivedNodeRevision {
                time_updated,
                time_verified,
                node_index,
                dependency_index,
            },
        );
    }

    pub(crate) fn insert_derived_node(
        &self,
        derived_node: DerivedNode<Db>,
    ) -> Index<DerivedNodeId> {
        Index::new(self.derived_nodes.push(derived_node))
    }

    pub(crate) fn source_value_and_epoch(&self, key: Key) -> (Option<&dyn DynEq>, Epoch) {
        match self.source_nodes.get(&key) {
            Some(node) => (node.value.as_deref(), node.time_updated),
            // A key that has never been set has been absent since the initial epoch.
            None => (None, Epoch::new()),
        }
    }

    /// Inserting a source or changing its value advances the epoch.
    fn set_source<T: DynEq>(&mut self, source: T, source_id: SourceId<T>) {
        let node = self
            .source_nodes
            .entry(source_id.key)
            .or_insert(SourceNode {
                time_updated: self.current_epoch,
                value: None,
            });
        if node
            .value
            .as_deref()
            .is_some_and(|value| value.dyn_eq(&source))
        {
            return;
        }
        *node = SourceNode {
            time_updated: self.current_epoch.increment(),
            value: (source.boxed() as Box<dyn DynEq>).wrap_some(),
        };
    }

    pub fn remove_source<T>(&mut self, id: SourceId<T>) {
        if let Some(node) = self.source_nodes.get_mut(&id.key)
            && node.value.take().is_some()
        {
            node.time_updated = self.current_epoch.increment();
        }
    }
}

impl<Db: Database> Default for Storage<Db> {
    fn default() -> Self {
        Self::new()
    }
}

pub fn intern_value<Db: Database, T: Clone + Hash + DynEq + 'static>(
    db: &Db,
    value: T,
) -> MemoRef<T> {
    let wrapped_value = InternValueWrapper(value);
    let param_id = hash(&wrapped_value).to();
    intern(db, param_id, Cow::Owned(wrapped_value.0))
}

/// The input borrow can end before the first lookup. The node owns a
/// clone until collection, even if the input's owner is collected first.
pub fn intern_ref<Db: Database, T: Clone + Hash + DynEq + 'static>(
    db: &Db,
    value: &T,
) -> MemoRef<T> {
    intern(db, hash(value).to(), Cow::Borrowed(value))
}

fn interned_node_id(param_id: ParamId) -> DerivedNodeId {
    let mut param_ids = init_param_vec();
    param_ids.push(param_id);
    DerivedNodeId::new(param_id.inner().to(), param_ids)
}

fn intern<Db: Database, T: Clone + DynEq>(
    db: &Db,
    param_id: ParamId,
    value: Cow<'_, T>,
) -> MemoRef<T> {
    let derived_node_id = interned_node_id(param_id);
    let storage = db.get_storage();
    let current_epoch = storage.internal.current_epoch;
    let revisions = storage.internal.derived_node_id_to_revision.reference();

    let time_updated = if let Cow::Borrowed(_) = value
        && let Some(mut revision) = revisions.get_mut(derived_node_id.reference())
    {
        revision.time_verified = current_epoch;
        revision.time_updated
    } else {
        // Clone can reenter the database and insert this key. Holding
        // the shard lock during the clone would deadlock that insertion.
        let owned = value.into_owned();
        match revisions.entry(derived_node_id) {
            Entry::Vacant(vacant) => {
                let node_index = storage.internal.insert_derived_node(DerivedNode {
                    inner_fn: InnerFn::new(|_, _| {
                        unreachable!("interned derived node should never be executed")
                    }),
                    value: owned.boxed(),
                });
                let dependency_index = storage.internal.insert_dependencies(Vec::new());
                vacant.insert(DerivedNodeRevision {
                    time_updated: current_epoch,
                    time_verified: current_epoch,
                    node_index,
                    dependency_index,
                });
                current_epoch
            }
            Entry::Occupied(mut occupied) => {
                let revision = occupied.get_mut();
                revision.time_verified = current_epoch;
                revision.time_updated
            }
        }
    };

    storage.register_dependency_in_parent_memoized_fn(
        NodeKind::Derived(derived_node_id),
        time_updated,
    );

    MemoRef::new(derived_node_id)
}

// The wrapper gives owned inputs a distinct TypeId when hashing.
#[derive(Hash)]
struct InternValueWrapper<T>(T);

#[cfg(test)]
mod tests {
    use std::rc::{Rc, Weak};

    use super::*;

    #[derive(Default, pico_macros::Db)]
    struct TestDatabase {
        storage: Storage<Self>,
    }

    #[derive(Debug)]
    struct Reentrant(Weak<TestDatabase>);

    impl PartialEq for Reentrant {
        fn eq(&self, other: &Self) -> bool {
            self.0.ptr_eq(&other.0)
        }
    }

    impl Clone for Reentrant {
        fn clone(&self) -> Self {
            let db = self.0.upgrade().expect("the test holds the database");
            let key = ParamId::default();
            let revisions = db.storage.internal.derived_node_id_to_revision.reference();
            assert!(
                revisions
                    .try_get_mut(interned_node_id(key).reference())
                    .is_absent()
            );
            intern(db.as_ref(), key, Cow::<Self>::Owned(Self(self.0.clone())));
            Self(self.0.clone())
        }
    }

    #[test]
    fn clone_can_intern_the_same_key_before_insertion() {
        let db = Rc::new(TestDatabase::default());
        let value = Reentrant(Rc::downgrade(db.reference()));
        let key = ParamId::default();
        let handle = intern(db.as_ref(), key, Cow::Borrowed(value.reference()));
        assert_eq!(
            handle,
            intern(db.as_ref(), key, Cow::Borrowed(value.reference()))
        );
        assert_eq!(db.storage.internal.derived_nodes.count(), 1);
    }
}
