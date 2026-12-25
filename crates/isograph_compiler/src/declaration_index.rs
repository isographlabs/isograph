use std::collections::BTreeMap;

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use intern::Lookup;
use intern::string_key::Intern;
use isograph_parser::IsoLiteralItem;
use pico_macros::memo;
use prelude::Postfix;

use crate::{
    ClientId, CompilationProfile, IsographDb, LiteralId, iso_literals_in_file, parsed_iso_literal,
    source_file_paths,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum DeclaredName {
    Entity(EntityName),
    Selectable(SelectableName),
    Loadable,
}

impl DeclaredName {
    /// The grammar allows only ASCII characters in a name, so two names with
    /// the same lowercase form are one name to a file system that ignores case.
    fn lowercase(self) -> Self {
        let lowercase = |name: &str| name.to_ascii_lowercase().intern();
        match self {
            Self::Entity(name) => Self::Entity(lowercase(name.lookup()).to()),
            Self::Selectable(name) => Self::Selectable(lowercase(name.lookup()).to()),
            Self::Loadable => Self::Loadable,
        }
    }
}

/// Each name with the literal that declares it, in path order and then in the
/// order of the file.
fn declarations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = (DeclaredName, LiteralId)> {
    source_file_paths(db, client).iter().flat_map(move |path| {
        declared_names_in_file(db, client, path.dereference())
            .iter()
            .enumerate()
            .filter_map(move |(index, name)| {
                let literal = LiteralId {
                    client,
                    path: path.dereference(),
                    index,
                };
                (name.dereference()?, literal).wrap_some()
            })
    })
}

/// The literals that declare each name, in the order of `declarations`.
#[memo]
pub(crate) fn declaration_index<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<DeclaredName, Vec<LiteralId>> {
    let mut index = BTreeMap::<_, Vec<_>>::new();
    declarations(db, client)
        .for_each(|(name, literal)| index.entry(name).or_default().push(literal));
    index
}

/// The declarations of the names that the project writes in more than one case,
/// by the lowercase name.
#[memo]
fn declarations_in_several_cases<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<DeclaredName, Vec<(DeclaredName, LiteralId)>> {
    let mut index = BTreeMap::<_, Vec<_>>::new();
    declarations(db, client).for_each(|(name, literal)| {
        index
            .entry(name.lowercase())
            .or_default()
            .push((name, literal));
    });
    index.retain(|_, declarations| {
        declarations
            .windows(2)
            .any(|pair| matches!(pair, [(first, _), (second, _)] if first != second))
    });
    index
}

#[memo]
fn declarations_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    lowercase_name: DeclaredName,
) -> Vec<(DeclaredName, LiteralId)> {
    declarations_in_several_cases(db, client)
        .get(lowercase_name.reference())
        .cloned()
        .unwrap_or_default()
}

/// The declarations before the one of `name` in `literal` whose names differ
/// from `name` only in case.
pub(crate) fn earlier_declarations_in_another_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: DeclaredName,
) -> impl Iterator<Item = (DeclaredName, LiteralId)> {
    declarations_ignoring_case(db, literal.client, name.lowercase())
        .iter()
        .copied()
        .take_while(move |declaration| declaration.dereference() != (name, literal))
        .filter(move |(other, _)| other.dereference() != name)
}

#[memo]
pub(crate) fn literals_declaring<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: DeclaredName,
) -> Vec<LiteralId> {
    declaration_index(db, client)
        .get(name.reference())
        .cloned()
        .unwrap_or_default()
}

/// The name that each literal of a file declares, in the order of the file.
/// `None` when the literal has no declaration.
#[memo]
fn declared_names_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<Option<DeclaredName>> {
    iso_literals_in_file(db, client, path)
        .iter()
        .flatten()
        .map(|literal| {
            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
            match literal.declaration(parsed).ok()?? {
                IsoLiteralItem::Entity(declaration) => {
                    DeclaredName::Entity(declaration.name.item.0)
                }
                IsoLiteralItem::Selectable(declaration) => {
                    DeclaredName::Selectable(declaration.name.item.0)
                }
                IsoLiteralItem::Loadable(_) => DeclaredName::Loadable,
            }
            .wrap_some()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::{RelativePathToSourceFile, SelectableName};
    use intern::string_key::Intern;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{DeclaredName, declared_names_in_file, literals_declaring};
    use crate::test_profile::{CLIENT, TestProfile, db_with, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb, LiteralId};

    fn literal(path: &str, index: usize) -> LiteralId {
        LiteralId {
            client: CLIENT,
            path: source_path(path),
            index,
        }
    }

    fn literals_of_field<'db>(db: &'db IsographDb<TestProfile>, name: &str) -> &'db Vec<LiteralId> {
        let name = name.intern().to::<SelectableName>();
        literals_declaring(db, CLIENT, DeclaredName::Selectable(name))
    }

    static NAME_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn name_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        path: RelativePathToSourceFile,
    ) -> usize {
        NAME_READS.fetch_add(1, Ordering::SeqCst);
        declared_names_in_file(db, client, path).len()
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
        literals_declaring(db, client, DeclaredName::Selectable(name)).len()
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
            &[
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
            &[literal("src/a.ts", 1)]
        );
    }
}
