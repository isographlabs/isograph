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
    use std::cell::Cell;
    use std::path::Path;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use isograph_compiler::{ClientId, IsographDb, file_contents};
    use pico::Database;
    use pico_macros::memo;
    use prelude::Postfix;

    use crate::adapter::{references_response, rename_response, uri_for_path};
    use crate::compile::compile;
    use crate::diagnostics::{DiagnosticsScope, publish_diagnostics};
    use crate::discover::absolute_path_for_test;
    use crate::effect::IsographEffect;
    use crate::event::{
        ClientConnectionEvent, ClientStartedEvent, DiskChanged, DiskFileChanged, InternalEvent,
        LiveSession, Presence,
    };
    use crate::state::{IsographState, handle};
    use crate::test_profile::{TestProfile, armed_timer, diagnostics_capabilities, source_path};
    use crate::timer::{TimerPayload, Timers};

    fn state() -> IsographState<TestProfile> {
        IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], ".")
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

    thread_local! {
        static NEW_RESULTS: Cell<usize> = const { Cell::new(0) };
    }

    /// Adds the results that Pico stores for the first time to the
    /// `NEW_RESULTS` of the thread that computes them.
    struct CountNewResults;

    impl tracing::Subscriber for CountNewResults {
        fn enabled(&self, metadata: &tracing::Metadata<'_>) -> bool {
            metadata.name() == "creating_new_derived_node"
        }

        fn new_span(&self, _: &tracing::span::Attributes<'_>) -> tracing::span::Id {
            NEW_RESULTS.set(NEW_RESULTS.get() + 1);
            tracing::span::Id::from_u64(1)
        }

        fn record(&self, _: &tracing::span::Id, _: &tracing::span::Record<'_>) {}
        fn record_follows_from(&self, _: &tracing::span::Id, _: &tracing::span::Id) {}
        fn event(&self, _: &tracing::Event<'_>) {}
        fn enter(&self, _: &tracing::span::Id) {}
        fn exit(&self, _: &tracing::span::Id) {}
    }

    fn new_results(state: &mut IsographState<TestProfile>) -> usize {
        NEW_RESULTS.set(0);
        compile(state);
        publish_diagnostics(state, DiagnosticsScope::Project);
        NEW_RESULTS.get()
    }

    #[memo]
    fn number(_db: &IsographDb<TestProfile>, number: usize) -> usize {
        number
    }

    /// Finds the references of the field `shared` and renames it.
    fn request_shared(state: &IsographState<TestProfile>) {
        let uri = uri_for_path(state.db.reference(), source_path("src/shared.ts"))
            .expect("the path is absolute");
        let position = lsp_types::TextDocumentPositionParams {
            text_document: lsp_types::TextDocumentIdentifier { uri },
            position: lsp_types::Position::new(0, SHARED.rfind("shared").expect("the name") as u32),
        };
        let references = references_response(
            state.db.reference(),
            ClientId(1),
            lsp_types::ReferenceParams {
                text_document_position: position.clone(),
                work_done_progress_params: Default::default(),
                partial_result_params: Default::default(),
                context: lsp_types::ReferenceContext {
                    include_declaration: true,
                },
            },
        );
        assert!(references.is_ok_and(|locations| locations.is_some()));
        let edit = rename_response(
            state.db.reference(),
            ClientId(1),
            lsp_types::RenameParams {
                text_document_position: position,
                new_name: "renamed".to_owned(),
                work_done_progress_params: Default::default(),
            },
        );
        assert!(edit.is_ok_and(|edit| edit.is_some()));
    }

    const SHARED: &str = "export const shared = iso(`field Root.shared`)(() => null)";

    #[test]
    fn a_collection_keeps_the_results_of_a_check_of_many_files() {
        // Pico keeps the results of the last 10_000 calls. After the other
        // calls here, 15 of them are calls of the compile, the diagnostics and
        // the two requests.
        const OTHER_CALLS: usize = 9_985;
        // A subscriber of one thread misses the spans that another thread
        // reached first.
        tracing::subscriber::set_global_default(CountNewResults)
            .expect("no other test sets the subscriber of the process");
        tracing::callsite::rebuild_interest_cache();
        let new_results_after_a_collection = [" { shared }", " { undefined }"].map(|selections| {
            let mut state = IsographState::for_test(Path::new("/tmp/proj"), &["src/**"], "src");
            state
                .db
                .insert_disk_file(source_path("src/shared.ts"), SHARED.to_owned());
            for name in 'a'..='j' {
                state.db.insert_disk_file(
                    source_path(format!("src/{name}.ts").as_str()),
                    format!(
                        "export const {name} = iso(`field Root.{name}{selections}`)(() => null)"
                    ),
                );
            }
            let (sender, _messages) = crossbeam::channel::unbounded();
            let (assign, _assigned) = crossbeam::channel::bounded(1);
            let session = LiveSession {
                sender,
                capabilities: diagnostics_capabilities(),
                errors_subscription: None,
                published_diagnostics: Default::default(),
                outstanding: Default::default(),
            };
            handle(
                &mut state,
                ClientConnectionEvent::Started(ClientStartedEvent { session, assign }).to(),
            );
            assert_ne!(new_results(&mut state), 0);
            (0..OTHER_CALLS).for_each(|call| {
                number(state.db.reference(), call);
            });
            request_shared(state.reference());
            state.db.run_garbage_collection();
            new_results(&mut state)
        });
        assert_eq!(new_results_after_a_collection, [0, 0]);
    }
}
