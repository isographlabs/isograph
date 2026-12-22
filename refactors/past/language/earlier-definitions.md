# Earlier definitions in diagnostics

Upstream keeps the first declaration on a conflict and reports a nonfatal error at the later declaration (`../isograph/crates/isograph_schema/src/memoized/client_declaration_access.rs:158-176`). The editor links that error to the earlier declaration when the declaration has a location and the client advertises `textDocument.publishDiagnostics.relatedInformation`. The CLI uses the capability in `lsp-types` 0.97.0, `src/lib.rs:1270-1273`, when translating each diagnostic to the client protocol. A client that omits or declines the capability gets the primary error alone. The memo retains each file diagnostic independently of the protocol conversion. The LSP file memo asks the existing name lookup for that location only for a duplicate. Keeping the lookup in the LSP layer lets CLI text diagnostics stay unchanged. The adapter maps the definition to an editor URI and range through the existing go-to-definition conversion. Failure to locate the earlier declaration leaves the diagnostic visible. Markdown has only parse errors and never needs a related location.

## `crates/isograph_lsp/src/file_diagnostics.rs`

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, FileSpan, IsographDb, LiteralSpan, compiler_errors_in_file,
    parsed_iso_literal,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::markdown::document_iso_literals;
use crate::{LineIndex, iso_literal_line_index};

const DIAGNOSTIC_SOURCE: &str = "isograph";

