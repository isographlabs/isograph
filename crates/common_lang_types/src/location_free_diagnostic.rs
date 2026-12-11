/// A message without a location. Whoever knows the location wraps it.
#[derive(Clone, Debug, PartialEq, Eq, derive_more::From, derive_more::Display)]
pub struct LocationFreeDiagnostic(pub String);

pub type LocationFreeDiagnosticResult<T> = Result<T, LocationFreeDiagnostic>;
pub type LocationFreeDiagnosticVecResult<T> = Result<T, Vec<LocationFreeDiagnostic>>;

impl LocationFreeDiagnostic {
    pub fn from_error(e: impl std::error::Error) -> Self {
        LocationFreeDiagnostic(e.to_string())
    }
}
