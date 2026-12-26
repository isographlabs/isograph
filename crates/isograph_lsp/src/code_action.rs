use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use common_lang_types::RelativePathToSourceFile;
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, DocumentLanguage, EntityNameAndSelectableName, FileSpan,
    HostLanguage, IsoSourceKind, IsographDb, LiteralId, QuickFix, document_language,
    editable_literal_start, file_contents, iso_literal_starts_in_file,
    iso_literal_validation_errors, named_type_parameters,
};
use isograph_parser::{DeclarationKeyword, LineEnding};
use line_index::LineIndex;
use lsp_types::{
    CodeAction, CodeActionKind, CodeActionOrCommand, CodeActionParams, CodeActionResponse, Range,
    TextEdit, WorkspaceEdit,
};
use prelude::Postfix;
use span::Span;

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
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
    let contents = file_contents(db, client, path).as_deref()?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    let kind = IsoSourceKind::of_path(Path::new(path.lookup()));
    let mut actions = BTreeMap::new();
    starts
        .iter()
        .enumerate()
        .flat_map(|(literal, start)| {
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
            let range = index.range(error.location.in_file(start.dereference()));
            if !overlaps(params.range, range) {
                return None;
            }
            let start = editable_literal_start(db, literal, start.dereference())?;
            let edit = match fix {
                QuickFix::EditLiteral(edit) => FileEdit {
                    span: edit.span.in_file(start).0,
                    title: edit.title.to_string(),
                    replacement: edit.replacement.to_string(),
                },
                QuickFix::CreateField(field) => match kind {
                    IsoSourceKind::Embedded => {
                        field_at_end_of_file(db, client, contents, field.dereference())
                    }
                    // The file cannot contain the function of the field.
                    IsoSourceKind::Standalone => return None,
                },
            };
            (edit, diagnostic(range, error.message.to_string())).wrap_some()
        })
        .for_each(|(edit, problem)| {
            actions.entry(edit).or_insert_with(Vec::new).push(problem);
        });
    if actions.is_empty() {
        return Vec::new().wrap_some();
    }
    // The index of the literals ends before the end of the file.
    let index = LineIndex::new(contents);
    actions
        .into_iter()
        .map(|(edit, diagnostics)| {
            let change = TextEdit {
                range: index.range(FileSpan(edit.span)),
                new_text: edit.replacement,
            };
            CodeActionOrCommand::CodeAction(CodeAction {
                title: edit.title,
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

#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct FileEdit {
    span: Span,
    title: String,
    replacement: String,
}

/// The new literal stands after one blank line, and the file ends with one line
/// break.
fn field_at_end_of_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    contents: &str,
    field: EntityNameAndSelectableName,
) -> FileEdit {
    let entity = field.parent_entity_name;
    let names = named_type_parameters(db, client, entity)
        .expect("the entity of a record has type parameters that parsed");
    let parameters = if names.is_empty() {
        String::new()
    } else {
        let names = names.iter().map(|name| name.lookup()).collect::<Vec<_>>();
        format!("<{}>", names.join(", "))
    };
    let name = format!("{entity}{parameters}.{}", field.selectable_name);
    let keyword = DeclarationKeyword::Field.into_str();
    let literal =
        TProfile::HostLanguage::new_field(field, format!("{keyword}{parameters} {name}").as_str());
    FileEdit {
        span: Span::from_usize(contents.trim_end().len(), contents.len()),
        title: format!("Create field `{name}`"),
        replacement: format!("\n\n{literal}\n")
            .replace('\n', LineEnding::of_file(contents).as_str()),
    }
}

fn overlaps(request: Range, problem: Range) -> bool {
    if request.start == request.end {
        problem.start <= request.start && request.start <= problem.end
    } else {
        request.start < problem.end && problem.start < request.end
    }
}
