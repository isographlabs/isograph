use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName, TypeParameterName};
use intern::Lookup;
use intern::string_key::{Intern, StringKey};
use isograph_parser::{IsoLiteralItem, SelectableDeclaration};
use pico_macros::memo;
use prelude::Postfix;

use crate::built_ins_file::built_ins_path;
use crate::directive_set::readonly_directive_of;
use crate::entity_definition::EntityDefinitionId;
use crate::plugin::{plugin_definition_names, plugin_definitions, plugin_entity, plugin_names};
use crate::schema::{declared_keys, entity_names};
use crate::selectable_definition::SelectableDefinitionId;
use crate::type_parameter_for_path::parameters;
use crate::{
    ClientId, CompilationProfile, FieldOwner, IsographDb, LiteralId, iso_literals_in_file,
    parsed_iso_literal, source_file_paths,
};

/// The literals that define each name, in path order and then in the order of
/// the file. The definitions of an entity are in the order of
/// `EntityDefinitionId`. A struct defines its own name and the names of its
/// members. Only the first literal of a struct defines members.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclarationIndex {
    pub entities: BTreeMap<EntityName, BTreeSet<EntityDefinitionId>>,
    pub fields: BTreeMap<FieldOwner, BTreeMap<SelectableName, BTreeSet<LiteralId>>>,
    pub loadables: BTreeSet<LiteralId>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DeclarationsInFile {
    entities: Vec<(EntityName, EntityDefinitionId)>,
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
    for file in files {
        file.entities.iter().for_each(|(name, definition)| {
            let definitions = index.entities.entry(name.dereference()).or_default();
            definitions.insert(definition.dereference());
        });
        file.fields.iter().for_each(|(owner, name, literal)| {
            let names = index.fields.entry(owner.dereference()).or_default();
            let literals = names.entry(name.dereference()).or_default();
            literals.insert(literal.dereference());
        });
        members.extend(file.members.iter());
        index.loadables.extend(file.loadables.iter());
    }
    for (entity, name, literal) in members {
        let definitions = index.entities.get(entity.reference());
        let first = definitions.and_then(BTreeSet::first);
        if first.and_then(|first| first.literal()) == literal.wrap_some() {
            let names = index.fields.entry(FieldOwner::Entity(entity)).or_default();
            names.entry(name).or_default().insert(literal);
        }
    }
    index
}

#[memo]
pub(crate) fn definitions_of_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> BTreeSet<EntityDefinitionId> {
    let literals = declaration_index(db, client).entities.get(name.reference());
    plugin_names(db)
        .filter(|plugin| {
            let entity = plugin_entity(db, client, plugin.dereference(), name);
            matches!(entity, Ok(Some(_)))
        })
        .map(EntityDefinitionId::Plugin)
        .chain(literals.into_iter().flatten().copied())
        .collect()
}

/// Whether the compiler defines the type `name` for every project, as it does
/// for `String` and `Option`.
#[memo]
pub fn is_built_in_entity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> bool {
    built_ins_path(db).is_some_and(|path| {
        let declarations = declarations_in_file(db, client, path);
        let mut entities = declarations.entities.iter();
        entities.any(|(entity, _)| entity.dereference() == name)
    })
}

/// The definitions of `name` on `owner` or on a type parameter.
#[memo]
pub(crate) fn definitions_of_name<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
    name: SelectableName,
) -> BTreeSet<SelectableDefinitionId> {
    let index = declaration_index(db, client);
    let owners = [owner, FieldOwner::EveryType];
    let literals = owners
        .into_iter()
        .filter_map(|owner| index.fields.get(owner.reference())?.get(name.reference()))
        .flatten()
        .copied()
        .map(SelectableDefinitionId::Literal);
    owners
        .into_iter()
        .flat_map(|owner| plugin_definitions(db, client, owner, name))
        .chain(literals)
        .collect()
}

/// The names of the fields on `owner`.
#[memo]
pub(crate) fn field_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    owner: FieldOwner,
) -> BTreeSet<SelectableName> {
    field_names_in_literals(db, client, owner)
        .iter()
        .copied()
        .chain(plugin_definition_names(db, client, owner))
        .collect()
}

