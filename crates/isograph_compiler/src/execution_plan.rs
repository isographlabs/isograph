use common_lang_types::{
    Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName, SelectableName,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::directive_set::field_directive_set;
use crate::field_declaration::field_declaration_diagnostic;
use crate::schema::selectable_kind;
use crate::{
    ClientId, CompilationProfile, IsographDb, SelectableDeclarationDirectiveSet, SelectableKind,
    field_declaration,
};

/// The target, directive set and variables of a `field` literal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeclaredField {
    pub target: DeclaredFieldTarget,
    pub directive_set: SelectableDeclarationDirectiveSet,
    pub variables: FieldVariables,
}

/// What a `field` literal points at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeclaredFieldTarget {
    /// The field is declared without `to`.
    Opaque,
    /// The first entity that the type after `to` names.
    To(EntityName),
}

/// Whether a `field` literal declares variables.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldVariables {
    NotDeclared,
    Declared,
}

/// The target, directive set and variables of `field entity.selectable`. `Err` when the
/// field is not defined exactly once, when the type after `to` did not parse, or when the
/// directive list is not a directive set.
#[memo]
pub fn declared_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<DeclaredField> {
    let field = EntityNameAndSelectableName {
        parent_entity_name: entity,
        selectable_name: selectable,
    };
    let target = match selectable_kind(db, client, entity, selectable)
        .clone_err()?
        .dereference()
    {
        SelectableKind::Opaque => DeclaredFieldTarget::Opaque,
        SelectableKind::To(target) => DeclaredFieldTarget::To(
            target.map_err(|error| Diagnostic::new(error.to_string(), None))?,
        ),
    };
    let directive_set = field_directive_set(db, client, field)
        .clone_err()?
        .dereference();
    let variables = match field_declaration(db, client, field)
        .as_ref()
        .map_err(|error| field_declaration_diagnostic(field, error.dereference()))?
        .declaration
        .variable_definitions
        .as_ref()
    {
        None => FieldVariables::NotDeclared,
        Some(_) => FieldVariables::Declared,
    };
    DeclaredField {
        target,
        directive_set,
        variables,
    }
    .wrap_ok()
}

#[cfg(test)]
mod tests {
    use common_lang_types::{EntityName, SelectableName};
    use intern::string_key::Intern;
    use prelude::{ErrClone, Postfix};

    use super::{DeclaredField, DeclaredFieldTarget, FieldVariables, declared_field};
    use crate::test_profile::TestProfile;
    use crate::validation::SelectableKey;
    use crate::{
        ClientId, DisposableDirectiveParameters, DisposableDirectiveSet, FileMembership,
        IncludeFile, IsographDb, SelectableDeclarationDirectiveSet,
    };

    const CLIENT: ClientId = ClientId(1);

    const DISPOSABLE: SelectableDeclarationDirectiveSet =
        SelectableDeclarationDirectiveSet::Disposable(DisposableDirectiveSet {
            disposable: DisposableDirectiveParameters {},
        });

    const SOURCE_FILE: FileMembership = FileMembership {
        source_file: IncludeFile::Include,
    };

    fn db_with(files: &[(&str, &str)]) -> IsographDb<TestProfile> {
        let mut db = IsographDb::<TestProfile>::default();
        for (path, contents) in files {
            db.insert_disk_file(
                path.intern().to(),
                SOURCE_FILE,
                contents.dereference().to_owned(),
            );
        }
        db
    }

    fn key(entity: &str, selectable: &str) -> SelectableKey {
        SelectableKey {
            entity: entity.intern().to::<EntityName>(),
            selectable: selectable.intern().to::<SelectableName>(),
        }
    }

    #[test]
    fn a_field_whose_braces_select_a_field_that_is_not_defined_is_declared() {
        let db = db_with(&[(
            "src/a.ts",
            "iso(`entity Query`) iso(`field Query.Page @disposable { nope }`)",
        )]);
        let page = key("Query", "Page");
        assert_eq!(
            declared_field(db.reference(), CLIENT, page.entity, page.selectable)
                .clone_err()
                .copied(),
            DeclaredField {
                target: DeclaredFieldTarget::Opaque,
                directive_set: DISPOSABLE,
                variables: FieldVariables::NotDeclared,
            }
            .wrap_ok()
        );
    }
}
