use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{
    EntityName, ProvidedDeclarationId, RelativePathToSourceFile, SelectableName,
};
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use iso_types::built_in;
use isograph_parser::IsoLiteralItem;
use pico_macros::memo;
use prelude::Postfix;

use crate::iso_literals::parsed_item;
use crate::provided_declarations::provided_texts;
use crate::selectable_definition::{SelectableDefinition, definitions_in_item};
use crate::{
    ClientId, CompilationProfile, DeclarationId, FieldOwner, IsographDb, LiteralId,
    iso_literals_in_file, parsed_iso_literal, source_file_paths,
};

/// What defines each name: the declarations of the plugins, and then the
/// literals in path order and in the order of the file. A struct defines its
/// own name and the names of its members. Only the first definition of a struct
/// defines members.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclarationIndex {
    pub entities: BTreeMap<EntityName, BTreeSet<DeclarationId>>,
    pub fields: BTreeMap<FieldOwner, BTreeMap<SelectableName, BTreeSet<DeclarationId>>>,
    pub loadables: BTreeSet<LiteralId>,
}

/// The names that items define, each with the ID of its item.
#[derive(Clone, Debug, PartialEq, Eq)]
struct DefinedNames<TId> {
    entities: Vec<(EntityName, TId)>,
    fields: Vec<(FieldOwner, SelectableName, TId)>,
    members: Vec<(EntityName, SelectableName, TId)>,
}

impl<TId> Default for DefinedNames<TId> {
    fn default() -> Self {
        Self {
            entities: Vec::new(),
            fields: Vec::new(),
            members: Vec::new(),
        }
    }
}

impl<TId: Copy> DefinedNames<TId> {
    fn add(&mut self, item: &IsoLiteralItem, id: TId) {
        match item {
            IsoLiteralItem::Entity(declaration) => {
                let entity = declaration.name.item.0;
                self.entities.push((entity, id));
                let members = definitions_in_item(item);
                self.members
                    .extend(members.map(|member| (entity, member.name().item, id)));
            }
            IsoLiteralItem::Selectable(declaration) => {
                let definition = SelectableDefinition::Field(declaration);
                let name = definition.name().item;
                self.fields.push((definition.owner(), name, id));
            }
            IsoLiteralItem::Loadable(_) => {}
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DeclarationsInFile {
    names: DefinedNames<LiteralId>,
    loadables: Vec<LiteralId>,
}

impl DeclarationIndex {
    fn add_field(&mut self, owner: FieldOwner, name: SelectableName, id: DeclarationId) {
        let names = self.fields.entry(owner).or_default();
        names.entry(name).or_default().insert(id);
    }

    /// Returns the members, which are in the index only when their struct is
    /// the first definition of its name.
    fn add<TId: Copy + Into<DeclarationId>>(
        &mut self,
        names: &DefinedNames<TId>,
    ) -> impl Iterator<Item = (EntityName, SelectableName, DeclarationId)> {
        names.entities.iter().for_each(|(name, id)| {
            let ids = self.entities.entry(name.dereference()).or_default();
            ids.insert(id.dereference().to());
        });
        names.fields.iter().for_each(|(owner, name, id)| {
            self.add_field(
                owner.dereference(),
                name.dereference(),
                id.dereference().to(),
            );
        });
        let members = names.members.iter().copied();
        members.map(|(entity, name, id)| (entity, name, id.to()))
    }
}

#[memo]
pub(crate) fn declaration_index<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationIndex {
    let mut index = DeclarationIndex::default();
    let mut members = index.add(names_of_plugins(db, client)).collect::<Vec<_>>();
    for path in source_file_paths(db, client) {
        let file = declarations_in_file(db, client, path.dereference());
        members.extend(index.add(file.names.reference()));
        index.loadables.extend(file.loadables.iter());
    }
    for (entity, name, id) in members {
        let definitions = index.entities.get(entity.reference());
        let first = definitions.and_then(|ids| definitions_in_order(entity, ids).next());
        if first == id.wrap_some().wrap_some() {
            index.add_field(FieldOwner::Entity(entity), name, id);
        }
    }
    index
}

#[memo]
fn names_of_plugins<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DefinedNames<ProvidedDeclarationId> {
    let mut names = DefinedNames::default();
    provided_texts(db, client).for_each(|(id, text)| {
        if let Some(item) = parsed_item(parsed_iso_literal(db, text.to_owned())) {
            names.add(item, id);
        }
    });
    names
}

/// The definitions of `entity` out of the `literals` that declare it, the first
/// definition first. A built-in entity has a definition without a literal.
pub(crate) fn definitions_in_order(
    entity: EntityName,
    literals: &BTreeSet<DeclarationId>,
) -> impl Iterator<Item = Option<DeclarationId>> {
    built_in(entity)
        .map(|_| None)
        .into_iter()
        .chain(literals.iter().copied().map(Some))
}

#[memo]
pub(crate) fn literals_declaring_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> BTreeSet<DeclarationId> {
    declaration_index(db, client)
        .entities
        .get(name.reference())
        .cloned()
        .unwrap_or_default()
}

/// What defines `name` on `owner` or on a type parameter.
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
            declarations.names.add(item, id);
            if matches!(item, IsoLiteralItem::Loadable(_)) {
                declarations.loadables.push(id);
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
        declarations_in_file(db, client, path).names.fields.len()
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
