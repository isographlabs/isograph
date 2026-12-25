use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::time::Duration;

use freddie_timer::{TimerFired, TimerGuard, timer_effect_and_guard};
use prelude::Postfix;

use crate::effect::{IsographEffect, no_effects};

/// What to do when the timer fires.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum TimerPayload {
    /// Sends the errors of the open files.
    DiagnosticsDebounce,
    /// Sends the errors of every source file.
    ProjectDiagnosticsDebounce,
    CompileDebounce,
    /// Runs only while no client is connected.
    IdleShutdown,
    GarbageCollection,
}

pub(crate) struct TimerDelay {
    /// Counts from the last call of `Timers::arm`.
    pub inactivity: Duration,
    /// Counts from the first call. `None` if the timer can wait without end.
    pub limit: Option<Duration>,
}

impl TimerPayload {
    pub(crate) const fn delay(self) -> TimerDelay {
        match self {
            Self::DiagnosticsDebounce | Self::CompileDebounce => TimerDelay {
                inactivity: Duration::from_millis(100),
                limit: None,
            },
            Self::ProjectDiagnosticsDebounce => TimerDelay {
                inactivity: Duration::from_secs(1),
                limit: None,
            },
            Self::IdleShutdown => TimerDelay {
                inactivity: Duration::from_hours(1),
                limit: None,
            },
            Self::GarbageCollection => TimerDelay {
                inactivity: Duration::from_secs(30),
                limit: Some(Duration::from_mins(5)),
            },
        }
    }
}

/// The first guard whose timer fires ends both.
#[derive(Debug)]
struct RunningTimer {
    inactivity: TimerGuard,
    limit: Option<TimerGuard>,
}

#[derive(Debug, Default)]
pub(crate) struct Timers(BTreeMap<TimerPayload, RunningTimer>);

impl Timers {
    /// Starts the timer, or restarts its inactivity if it runs.
    pub(crate) fn arm(&mut self, payload: TimerPayload) -> Vec<IsographEffect> {
        let delay = payload.delay();
        let (inactivity, effect) = timer_effect_and_guard(delay.inactivity, payload);
        let limit_effect = match self.0.entry(payload) {
            Entry::Occupied(mut running) => {
                running.get_mut().inactivity = inactivity;
                None
            }
            Entry::Vacant(slot) => {
                let (limit, limit_effect) = delay
                    .limit
                    .map(|limit| timer_effect_and_guard(limit, payload))
                    .unzip();
                slot.insert(RunningTimer { inactivity, limit });
                limit_effect
            }
        };
        std::iter::once(effect)
            .chain(limit_effect)
            .map(IsographEffect::Timer)
            .collect()
    }

    /// Does nothing if the timer does not run.
    pub(crate) fn rearm(&mut self, payload: TimerPayload) -> Vec<IsographEffect> {
        if self.0.contains_key(payload.reference()) {
            self.arm(payload)
        } else {
            no_effects()
        }
    }

    pub(crate) fn cancel(&mut self, payload: TimerPayload) {
        self.0.remove(payload.reference());
    }

    /// Ends the timer that fired. `None` if it was cancelled or restarted after
    /// it fired.
    pub(crate) fn remove_fired(
        &mut self,
        fired: &TimerFired<TimerPayload>,
    ) -> Option<TimerPayload> {
        let payload = self
            .0
            .values()
            .flat_map(|running| {
                std::iter::once(running.inactivity.reference()).chain(running.limit.as_ref())
            })
            .find_map(|guard| fired.trigger_if_matching(guard.wrap_some()))
            .copied()?;
        self.cancel(payload);
        payload.wrap_some()
    }

    #[cfg(test)]
    pub(crate) fn guard(&self, payload: TimerPayload) -> Option<&TimerGuard> {
        self.0
            .get(payload.reference())
            .map(|running| running.inactivity.reference())
    }

    #[cfg(test)]
    pub(crate) fn limit_guard(&self, payload: TimerPayload) -> Option<&TimerGuard> {
        self.0.get(payload.reference())?.limit.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use prelude::Postfix;

    use super::TimerPayload;
    use crate::discover::absolute_path_for_test;
    use crate::effect::IsographEffect;
    use crate::event::{
        ClientConnectionEvent, ClientStartedEvent, DiskChanged, DiskFileChanged, InternalEvent,
        LiveSession, Presence,
    };
    use crate::state::{IsographState, handle};
    use crate::test_profile::{TestProfile, armed_timer, assigned_client};
    use isograph_compiler::ClientId;

    fn state() -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], ".")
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
        assigned_client(effects.as_slice())
    }

    #[test]
    fn a_connected_client_prevents_the_shutdown() {
        let mut state = state();
        let armed = state.timers.arm(TimerPayload::IdleShutdown);
        let timer = armed_timer(
            armed.as_slice(),
            state.timers.guard(TimerPayload::IdleShutdown),
        )
        .event;
        connect(&mut state);
        assert!(handle(&mut state, timer.to()).is_empty());
    }

    #[test]
    fn the_shutdown_is_armed_when_the_last_client_disconnects() {
        let mut state = state();
        let one = connect(&mut state);
        let two = connect(&mut state);
        assert!(handle(&mut state, ClientConnectionEvent::Gone(one).to()).is_empty());
        let armed = handle(&mut state, ClientConnectionEvent::Gone(two).to());
        let timer = armed_timer(
            armed.as_slice(),
            state.timers.guard(TimerPayload::IdleShutdown),
        )
        .event;
        assert!(matches!(
            handle(&mut state, timer.to()).as_slice(),
            [IsographEffect::Kill]
        ));
    }

    #[test]
    fn a_source_change_postpones_the_shutdown() {
        let mut state = state();
        let armed = state.timers.arm(TimerPayload::IdleShutdown);
        let timer = armed_timer(
            armed.as_slice(),
            state.timers.guard(TimerPayload::IdleShutdown),
        )
        .event;
        let changed = DiskChanged::File(DiskFileChanged {
            path: absolute_path_for_test("/tmp/proj/src/a.ts"),
            presence: Presence::Present(String::new()),
        });
        handle(&mut state, InternalEvent::DiskChanged(changed).to());
        assert!(handle(&mut state, timer.to()).is_empty());
        assert!(state.timers.guard(TimerPayload::IdleShutdown).is_some());
    }
}
