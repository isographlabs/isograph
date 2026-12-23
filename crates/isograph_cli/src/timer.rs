#[derive(Clone, Copy, Debug)]
pub enum TimerPayload {
    DiagnosticsDebounce,
    CompileDebounce,
    IdleShutdown,
}
