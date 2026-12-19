use common_lang_types::{Diagnostic, DiagnosticResult, EntityName, SelectionName};
use isograph_parser::{
    SelectableDeclaration, SelectableNameWrapperParent, SelectableNameWrapperPath, SelectionPath,
    SelectionSetParent, SelectionSetPath,
};
use prelude::{ErrClone, Postfix};

use crate::iso_types::{
    EntrypointError, LiteralSource, SelectionChecks, SelectionResolution,
    declaration_selection_checks, entrypoint_resolution, selection_alias,
};
use crate::schema::selectable_of_declaration;
use crate::validation::SelectionSetOnFieldWithoutTargetError;
use crate::{ClientId, CompilationProfile, IsographDb, Selectable, named_type, selectable_named};

pub fn selectable_for_selection_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_path: &SelectionPath<'_>,
) -> DiagnosticResult<Selectable> {
    let field = selection_resolution(db, client, selection_path)?.field;
    selectable_named(db, client, field).clone()
}

/// The resolution of the selection of `selection_path`, from the selection
/// checks of the declaration that holds it.
pub fn selection_resolution<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_path: &SelectionPath<'_>,
) -> DiagnosticResult<SelectionResolution> {
    let (declaration, outer) = declaration_and_outer_aliases(selection_path);
    let checks = declaration_selection_checks(db, client, declaration).ok_or_else(|| {
        Diagnostic::new(
            format!(
                "The declaration of `{}` that holds this selection has an error.",
                declaration.name.item.0
            ),
            None,
        )
    })?;
    let innermost = outer.iter().try_fold(checks.reference(), |checks, alias| {
        resolution(checks, alias.dereference())?
            .selection_set
            .as_ref()
            .ok_or_else(|| Diagnostic::new(format!("`{alias}` has no selection set."), None))?
            .as_ref()
            .map_err(|error| Diagnostic::new(error.to_string(), None))
    })?;
    resolution(innermost, selection_alias(selection_path.inner)).cloned()
}

/// The resolution of the selection with `alias` in the selection set of
/// `checks`.
fn resolution(
    checks: &SelectionChecks,
    alias: SelectionName,
) -> DiagnosticResult<&SelectionResolution> {
    match checks.0.get(alias.reference()) {
        None => {
            Diagnostic::new(format!("The selection `{alias}` was not checked."), None).wrap_err()
        }
        Some(Err(errors)) => Diagnostic::new(errors.head.to_string(), None).wrap_err(),
        Some(Ok(resolution)) => resolution.wrap_ok(),
    }
}

/// The first error of `error`.
fn entrypoint_error_message(error: &EntrypointError) -> String {
    match error {
        EntrypointError::Record(errors) => errors.head.to_string(),
        EntrypointError::Selection(errors) => errors.head.to_string(),
    }
}

/// The field declaration that holds the selection of `selection_path`, and
/// the alias of each selection that holds that selection, outermost first.
fn declaration_and_outer_aliases<'a>(
    selection_path: &SelectionPath<'a>,
) -> (&'a SelectableDeclaration, Vec<SelectionName>) {
    match selection_path.parent.parent.parent.reference() {
        SelectionSetParent::SelectableDeclaration(declaration_path) => {
            (declaration_path.inner, Vec::new())
        }
        SelectionSetParent::Selection(parent) => {
            let (declaration, mut aliases) = declaration_and_outer_aliases(parent);
            aliases.push(selection_alias(parent.inner));
            (declaration, aliases)
        }
    }
}

/// The name of the entity of the records that `selection_set_path` selects
/// on.
pub fn entity_for_selection_set_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selection_set_path: &SelectionSetPath<'_>,
) -> DiagnosticResult<EntityName> {
    let entity_name = match selection_set_path.parent.reference() {
        SelectionSetParent::SelectableDeclaration(selectable_declaration_path) => {
            selectable_declaration_path
                .inner
                .parent_type
                .item
                .name
                .item
                .0
        }
        SelectionSetParent::Selection(selection_path) => selectable_target(
            selectable_for_selection_path(db, client, selection_path)?.reference(),
        )?,
    };
    named_type(db, client, entity_name)
        .clone_err()
        .map(|named| named.name())
}

pub fn selectable_target(selectable: &Selectable) -> DiagnosticResult<EntityName> {
    selectable.target_entity().ok_or_else(|| {
        Diagnostic::new(
            match selectable.key {
                Some(key) => SelectionSetOnFieldWithoutTargetError(key).to_string(),
                None => format!(
                    "The declaration of `{}.{}` has an error.",
                    selectable.parent_entity, selectable.name
                ),
            },
            None,
        )
    })
}

