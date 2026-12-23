use std::collections::{BTreeMap, HashMap};

use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, FileSpan, IsographDb, LiteralId,
    document_language, iso_literal_validation_errors, parsed_iso_literals_in_file,
};
use lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, CodeActionParams, CodeActionResponse, Range,
    TextEdit, WorkspaceEdit,
};
use prelude::Postfix;

use crate::file_diagnostics::diagnostic;
use crate::iso_literal_line_index;

pub fn code_actions_for_range<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
    params: &CodeActionParams,
) -> Option<CodeActionResponse> {
    if params.context.only.as_ref().is_some_and(|kinds| {
        !kinds.contains(CodeActionKind::QUICKFIX.reference())
            && !kinds.contains(CodeActionKind::EMPTY.reference())
    }) || matches!(
        document_language(db, client, path),
        DocumentLanguage::Markdown
    ) {
        return None;
    }
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    let mut actions = BTreeMap::new();
    literals
        .iter()
        .enumerate()
        .flat_map(|(literal, (extraction, _))| {
            let start = extraction.iso_literal_start_index;
            let literal = LiteralId {
                client,
                path,
                index: literal,
            };
            iso_literal_validation_errors(db, literal)
                .iter()
                .flat_map(move |error| {
                    error
                        .code_actions
                        .iter()
                        .map(move |fix| (literal, start, error, fix))
                })
        })
        .filter_map(|(literal, start, error, fix)| {
            let range = index.range(error.location.in_file(start));
            if !overlaps(params.range, range) {
                return None;
            }
            let span = fix.editable_span(db, literal)?;
            let edit = (span.0, fix.title.lookup(), fix.replacement.lookup());
            (edit, diagnostic(range, error.message.to_string())).wrap_some()
        })
        .for_each(|(edit, problem)| {
            actions.entry(edit).or_insert_with(Vec::new).push(problem);
        });
    actions
        .into_iter()
        .map(|((span, title, replacement), diagnostics)| {
            let change = TextEdit {
                range: index.range(FileSpan(span)),
                new_text: replacement.to_owned(),
            };
            CodeActionOrCommand::CodeAction(CodeAction {
                title: title.to_owned(),
                kind: CodeActionKind::QUICKFIX.wrap_some(),
                diagnostics: diagnostics.wrap_some(),
                edit: WorkspaceEdit {
                    changes: HashMap::from([(params.text_document.uri.clone(), change.wrap_vec())])
                        .wrap_some(),
                    ..Default::default()
                }
                .wrap_some(),
                ..Default::default()
            })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

fn overlaps(request: Range, problem: Range) -> bool {
    if request.start == request.end {
        problem.start <= request.start && request.start <= problem.end
    } else {
        request.start < problem.end && problem.start < request.end
    }
}
