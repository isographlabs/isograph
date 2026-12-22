use std::convert::Infallible;

use span::WithGenericLocation;

use crate::Location;

#[derive(Debug, Clone, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct Diagnostic<E = String, L = Option<Location>, A = Infallible> {
    pub message: E,
    pub location: L,
    pub code_actions: Vec<A>,
}

impl<E, L, A> Diagnostic<E, L, A> {
    pub fn new(message: E, location: L) -> Self {
        Self {
            message,
            location,
            code_actions: Vec::new(),
        }
    }

    pub fn map<T>(self, map: impl FnOnce(E) -> T) -> Diagnostic<T, L, A> {
        Diagnostic {
            message: map(self.message),
            location: self.location,
            code_actions: self.code_actions,
        }
    }
}

impl<E, L, A> From<WithGenericLocation<E, L>> for Diagnostic<E, L, A> {
    fn from(error: WithGenericLocation<E, L>) -> Self {
        Self::new(error.item, error.location)
    }
}

pub type DiagnosticResult<T> = Result<T, Diagnostic>;
