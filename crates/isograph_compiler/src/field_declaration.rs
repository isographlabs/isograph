use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityNameAndSelectableName, RelativePathToSourceFile,
};
use isograph_parser::{IsoLiteralItem, SelectableDeclaration};
use pico_macros::memo;
use prelude::Postfix;

use crate::schema::{Definitions, LiteralContextOf, source_iso_literal_items};
use crate::{ClientId, CompilationProfile, IsographDb};

/// The one `field` declaration of a client field or pointer, with its source file and its
/// literal's host-language context.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDeclaration<TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub context: TLiteralContext,
    pub declaration: SelectableDeclaration,
}

/// The declaration of `field` in the source files `client` reads.
#[memo]
pub fn field_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: EntityNameAndSelectableName,
) -> DiagnosticResult<FieldDeclaration<LiteralContextOf<TProfile>>> {
    let EntityNameAndSelectableName {
        parent_entity_name,
        selectable_name,
    } = field;
    let declarations =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Selectable(declaration) => (declaration.parent_type.item.0
                == parent_entity_name
                && declaration.name.item.0 == selectable_name)
                .then(|| FieldDeclaration {
                    path: source_item.path,
                    context: source_item.context.clone(),
                    declaration: declaration.clone(),
                }),
            IsoLiteralItem::Entity(_) | IsoLiteralItem::Entrypoint(_) => None,
        });
    match Definitions::count(declarations) {
        Definitions::Unique(declaration) => declaration.wrap_ok(),
        Definitions::Undefined => Diagnostic::new(
            format!("Field `{parent_entity_name}.{selectable_name}` is not defined."),
            None,
        )
        .wrap_err(),
        Definitions::Duplicated => Diagnostic::new(
            format!("Field `{parent_entity_name}.{selectable_name}` is defined more than once."),
            None,
        )
        .wrap_err(),
    }
}
