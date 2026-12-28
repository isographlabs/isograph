use std::{
    any::{Any, TypeId},
    hash::{DefaultHasher, Hash, Hasher},
};

use dashmap::Entry;
use prelude::Postfix;
use tinyvec::ArrayVec;

use crate::{Database, ParamId, index::Index};

pub fn init_param_vec() -> ArrayVec<[ParamId; 8]> {
    ArrayVec::<[ParamId; 8]>::default()
}

pub fn intern_borrowed_param<Db: Database, T: Hash + Clone + 'static>(
    db: &Db,
    param: &T,
) -> ParamId {
    let param_id: ParamId = hash(param).to();
    let indexes = db.get_storage().internal.param_id_to_index.reference();
    if indexes.contains_key(param_id.reference()) {
        return param_id;
    }
    // Clone can reenter the database and intern a param. Holding the shard
    // lock during the clone would deadlock that insertion.
    intern_owned_param(db, param.clone())
}

pub fn intern_owned_param<Db: Database, T: Hash + Clone + 'static>(db: &Db, param: T) -> ParamId {
    let param_id = hash(&param).to();
    if let Entry::Vacant(v) = db.get_storage().internal.param_id_to_index.entry(param_id) {
        let idx = db.get_storage().internal.params.push(param.boxed());
        v.insert(Index::new(idx));
    }
    param_id
}

pub fn get_param<Db: Database>(db: &Db, param_id: ParamId) -> Option<&Box<dyn Any>> {
    db.get_storage().internal.get_param(param_id)
}

pub fn hash<T: Hash + 'static>(value: &T) -> u64 {
    let mut s = DefaultHasher::new();
    // hash `TypeId` to prevent collisions for newtypes
    TypeId::of::<T>().hash(&mut s);
    value.hash(&mut s);
    s.finish()
}

#[cfg(test)]
mod tests {
    use std::rc::{Rc, Weak};

    use prelude::Postfix;

    use super::{hash, intern_borrowed_param};
    use crate::{ParamId, Storage};

    #[derive(Default, pico_macros::Db)]
    struct TestDatabase {
        storage: Storage<Self>,
    }

    struct Reentrant(Weak<TestDatabase>);

    impl std::hash::Hash for Reentrant {
        fn hash<H: std::hash::Hasher>(&self, _state: &mut H) {}
    }

    impl Clone for Reentrant {
        fn clone(&self) -> Self {
            let db = self.0.upgrade().expect("the test holds the database");
            let param_id: ParamId = hash(self).to();
            let indexes = db.storage.internal.param_id_to_index.reference();
            assert!(indexes.try_get_mut(param_id.reference()).is_absent());
            Self(self.0.clone())
        }
    }

    #[test]
    fn clone_can_intern_the_same_param_before_insertion() {
        let db = Rc::new(TestDatabase::default());
        let param = Reentrant(Rc::downgrade(db.reference()));
        intern_borrowed_param(db.as_ref(), param.reference());
    }
}
