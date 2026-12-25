use std::time::Duration;

use freddie_timer::{TimerGuard, timer_effect_and_guard};
use isograph_compiler::CompilationProfile;
use prelude::Postfix;

use crate::effect::IsographEffect;
use crate::state::IsographState;
use crate::timer::TimerPayload;

const COLLECTION_INACTIVITY: Duration = Duration::from_secs(30);
const COLLECTION_LIMIT: Duration = Duration::from_mins(5);

/// The first timer that fires starts the collection and drops both.
pub(crate) struct GarbageCollectionTimers {
    /// Each call of `arm_garbage_collection` replaces it.
    pub inactivity: TimerGuard,
    /// Starts with the first call after a collection.
    pub limit: TimerGuard,
}

/// Pico records each call of a memoized function until the next collection,
/// also when it returns a stored result. So the errors of a project use
/// memory each time, even if nothing changed.
pub(crate) fn arm_garbage_collection<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    let (inactivity, inactivity_effect) =
        timer_effect_and_guard(COLLECTION_INACTIVITY, TimerPayload::GarbageCollection);
    let inactivity_effect = IsographEffect::Timer(inactivity_effect);
    if let Some(timers) = state.garbage_collection.as_mut() {
        timers.inactivity = inactivity;
        return inactivity_effect.wrap_vec();
    }
    let (limit, limit_effect) =
        timer_effect_and_guard(COLLECTION_LIMIT, TimerPayload::GarbageCollection);
    state.garbage_collection = GarbageCollectionTimers { inactivity, limit }.wrap_some();
    vec![inactivity_effect, IsographEffect::Timer(limit_effect)]
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use freddie_timer::TimerGuard;
    use isograph_compiler::{ClientId, IsographDb, file_contents};
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{COLLECTION_INACTIVITY, COLLECTION_LIMIT, GarbageCollectionTimers};
    use crate::discover::absolute_path_for_test;
    use crate::effect::IsographEffect;
    use crate::event::{DiskChanged, DiskFileChanged, InternalEvent, Presence};
    use crate::state::{IsographState, handle};
    use crate::test_profile::{TestProfile, armed_timer, source_path};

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
        let timer = armed_timer(armed.as_slice(), state.diagnostics_debounce.as_ref()).event;
        handle(state, timer.to())
    }

    const INACTIVITY: fn(&GarbageCollectionTimers) -> &TimerGuard =
        |timers| timers.inactivity.reference();
    const LIMIT: fn(&GarbageCollectionTimers) -> &TimerGuard = |timers| timers.limit.reference();

    #[test]
    fn a_second_change_replaces_only_the_inactivity_timer() {
        let mut state = state();
        let effects = save(&mut state, "1");
        let timers = state.garbage_collection.as_ref();
        let first = armed_timer(effects.as_slice(), timers.map(INACTIVITY));
        let limit = armed_timer(effects.as_slice(), timers.map(LIMIT));
        let effects = save(&mut state, "2");
        let timers = state.garbage_collection.as_ref();
        let second = armed_timer(effects.as_slice(), timers.map(INACTIVITY));
        assert_eq!(
            [first.delay, limit.delay, second.delay],
            [
                COLLECTION_INACTIVITY,
                COLLECTION_LIMIT,
                COLLECTION_INACTIVITY
            ]
        );
        handle(&mut state, first.event.to());
        assert!(state.garbage_collection.is_some());
        handle(&mut state, limit.event.to());
        assert!(state.garbage_collection.is_none());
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
        for guard in [INACTIVITY, LIMIT] {
            let mut state = state();
            save(&mut state, "old");
            length_of_a(state.db.reference());
            state.garbage_collection = None;
            let effects = save(&mut state, "new");
            length_of_a(state.db.reference());
            let timers = state.garbage_collection.as_ref();
            let timer = armed_timer(effects.as_slice(), timers.map(guard)).event;
            handle(&mut state, timer.to());
            assert!(state.garbage_collection.is_none());

            let calls = CALLS.load(Ordering::Relaxed);
            length(state.db.reference(), "new".to_owned());
            assert_eq!(CALLS.load(Ordering::Relaxed), calls);
            length(state.db.reference(), "old".to_owned());
            assert_eq!(CALLS.load(Ordering::Relaxed), calls + 1);
        }
    }
}