/// The field that the declaration in the literal of `source` declares, or
/// the field that an entrypoint names.
pub fn selectable_for_selectable_name_path<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    source: LiteralSource,
    selectable_name_path: &SelectableNameWrapperPath<'_>,
) -> DiagnosticResult<Selectable> {
    match selectable_name_path.parent.reference() {
        SelectableNameWrapperParent::EntrypointDeclaration(entrypoint_declaration_path) => {
            let key = entrypoint_resolution(db, client, entrypoint_declaration_path.inner)
                .ok_or_else(|| Diagnostic::new("The entrypoint did not parse.".to_owned(), None))?
                .map_err(|error| Diagnostic::new(entrypoint_error_message(&error), None))?;
            selectable_named(db, client, key.field).clone()
        }
        SelectableNameWrapperParent::SelectableDeclaration(selectable_declaration_path) => {
            selectable_of_declaration(
                db,
                client,
                source.path,
                source.literal_start,
                selectable_declaration_path.inner,
            )
            .wrap_ok()
        }
    }
}

#[cfg(test)]
mod tests {
    use common_lang_types::{CanonicalTypeArguments, DiagnosticResult};
    use intern::string_key::Intern;
    use isograph_parser::{IsographResolutionNode, parse_iso_literal, resolve_offset};
    use prelude::Postfix;
    use span::Span;

    use super::{selectable_for_selectable_name_path, selectable_for_selection_path};
    use crate::test_profile::{CLIENT, TestProfile, db_with, key};
    use crate::{IsoLiteralStartIndex, IsographDb, LiteralSource, ParentPattern, SelectableKey};

    const OPTIONS: &str = "
        iso(`entity Root`) iso(`struct Cursor(String)`) iso(`struct Range { from: Number }`)
        iso(`field Option<Cursor>.after`) iso(`field Option<Range>.after`)
        iso(`field Root.cursor to Option<Cursor>`) iso(`field Root.range to Option<Range>`)
        iso(`field Root.Page { cursor { after }, range { after } }`)
        iso(`entrypoint Root.Page`)
    ";

    fn after_on(argument: &str) -> SelectableKey {
        SelectableKey {
            parent: ParentPattern::Specific(
                format!("${argument}")
                    .intern()
                    .to::<CanonicalTypeArguments>(),
            ),
            ..key("Option", "after")
        }
    }

    /// The key of the selectable at the `nth` occurrence of `needle` in
    /// `text`, a literal of `OPTIONS` in `src/a.ts` when `needle` is the name
    /// of a declaration.
    fn key_at(
        db: &IsographDb<TestProfile>,
        text: &str,
        needle: &str,
        nth: usize,
    ) -> DiagnosticResult<Option<SelectableKey>> {
        let (start, _) = text
            .match_indices(needle)
            .nth(nth)
            .expect("the fixture contains the needle");
        let parsed = parse_iso_literal(text);
        assert_eq!(parsed.errors, vec![], "for literal {text:?}");
        let start = start as u32;
        let node = resolve_offset(parsed.reference(), Span::new(start, start + 1))
            .expect("the fixture parses to an item");
        match node {
            IsographResolutionNode::SelectionNameWrapper(selection_name_path) => {
                selectable_for_selection_path(db, CLIENT, selection_name_path.parent.reference())
            }
            IsographResolutionNode::SelectableNameWrapper(selectable_name_path) => {
                selectable_for_selectable_name_path(
                    db,
                    CLIENT,
                    LiteralSource {
                        path: "src/a.ts".intern().to(),
                        literal_start: IsoLiteralStartIndex(
                            OPTIONS
                                .find(text)
                                .expect("a fixture declaration is a literal of OPTIONS"),
                        ),
                    },
                    selectable_name_path.reference(),
                )
            }
            node => panic!("expected {needle:?} to resolve to a selectable, got {node}"),
        }
        .map(|selectable| selectable.key)
    }

    #[test]
    fn a_selection_resolves_to_the_field_whose_parent_its_record_matches() {
        let db = db_with(&[("src/a.ts", OPTIONS)]);
        let page = "field Root.Page { cursor { after }, range { after } }";
        assert_eq!(
            key_at(db.reference(), page, "after", 0),
            after_on("Cursor").wrap_some().wrap_ok()
        );
        assert_eq!(
            key_at(db.reference(), page, "after", 1),
            after_on("Range").wrap_some().wrap_ok()
        );
        assert_eq!(
            key_at(db.reference(), page, "range", 0),
            key("Root", "range").wrap_some().wrap_ok()
        );
    }

    #[test]
    fn a_declaration_name_is_the_field_that_its_header_declares() {
        let db = db_with(&[("src/a.ts", OPTIONS)]);
        assert_eq!(
            key_at(db.reference(), "field Option<Range>.after", "after", 0),
            after_on("Range").wrap_some().wrap_ok()
        );
    }

    #[test]
    fn an_entrypoint_name_is_the_field_on_its_entity() {
        let db = db_with(&[("src/a.ts", OPTIONS)]);
        assert_eq!(
            key_at(db.reference(), "entrypoint Root.Page", "Page", 0),
            key("Root", "Page").wrap_some().wrap_ok()
        );
    }

    #[test]
    fn a_selection_in_a_declaration_whose_header_does_not_resolve_is_an_error() {
        let db = db_with(&[("src/a.ts", OPTIONS)]);
        assert!(key_at(db.reference(), "field Missing.x { cursor }", "cursor", 0).is_err());
    }
}
