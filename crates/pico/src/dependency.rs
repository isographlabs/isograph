use std::cell::RefCell;

use crate::{derived_node::DerivedNodeId, epoch::Epoch, interned_ids::Key};

#[derive(Debug, Clone, Copy)]
pub struct Dependency {
    pub node_to: NodeKind,
    pub time_verified_or_updated: Epoch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NodeKind {
    Source(Key),
    Derived(DerivedNodeId),
}

#[derive(Debug)]
pub struct TrackedDependencies {
    pub dependencies: Vec<Dependency>,
    pub max_time_updated: Epoch,
    pub derived_node_id: DerivedNodeId,
}

impl TrackedDependencies {
    pub fn new(derived_node_id: DerivedNodeId) -> Self {
        Self {
            dependencies: vec![],
            max_time_updated: Epoch::new(),
            derived_node_id,
        }
    }

    pub fn push(&mut self, dependency: Dependency, time_updated: Epoch) {
        self.max_time_updated = std::cmp::max(time_updated, self.max_time_updated);
        if let Some(last_dependency) = self.dependencies.last_mut()
            && last_dependency.node_to == dependency.node_to
        {
            last_dependency.time_verified_or_updated = dependency.time_verified_or_updated;
            return;
        }
        self.dependencies.push(dependency);
    }
}

/// One memo call that has started and has not finished.
#[derive(Debug)]
enum Frame {
    /// The memo's function is running. Its reads are recorded here.
    Invoking(TrackedDependencies),
    /// The stored dependencies of the memo are being checked for changes.
    Verifying(DerivedNodeId),
}

impl Frame {
    fn derived_node_id(&self) -> DerivedNodeId {
        match self {
            Frame::Invoking(tracked) => tracked.derived_node_id,
            Frame::Verifying(derived_node_id) => *derived_node_id,
        }
    }
}

/// The memo calls that have started and have not finished, outermost first.
///
/// When a memoized function calls another memoized function or accesses a source, a
/// [`Dependency`] is pushed to the frame at the top of the stack, if that frame is
/// [`Frame::Invoking`]. A read that happens while the top frame is [`Frame::Verifying`] is not
/// recorded, because no function made it.
///
/// `RefCell` gives us dynamically checked borrow checking rules.
/// This is required because calling a memoized function only takes an `&Database`.
#[derive(Debug, Default)]
pub struct DependencyStack(RefCell<Vec<Frame>>);

impl DependencyStack {
    pub fn new() -> Self {
        Self(RefCell::new(Vec::new()))
    }

    /// Runs `function` while the memo is on the stack as a memo whose function is running.
    /// Returns what `function` returned and what it read.
    pub fn with_invoking_frame<T>(
        &self,
        derived_node_id: DerivedNodeId,
        function: impl FnOnce() -> T,
    ) -> (T, TrackedDependencies) {
        let guard = self.enter(Frame::Invoking(TrackedDependencies::new(derived_node_id)));
        let result = function();
        (result, guard.release_invocation())
    }

    /// Runs `check` while the memo is on the stack as a memo whose stored dependencies are
    /// being checked.
    pub fn with_verifying_frame<T>(
        &self,
        derived_node_id: DerivedNodeId,
        check: impl FnOnce() -> T,
    ) -> T {
        let _guard = self.enter(Frame::Verifying(derived_node_id));
        check()
    }

    fn enter(&self, frame: Frame) -> DependencyStackGuard<'_> {
        self.assert_no_cycles(frame.derived_node_id());
        self.0.borrow_mut().push(frame);
        DependencyStackGuard {
            stack: self,
            released: false,
        }
    }

    fn leave(&self) -> Frame {
        self.0
            .borrow_mut()
            .pop()
            .expect("Dependency stack should not be empty. Leave must be called after enter.")
    }

    pub fn push_if_not_empty(&self, dependency: Dependency, time_updated: Epoch) {
        if let Some(Frame::Invoking(tracked)) = self.0.borrow_mut().last_mut() {
            tracked.push(dependency, time_updated);
        }
    }

    pub fn is_empty(&self) -> bool {
        self.0.borrow().is_empty()
    }

    fn assert_no_cycles(&self, derived_node_id: DerivedNodeId) {
        for frame in self.0.borrow().iter() {
            assert!(
                frame.derived_node_id() != derived_node_id,
                "Cyclic dependency detected. This is not supported in pico."
            );
        }
    }
}

struct DependencyStackGuard<'a> {
    stack: &'a DependencyStack,
    released: bool,
}

impl DependencyStackGuard<'_> {
    fn release_invocation(mut self) -> TrackedDependencies {
        let frame = self.stack.leave();
        self.released = true;
        match frame {
            Frame::Invoking(tracked) => tracked,
            Frame::Verifying(_) => panic!(
                "Expected the frame of an invocation to be an invoking frame. \
                This is indicative of a bug in Pico."
            ),
        }
    }
}

impl Drop for DependencyStackGuard<'_> {
    fn drop(&mut self) {
        if !self.released {
            self.stack.leave();
        }
    }
}
