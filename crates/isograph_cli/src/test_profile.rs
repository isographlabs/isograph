use std::path::Path;

use common_lang_types::{
    RelativePathToSourceFile, relative_path_from_absolute_and_working_directory,
};
use isograph_compiler::CompilationProfile;
use isograph_extract_typescript::TypeScriptHostLanguage;
use prelude::Postfix;

use crate::discover::{absolute_path_for_test, config_path_for_test};
use crate::effect::IsographEffect;
use crate::state::{IsographState, handle};
use crate::timer::TimerPayload;

pub(crate) struct TestProfile;

impl CompilationProfile for TestProfile {
    type HostLanguage = TypeScriptHostLanguage;
}

/// Fires a timer and returns the effects without the timers of the garbage
/// collection.
pub(crate) fn fire_timer(
    state: &mut IsographState<TestProfile>,
    event: freddie_timer::TimerFired<TimerPayload>,
) -> Vec<IsographEffect> {
    handle(state, event.to())
        .into_iter()
        .filter(|effect| !matches!(effect, IsographEffect::Timer(_)))
        .collect()
}

pub(crate) fn source_path(path: &str) -> RelativePathToSourceFile {
    let directory = config_path_for_test(Path::new("/tmp/proj")).directory();
    let path = absolute_path_for_test(directory.as_path().join(path));
    relative_path_from_absolute_and_working_directory(directory, path.reference())
        .expect("the test path is UTF-8")
}
