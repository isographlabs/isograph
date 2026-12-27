use std::path::{Component, Path, PathBuf, is_separator};

use common_lang_types::{
    AbsolutePath, ArtifactFolder, CurrentWorkingDirectory, Diagnostic, RelativePathToSourceFile,
};
use globset::{Glob, GlobBuilder, GlobMatcher};
use intern::Lookup;
use isograph_config::{IsographProjectConfig, RelativePathToArtifactFolder};
use prelude::Postfix;

use crate::built_ins_file::is_in_sources_folder;
use crate::{CompilationProfile, HostLanguage, IncludeFile, IsoSourceKind};

/// The index of a pattern in `source_files`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PatternIndex(pub usize);

#[derive(Clone, Debug, PartialEq)]
pub struct ProjectGlobs {
    source_files: Globs,
    artifact_folder: RelativePathToArtifactFolder,
}

impl ProjectGlobs {
    pub fn new(config: &IsographProjectConfig) -> Result<Self, Diagnostic<PatternIndex>> {
        ProjectGlobs {
            source_files: Globs::parse(config.source_files.as_slice())?,
            artifact_folder: config.artifact_folder.clone(),
        }
        .wrap_ok()
    }

    pub fn absolute_artifact_folder(
        &self,
        config_directory: CurrentWorkingDirectory,
    ) -> ArtifactFolder {
        config_directory.join_artifact_folder(self.artifact_folder.reference())
    }

    pub fn is_in_artifact_folder(
        &self,
        path: &AbsolutePath,
        config_directory: CurrentWorkingDirectory,
    ) -> bool {
        path.as_path()
            .starts_with(self.absolute_artifact_folder(config_directory).as_path())
    }

    pub fn directory_walk(
        &self,
        directory: &AbsolutePath,
        config_directory: CurrentWorkingDirectory,
    ) -> DirectoryWalk {
        if self.is_in_artifact_folder(directory, config_directory) {
            return DirectoryWalk::Skip;
        }
        let Ok(relative) = directory.as_path().strip_prefix(config_directory.as_path()) else {
            return DirectoryWalk::Enter;
        };
        self.source_files.directory_walk(relative)
    }

    /// Whether a pattern of the config includes the path. A path outside the
    /// config directory is not included.
    pub fn matches_source_files(
        &self,
        path: &AbsolutePath,
        config_directory: CurrentWorkingDirectory,
    ) -> bool {
        path.as_path()
            .strip_prefix(config_directory.as_path())
            .is_ok_and(|relative| self.source_files.contains(relative))
    }

    /// The same check as `should_include_source_file` for a path that is
    /// possibly not UTF-8.
    pub fn should_include_file<TProfile: CompilationProfile>(
        &self,
        file: &AbsolutePath,
        config_directory: CurrentWorkingDirectory,
    ) -> IncludeFile {
        match file.as_path().strip_prefix(config_directory.as_path()) {
            Ok(relative) => self.should_include::<TProfile>(file, relative, config_directory),
            Err(_) => IncludeFile::Skip,
        }
    }

    pub fn should_include_source_file<TProfile: CompilationProfile>(
        &self,
        path: RelativePathToSourceFile,
        config_directory: CurrentWorkingDirectory,
    ) -> IncludeFile {
        self.should_include::<TProfile>(
            config_directory.join(path).reference(),
            Path::new(path.lookup()),
            config_directory,
        )
    }

    /// The globs match `relative`, which is the same path as `file`.
    fn should_include<TProfile: CompilationProfile>(
        &self,
        file: &AbsolutePath,
        relative: &Path,
        config_directory: CurrentWorkingDirectory,
    ) -> IncludeFile {
        if self.is_in_artifact_folder(file, config_directory)
            || !self.source_files.contains(relative)
        {
            return IncludeFile::Skip;
        }
        can_hold_literals::<TProfile>(relative)
    }
}

/// Whether the name of the file is that of a file with iso literals.
pub(crate) fn can_hold_literals<TProfile: CompilationProfile>(relative: &Path) -> IncludeFile {
    match IsoSourceKind::of_path(relative) {
        IsoSourceKind::Standalone => IncludeFile::Include,
        IsoSourceKind::Embedded => TProfile::HostLanguage::should_include_source_file(relative),
    }
}

