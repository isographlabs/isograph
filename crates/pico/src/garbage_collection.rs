use std::collections::HashSet;

use boxcar::Vec as BoxcarVec;
use dashmap::DashMap;
use prelude::Postfix;
use tracing::debug;

use crate::{
    Database, DerivedNode, DerivedNodeId, DerivedNodeRevision, InternalStorage, ParamId,
    dependency::{Dependency, NodeKind},
    derived_node::RevisionEntry,
    index::Index,
};

impl<Db: Database> InternalStorage<Db> {
    /// Run garbage collection, keeping top_level_derived_node_ids (which
    /// represent recent top level function calls), the nodes whose retain_count
    /// is not zero, and everything reachable from them.
    ///
    /// This will create new values for `self.derived_nodes`, `self.params`,
    /// `self.param_id_to_index`, `self.derived_node_id_to_revision` and
    /// `self.derived_node_dependencies`
    ///
    /// We do not garbage collect source nodes. Those are managed by the end user.
    pub fn run_garbage_collection(
        &mut self,
        top_level_derived_node_ids: impl Iterator<Item = DerivedNodeId>,
    ) {
        let retained_derived_node_ids = self
            .derived_node_id_to_revision
            .iter()
            .filter(|entry| entry.retain_count > 0)
            .map(|entry| *entry.key());
        let mut derived_node_id_queue = top_level_derived_node_ids
            .chain(retained_derived_node_ids)
            .collect::<Vec<_>>();

        // We need to keep track of nodes that we have already processed, since one top-level retained node
        // can be reachable from another, e.g. if the user called both capitalized_first_letter and first_letter.
        let mut processed_nodes = HashSet::new();
        let mut processed_params = HashSet::new();

        let new_params = BoxcarVec::new();
        let new_derived_nodes = BoxcarVec::new();
        let new_dependencies = BoxcarVec::new();
        let new_param_id_to_index = DashMap::new();
        let new_derived_node_id_to_revision = DashMap::new();

        'derived_node_id_queue: while let Some(derived_node_id) = derived_node_id_queue.pop() {
            if processed_nodes.contains(&derived_node_id) {
                continue 'derived_node_id_queue;
            }
            processed_nodes.insert(derived_node_id);

            let old_entry = self
                .derived_node_id_to_revision
                .get(&derived_node_id)
                .expect("Expected revision to be present. This is indicative of a bug in Pico.");

            let old_derived_node = self
                .derived_nodes
                .get_mut(old_entry.revision.node_index.idx)
                .expect(
                    "Expected derived node to be present. This is indicative of a bug in Pico.",
                );

            let old_dependencies = self
                .derived_node_dependencies
                .get_mut(old_entry.revision.dependency_index.idx)
                .expect(
                     "Expected derived node dependencies to be present. This is indicative of a bug in Pico.",
                );

            add_dependencies_to_queue(&mut derived_node_id_queue, old_dependencies.iter());

            // We do this to avoid cloning the inner value
            let derived_node_value = std::mem::replace(&mut old_derived_node.value, ().boxed());
            let new_derived_node = DerivedNode {
                inner_fn: old_derived_node.inner_fn,
                value: derived_node_value,
            };
            let new_index = Index::new(new_derived_nodes.push(new_derived_node));

            let dependencies = std::mem::take(old_dependencies);
            let new_dependencies_index = Index::new(new_dependencies.push(dependencies));

            new_derived_node_id_to_revision.insert(
                derived_node_id,
                RevisionEntry {
                    revision: DerivedNodeRevision {
                        time_updated: old_entry.revision.time_updated,
                        time_verified: old_entry.revision.time_verified,
                        node_index: new_index,
                        dependency_index: new_dependencies_index,
                    },
                    retain_count: old_entry.retain_count,
                },
            );

            'param: for param_id in derived_node_id.params {
                if processed_params.contains(&param_id) {
                    continue 'param;
                }
                processed_params.insert(param_id);

                if let Some(old_param_index) = self.param_id_to_index.get_mut(&param_id) {
                    let old_param = self.params.get_mut(old_param_index.idx).expect(
                        "Expected param to be present. This is indicative of a bug in Pico.",
                    );

                    // Let's avoid cloning the param, as well
                    let param = std::mem::replace(old_param, ().boxed());

                    let new_param_index: Index<ParamId> = Index::new(new_params.push(param));
                    new_param_id_to_index.insert(param_id, new_param_index);
                } else {
                    // This is MemoRef or SourceId argument and should not be stored in the params storage
                }
            }
        }

        debug!(
            r"Garbage collection finished:
    params:
        before: {}
        after: {}
    derived_nodes:
        before: {}
        after: {}",
            self.params.count(),
            new_params.count(),
            self.derived_nodes.count(),
            new_derived_nodes.count(),
        );

        self.params = new_params;
        self.derived_nodes = new_derived_nodes;
        self.param_id_to_index = new_param_id_to_index;
        self.derived_node_id_to_revision = new_derived_node_id_to_revision;
        self.derived_node_dependencies = new_dependencies;
    }
}

fn add_dependencies_to_queue<'a>(
    derived_node_id_queue: &mut Vec<DerivedNodeId>,
    dependencies: impl Iterator<Item = &'a Dependency>,
) {
    for dependency in dependencies {
        match dependency.node_to {
            NodeKind::Source(_) => {}
            NodeKind::Derived(dependency_id) => {
                derived_node_id_queue.push(dependency_id);
            }
        }
    }
}
