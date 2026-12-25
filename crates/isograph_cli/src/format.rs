use std::borrow::{Borrow, Cow};
use std::io;
use std::path::{Component, Path};
use std::process::ExitCode;

use common_lang_types::{AbsolutePath, DiagnosticResult};
use intern::Lookup;
use isograph_compiler::{
    CompilationProfile, FileSpan, HostLanguage, IsoLiteralStartIndex, IsoSourceKind, LiteralSpan,
    standalone_declaration_error,
};
use isograph_lsp::LineIndex;
use isograph_parser::{
    Comment, LineEnding, ParsedIsoLiteral, Spacing, StandaloneItem, format_recorded,
    format_standalone_declaration, line_width, parse_iso_literal, standalone_items,
};
use prelude::Postfix;

use crate::ConfigFlag;
use crate::discover::{self, DiscoverError};
use crate::watch;

#[derive(clap::Args)]
pub(crate) struct FormatArgs {
    #[command(flatten)]
    pub id: ConfigFlag,
    /// Report unformatted files and exit with failure without writing changes.
    #[arg(long)]
    check: bool,
}

#[derive(Debug, thiserror::Error)]
enum FormatError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
}

#[expect(clippy::print_stderr)]
pub(crate) fn run<TProfile: CompilationProfile>(args: FormatArgs) -> ExitCode {
    let mut status = ExitCode::SUCCESS;
    let mut report = |message: String| {
        eprintln!("{message}");
        status = ExitCode::FAILURE;
    };
    if let Err(error) = format_project::<TProfile>(args, &mut report) {
        report(error.to_string());
    }
    status
}

fn format_project<TProfile: CompilationProfile>(
    args: FormatArgs,
    report: &mut impl FnMut(String),
) -> Result<(), FormatError> {
    let config_path = discover::config_path(args.id.config.as_deref())?;
    let globs = discover::load_project(config_path.reference()).map_err(DiscoverError::Load)?;
    let directory = config_path.directory();
    watch::visit_source_paths(
        config_path.reference(),
        AbsolutePath::from(directory).reference(),
        globs.reference(),
        watch::Symlinks::Skip,
        |file| {
            let source = file.and_then(|path| {
                watch::read_source_file::<TProfile>(directory, globs.reference(), path.reference())
            });
            let watch::SourceFile {
                path,
                relative,
                text: contents,
            } = match source {
                Ok(Some(file)) => file,
                Ok(None) => return,
                Err(error) => return report(error.to_string()),
            };
            if !matches!(
                Path::new(relative.lookup()).components().next(),
                Some(Component::Normal(_))
            ) {
                return report(format!(
                    "{} is outside the project",
                    path.as_path().display()
                ));
            }
            let Ok(Some(formatted)) =
                format_file::<TProfile>(path.as_path(), contents.as_str(), report).inspect_err(
                    |error| report(format!("{}: {}", path.as_path().display(), error.message)),
                )
            else {
                return;
            };
            if args.check {
                report(format!("{} needs formatting", path.as_path().display()));
            } else if let Err(error) =
                write_file(path.reference(), contents.as_str(), formatted.as_str())
            {
                report(format!(
                    "could not format {}: {error}",
                    path.as_path().display()
                ));
            }
        },
    );
    ().wrap_ok()
}

fn format_file<TProfile: CompilationProfile>(
    path: &Path,
    contents: &str,
    report: &mut impl FnMut(String),
) -> DiagnosticResult<Option<String>> {
    let kind = IsoSourceKind::of_path(path);
    let mut index = None;
    let parse = parse_for_formatting(kind, parse_iso_literal, |span, error| {
        let index = index.get_or_insert_with(|| LineIndex::new(contents));
        let start = index.range(span).start;
        report(format!(
            "{}:{}:{}: {error}",
            path.display(),
            start.line + 1,
            start.character + 1
        ));
    });
    if kind == IsoSourceKind::Standalone {
        return format_standalone(contents, parse).wrap_ok();
    }
    let ranges = TProfile::HostLanguage::extract_iso_literals_for_formatting(path, contents)?;
    let mut out = String::new();
    let mut cursor = 0;
    for (span, formatted) in format_literals(contents, ranges, parse) {
        let range = span.0.as_usize_range();
        out.push_str(&contents[cursor..range.start]);
        out.push_str(formatted.as_str());
        cursor = range.end;
    }
    if cursor == 0 {
        return None.wrap_ok();
    }
    out.push_str(&contents[cursor..]);
    out.wrap_some().wrap_ok()
}

pub(crate) fn parse_for_formatting<P: Borrow<ParsedIsoLiteral>>(
    kind: IsoSourceKind,
    mut parse: impl FnMut(&str) -> P,
    mut report: impl FnMut(FileSpan, &str),
) -> impl FnMut(IsoLiteralStartIndex, &str) -> Option<P> {
    move |start, text| {
        let mut diagnostic = |span: LiteralSpan, error: &str| report(span.in_file(start), error);
        if kind == IsoSourceKind::Standalone
            && let Some(error) = standalone_declaration_error(text)
        {
            diagnostic(error.location, error.message.lookup());
            return None;
        }
        let parsed = parse(text);
        let errors = parsed.borrow().errors.as_slice();
        if errors.is_empty() {
            return parsed.wrap_some();
        }
        for error in errors {
            diagnostic(error.location, error.message.lookup());
        }
        None
    }
}