/// A list of include globs and `!` exclude globs, in which the last pattern
/// that matches a path decides. No pattern matches a file in the sources folder
/// of an artifact folder.
#[derive(Clone, Debug, PartialEq)]
struct Globs {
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
    fn parse(globs: &[String]) -> Result<Self, Diagnostic<PatternIndex>> {
        let patterns = globs
            .iter()
            .enumerate()
            .map(|(index, raw)| {
                let (exclude, glob_str) = match raw.strip_prefix('!') {
                    Some(rest) => (ExcludeGlob::Exclude, rest),
                    None => (ExcludeGlob::Include, raw.as_str()),
                };
                let glob = GlobBuilder::new(glob_str)
                    .literal_separator(true)
                    .build()
                    .map_err(|error| {
                        Diagnostic::new(
                            format!("invalid source_files glob {raw}: {error}"),
                            PatternIndex(index),
                        )
                    })?;
                let literal_prefix = glob_str
                    .split('/')
                    .take_while(|component| !component.contains(['*', '?', '[', '{', '}', '\\']))
                    .collect::<PathBuf>();
                // `..` after a wildcard is valid, because `**/../a` matches
                // `../a`.
                let two_dots_after_a_name = literal_prefix
                    .components()
                    .skip_while(|component| matches!(component, Component::ParentDir))
                    .any(|component| matches!(component, Component::ParentDir));
                if two_dots_after_a_name
                    || glob_str.split(is_separator).any(|segment| segment == ".")
                    || matches!(
                        Path::new(glob_str).components().next(),
                        Some(Component::Prefix(_) | Component::RootDir)
                    )
                {
                    return Diagnostic::new(
                        format!(
                            "invalid source_files glob {raw}: a pattern is compared with paths \
                             relative to the folder of the config file, so it cannot start with \
                             `/`, no segment can be `.`, and `..` cannot come after the name of a \
                             folder"
                        ),
                        PatternIndex(index),
                    )
                    .wrap_err();
                }
                GlobPattern {
                    exclude,
                    literal_prefix,
                    matcher: glob.compile_matcher(),
                    glob,
                }
                .wrap_ok()
            })
            .collect::<Result<Vec<_>, _>>()?;
        Globs { patterns }.wrap_ok()
    }

    fn contains(&self, relative: &Path) -> bool {
        if is_in_sources_folder(relative) {
            return false;
        }
        let last_match = self
            .patterns
            .iter()
            .rev()
            .find(|pattern| pattern.matcher.is_match(relative));
        match last_match.map(|pattern| pattern.exclude) {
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

    #[test]
    fn no_glob_contains_a_file_in_the_sources_folder_of_an_artifact_folder() {
        let globs = Globs::parse(&["**/*.iso".to_owned()]).expect("valid glob");
        assert!(globs.contains(Path::new("sources/a.iso")));
        for path in [
            "__isograph/sources/built_ins.iso",
            "old/__isograph/sources/a.iso",
            "old/__isograph/sources/b/a.iso",
        ] {
            assert!(!globs.contains(Path::new(path)), "{path}");
        }
    }

    #[test]
    fn a_star_does_not_match_a_separator() {
        let globs = Globs::parse(&["src/*.ts".to_owned()]).expect("valid glob");
        assert!(globs.contains(Path::new("src/a.ts")));
        assert!(!globs.contains(Path::new("src/a/b.ts")));
    }

    #[test]
    fn two_stars_that_are_not_a_whole_path_segment_are_an_error() {
        for glob in ["src/**.ts", "**.iso", "src/a**/x.ts"] {
            assert!(Globs::parse(&[glob.to_owned()]).is_err(), "{glob}");
        }
    }

    #[test]
    fn a_pattern_that_cannot_match_a_relative_path_is_an_error() {
        for glob in ["./src/**/*.ts", "/abs/src/*.ts", "src/../lib/*.ts"] {
            assert!(Globs::parse(&[glob.to_owned()]).is_err(), "{glob}");
        }
    }

    #[test]
    fn two_dots_after_a_wildcard_can_match_the_start_of_a_path() {
        let globs = Globs::parse(&["**/../shared/*.ts".to_owned()]).expect("valid glob");
        assert!(globs.contains(Path::new("../shared/a.ts")));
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
    fn a_pattern_with_a_dot_segment_after_a_folder_is_an_error() {
        assert!(Globs::parse(&["src/./*.ts".to_owned()]).is_err());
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