/// The names of the fields that literals define on `owner`.
#[memo]
pub(crate) fn field_names_in_literals<TProfile: CompilationProfile>(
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

/// What has at least one field that a literal defines.
#[memo]
pub(crate) fn field_owners<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<FieldOwner> {
    let fields = declaration_index(db, client).fields.reference();
    fields.keys().copied().collect()
}

/// Each entity in `entity_names`, and `EveryType`.
pub(crate) fn possible_owners<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = FieldOwner> {
    let entities = entity_names(db, client).iter().copied();
    entities
        .map(FieldOwner::Entity)
        .chain([FieldOwner::EveryType])
}

/// What has a field called `name`. Asks each plugin about each entity.
#[memo]
pub(crate) fn owners_defining<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> BTreeSet<FieldOwner> {
    let index = declaration_index(db, client);
    let in_literals = index
        .fields
        .iter()
        .filter(|(_, names)| names.contains_key(name.reference()))
        .map(|(owner, _)| owner.dereference());
    possible_owners(db, client)
        .filter(|owner| {
            let mut definitions = plugin_definitions(db, client, owner.dereference(), name);
            definitions.next().is_some()
        })
        .chain(in_literals)
        .collect()
}

/// The grammar allows only ASCII characters in a name, so two names with the
/// same lowercase form are one name to a file system that ignores case.
pub(crate) fn lowercase<TName: Lookup + From<StringKey>>(name: TName) -> TName {
    name.lookup().to_ascii_lowercase().intern().to()
}

pub(crate) fn names_by_key<TKey: Ord, TName: Ord>(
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
    let names = entity_names(db, client).iter().copied();
    names_by_key(names.map(|name| (lowercase(name), name)))
}

/// The names of the entities that are `name` when case is ignored.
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
    owner: FieldOwner,
) -> BTreeMap<SelectableName, BTreeSet<SelectableName>> {
    let names = field_names(db, client, owner).iter().copied();
    names_by_key(names.map(|name| (lowercase(name), name)))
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
    let names = field_names_by_lowercase_name(db, client, owner);
    ignoring_case(names.get(lowercase(name).reference()), name)
}

/// The parent as it is written. Its type arguments are not read.
fn declared_owner(declaration: &SelectableDeclaration) -> FieldOwner {
    let name = declaration.parent_name().item.0;
    let parameter = name.unchecked_conversion::<TypeParameterName>();
    if parameters(declaration.parent_type_parameters.as_ref())
        .any(|declared| declared.item.0 == parameter)
    {
        FieldOwner::EveryType
    } else {
        FieldOwner::Entity(name)
    }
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
            let Some(item) = parsed.declaration() else {
                return;
            };
            match item {
                IsoLiteralItem::Entity(declaration) => {
                    let entity = declaration.name.item.0;
                    let definition = if readonly_directive_of(declaration).is_some() {
                        EntityDefinitionId::ReadOnly(id)
                    } else {
                        EntityDefinitionId::Literal(id)
                    };
                    declarations.entities.push((entity, definition));
                    let keys = declared_keys(declaration);
                    declarations.members.extend(
                        keys.map(|key| (entity, key.key.item.0.unchecked_conversion(), id)),
                    );
                }
                IsoLiteralItem::Selectable(declaration) => {
                    let name = declaration.name.item.0;
                    let owner = declared_owner(declaration);
                    declarations.fields.push((owner, name, id));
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

    use super::{declarations_in_file, definitions_of_name};
    use crate::selectable_definition::SelectableDefinitionId;
    use crate::test_profile::{CLIENT, TestProfile, db_with, key, source_path};
    use crate::{ClientId, CompilationProfile, IsographDb, LiteralId, SelectableKey};

    fn literal(path: &str, index: usize) -> SelectableDefinitionId {
        SelectableDefinitionId::Literal(LiteralId {
            client: CLIENT,
            path: source_path(path),
            index,
        })
    }

    fn definitions(db: &IsographDb<TestProfile>, name: &str) -> Vec<SelectableDefinitionId> {
        let key = key("Root", name);
        definitions_of_name(db, CLIENT, key.entity(), key.selectable)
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
        definitions_of_name(db, client, key.entity(), key.selectable).len()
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
            definitions(db.reference(), "a"),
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
        assert_eq!(definitions(db.reference(), "a"), [literal("src/a.ts", 1)]);
    }
}
