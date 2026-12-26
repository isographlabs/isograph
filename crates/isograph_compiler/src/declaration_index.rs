use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use isograph_parser::IsoLiteralItem;
use pico_macros::memo;
use prelude::Postfix;

use crate::directive_set::readonly_directive_of;
use crate::selectable_definition::{SelectableDefinition, definitions_in_item};
use crate::{
    ClientId, CompilationProfile, DeclarationId, FieldOwner, IsographDb, LiteralId,
    iso_literals_in_file, parsed_iso_literal, source_file_paths,
};

/// The literals that define each name, in path order and then in the order of
/// the file. The definitions of an entity with `@readonly` are before the
/// others. A struct defines its own name and the names of its members. Only the
/// first definition of a struct defines members.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclarationIndex {
    pub entities: BTreeMap<EntityName, Vec<DeclarationId>>,
    pub fields: BTreeMap<FieldOwner, BTreeMap<SelectableName, BTreeSet<DeclarationId>>>,
    pub loadables: BTreeSet<LiteralId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DeclarationsInFile {
    read_only_entities: Vec<(EntityName, LiteralId)>,
    other_entities: Vec<(EntityName, LiteralId)>,
    fields: Vec<(FieldOwner, SelectableName, LiteralId)>,
    members: Vec<(EntityName, SelectableName, LiteralId)>,
    loadables: Vec<LiteralId>,
}

#[memo]
pub(crate) fn declaration_index<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationIndex {
    let mut index = DeclarationIndex::default();
    let mut members = Vec::new();
    let files = source_file_paths(db, client)
        .iter()
        .map(|path| declarations_in_file(db, client, path.dereference()))
        .collect::<Vec<_>>();
    let read_only = files.iter().flat_map(|file| file.read_only_entities.iter());
    let others = files.iter().flat_map(|file| file.other_entities.iter());
    read_only.chain(others).for_each(|(name, literal)| {
        let literals = index.entities.entry(name.dereference()).or_default();
        literals.push(literal.dereference().to());
    });
    for file in files {
        file.fields.iter().for_each(|(owner, name, literal)| {
            let names = index.fields.entry(owner.dereference()).or_default();
            let literals = names.entry(name.dereference()).or_default();
            literals.insert(literal.dereference().to());
        });
        members.extend(file.members.iter());
        index.loadables.extend(file.loadables.iter());
    }
    for (entity, name, literal) in members {
        let definitions = index.entities.get(entity.reference());
        let literal = DeclarationId::from(literal);
        if definitions.and_then(|literals| literals.first()) == literal.reference().wrap_some() {
            let names = index.fields.entry(FieldOwner::Entity(entity)).or_default();
            names.entry(name).or_default().insert(literal);
        }
    }
    index
}

#[memo]
pub(crate) fn literals_declaring_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Vec<DeclarationId> {
    declaration_index(db, client)
        .entities
        .get(name.reference())
        .cloned()
        .unwrap_or_default()
}

/// The literals that define `name` on `owner` or on a type parameter.
#[memo]
pub(crate) fn literals_defining<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> BTreeSet<DeclarationId> {
    let index = declaration_index(db, client);
    [owner, FieldOwner::EveryType]
        .into_iter()
        .filter_map(|owner| index.fields.get(owner.reference())?.get(name.reference()))
        .flatten()
        .copied()
        .collect()
}

/// The names of the fields on `owner`.
#[memo]
pub(crate) fn field_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
) -> BTreeSet<SelectableName> {
    let fields = declaration_index(db, client).fields.get(owner.reference());
    fields
        .into_iter()
        .flat_map(BTreeMap::keys)
        .copied()
        .collect()
}

/// What has at least one field.
#[memo]
pub(crate) fn field_owners<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<FieldOwner> {
    let fields = declaration_index(db, client).fields.reference();
    fields.keys().copied().collect()
}

/// What has a field called `name`.
#[memo]
pub(crate) fn owners_defining<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> BTreeSet<FieldOwner> {
    let fields = declaration_index(db, client).fields.iter();
    fields
        .filter(|(_, names)| names.contains_key(name.reference()))
        .map(|(owner, _)| owner.dereference())
        .collect()
}

/// The grammar allows only ASCII characters in a name, so two names with the
/// same lowercase form are one name to a file system that ignores case.
fn lowercase<TName: Lookup + From<StringKey>>(name: TName) -> TName {
    name.lookup().to_ascii_lowercase().intern().to()
}

