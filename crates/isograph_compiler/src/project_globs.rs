use std::path::{Path, PathBuf};

use globset::{Glob, GlobMatcher};
use isograph_config::ISOGRAPH_FOLDER;
use prelude::Postfix;

use crate::{CompilationProfile, FileMembership, HostLanguage, IncludeFile, IsoSourceKind};

#[derive(Debug, thiserror::Error)]
#[error("invalid source_files glob {glob}: {source}")]
pub struct InvalidGlob {
    pub glob: String,
    pub source: globset::Error,
}

#[derive(Clone)]
pub struct ProjectGlobs {
    pub source_files: Globs,
    /// This is `<output_directory>/__isograph`, or `__isograph` when the config
    /// has no `output_directory`.
    artifact_folder: PathBuf,
}

impl ProjectGlobs {
    pub fn parse(
        source_files: &[String],
        output_directory: Option<&Path>,
    ) -> Result<Self, InvalidGlob> {
        ProjectGlobs {
            source_files: Globs::parse(source_files)?,
            artifact_folder: output_directory
                .unwrap_or(Path::new(""))
                .join(ISOGRAPH_FOLDER),
        }
        .wrap_ok()
    }

    /// The folder is relative to the config's directory.
    pub fn artifact_folder(&self) -> &Path {
        self.artifact_folder.as_path()
    }

    pub fn is_in_artifact_folder(&self, path: &Path, config_directory: &Path) -> bool {
        path.starts_with(config_directory.join(self.artifact_folder.reference()))
    }

    pub fn should_include_source_file<TProfile: CompilationProfile>(
        &self,
        relative: &Path,
    ) -> IncludeFile {
        let artifacts = self.artifact_folder();
        if relative.starts_with(artifacts.strip_prefix(".").unwrap_or(artifacts))
            || !self.source_files.contains(relative)
        {
            return IncludeFile::Skip;
        }
        match IsoSourceKind::of_path(relative) {
            IsoSourceKind::Standalone => IncludeFile::Include,
            IsoSourceKind::Embedded => TProfile::HostLanguage::should_include_source_file(relative),
        }
    }

    pub fn membership<TProfile: CompilationProfile>(&self, relative: &Path) -> FileMembership {
        FileMembership {
            source_file: self.should_include_source_file::<TProfile>(relative),
        }
    }
}

/// A list of include globs and `!` exclude globs, in which the last pattern
/// that matches a path decides.
#[derive(Clone)]
pub struct Globs {
    patterns: Vec<GlobPattern>,
}

#[derive(Clone)]
struct GlobPattern {
    exclude: ExcludeGlob,
    matcher: GlobMatcher,
}

#[derive(Clone, Copy)]
enum ExcludeGlob {
    Include,
    Exclude,
}

impl Globs {
    fn parse(globs: &[String]) -> Result<Self, InvalidGlob> {
        let patterns = globs
            .iter()
            .map(|raw| {
                let (exclude, glob_str) = match raw.strip_prefix('!') {
                    Some(rest) => (ExcludeGlob::Exclude, rest),
                    None => (ExcludeGlob::Include, raw.as_str()),
                };
                let matcher = Glob::new(glob_str)
                    .map_err(|source| InvalidGlob {
                        glob: raw.clone(),
                        source,
                    })?
                    .compile_matcher();
                GlobPattern { exclude, matcher }.wrap_ok()
            })
            .collect::<Result<Vec<_>, _>>()?;
        Globs { patterns }.wrap_ok()
    }

    pub fn contains(&self, relative: &Path) -> bool {
        let last_match = self
            .patterns
            .iter()
            .rev()
            .find(|pattern| pattern.matcher.is_match(relative));
        match last_match.map(|pattern| pattern.exclude.reference()) {
            Some(ExcludeGlob::Include) => true,
            Some(ExcludeGlob::Exclude) | None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Globs;

    #[test]
    fn globs_last_match_wins_and_empty_contains_nothing() {
        let ts = Globs::parse(&["src/**/*.ts".to_owned()]).expect("valid glob");
        assert!(ts.contains(Path::new("src/a.ts")));
        assert!(!ts.contains(Path::new("src/a.tsx")));
        assert!(!ts.contains(Path::new("lib/a.ts")));
        let with_exclude =
            Globs::parse(&["src/**/*.ts".to_owned(), "!src/**/*.test.ts".to_owned()])
                .expect("valid glob");
        assert!(with_exclude.contains(Path::new("src/a.ts")));
        assert!(!with_exclude.contains(Path::new("src/a.test.ts")));
        let empty = Globs::parse(&[]).expect("empty is valid");
        assert!(!empty.contains(Path::new("src/a.ts")));
        let inn = Globs::parse(&["src/**/*.in".to_owned()]).expect("valid glob");
        assert!(inn.contains(Path::new("src/a.in")));
        assert!(!inn.contains(Path::new("src")));
    }
}