#[memo]
pub fn lsp_diagnostics_for_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<lsp_types::Diagnostic>> {
    let errors = compiler_errors_in_file(db, client, path).as_ref()?;
    if errors.is_empty() {
        return Vec::new().wrap_some();
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
use common_lang_types::RelativePathToSourceFile;
use isograph_compiler::{
    ClientId, CompilationProfile, CompilerError, DefinitionLocation, DuplicateDefinitionError,
    IsographDb, LiteralSpan, ValidationError, compiler_errors_in_file, entity_named,
    parsed_iso_literal, selectable_named,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::iso_literal_line_index;
use crate::markdown::document_iso_literals;

const DIAGNOSTIC_SOURCE: &str = "isograph";

#[derive(Clone, Debug, PartialEq)]
pub struct FileDiagnostic {
    range: lsp_types::Range,
    message: String,
    related_definition: Option<DefinitionLocation>,
}

impl FileDiagnostic {
    pub fn into_lsp(
        self,
        location: impl FnOnce(DefinitionLocation) -> Option<lsp_types::Location>,
    ) -> lsp_types::Diagnostic {
        lsp_types::Diagnostic {
            range: self.range,
            severity: lsp_types::DiagnosticSeverity::ERROR.wrap_some(),
            source: DIAGNOSTIC_SOURCE.to_owned().wrap_some(),
            message: self.message,
            related_information: self.related_definition.and_then(location).map(|location| {
                lsp_types::DiagnosticRelatedInformation {
                    location,
                    message: "The earlier declaration.".to_owned(),
                }
                .wrap_vec()
            }),
            ..Default::default()
        }
    }
}

#[memo]
pub fn lsp_diagnostics_for_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic>> {
    let errors = compiler_errors_in_file(db, client, path).as_ref()?;
    if errors.is_empty() {
        return Vec::new().wrap_some();
```

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    errors
        .iter()
        .map(|error| diagnostic(line_index, error.location, error.item.to_string()))
        .collect::<Vec<_>>()
        .wrap_some()
}

/// Returns the parse errors of the iso literals of a Markdown document.
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    errors
        .iter()
        .map(|error| FileDiagnostic {
            range: line_index.range(error.location),
            message: error.item.to_string(),
            related_definition: match error.item.reference() {
                CompilerError::Validation(ValidationError::DuplicateDefinition(duplicate)) => {
                    earlier_definition(db, client, duplicate)
                }
                _ => None,
            },
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

fn earlier_definition<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    duplicate: &DuplicateDefinitionError,
) -> Option<DefinitionLocation> {
    match duplicate {
        DuplicateDefinitionError::Entity(name) => entity_named(db, client, name.dereference())
            .as_ref()
            .ok()
            .map(|entity| entity.definition),
        DuplicateDefinitionError::Selectable(field) => {
            selectable_named(db, client, field.0.entity, field.0.selectable)
                .as_ref()
                .ok()
                .map(|field| field.definition)
        }
    }
}

/// Returns the parse errors of the iso literals of a Markdown document.
```

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<lsp_types::Diagnostic>> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    literals
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic>> {
    let literals = document_iso_literals(db, client, path).as_ref()?;
    let line_index = iso_literal_line_index(db, client, path).as_ref()?;
    literals
```

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
            parsed_iso_literal(db, literal.iso_literal_text.clone())
                .errors
                .iter()
                .map(|error| {
                    diagnostic(
                        line_index,
                        LiteralSpan(error.location).in_file(literal.iso_literal_start_index),
                        error.item.to_string(),
                    )
                })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

fn diagnostic(
    line_index: &LineIndex,
    location: FileSpan,
    message: String,
) -> lsp_types::Diagnostic {
    lsp_types::Diagnostic {
        range: line_index.range(location),
        severity: lsp_types::DiagnosticSeverity::ERROR.wrap_some(),
        source: DIAGNOSTIC_SOURCE.to_owned().wrap_some(),
        message,
        ..Default::default()
    }
}

#[cfg(test)]
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
            parsed_iso_literal(db, literal.iso_literal_text.clone())
                .errors
                .iter()
                .map(|error| FileDiagnostic {
                    range: line_index.range(
                        LiteralSpan(error.location).in_file(literal.iso_literal_start_index),
                    ),
                    message: error.item.to_string(),
                    related_definition: None,
                })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[cfg(test)]
```

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
        s.intern().to()
    }

    fn diagnostics_of(contents: &str) -> Vec<lsp_types::Diagnostic> {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, contents.to_owned());
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
        s.intern().to()
    }

    fn diagnostics_of(contents: &str) -> Vec<super::FileDiagnostic> {
        let mut db = IsographDb::<TestProfile>::default();
        let path = intern_path("src/a.ts");
        db.insert_disk_file(path, SOURCE_FILE, contents.to_owned());
```

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
                .map(|error| error.item.to_string())
                .collect::<Vec<_>>()
        );
        assert!(diagnostics.iter().all(|diagnostic| {
            diagnostic.severity == lsp_types::DiagnosticSeverity::ERROR.wrap_some()
                && diagnostic.source == "isograph".to_owned().wrap_some()
                && diagnostic.code.is_none()
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
                .map(|error| error.item.to_string())
                .collect::<Vec<_>>()
        );
        assert!(diagnostics.into_iter().all(|diagnostic| {
            let diagnostic = diagnostic.into_lsp(|_| None);
            diagnostic.severity == lsp_types::DiagnosticSeverity::ERROR.wrap_some()
                && diagnostic.source == "isograph".to_owned().wrap_some()
                && diagnostic.code.is_none()
```

## `crates/isograph_lsp/src/lib.rs`

Before

```rust
// from crates/isograph_lsp/src/lib.rs
pub use completion::completion_at_lsp_position;
pub use definition::definition_at_lsp_position;
pub use document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
pub use file_diagnostics::{lsp_diagnostics_for_file, lsp_diagnostics_for_markdown_file};
pub use file_semantic_tokens::lsp_semantic_tokens_for_file;
pub use hover::hover_for_position;
pub use line_index::{LineIndex, iso_literal_line_index};
```

After

```rust
// from crates/isograph_lsp/src/lib.rs
pub use completion::completion_at_lsp_position;
pub use definition::definition_at_lsp_position;
pub use document_highlight::{TokenUnderCursor, token_range_at_lsp_position};
pub use file_diagnostics::{
    FileDiagnostic, lsp_diagnostics_for_file, lsp_diagnostics_for_markdown_file,
};
pub use file_semantic_tokens::lsp_semantic_tokens_for_file;
pub use hover::hover_for_position;
pub use line_index::{LineIndex, iso_literal_line_index};
```

## `crates/isograph_cli/src/adapter.rs`

Before

```rust
// from crates/isograph_cli/src/adapter.rs
    response.wrap_ok()
}

fn definition_lsp_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: DefinitionLocation,
```

After

```rust
// from crates/isograph_cli/src/adapter.rs
    response.wrap_ok()
}

pub(crate) fn definition_lsp_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    definition: DefinitionLocation,
```

## `crates/isograph_cli/src/diagnostics.rs`

Before

```rust
// from crates/isograph_cli/src/diagnostics.rs
fn publish_to_client<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    session: &mut LiveSession,
) -> Option<IsographEffect> {
    session
        .capabilities
        .text_document
        .as_ref()
        .and_then(|text_document| text_document.publish_diagnostics.as_ref())?;
    let previous = std::mem::take(&mut session.published_diagnostics);
    let mut current = client_diagnostics(db, client);
```

After

```rust
// from crates/isograph_cli/src/diagnostics.rs
fn publish_to_client<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    session: &mut LiveSession,
) -> Option<IsographEffect> {
    let capabilities = session
        .capabilities
        .text_document
        .as_ref()
        .and_then(|text_document| text_document.publish_diagnostics.as_ref())?;
    let previous = std::mem::take(&mut session.published_diagnostics);
    let mut current = client_diagnostics(db, client, capabilities);
```

Before

```rust
// from crates/isograph_cli/src/diagnostics.rs
fn client_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>> {
    let markdown_paths = db
        .all_editor_buffer_paths_of_client(client)
        .into_iter()
        .filter(|path| {
            document_language(db, client, path.dereference()).dereference()
                == DocumentLanguage::Markdown
        });
    db.editor_buffer_paths_of_client(client)
        .into_iter()
        .chain(markdown_paths)
        .map(|path| (path, document_diagnostics(db, client, path)))
        .filter_map(|(path, diagnostics)| {
            let diagnostics = diagnostics.as_ref()?;
            (!diagnostics.is_empty())
                .to_option()
                .map(|()| (path, diagnostics.clone()))
        })
        .collect()
}

fn document_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> &Option<Vec<lsp_types::Diagnostic>> {
    match document_language(db, client, path) {
        DocumentLanguage::Markdown => {
            isograph_lsp::lsp_diagnostics_for_markdown_file(db, client, path)
        }
        DocumentLanguage::HostLanguage => isograph_lsp::lsp_diagnostics_for_file(db, client, path),
    }
}
```

After

```rust
// from crates/isograph_cli/src/diagnostics.rs
fn client_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    capabilities: &lsp_types::PublishDiagnosticsClientCapabilities,
) -> BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Diagnostic>> {
    let markdown_paths = db
        .all_editor_buffer_paths_of_client(client)
        .into_iter()
        .filter(|path| {
            document_language(db, client, path.dereference()).dereference()
                == DocumentLanguage::Markdown
        });
    let location = |definition| {
        if !matches!(capabilities.related_information, Some(true)) {
            return None;
        }
        crate::adapter::definition_lsp_location(db, client, definition)
            .inspect_err(|error| tracing::warn!(?error, "related definition"))
            .ok()
    };
    db.editor_buffer_paths_of_client(client)
        .into_iter()
        .chain(markdown_paths)
        .filter_map(|path| {
            let errors = document_diagnostics(db, client, path).as_ref()?;
            if errors.is_empty() {
                return None;
            }
            let diagnostics = errors
                .iter()
                .cloned()
                .map(|error| error.into_lsp(location))
                .collect::<Vec<_>>();
            (path, diagnostics).wrap_some()
        })
        .collect()
}

fn document_diagnostics<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> &Option<Vec<isograph_lsp::FileDiagnostic>> {
    match document_language(db, client, path) {
        DocumentLanguage::Markdown => {
            isograph_lsp::lsp_diagnostics_for_markdown_file(db, client, path)
        }
        DocumentLanguage::HostLanguage => isograph_lsp::lsp_diagnostics_for_file(db, client, path),
    }
}
```

## `crates/isograph_cli/src/compile.rs`

The CLI test compares the range and message of the converted diagnostic. The file diagnostic keeps its fields private.

Before

```rust
// from crates/isograph_cli/src/compile.rs
            diagnostics
                .into_iter()
                .map(|diagnostic| (diagnostic.range, diagnostic.message))
                .collect::<Vec<_>>()
```

After

```rust
// from crates/isograph_cli/src/compile.rs
            diagnostics
                .into_iter()
                .map(|error| error.into_lsp(|_| None))
                .map(|diagnostic| (diagnostic.range, diagnostic.message))
                .collect::<Vec<_>>()
```

## `crates/isograph_cli/src/state.rs`

Before

```rust
// from crates/isograph_cli/src/state.rs
            interned("src/x.ts"),
        )
        .clone()
        .expect("client 1 has a buffer");
        perform_all(effects);
        let sent_1 = drained(rx_1.reference());
        let sent_2 = drained(rx_2.reference());
```

After

```rust
// from crates/isograph_cli/src/state.rs
            interned("src/x.ts"),
        )
        .clone()
        .expect("client 1 has a buffer")
        .into_iter()
        .map(|error| error.into_lsp(|_| None))
        .collect::<Vec<_>>();
        perform_all(effects);
        let sent_1 = drained(rx_1.reference());
        let sent_2 = drained(rx_2.reference());
```
