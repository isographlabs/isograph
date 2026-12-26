//! The part of the Babel plugin that does not need Babel. It runs as WASM and
//! says which calls of a file the plugin replaces, and with what.

#[cfg(target_family = "wasm")]
mod exports;

use std::borrow::Cow;
use std::path::Path;

use iso_calls::{
    IsoCall, IsoLiteral, IsoMistake, IsoValue, LoadableHash, UNKNOWN_KEYWORD, parse_file,
    parser_panicked, visit_unmarked_iso_calls,
};
use isograph_config::IsographProjectConfig;
use prelude::Postfix;
use serde::Serialize;
use swc_common::Span;
use swc_ecma_ast::Program;

pub struct PluginFile<'a> {
    /// The absolute path of the file.
    pub filename: &'a str,
    /// The absolute path of the directory of the config.
    pub root: &'a str,
    /// The text of the config.
    pub config: &'a str,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value")]
pub enum CompiledFile {
    Replacements(Vec<ReplacedCall>),
    /// The first mistake. Babel can report only one error for a file.
    Mistake(Mistake),
    /// The file does not parse. It contains the word `iso`, but maybe no call
    /// of it.
    SyntaxError(Mistake),
    InvalidConfig(String),
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ReplacedCall {
    /// A call expression.
    pub call: Range,
    pub replacement: Replacement,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value")]
pub enum Replacement {
    Undefined,
    /// The statement that is the call is removed.
    NoStatement,
    /// The first argument of the call.
    Argument,
    /// `x => x`
    Identity,
    /// The default export of the file with this path.
    Loadable(String),
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Mistake {
    pub range: Range,
    pub message: String,
}

/// A range of the text, in UTF-16 code units, as the positions of Babel.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Range {
    pub start: usize,
    pub end: usize,
}

pub fn compile_file(file: &PluginFile<'_>, text: &str) -> CompiledFile {
    let config = match IsographProjectConfig::from_json(file.config) {
        Ok(config) => config,
        Err(error) => return CompiledFile::InvalidConfig(error.to_string()),
    };
    match parse_file(Path::new(file.filename), text) {
        Ok(Some(program)) => replaced_calls(program, file, config.reference(), text).map_or_else(
            |mistake| CompiledFile::Mistake(reported(mistake, text)),
            CompiledFile::Replacements,
        ),
        Ok(None) => CompiledFile::Replacements(Vec::new()),
        Err(error) => CompiledFile::SyntaxError(reported(error, text)),
    }
}

/// The result for a file on which the parser panicked. A panic stops a WASM
/// instance, so another instance has to answer.
pub fn compile_file_after_panic(text: &str) -> CompiledFile {
    parser_panicked(text).map_or(CompiledFile::Replacements(Vec::new()), |error| {
        CompiledFile::SyntaxError(reported(error, text))
    })
}

fn reported(mistake: IsoMistake, text: &str) -> Mistake {
    Mistake {
        range: utf16_range(mistake.span, text),
        message: mistake.message.into_owned(),
    }
}

/// Fails with the first mistake of the file.
fn replaced_calls(
    program: Program,
    file: &PluginFile<'_>,
    config: &IsographProjectConfig,
    text: &str,
) -> Result<Vec<ReplacedCall>, IsoMistake> {
    let mut calls = Vec::new();
    let mut first_mistake = None;
    visit_unmarked_iso_calls(program, |call| {
        let replaced = call.and_then(|call| match call {
            IsoCall::Declaration(literal) => (literal.span, Replacement::NoStatement).wrap_ok(),
            IsoCall::Expression(call) => {
                replaced_expression(call.literal.reference(), file, config)
            }
        });
        match replaced {
            Ok((span, replacement)) => calls.push(ReplacedCall {
                call: utf16_range(span, text),
                replacement,
            }),
            Err(mistake) => {
                first_mistake.get_or_insert(mistake);
            }
        }
    });
    first_mistake.map_or(calls.wrap_ok(), Err)
}

fn replaced_expression(
    literal: &IsoLiteral<'_>,
    file: &PluginFile<'_>,
    config: &IsographProjectConfig,
) -> Result<(Span, Replacement), IsoMistake> {
    let mistake = |message| IsoMistake {
        span: literal.span,
        message,
    };
    let value = literal
        .value()
        .unwrap_or_else(|| mistake(Cow::Borrowed(UNKNOWN_KEYWORD)).wrap_err())?;
    let outer_call = literal.outer_call.map_or(literal.span, |call| call.span);
    match value {
        IsoValue::Entity(None) => (outer_call, Replacement::Undefined),
        IsoValue::Entity(Some(_)) => (outer_call, Replacement::Argument),
        IsoValue::Field(function) if function.spread.is_none() => {
            (outer_call, Replacement::Argument)
        }
        IsoValue::Field(_) => (literal.span, Replacement::Identity),
        IsoValue::Fn(_) => {
            let path = LoadableHash::of(literal.text.raw.as_str())
                .import_path(Path::new(file.filename), config, Path::new(file.root))
                .map_err(|error| mistake(error.to_string().to()))?;
            (
                literal.span,
                Replacement::Loadable(path.display().to_string()),
            )
        }
    }
    .wrap_ok()
}

/// SWC counts bytes of UTF-8.
fn utf16_range(span: Span, text: &str) -> Range {
    let position = |byte: u32| text[..byte as usize].encode_utf16().count();
    Range {
        start: position(span.lo.0),
        end: position(span.hi.0),
    }
}

#[cfg(test)]
mod tests {
    use prelude::Postfix;

    use super::{CompiledFile, PluginFile, compile_file, compile_file_after_panic};

    fn compile(config: &str, text: &str) -> CompiledFile {
        let file = PluginFile {
            filename: "/project/src/a.ts",
            root: "/project",
            config,
        };
        compile_file(file.reference(), text)
    }

    #[test]
    fn a_range_counts_utf16_code_units() {
        let text = "const s = '\u{1f600}\u{e9}'; iso(`entity X`)();";
        let CompiledFile::Replacements(calls) = compile(r#"{"source_files":[]}"#, text) else {
            panic!("the text has no mistake");
        };
        let units = text.encode_utf16().collect::<Vec<_>>();
        let [call] = calls.as_slice() else {
            panic!("the text has one literal");
        };
        assert_eq!(
            String::from_utf16_lossy(&units[call.call.start..call.call.end]),
            "iso(`entity X`)()"
        );
    }

    #[test]
    fn a_file_that_makes_the_parser_panic_has_an_error_only_with_a_literal() {
        assert!(matches!(
            compile_file_after_panic("-`\\u`; iso(`entity X`)();"),
            CompiledFile::SyntaxError(error) if error.range.start == 7
        ));
        assert_eq!(
            compile_file_after_panic("-`\\u`;"),
            CompiledFile::Replacements(Vec::new())
        );
    }

    #[test]
    fn an_unknown_key_of_the_config_is_an_error() {
        assert!(matches!(
            compile(r#"{"source_files":[],"output_dir":"src"}"#, ""),
            CompiledFile::InvalidConfig(message)
                if message.starts_with("The config is not valid: unknown field `output_dir`")
        ));
    }
}
