use std::path::Path;

use common_lang_types::{Diagnostic, DiagnosticResult};
use dprint_plugin_typescript::configuration::{
    Configuration, ConfigurationBuilder, OperatorPosition, QuoteProps, QuoteStyle, Semicolons,
    SortOrder, TrailingCommas, UseParentheses,
};
use dprint_plugin_typescript::{FormatTextOptions, format_text};
use isograph_compiler::ArtifactPath;
use prelude::Postfix;

/// These settings mirror the repo's `.prettierrc.json`.
pub(crate) fn configuration() -> Configuration {
    ConfigurationBuilder::new()
        .line_width(80)
        .indent_width(2)
        .use_tabs(false)
        .quote_style(QuoteStyle::PreferSingle)
        .quote_props(QuoteProps::AsNeeded)
        .semicolons(Semicolons::Always)
        .trailing_commas(TrailingCommas::OnlyMultiLine)
        .arrow_function_use_parentheses(UseParentheses::Force)
        .binary_expression_operator_position(OperatorPosition::SameLine)
        .module_sort_import_declarations(SortOrder::Maintain)
        .import_declaration_sort_named_imports(SortOrder::Maintain)
        .module_blank_lines_after_imports(1)
        .build()
}

pub(crate) fn formatted(
    configuration: &Configuration,
    path: &ArtifactPath,
    text: String,
) -> DiagnosticResult<String> {
    format_text(FormatTextOptions {
        path: Path::new(path.as_str()),
        extension: None,
        text: text.as_str().to(),
        config: configuration,
        external_formatter: None,
        arena_pool: None,
    })
    .map_err(|error| {
        Diagnostic::new(
            format!(
                "The generated artifact `{}` could not be formatted: {error}",
                path.as_str()
            ),
            None,
        )
    })
    .map(|formatted| formatted.unwrap_or(text))
}