/// One blank line stands between two declarations without a comment between
/// them. A comment keeps its place, which is on the line of the item before it,
/// on the next line, or after a blank line.
pub(crate) fn format_standalone<P: Borrow<ParsedIsoLiteral>>(
    contents: &str,
    mut parse: impl FnMut(IsoLiteralStartIndex, &str) -> Option<P>,
) -> Option<String> {
    let ending = LineEnding::of_file(contents);
    let mut out = String::with_capacity(contents.len());
    if contents.starts_with('\u{feff}') {
        out.push('\u{feff}');
    }
    let mut items = standalone_items(contents).enumerate().peekable();
    while let Some((i, item)) = items.next() {
        let range = match item.reference() {
            StandaloneItem::Declaration(range) => range.clone(),
            StandaloneItem::Comment(comment) => comment.location.as_usize_range(),
        };
        let text = &contents[range.clone()];
        let formatted = match item.reference() {
            StandaloneItem::Comment(comment) if comment.item == Comment::Closed => {
                Cow::Borrowed(text).wrap_some()
            }
            // The parser reports the unclosed comment.
            StandaloneItem::Declaration(_) | StandaloneItem::Comment(_) => {
                parse(IsoLiteralStartIndex(range.start), text).map(|parsed| {
                    let tokens = parsed.borrow().tokens.as_slice();
                    Cow::Owned(format_standalone_declaration(text, tokens, ending))
                })
            }
        };
        let Some((_, next)) = items.peek() else {
            match formatted {
                Some(formatted) => {
                    out.push_str(formatted.as_ref());
                    out.push_str(ending.as_str());
                }
                None if i == 0 => return None,
                // A trailing newline would become part of an unterminated
                // string or comment.
                None => out.push_str(&contents[range.start..]),
            }
            break;
        };
        out.push_str(formatted.as_deref().unwrap_or(text));
        let spacing = match (item, next) {
            (StandaloneItem::Declaration(_), StandaloneItem::Declaration(_)) => Spacing::BlankLine,
            (StandaloneItem::Comment(_), _) | (_, StandaloneItem::Comment(_)) => {
                Spacing::before(&contents[range.end..])
            }
        };
        match spacing {
            Spacing::SameLine => out.push(' '),
            Spacing::NextLine => out.push_str(ending.as_str()),
            Spacing::BlankLine => {
                out.push_str(ending.as_str());
                out.push_str(ending.as_str());
            }
        }
    }
    if out == contents {
        None
    } else {
        out.wrap_some()
    }
}

/// The literals whose text changes, with their new texts.
///
/// The host suffix ends at the next line break or the next literal.
/// Each prefix includes the formatted width of earlier calls on the line.
pub(crate) fn format_literals<P: Borrow<ParsedIsoLiteral>>(
    contents: &str,
    ranges: Vec<FileSpan>,
    mut parse: impl FnMut(IsoLiteralStartIndex, &str) -> Option<P>,
) -> impl Iterator<Item = (FileSpan, String)> {
    let line_ending = LineEnding::of_file(contents);
    let mut literals = ranges
        .into_iter()
        .filter_map(move |span| {
            let range = span.0.as_usize_range();
            let parsed = parse(IsoLiteralStartIndex(range.start), &contents[range])?;
            (span, parsed).wrap_some()
        })
        .peekable();
    let source = contents.strip_prefix('\u{feff}').unwrap_or(contents);
    let mut previous_end = contents.len() - source.len();
    let mut indent = leading_indent(source);
    let mut column = 0;
    std::iter::from_fn(move || {
        let (span, parsed) = literals.next()?;
        let range = span.0.as_usize_range();
        let between = &contents[previous_end..range.start];
        let prefix = if let Some((_, line)) = between.rsplit_once(['\r', '\n']) {
            indent = leading_indent(line);
            line_width(line)
        } else {
            column + line_width(between)
        };
        let end = literals
            .peek()
            .map_or(contents.len(), |(next, _)| next.0.as_usize_range().start);
        let suffix = &contents[range.end..end];
        let suffix = suffix
            .split_once(['\r', '\n'])
            .map_or(suffix, |(line, _)| line);
        // A standalone block needs its final newline before the closing fence.
        let host_width = (prefix > line_width(indent))
            .to_option()
            .map(|()| prefix + line_width(suffix));
        previous_end = range.end;
        let formatted = format_recorded(
            &contents[range],
            parsed.borrow(),
            line_ending,
            indent,
            host_width,
        );
        column = formatted.rsplit_once(['\r', '\n']).map_or_else(
            || prefix + line_width(formatted.as_str()),
            |(_, last)| line_width(last),
        );
        (span, formatted).wrap_some()
    })
    .filter(|(span, formatted)| formatted != &contents[span.0.as_usize_range()])
}

