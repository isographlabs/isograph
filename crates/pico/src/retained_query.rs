use prelude::Postfix;

use crate::{Database, DerivedNodeId, MemoRef};

/// Calling [`retain(&db, memo_ref)`][retain] returns a [`RetainedQuery`]
/// object if the result is still stored. **This object acts as a temporary
/// guard** — as long as it exists, the memoized function and its
/// dependencies will not be garbage collected.
///
/// ### Managing Retention
/// - To **stop retaining** the query (i.e. allowing garbage collection),
///   call [`clear_retain(&db, retained_query)`][clear_retain].
/// - To **permanently retain** the query (prevent garbage collection
///   indefinitely), call
///   [`retained_query.never_garbage_collect()`][RetainedQuery::never_garbage_collect].
///
/// ### Critical Behavior
/// The `RetainedQuery` **will panic if dropped** without first calling
/// either [`never_garbage_collect()`][RetainedQuery::never_garbage_collect] or
/// [`clear_retain()`][clear_retain].
pub struct RetainedQuery {
    pub derived_node_id: DerivedNodeId,
    pub cleared: bool,
}

impl RetainedQuery {
    /// This causes the query to be permanently retained in the database.
    pub fn never_garbage_collect(mut self) {
        // set cleared to true so that we don't panic when dropping the RetainedQuery
        self.cleared = true;
    }
}

impl std::ops::Drop for RetainedQuery {
    fn drop(&mut self) {
        assert!(
            self.cleared,
            "RetainedQuery dropped while still retained. Either call Database::clear_retain or RetainedQuery::never_garbage_collect."
        );
    }
}

/// Returns `None` if the result of `memo_ref` was already garbage collected.
pub fn retain<Db: Database, T>(db: &Db, memo_ref: MemoRef<T>) -> Option<RetainedQuery> {
    let mut entry = db
        .get_storage()
        .internal
        .derived_node_id_to_revision
        .get_mut(&memo_ref.derived_node_id)?;
    entry.retain_count += 1;
    RetainedQuery {
        derived_node_id: memo_ref.derived_node_id,
        cleared: false,
    }
    .wrap_some()
}

pub fn clear_retain<Db: Database>(db: &Db, mut retained_query: RetainedQuery) {
    let mut entry = db
        .get_storage()
        .internal
        .derived_node_id_to_revision
        .get_mut(&retained_query.derived_node_id)
        .expect("RetainedQuery not found in database. This is indicative of a bug in Pico.");
    entry.retain_count = entry
        .retain_count
        .checked_sub(1)
        .expect("RetainedQuery not found in database. This is indicative of a bug in Pico.");
    retained_query.cleared = true;
}