fn names_by_key<TKey: Ord, TName: Ord>(
    names: impl Iterator<Item = (TKey, TName)>,
) -> BTreeMap<TKey, BTreeSet<TName>> {
    let mut index = BTreeMap::<_, BTreeSet<_>>::new();
    names.for_each(|(key, name)| {
        index.entry(key).or_default().insert(name);
    });
    index
}

/// Empty when none of `names` differs from `name`.
fn ignoring_case<TName: Copy + Ord>(
    names: Option<&BTreeSet<TName>>,
    name: TName,
) -> BTreeSet<TName> {
    names
        .filter(|names| names.iter().any(|other| other.dereference() != name))
        .cloned()
        .unwrap_or_default()
}

#[memo]
fn entity_names_by_lowercase_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, BTreeSet<EntityName>> {
    let names = declaration_index(db, client).entities.keys().copied();
    names_by_key(names.map(|name| (lowercase(name), name)))
}

/// The names of the declared entities that are `name` when case is ignored.
/// Empty when none of them differs from `name`.
#[memo]
pub(crate) fn entity_names_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> BTreeSet<EntityName> {
    let names = entity_names_by_lowercase_name(db, client);
    ignoring_case(names.get(lowercase(name).reference()), name)
}

#[memo]
fn field_names_by_lowercase_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<(FieldOwner, SelectableName), BTreeSet<SelectableName>> {
    let fields = declaration_index(db, client).fields.iter();
    names_by_key(fields.flat_map(|(owner, names)| {
        let names = names.keys().copied();
        names.map(|name| ((owner.dereference(), lowercase(name)), name))
    }))
}

/// The names of the fields on `owner` that are `name` when case is ignored.
/// Empty when none of them differs from `name`.
#[memo]
pub(crate) fn field_names_ignoring_case<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> BTreeSet<SelectableName> {
    let names = field_names_by_lowercase_name(db, client);
    ignoring_case(names.get((owner, lowercase(name)).reference()), name)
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
                    let entity = declaration.name.item.0;
                    let entities = if readonly_directive_of(declaration).is_some() {
                        &mut declarations.read_only_entities
                    } else {
                        &mut declarations.other_entities
                    };
                    entities.push((entity, id));
                    let members = definitions_in_item(item);
                    declarations
                        .members
                        .extend(members.map(|member| (entity, member.name().item, id)));
                }
                IsoLiteralItem::Selectable(declaration) => {
                    let definition = SelectableDefinition::Field(declaration);
                    let name = definition.name().item;
                    declarations.fields.push((definition.owner(), name, id));
                }
                IsoLiteralItem::Loadable(_) => declarations.loadables.push(id),
            }
        });
    declarations
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use common_lang_types::RelativePathToSourceFile;
    use pico_macros::memo;
    use prelude::Postfix;

    use super::{declarations_in_file, literals_defining};
    use crate::test_profile::{CLIENT, TestProfile, db_with, key, source_path};
    use crate::{
        ClientId, CompilationProfile, DeclarationId, IsographDb, LiteralId, SelectableKey,
    };

    fn literal(path: &str, index: usize) -> DeclarationId {
        DeclarationId::Literal(LiteralId {
            client: CLIENT,
            path: source_path(path),
            index,
        })
    }

    fn literals_of_field(db: &IsographDb<TestProfile>, name: &str) -> Vec<DeclarationId> {
        let key = key("Root", name);
        literals_defining(db, CLIENT, key.entity(), key.selectable)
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
        key: SelectableKey,
    ) -> usize {
        LITERAL_READS.fetch_add(1, Ordering::SeqCst);
        literals_defining(db, client, key.entity(), key.selectable).len()
    }

    #[test]
    fn a_reader_of_a_name_does_not_run_after_another_name_is_declared() {
        let key = key("Root", "a");
        let mut db = db_with(&[("src/a.ts", "iso(`field Root.a`)")]);
        literal_count(db.reference(), CLIENT, key);
        db.insert_disk_file(source_path("src/b.ts"), "iso(`field Root.b`)".to_owned());
        literal_count(db.reference(), CLIENT, key);
        assert_eq!(LITERAL_READS.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn the_literals_of_a_name_are_in_path_order_and_then_in_file_order() {
        let db = db_with(&[
            ("src/b.ts", "iso(`field Root.a`)"),
            ("src/a.ts", "iso(`field Root.a`) iso(`field Root.a`)"),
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