fn leading_indent(line: &str) -> &str {
    let end = line
        .find(|c| !matches!(c, ' ' | '\t'))
        .unwrap_or(line.len());
    &line[..end]
}

fn write_file(path: &AbsolutePath, original: &str, formatted: &str) -> io::Result<()> {
    let temp = crate::write_file::stage_file(path, formatted)?;
    if std::fs::read_to_string(path.as_path())? != original {
        return io::Error::other("the file changed during formatting").wrap_err();
    }
    crate::write_file::replace_file(temp, path)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use prelude::Postfix;

    use super::{FormatArgs, format_file, format_project};
    use crate::ConfigFlag;
    use crate::test_profile::TestProfile;

    #[test]
    fn formatting_a_project_formats_a_file_with_a_long_path() {
        let dir = tempfile::tempdir().expect("a test can create a temp directory");
        let config = dir.path().join("isograph.config.json");
        std::fs::write(config.reference(), r#"{"source_files":["**/*.iso"]}"#)
            .expect("a test can write a config file");
        // Windows has no plain form for a path of more than 260 characters.
        let folder = dir
            .path()
            .join("a".repeat(100))
            .join("b".repeat(100))
            .join("c".repeat(100));
        std::fs::create_dir_all(folder.reference()).expect("a test can create a folder");
        let file = folder.join("types.iso");
        std::fs::write(file.reference(), "struct  Id( String )").expect("a test can write a file");
        let args = FormatArgs {
            id: ConfigFlag {
                config: config.wrap_some(),
            },
            check: false,
        };
        let mut messages = Vec::new();
        format_project::<TestProfile>(args, &mut |message| messages.push(message))
            .expect("the config is valid");
        assert_eq!(messages, Vec::<String>::new());
        assert_eq!(
            std::fs::read_to_string(file).expect("the file is still there"),
            "struct Id(String)\n"
        );
    }

    #[test]
    fn formatting_a_standalone_file_preserves_the_bom_crlf_and_an_unterminated_string() {
        let format = |text| {
            format_file::<TestProfile>(Path::new("types.iso"), text, &mut |_| {})
                .expect("the fixture is a standalone file")
        };
        let text = "\u{feff}struct  Id( String )\r\nstruct Name(String) \"unfinished";
        let formatted = format(text).expect("the first declaration has extra spaces");
        assert_eq!(
            formatted,
            "\u{feff}struct Id(String)\r\n\r\nstruct Name(String) \"unfinished"
        );
        assert_eq!(format(formatted.as_str()), None);
    }

    #[test]
    fn formatting_a_standalone_file_keeps_the_place_of_each_comment() {
        let mut messages = Vec::new();
        let mut format = |text: &str| {
            format_file::<TestProfile>(Path::new("types.iso"), text, &mut |message| {
                messages.push(message);
            })
            .expect("the fixture is a standalone file")
        };
        for (text, expected) in [
            (
                "\n // only  \n\n\n/* comments */",
                "// only  \n\n/* comments */\n",
            ),
            (
                "// License\n\n\n  // About A\nstruct  A(String) // é\nstruct B(String)",
                "// License\n\n// About A\nstruct A(String) // é\nstruct B(String)\n",
            ),
            (
                "struct A(String)\n// a\n\nstruct B(String)\nstruct C(String)",
                "struct A(String)\n// a\n\nstruct B(String)\n\nstruct C(String)\n",
            ),
            (
                "/* a\r\n   b */   struct A{a:B}  /* c */\r\n// d",
                "/* a\r\n   b */ struct A {\r\n  a: B\r\n} /* c */\r\n// d\r\n",
            ),
            (
                "  // a\nstruct  A(String)\n  /* never closed",
                "// a\nstruct A(String)\n/* never closed",
            ),
            (
                "//  a\nstruct  A {\n  // inside\n}\n  // b",
                "//  a\nstruct  A {\n  // inside\n}\n// b\n",
            ),
        ] {
            assert_eq!(format(text).as_deref(), expected.wrap_some());
            assert_eq!(format(expected), None, "{expected:?}");
        }
        messages.dedup();
        assert_eq!(
            messages,
            [
                "types.iso:3:3: Unclosed '/*'",
                "types.iso:3:1: Unclosed '/*'",
                "types.iso:3:3: A comment is not allowed here. Comments can stand only outside of the declarations of a `.iso` file and in front of a top-level `fn`.",
            ]
        );
    }

    #[test]
    fn a_loadable_fits_only_if_the_indent_and_suffix_fit_too() {
        let format = |text| {
            format_file::<TestProfile>(Path::new("page.ts"), text, &mut |_| {})
                .expect("the fixture is valid TypeScript")
        };
        let line =
            "  const screens = iso(`fn() => MountRushmorePage`)(undefined, initialParameters)";
        assert_eq!(line.len(), 80);
        assert_eq!(format(line), None);
        assert_eq!(
            format(format!("{line};").as_str()).as_deref(),
            "  const screens = iso(`\n    fn() => MountRushmorePage\n  `)(undefined, initialParameters);".wrap_some()
        );
    }
}
