use std::path::{Path, PathBuf};

use common_lang_types::Diagnostic;
use globset::{Glob, GlobMatcher};
use isograph_config::ISOGRAPH_FOLDER;
use prelude::Postfix;

use crate::{CompilationProfile, CompilerConfig, HostLanguage, IncludeFile, IsoSourceKind};

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("invalid source_files glob {glob}: {source}")]
pub struct InvalidGlob {
    pub glob: String,
    pub source: globset::Error,
}

impl From<InvalidGlob> for Diagnostic {
    fn from(error: InvalidGlob) -> Self {
        Diagnostic::new(error.to_string(), None)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectGlobs {
    pub source_files: Globs,
    /// This is `<output_directory>/__isograph`, or `__isograph` when the config
    /// has no `output_directory`.
    artifact_folder: PathBuf,
}

impl ProjectGlobs {
    pub fn new(config: &CompilerConfig) -> Result<Self, InvalidGlob> {
        ProjectGlobs {
            source_files: Globs::parse(config.source_files.as_slice())?,
            artifact_folder: config
                .artifact_folder
                .as_ref()
                .map_or(Path::new(ISOGRAPH_FOLDER), AsRef::as_ref)
                .to_owned(),
        }
        .wrap_ok()
    }

    /// The folder is relative to the config's directory.
    fn artifact_folder(&self) -> &Path {
        self.artifact_folder.as_path()
    }

    pub fn absolute_artifact_folder(&self, config_directory: &Path) -> PathBuf {
        config_directory.join(self.artifact_folder.reference())
    }

    pub fn is_in_artifact_folder(&self, path: &Path, config_directory: &Path) -> bool {
        path.starts_with(self.absolute_artifact_folder(config_directory))
    }

    /// `directory` is absolute.
    pub fn directory_walk(&self, directory: &Path, config_directory: &Path) -> DirectoryWalk {
        if self.is_in_artifact_folder(directory, config_directory) {
            return DirectoryWalk::Skip;
        }
        let Ok(relative) = directory.strip_prefix(config_directory) else {
            return DirectoryWalk::Enter;
        };
        self.source_files.directory_walk(relative)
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
}

/// A list of include globs and `!` exclude globs, in which the last pattern
/// that matches a path decides.
#[derive(Clone, Debug, PartialEq)]
pub struct Globs {
    patterns: Vec<GlobPattern>,
}

#[derive(Clone, Debug)]
struct GlobPattern {
    exclude: ExcludeGlob,
    /// Every path that the glob matches starts with these components.
    literal_prefix: PathBuf,
    glob: Glob,
    matcher: GlobMatcher,
}

/// The matcher and the prefix come from the glob.
impl PartialEq for GlobPattern {
    fn eq(&self, other: &Self) -> bool {
        self.exclude == other.exclude && self.glob == other.glob
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
                let glob = Glob::new(glob_str).map_err(|source| InvalidGlob {
                    glob: raw.clone(),
                    source,
                })?;
                GlobPattern {
                    exclude,
                    literal_prefix: literal_prefix(glob_str),
                    matcher: glob.compile_matcher(),
                    glob,
                }
                .wrap_ok()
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

    fn directory_walk(&self, relative: &Path) -> DirectoryWalk {
        self.patterns
            .iter()
            .fold(DirectoryWalk::Skip, |walk, pattern| match pattern.exclude {
                ExcludeGlob::Include if pattern.can_match_in(relative) => DirectoryWalk::Enter,
                ExcludeGlob::Exclude if pattern.matches_all_in(relative) => DirectoryWalk::Skip,
                ExcludeGlob::Include | ExcludeGlob::Exclude => walk,
            })
    }
}

impl GlobPattern {
    fn can_match_in(&self, directory: &Path) -> bool {
        self.literal_prefix.starts_with(directory)
            || directory.starts_with(self.literal_prefix.reference())
    }

    fn matches_all_in(&self, directory: &Path) -> bool {
        // A final `**` matches every path below a directory, so such a glob
        // that matches one child matches all of them.
        let glob = self.glob.glob();
        (glob == "**" || glob.ends_with("/**")) && self.matcher.is_match(directory.join("child"))
    }
}

/// `Skip` means that no source file can be in the directory.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DirectoryWalk {
    Enter,
    Skip,
}

fn literal_prefix(glob: &str) -> PathBuf {
    glob.split('/')
        .take_while(|component| !component.contains(['*', '?', '[', '{', '}', '\\']))
        .collect::<PathBuf>()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use prelude::Postfix;

    use super::{DirectoryWalk, Globs};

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

    fn walk(globs: &[&str], directory: &str) -> DirectoryWalk {
        Globs::parse(
            globs
                .iter()
                .map(|glob| (*glob).to_owned())
                .collect::<Vec<_>>()
                .as_slice(),
        )
        .expect("the test globs are valid")
        .directory_walk(Path::new(directory))
    }

    #[test]
    fn a_walk_enters_the_directories_above_and_below_a_literal_prefix() {
        let one = ["a/b/*.ts", "!c/**"];
        for directory in ["", "a", "a/b", "a/b/c"] {
            assert_eq!(walk(&one, directory), DirectoryWalk::Enter, "{directory}");
        }
        for directory in ["c", "ab", "a/c", "node_modules"] {
            assert_eq!(walk(&one, directory), DirectoryWalk::Skip, "{directory}");
        }
        for glob in ["*.ts", "{a,b}/x.ts", "}a/?", "[a]/x.ts", "**/x.ts"] {
            assert_eq!(walk(&[glob], "a"), DirectoryWalk::Enter, "{glob}");
        }
    }

    #[test]
    fn a_walk_skips_a_directory_whose_files_are_all_excluded() {
        let private = ["src/**", "!src/private/**"];
        assert_eq!(walk(&private, "src"), DirectoryWalk::Enter);
        assert_eq!(walk(&private, "src/private"), DirectoryWalk::Skip);
        assert_eq!(walk(&private, "src/private/a"), DirectoryWalk::Skip);
        assert_eq!(walk(&private, "src/private2"), DirectoryWalk::Enter);
        for exclude in ["!a/*", "!a", "!a/**/*.ts"] {
            assert_eq!(
                walk(&["**", exclude], "a"),
                DirectoryWalk::Enter,
                "{exclude}"
            );
        }
        assert_eq!(walk(&["**", "!**"], ""), DirectoryWalk::Skip);
        let modules = ["**/*.ts", "!**/node_modules/**"];
        assert_eq!(walk(&modules, "a/node_modules/b"), DirectoryWalk::Skip);

        let included_again = ["**", "!a/**", "a/b/*.ts"];
        assert_eq!(walk(&included_again, "a"), DirectoryWalk::Enter);
        assert_eq!(walk(&included_again, "a/b"), DirectoryWalk::Enter);
        assert_eq!(walk(&included_again, "a/c"), DirectoryWalk::Skip);
    }

    #[test]
    fn globs_are_equal_if_their_patterns_are() {
        let globs = |pattern: &str| {
            Globs::parse(pattern.to_owned().wrap_vec().as_slice()).expect("the pattern is valid")
        };
        assert_eq!(globs("src/a.ts"), globs("src/a.ts"));
        assert_ne!(globs("src/a.ts"), globs("src/b.ts"));
        assert_ne!(globs("src/a.ts"), globs("!src/a.ts"));
    }
}
