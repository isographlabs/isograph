use iso_types::SelectableKey;
use isograph_parser::{SelectableDeclaration, canonical_type};
use prelude::Postfix;

use crate::field_declaration::field_parent;
use crate::{ClientId, CompilationProfile, IsographDb};

#[derive(Clone, Debug, PartialEq, Eq, derive_more::Display)]
pub struct WrittenFieldName(String);

impl From<&SelectableDeclaration> for WrittenFieldName {
    fn from(declaration: &SelectableDeclaration) -> Self {
        let parent = canonical_type(declaration.parent_type.item.reference());
        Self(format!("{parent}.{}", declaration.name.item.0))
    }
}

pub fn written_field_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> WrittenFieldName {
    let name = field.selectable;
    WrittenFieldName(match field_parent(db, client, field) {
        Ok(parent) => format!("{parent}.{name}"),
        Err(_) => format!("{}.{name}", field.entity()),
    })
}

/// A second declaration of a field can write other type parameters than the
/// first.
pub(crate) fn field_name_in_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
    declaration: &SelectableDeclaration,
    selected: SelectableKey,
) -> WrittenFieldName {
    if selected == field {
        declaration.to()
    } else {
        written_field_name(db, client, selected)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use pico_macros::memo;
    use prelude::Postfix;

    use super::{SelectableKey, written_field_name};
    use crate::test_profile::{CLIENT, db_with, key, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb};

    static NAME_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn name_text<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        field: SelectableKey,
    ) -> String {
        NAME_READS.fetch_add(1, Ordering::SeqCst);
        written_field_name(db, client, field).to_string()
    }

    #[test]
    fn only_an_edit_of_the_name_looks_it_up_again() {
        let mut db = db_with(&[("src/a.ts", "iso(`field Root.a => { }`)")]);
        let field = key("Root", "a");
        assert_eq!(name_text(db.reference(), CLIENT, field), "Root.a");
        for (path, contents) in [
            ("src/a.ts", "iso(`field Root.a => { b }`)"),
            ("src/b.ts", "iso(`field String.a`)"),
        ] {
            db.insert_disk_file(source_path(path), contents.to_owned());
            assert_eq!(name_text(db.reference(), CLIENT, field), "Root.a");
            assert_eq!(NAME_READS.load(Ordering::SeqCst), 1, "{contents}");
        }
    }
}
