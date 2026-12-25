#[derive(Clone, Copy, Debug)]
pub enum TimerPayload {
    DiagnosticsDebounce,
    CompileDebounce,
    ArtifactsDebounce,
    IdleShutdown,
    GarbageCollection,
}
