/// A path inside the `__isograph` folder, `/`-separated, with no `.` or `..`
/// component.
#[derive(
    Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub struct ArtifactPath(pub String);
