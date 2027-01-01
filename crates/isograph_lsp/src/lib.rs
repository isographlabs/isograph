mod code_action;
mod completion;
mod definition;
mod document_highlight;
mod file_diagnostics;
mod file_semantic_tokens;
mod folding;
mod hover;
mod line_index;
pub mod lsp_runtime_error;
#[cfg(test)]
mod lsp_test_profile;
mod markdown;
mod reference_index;
mod references;
mod rename;
mod semantic_tokens;

pub use code_action::code_actions_for_range;
pub use completion::completion_at_lsp_position;
pub use definition::{DefinitionTarget, definition_at_lsp_position};
pub use document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
pub use file_diagnostics::{
    FileDiagnostic, diagnostic, lsp_diagnostics_for_file, lsp_diagnostics_for_markdown_file,
};
pub use file_semantic_tokens::lsp_semantic_tokens_for_file;
pub use folding::folding_ranges;
pub use hover::hover_for_position;
pub use line_index::{LineIndex, file_line_index, iso_literal_line_index};
pub use markdown::{
    DocumentIsoLiteral, document_iso_literals, formatting_iso_literals, iso_blocks,
};
pub use references::{References, ReferencesUnderCursor, references_at_lsp_position};
pub use rename::{prepare_rename, rename};
pub use semantic_tokens::{semantic_token_legend, semantic_token_type};
