use common_lang_types::{Diagnostic, DiagnosticResult, IsographDirectiveName};
use intern::string_key::Intern;
use isograph_parser::{IsographFieldDirective, IsographFieldDirectiveList, RecordKeyDeclaration};
use pico_macros::memo;
use prelude::Postfix;

use crate::field_declaration::{field_declaration_diagnostic, field_literal};
use crate::{ArgumentDefinition, ClientId, CompilationProfile, IsographDb};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectiveDefinition {
    pub name: IsographDirectiveName,
    pub parameters: Vec<ArgumentDefinition>,
}

pub(crate) fn disposable_directive() -> DirectiveDefinition {
    DirectiveDefinition {
        name: "disposable".intern().to(),
        parameters: vec![],
    }
}

pub(crate) fn id_directive() -> DirectiveDefinition {
    DirectiveDefinition {
        name: "id".intern().to(),
        parameters: vec![],
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum SelectableDeclarationDirectiveSet {
    Disposable(DisposableDirectiveSet),
    None(EmptyDirectiveSet),
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DisposableDirectiveSet {
    pub disposable: DisposableDirectiveParameters,
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct DisposableDirectiveParameters {}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct EmptyDirectiveSet {}

/// The directives of `id: UserId @id`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum RecordKeyDirectiveSet {
    Id,
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, thiserror::Error)]
#[error("A directive name did not parse.")]
pub(crate) struct UnparsedDirectiveError;

#[memo]
pub fn field_directive_set<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: crate::SelectableKey,
) -> DiagnosticResult<SelectableDeclarationDirectiveSet> {
    let literal =
        field_literal(db, client, field).ok_or_else(|| field_declaration_diagnostic(field))?;
    let Some(list) = literal.item.directive_set.as_ref() else {
        return SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}).wrap_ok();
    };
    let disposable = find_directive(list.item.reference(), disposable_directive().name)
        .map_err(|error| Diagnostic::new(error.to_string(), None))?;
    match disposable {
        Some(_) => SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default()),
        None => SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}),
    }
    .wrap_ok()
}

#[cfg_attr(not(test), expect(dead_code))]
pub(crate) fn record_key_directive_set(
    key: &RecordKeyDeclaration,
) -> Result<RecordKeyDirectiveSet, UnparsedDirectiveError> {
    let Some(list) = key.directive_set.as_ref() else {
        return RecordKeyDirectiveSet::None.wrap_ok();
    };
    match find_directive(list.item.reference(), id_directive().name)? {
        Some(_) => RecordKeyDirectiveSet::Id,
        None => RecordKeyDirectiveSet::None,
    }
    .wrap_ok()
}

/// `Err` when no directive has the name and a directive did not parse.
fn find_directive(
    directives: &IsographFieldDirectiveList,
    name: IsographDirectiveName,
) -> Result<Option<&IsographFieldDirective>, UnparsedDirectiveError> {
    let found = directives
        .0
        .iter()
        .flatten()
        .find(|directive| directive.item.name.item.0 == name);
    if let Some(directive) = found {
        return directive.item.reference().wrap_some().wrap_ok();
    }
    if directives.0.iter().any(Result::is_err) {
        return UnparsedDirectiveError.wrap_err();
    }
    None.wrap_ok()
}

#[cfg(test)]
mod tests {
    use common_lang_types::Diagnostic;
    use intern::string_key::Intern;
    use isograph_parser::{EntityBody, IsoLiteralItem, items_that_parsed, parse_iso_literal};
    use prelude::Postfix;

    use super::{
        DisposableDirectiveSet, EmptyDirectiveSet, RecordKeyDirectiveSet,
        SelectableDeclarationDirectiveSet, field_directive_set, record_key_directive_set,
    };
    use crate::test_profile::TestProfile;
    use crate::{ClientId, IsographDb};

    #[test]
    fn a_key_with_an_id_directive_has_the_directive_set_id() {
        let parsed = parse_iso_literal("struct User { id: Number @id, name: String }");
        let Ok(IsoLiteralItem::Entity(declaration)) = parsed.item.map(|item| item.item.item.item)
        else {
            panic!("the fixture is a struct declaration");
        };
        let Some(Ok(body)) = declaration.body else {
            panic!("the fixture has a body");
        };
        let EntityBody::Record(record) = body.item else {
            panic!("the fixture has keys");
        };
        assert_eq!(
            items_that_parsed(record.0.reference())
                .map(|key| record_key_directive_set(key.item.reference()))
                .collect::<Vec<_>>(),
            [
                RecordKeyDirectiveSet::Id.wrap_ok(),
                RecordKeyDirectiveSet::None.wrap_ok()
            ]
        );
    }

    #[test]
    fn field_directive_set_reads_the_field_declaration() {
        let mut db = IsographDb::<TestProfile>::default();
        db.insert_disk_file(
            "src/a.ts".intern().to(),
            "iso(`entity User`) iso(`field Root.disposable to User @disposable`) iso(`field Root.plain to User`)".to_owned(),
        );
        let set_of = |selectable: &str| {
            field_directive_set(
                db.reference(),
                ClientId(1),
                crate::test_profile::key("Root", selectable),
            )
            .clone()
        };
        assert_eq!(
            set_of("disposable"),
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default())
                .wrap_ok()
        );
        assert_eq!(
            set_of("plain"),
            SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {}).wrap_ok()
        );
        assert_eq!(
            set_of("missing"),
            Diagnostic::new("Field `Root.missing` is not defined.".to_owned(), None).wrap_err()
        );
    }

    #[test]
    fn a_mistake_in_a_directive_does_not_hide_which_directives_a_field_has() {
        let set_of = |directives: &str| {
            let mut db = IsographDb::<TestProfile>::default();
            db.insert_disk_file(
                "src/a.ts".intern().to(),
                format!("iso(`field Root.a {directives}`)"),
            );
            field_directive_set(
                db.reference(),
                ClientId(1),
                crate::test_profile::key("Root", "a"),
            )
            .clone()
        };
        let disposable =
            SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet::default());
        let none = SelectableDeclarationDirectiveSet::None(EmptyDirectiveSet {});
        for (directives, expected) in [
            ("@disposable(1)", disposable),
            ("@disposable(: 2)", disposable),
            ("@disposable @disposable", disposable),
            ("@updatable @disposable", disposable),
            ("@ @disposable", disposable),
            ("@updatable(: 2)", none),
        ] {
            assert_eq!(set_of(directives), expected.wrap_ok(), "{directives}");
        }
        assert_eq!(
            set_of("@updatable @"),
            Diagnostic::new("A directive name did not parse.".to_owned(), None).wrap_err()
        );
    }
}
