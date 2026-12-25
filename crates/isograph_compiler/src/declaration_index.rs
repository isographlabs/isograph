use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use isograph_parser::IsoLiteralItem;
use pico_macros::memo;
use prelude::Postfix;

use crate::{
    ClientId, CompilationProfile, IsographDb, LiteralId, iso_literals_in_file, parsed_iso_literal,
    source_file_paths,
};

/// The literals that declare each name, in path order and then in the order of
/// the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclarationIndex {
    pub entities: BTreeMap<EntityName, BTreeSet<LiteralId>>,
    pub fields: BTreeMap<SelectableName, BTreeSet<LiteralId>>,
    pub loadables: BTreeSet<LiteralId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DeclarationsInFile {
    entities: Vec<(EntityName, LiteralId)>,
    fields: Vec<(SelectableName, LiteralId)>,
    loadables: Vec<LiteralId>,
}

#[memo]
pub(crate) fn declaration_index<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationIndex {
    let mut index = DeclarationIndex::default();
    for path in source_file_paths(db, client) {
        let file = declarations_in_file(db, client, path.dereference());
        file.entities.iter().for_each(|(name, literal)| {
            let literals = index.entities.entry(name.dereference()).or_default();
            literals.insert(literal.dereference());
        });
        file.fields.iter().for_each(|(name, literal)| {
            let literals = index.fields.entry(name.dereference()).or_default();
            literals.insert(literal.dereference());
        });
        index.loadables.extend(file.loadables.iter());
    }
    index
}

#[memo]
pub(crate) fn literals_declaring_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> BTreeSet<LiteralId> {
    declaration_index(db, client)
        .entities
        .get(name.reference())
        .cloned()
        .unwrap_or_default()
}

#[memo]
pub(crate) fn literals_declaring_field<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> BTreeSet<LiteralId> {
    declaration_index(db, client)
        .fields
        .get(name.reference())
        .cloned()
        .unwrap_or_default()
}

/// The grammar allows only ASCII characters in a name, so two names with the
/// same lowercase form are one name to a file system that ignores case.
fn lowercase<TName: Lookup + From<StringKey>>(name: TName) -> TName {
    name.lookup().to_ascii_lowercase().intern().to()
}

fn names_by_lowercase_name<TName: Copy + Ord + Lookup + From<StringKey>>(
    names: impl Iterator<Item = TName>,
) -> BTreeMap<TName, BTreeSet<TName>> {
    let mut index = BTreeMap::<_, BTreeSet<_>>::new();
    names.for_each(|name| {
        index.entry(lowercase(name)).or_default().insert(name);
    });
    index
}

/// Empty when none of the names differs from `name`.
fn ignoring_case<TName: Copy + Ord + Lookup + From<StringKey>>(
    index: &BTreeMap<TName, BTreeSet<TName>>,
    name: TName,
) -> BTreeSet<TName> {
    index
        .get(lowercase(name).reference())
        .filter(|names| names.iter().any(|other| other.dereference() != name))
        .cloned()
        .unwrap_or_default()
}

#[memo]
fn entity_names_by_lowercase_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, BTreeSet<EntityName>> {
    names_by_lowercase_name(declaration_index(db, client).entities.keys().copied())
}

/// The names of the declared entities that are `name` when case is ignored.
/// Empty when none of them differs from `name`.
#[memo]
pub(crate) fn entity_names_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> BTreeSet<EntityName> {
    ignoring_case(entity_names_by_lowercase_name(db, client), name)
}

#[memo]
fn field_names_by_lowercase_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<SelectableName, BTreeSet<SelectableName>> {
    names_by_lowercase_name(declaration_index(db, client).fields.keys().copied())
}

/// The names of the declared fields that are `name` when case is ignored.
/// Empty when none of them differs from `name`.
#[memo]
pub(crate) fn field_names_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> BTreeSet<SelectableName> {
    ignoring_case(field_names_by_lowercase_name(db, client), name)
}

#[memo]
fn declarations_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> DeclarationsInFile {
    let mut declarations = DeclarationsInFile::default();
    iso_literals_in_file(db, client, path)
        .iter()
        .flatten()
        .enumerate()
        .for_each(|(index, literal)| {
            let id = LiteralId {
                client,
                path,
                index,
            };
            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
            let Ok(Some(item)) = literal.declaration(parsed) else {
                return;
            };
            match item {
                IsoLiteralItem::Entity(declaration) => {
                    declarations.entities.push((declaration.name.item.0, id));
                }
                IsoLiteralItem::Selectable(declaration) => {
                    declarations.fields.push((declaration.name.item.0, id));
                }
                IsoLiteralItem::Loadable(_) => declarations.loadables.push(id),
            }
        });
    declarations
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{RelativePathToSourceFile, SelectableName};
    use intern::string_key::Intern;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{declarations_in_file, literals_declaring_field};
    use crate::test_profile::{CLIENT, TestProfile, db_with, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb, LiteralId};

    fn literal(path: &str, index: usize) -> LiteralId {
        LiteralId {
            client: CLIENT,
            path: source_path(path),
            index,
        }
    }

    fn literals_of_field(db: &IsographDb<TestProfile>, name: &str) -> Vec<LiteralId> {
        literals_declaring_field(db, CLIENT, name.intern().to())
            .iter()
            .copied()
            .collect()
    }

    static NAME_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn name_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> usize {
        NAME_READS.fetch_add(1, Ordering::SeqCst);
        declarations_in_file(db, client, path).fields.len()
    }

    #[test]
    fn a_reader_of_the_names_of_a_file_does_not_run_after_a_literal_moves() {
        let path = source_path("src/a.ts");
        let mut db = db_with(&[("src/a.ts", "iso(`field Root.a`)")]);
        name_count(db.reference(), CLIENT, path);
        db.insert_disk_file(path, "\niso(`field Root.a`)".to_owned());
        name_count(db.reference(), CLIENT, path);
        assert_eq!(NAME_READS.load(Ordering::SeqCst), 1);
    }

    static LITERAL_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn literal_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: SelectableName,
    ) -> usize {
        LITERAL_READS.fetch_add(1, Ordering::SeqCst);
        literals_declaring_field(db, client, name).len()
    }

    #[test]
    fn a_reader_of_a_name_does_not_run_after_another_name_is_declared() {
        let name = "a".intern().to();
        let mut db = db_with(&[("src/a.ts", "iso(`field Root.a`)")]);
        literal_count(db.reference(), CLIENT, name);
        db.insert_disk_file(source_path("src/b.ts"), "iso(`field Root.b`)".to_owned());
        literal_count(db.reference(), CLIENT, name);
        assert_eq!(LITERAL_READS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_literals_of_a_name_are_in_path_order_and_then_in_file_order() {
        let db = db_with(&[
            ("src/b.ts", "iso(`field Root.a`)"),
            ("src/a.ts", "iso(`field Root.a`) iso(`field User.a`)"),
        ]);
        assert_eq!(
            literals_of_field(db.reference(), "a"),
            [
                literal("src/a.ts", 0),
                literal("src/a.ts", 1),
                literal("src/b.ts", 0),
            ]
        );
    }

    #[test]
    fn a_literal_that_did_not_parse_counts_in_the_index_of_the_next_one() {
        let db = db_with(&[("src/a.ts", "iso(`junk`) iso(`field Root.a`)")]);
        assert_eq!(
            literals_of_field(db.reference(), "a"),
            [literal("src/a.ts", 1)]
        );
    }
}
