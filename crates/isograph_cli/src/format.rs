use std::borrow::Borrow;
use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use isograph_compiler::{
    CompilationProfile, FileSpan, HostLanguage, IsoLiteralStartIndex, LiteralSpan,
};
use isograph_lsp::LineIndex;
use isograph_parser::{
    LineEnding, ParsedIsoLiteral, format_recorded, line_width, parse_iso_literal,
};
use prelude::Postfix;
use tempfile::NamedTempFile;

use crate::ConfigFlag;
use crate::discover::{self, DiscoverError};
use crate::watch::{self, InvalidGlob, ProjectGlobs};

#[derive(clap::Args)]
pub(crate) struct FormatArgs {
    #[command(flatten)]
    id: ConfigFlag,
    /// Report unformatted files and exit with failure without writing changes.
    #[arg(long)]
    check: bool,
}

#[derive(Debug, thiserror::Error)]
enum FormatError {
    #[error("{0}")]
    Discover(#[from] DiscoverError),
    #[error("the config path has no parent directory")]
    NoConfigDirectory,
    #[error("{0}")]
    Globs(#[from] InvalidGlob),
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
    let config = discover::load_config(config_path.reference()).map_err(DiscoverError::Load)?;
    let directory = config_path.parent().ok_or(FormatError::NoConfigDirectory)?;
    let globs = ProjectGlobs::parse(
        config.source_files.as_slice(),
        config.output_directory.as_deref(),
    )?;
    watch::visit_source_paths(
        config_path.reference(),
        directory,
        globs.reference(),
        watch::Symlinks::Skip,
        |file| {
            let source = file.and_then(|path| {
                watch::read_source_file::<TProfile>(directory, globs.reference(), path.reference())
            });
            let (path, contents) = match source {
                Ok(Some(file)) => file,
                Ok(None) => return,
                Err(error) => return report(error.to_string()),
            };
            if !path.starts_with(directory) {
                return report(format!("{} is outside the project", path.display()));
            }
            let Some(formatted) =
                format_file::<TProfile>(path.reference(), contents.as_str(), report)
            else {
                return;
            };
            if args.check {
                report(format!("{} needs formatting", path.display()));
            } else if let Err(error) =
                write_file(path.reference(), contents.as_str(), formatted.as_str())
            {
                report(format!("could not format {}: {error}", path.display()));
            }
        },
    );
    ().wrap_ok()
}

fn format_file<TProfile: CompilationProfile>(
    path: &Path,
    contents: &str,
    report: &mut impl FnMut(String),
) -> Option<String> {
    let ranges = TProfile::HostLanguage::extract_iso_literals_for_formatting(path, contents)
        .inspect_err(|error| report(format!("{}: {}", path.display(), error.0.message)))
        .ok()?;
    let mut index = None;
    let literals = ranges.into_iter().filter_map(|span| {
        let range = span.0.as_usize_range();
        let text = &contents[range.clone()];
        let parsed = parse_iso_literal(text);
        if !parsed.errors.is_empty() {
            let index = index.get_or_insert_with(|| LineIndex::new(contents));
            parsed.errors.iter().for_each(|error| {
                let span = LiteralSpan(error.location).in_file(IsoLiteralStartIndex(range.start));
                let start = index.range(span).start;
                report(format!(
                    "{}:{}:{}: {}",
                    path.display(),
                    start.line + 1,
                    start.character + 1,
                    error.item
                ));
            });
            return None;
        }
        (span, parsed).wrap_some()
    });
    let mut out = String::new();
    let mut cursor = 0;
    for (span, formatted) in format_literals(contents, literals) {
        let range = span.0.as_usize_range();
        if formatted != contents[range.clone()] {
            out.push_str(&contents[cursor..range.start]);
            out.push_str(formatted.as_str());
            cursor = range.end;
        }
    }
    if cursor == 0 {
        return None;
    }
    out.push_str(&contents[cursor..]);
    out.wrap_some()
}

/// The host suffix ends at the next line break or the next literal.
/// Each prefix includes the formatted width of earlier calls on the line.
pub(crate) fn format_literals<P: Borrow<ParsedIsoLiteral>>(
    contents: &str,
    literals: impl Iterator<Item = (FileSpan, P)>,
) -> impl Iterator<Item = (FileSpan, String)> {
    let line_ending = LineEnding::of_file(contents);
    let mut literals = literals.peekable();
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
}

fn leading_indent(line: &str) -> &str {
    let end = line
        .find(|c| !matches!(c, ' ' | '\t'))
        .unwrap_or(line.len());
    &line[..end]
}

fn write_file(path: &Path, original: &str, formatted: &str) -> io::Result<()> {
    let directory = path.parent().ok_or(io::ErrorKind::InvalidInput)?;
    let permissions = path.metadata()?.permissions();
    if permissions.readonly() {
        return io::ErrorKind::PermissionDenied.to::<io::Error>().wrap_err();
    }
    let mut temp = NamedTempFile::new_in(directory)?;
    temp.write_all(formatted.as_bytes())?;
    temp.as_file().set_permissions(permissions)?;
    if std::fs::read_to_string(path)? != original {
        return io::Error::other("the file changed during formatting").wrap_err();
    }
    temp.persist(path)?;
    ().wrap_ok()
}
