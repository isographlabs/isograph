use std::time::Duration;

use isograph_compiler::CompilationProfile;
use prelude::Postfix;

use crate::effect::{IsographEffect, no_effects};
use crate::state::IsographState;
use crate::timer::TimerPayload;

pub(crate) const IDLE_SHUTDOWN: Duration = Duration::from_secs(60 * 60);

/// Assigning the new guard drops the previous guard, which cancels the pending
/// shutdown.
pub(crate) fn arm_idle_shutdown<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> IsographEffect {
    let (guard, effect) =
        freddie_timer::timer_effect_and_guard(IDLE_SHUTDOWN, TimerPayload::IdleShutdown);
    state.idle_shutdown = guard.wrap_some();
    IsographEffect::Timer(effect)
}

/// Gives a pending shutdown its full delay again.
pub(crate) fn postpone_idle_shutdown<TProfile: CompilationProfile>(
    state: &mut IsographState<TProfile>,
) -> Vec<IsographEffect> {
    if state.idle_shutdown.is_some() {
        arm_idle_shutdown(state).wrap_vec()
    } else {
        no_effects()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use prelude::Postfix;

    use super::arm_idle_shutdown;
    use crate::discover::absolute_path_for_test;
    use crate::effect::IsographEffect;
    use crate::event::{
        ClientConnectionEvent, ClientStartedEvent, DiskChanged, DiskFileChanged, InternalEvent,
        LiveSession, Presence,
    };
    use crate::state::{IsographState, handle};
    use crate::test_profile::TestProfile;
    use isograph_compiler::ClientId;

    fn state() -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], None)
    }

    fn connect(state: &mut IsographState<TestProfile>) -> ClientId {
        let (sender, _messages) = crossbeam::channel::unbounded();
        let (assign, _assigned) = crossbeam::channel::bounded(1);
        let session = LiveSession {
            sender,
            capabilities: lsp_types::ClientCapabilities::default(),
            errors_subscription: None,
            published_diagnostics: Default::default(),
            outstanding: Default::default(),
        };
        let effects = handle(
            state,
            ClientConnectionEvent::Started(ClientStartedEvent { session, assign }).to(),
        );
        let [IsographEffect::AssignClientId(assigned)] = effects.as_slice() else {
            panic!("Started returns AssignClientId");
        };
        assigned.client
    }

    fn only_timer(effects: Vec<IsographEffect>) -> crate::event::IsographEvent {
        let Ok([IsographEffect::Timer(timer)]) = <[IsographEffect; 1]>::try_from(effects) else {
            panic!("the only effect is a timer");
        };
        timer.event.to()
    }

    #[test]
    fn a_connected_client_prevents_the_shutdown() {
        let mut state = state();
        let fired = only_timer(arm_idle_shutdown(&mut state).wrap_vec());
        connect(&mut state);
        assert!(handle(&mut state, fired).is_empty());
    }

    #[test]
    fn the_shutdown_is_armed_when_the_last_client_disconnects() {
        let mut state = state();
        let one = connect(&mut state);
        let two = connect(&mut state);
        assert!(handle(&mut state, ClientConnectionEvent::Gone(one).to()).is_empty());
        let fired = only_timer(handle(&mut state, ClientConnectionEvent::Gone(two).to()));
        assert!(matches!(
            handle(&mut state, fired).as_slice(),
            [IsographEffect::Kill]
        ));
    }

    #[test]
    fn a_source_change_postpones_the_shutdown() {
        let mut state = state();
        let fired = only_timer(arm_idle_shutdown(&mut state).wrap_vec());
        let changed = DiskChanged::File(DiskFileChanged {
            path: absolute_path_for_test("/tmp/proj/src/a.ts"),
            presence: Presence::Present(String::new()),
        });
        handle(&mut state, InternalEvent::DiskChanged(changed).to());
        assert!(handle(&mut state, fired).is_empty());
        assert!(state.idle_shutdown.is_some());
    }
}
