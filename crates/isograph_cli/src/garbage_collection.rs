use isograph_compiler::CompilationProfile;

use crate::effect::IsographEffect;
use crate::state::IsographState;
use crate::timer::TimerPayload;

/// Pico records each call of a memoized function until the next collection,
/// also when it returns a stored result. So the errors of a project use
/// memory each time, even if nothing changed.
pub(crate) fn arm_garbage_collection<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    state.timers.arm(TimerPayload::GarbageCollection)
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use isograph_compiler::{ClientId, IsographDb, file_contents};
    use pico_macros::memo;
    use prelude::Postfix;

    use crate::discover::absolute_path_for_test;
    use crate::effect::IsographEffect;
    use crate::event::{DiskChanged, DiskFileChanged, InternalEvent, Presence};
    use crate::state::{IsographState, handle};
    use crate::test_profile::{TestProfile, armed_timer, source_path};
    use crate::timer::{TimerPayload, Timers};

    fn state() -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], None)
    }

    /// Saves `src/a.ts`, fires the diagnostics timer, and returns the effects,
    /// which contain the timers of the collection.
    fn save(state: &mut IsographState<TestProfile>, contents: &str) -> Vec<IsographEffect> {
        let changed = DiskChanged::File(DiskFileChanged {
            path: absolute_path_for_test("/tmp/proj/src/a.ts"),
            presence: Presence::Present(contents.to_owned()),
        });
        let armed = handle(state, InternalEvent::DiskChanged(changed).to());
        let timer = armed_timer(
            armed.as_slice(),
            state.timers.guard(TimerPayload::DiagnosticsDebounce),
        )
        .event;
        handle(state, timer.to())
    }

    #[test]
    fn a_second_change_replaces_only_the_inactivity_timer() {
        let mut state = state();
        let effects = save(&mut state, "1");
        let guard = state.timers.guard(TimerPayload::GarbageCollection);
        let first = armed_timer(effects.as_slice(), guard).event;
        let guard = state.timers.limit_guard(TimerPayload::GarbageCollection);
        let limit = armed_timer(effects.as_slice(), guard).event;
        save(&mut state, "2");
        handle(&mut state, first.to());
        assert!(
            state
                .timers
                .guard(TimerPayload::GarbageCollection)
                .is_some()
        );
        handle(&mut state, limit.to());
        assert!(
            state
                .timers
                .guard(TimerPayload::GarbageCollection)
                .is_none()
        );
    }

    static CALLS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn length(_db: &IsographDb<TestProfile>, text: String) -> usize {
        CALLS.fetch_add(1, Ordering::Relaxed);
        text.len()
    }

    #[memo]
    fn length_of_a(db: &IsographDb<TestProfile>) -> Option<usize> {
        let text = file_contents(db, ClientId(1), source_path("src/a.ts")).as_ref()?;
        length(db, text.clone()).dereference().wrap_some()
    }

    #[test]
    fn either_timer_drops_the_results_for_text_that_was_replaced() {
        for guard in [Timers::guard, Timers::limit_guard] {
            let mut state = state();
            save(&mut state, "old");
            length_of_a(state.db.reference());
            state.timers = Default::default();
            let effects = save(&mut state, "new");
            length_of_a(state.db.reference());
            let timer = armed_timer(
                effects.as_slice(),
                guard(state.timers.reference(), TimerPayload::GarbageCollection),
            )
            .event;
            handle(&mut state, timer.to());
            assert!(
                state
                    .timers
                    .guard(TimerPayload::GarbageCollection)
                    .is_none()
            );

            let calls = CALLS.load(Ordering::Relaxed);
            length(state.db.reference(), "new".to_owned());
            assert_eq!(CALLS.load(Ordering::Relaxed), calls);
            length(state.db.reference(), "old".to_owned());
            assert_eq!(CALLS.load(Ordering::Relaxed), calls + 1);
        }
    }
}
