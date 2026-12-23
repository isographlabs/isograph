# An edit runs only the memos whose answer it can change

A blank line above a literal changes no declaration. Today it runs every memo that looks up a declaration by name, because the memo that holds the literals of a file also holds their positions, and because each of those memos reads every file.

```text
src/other.ts, before                       after
                                           (blank line)
iso(`field User.other`)                    iso(`field User.other`)
```

This doc changes three things:

- One index maps each name to its declarations. A lookup of one name reads the index and not the files (step 2).
- A declaration is identified by its file and its index in the file, not by its position (steps 2 and 3).
- The literals of a file and their positions are two memos. Only a function whose answer has a position reads the positions (steps 4 and 5).

The errors, the generated files and every answer of the editor stay the same. The author gets them sooner after an edit.

## Which steps give the effect

Steps 1 and 2 give almost all of the time, and each lands by itself. These are medians for a project of 1000 files, where each file has 6 literals with names of their own:

- After a blank line in one file, a compile takes 1053 ms today and 30 ms after step 2.
- After a new field, it takes 1145 ms today and 141 ms after step 2.
- Completion in a selection set, right after an edit inside its literal, takes 834 ms today and 2.9 ms after step 2.
- With one plan error in each of the 1000 files, a compile after a blank line takes 1139 ms today, 183 ms with step 2 alone and 19 ms with steps 1 and 2.

Steps 3 to 5 save no time in such a project, where a blank line takes 35 ms after step 5. The reason for these steps is the rule that a function does not receive a position that its answer does not need. After step 5 a check, a type or a plan does not depend on where a literal is. The steps save time in two cases:

- When 1000 entities have a field with the same name, such as `id`, a blank line takes 924 ms today, 79 ms after step 2, 44 ms after step 3 and 36 ms after step 5.
- When one of the files has 1200 literals, a blank line in it takes 1094, 62, 51 and 46 ms.

Steps 4 and 5 are two PRs, and either both land or neither does. Step 4 saves nothing by itself.

## Step 1: plan errors are grouped by file once

`plan_errors_in_file` goes through the plan errors of the project for each file. After this step one memo groups them.

```rust
// from crates/isograph_compiler/src/plan_error.rs, before
#[memo]
pub fn plan_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<WithFileSpan<AddressedPlanError>> {
    plan_errors(db, client)
        .iter()
        .filter_map(|error| match error {
            PlanError::Addressed(addressed) => addressed_error_in_file(db, client, path, addressed),
            PlanError::InvalidDeclaration(_) => None,
        })
        .collect()
}
```

```rust
// from crates/isograph_compiler/src/plan_error.rs, after
#[memo]
pub fn plan_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<WithFileSpan<AddressedPlanError>> {
    plan_errors_by_file(db, client)
        .get(path.reference())
        .cloned()
        .unwrap_or_default()
}

/// The errors of `plan_errors` that have an address, each under the file of
/// its address, in the order of `plan_errors`.
#[memo]
fn plan_errors_by_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<RelativePathToSourceFile, Vec<WithFileSpan<AddressedPlanError>>> {
    let mut files = BTreeMap::<_, Vec<_>>::new();
    plan_errors(db, client)
        .iter()
        .filter_map(|error| match error {
            PlanError::Addressed(addressed) => located_error(db, client, addressed),
            PlanError::InvalidDeclaration(_) => None,
        })
        .for_each(|(path, error)| files.entry(path).or_default().push(error));
    files
}

fn located_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    error: &WithAddress<AddressedPlanError>,
) -> Option<(RelativePathToSourceFile, WithFileSpan<AddressedPlanError>)> {
    let declaration = field_declaration(db, client, error.location.field()).as_ref()?;
    let span = address_span(
        declaration.declaration.reference(),
        error.location.reference(),
    )?;
    (
        declaration.path,
        WithFileSpan::new(error.item.clone(), span.in_file(declaration.literal_start)),
    )
        .wrap_some()
}
```

`addressed_error_in_file` is deleted.

Without this step the grouping work grows with the number of files times the number of plan errors, and step 2 does not change that. A project without plan errors does not change.

One test has two files with a plan error each. `plan_errors_in_file` returns for each file its own error. Another test has two loadables with a plan error each in one file. `plan_errors_in_file` returns both errors.

## Step 2: one index of the declarations

Each lookup by name goes through every literal of the project. After this step it reads one entry of an index.

### Identity of a declaration

`LiteralId` moves from `isograph_lsp/src/markdown.rs` to the compiler, and its fields become public.

```rust
// from crates/isograph_compiler/src/iso_literals.rs, after
/// A literal of a file. The index counts the literals of the file from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LiteralId {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
    pub index: usize,
}
```

```rust
// from crates/isograph_compiler/src/lib.rs, after
mod declaration;
mod declaration_index;

pub use iso_literals::{
    LiteralId, StandaloneDeclarationError, editable_calls, extract_iso_literals,
    // the other names do not change
};
```

In `isograph_lsp`, `completion.rs`, `hover.rs`, `markdown.rs`, `references.rs` and `rename.rs` import `isograph_compiler::LiteralId`.

The index counts all literals of the file, also those that did not parse. For a host file and an `.iso` file, the literals of `parsed_iso_literals_in_file` and of `document_iso_literals` are the same and in the same order, so a `LiteralId` of the editor names the same literal in the compiler. A Markdown document has literals only in `document_iso_literals`.

- An edit inside a literal or between literals changes no `LiteralId`.
- A literal inserted above gives each later literal of that file the next index. Other files keep each `LiteralId`.

A `LiteralId` is correct only for the text that it was computed from. No event, state or message holds one. Each reader gets it from a memo of the same revision.

### The index

`declaration_index.rs` is a new file.

```rust
// from crates/isograph_compiler/src/declaration_index.rs
use std::collections::BTreeMap;

use common_lang_types::{EntityName, RelativePathToSourceFile, SelectableName};
use isograph_parser::IsoLiteralItem;
use pico_macros::memo;
use prelude::Postfix;

use crate::{
    ClientId, CompilationProfile, IsographDb, LiteralId, parsed_iso_literals_in_file,
    source_file_paths,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) enum DeclaredName {
    Entity(EntityName),
    Selectable(SelectableName),
    Loadable,
}

/// The literals that declare each name, in path order and then in the order of
/// the file.
#[memo]
pub(crate) fn declaration_index<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<DeclaredName, Vec<LiteralId>> {
    let mut declarations = BTreeMap::<_, Vec<_>>::new();
    source_file_paths(db, client)
        .iter()
        .flat_map(|path| {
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
        .for_each(|(name, literal)| declarations.entry(name).or_default().push(literal));
    declarations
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
    parsed_iso_literals_in_file(db, client, path)
        .iter()
        .flatten()
        .map(|(extraction, parsed)| {
            match extraction.declaration(parsed).ok()?? {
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
```

The names have no position and no text, so `declaration_index` runs only after an edit that adds, removes, renames or reorders a declaration, or that adds or removes a file. `literals_declaring` exists because the index changes after each new declaration. When a file declares another name, the list of this name stays equal, so `literals_declaring` does not cause its readers to run again.

Upstream has the same two parts: one map of the project, `client_selectable_declaration_map_from_iso_literals` (isograph `crates/isograph_schema/src/memoized/client_declaration_access.rs:23`), and one memo per key that reads it, `client_selectable_declaration` (`:89`). Its map holds the location of each declaration, so it runs again over every file when a literal moves. `memoized_parse_iso_literal` has the same defect, with a comment that says so (`crates/isograph_schema/src/validated_isograph_schema/isograph_literals.rs:264`). I read the upstream code and did not measure it.

### The readers of the index

`source_iso_literal_items`, which went through every literal of the project, is deleted. `literal_item` replaces it. The imports change:

- `schema.rs` imports `crate::declaration_index::{DeclaredName, declaration_index, literals_declaring}` and `crate::LiteralId`, and no longer `crate::source_file_paths`.
- `resolve_selection.rs` imports `crate::declaration_index::{DeclaredName, literals_declaring}` and `crate::schema::literal_item`, and no longer `crate::schema::source_iso_literal_items` and `isograph_parser::IsoLiteralItem`.

`keyword_of` stays private, because only `schema.rs` calls it.

```rust
// from crates/isograph_compiler/src/schema.rs, after
/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage>> {
    let (extraction, parsed) = parsed_iso_literals_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)?;
    SourceIsoLiteralItem {
        path: literal.path,
        extraction,
        parsed,
        item: extraction.declaration(parsed).ok()??,
    }
    .wrap_some()
}

type SelectableLiteral<'db, THost> = SourceIsoLiteralItem<'db, THost, SelectableDeclaration>;

impl<'db, THost: HostLanguage> SourceIsoLiteralItem<'db, THost> {
    fn entity(self) -> Option<EntityLiteral<'db, THost>> {
        let IsoLiteralItem::Entity(item) = self.item else {
            return None;
        };
        SourceIsoLiteralItem {
            path: self.path,
            extraction: self.extraction,
            parsed: self.parsed,
            item,
        }
        .wrap_some()
    }

    pub(crate) fn selectable(self) -> Option<SelectableLiteral<'db, THost>> {
        let IsoLiteralItem::Selectable(item) = self.item else {
            return None;
        };
        SourceIsoLiteralItem {
            path: self.path,
            extraction: self.extraction,
            parsed: self.parsed,
            item,
        }
        .wrap_some()
    }
}
```

Seven functions change. A lookup of one name reads `literals_declaring`:

```rust
// from crates/isograph_compiler/src/schema.rs, before, in source_entity_definitions
    source_iso_literal_items(db, client).filter_map(move |source| {
        let IsoLiteralItem::Entity(declaration) = source.item else {
            return None;
        };
        (declaration.name.item.0 == name)
            .to_option()
            .map(|()| EntityLiteral {
                item: declaration,
                path: source.path,
                extraction: source.extraction,
                parsed: source.parsed,
            })
    })
// after
    literals_declaring(db, client, DeclaredName::Entity(name))
        .iter()
        .filter_map(move |literal| literal_item(db, literal.dereference())?.entity())
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, before, in fields_named
    source_iso_literal_items(db, client).for_each(|source| {
        let IsoLiteralItem::Selectable(declaration) = source.item else {
            return;
        };
        if declaration.name.item.0 != name {
            return;
        }
        // the rest of the closure does not change
// after
    literals_declaring(db, client, DeclaredName::Selectable(name))
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference())?.selectable())
        .for_each(|source| {
            let declaration = source.item;
            // the rest of the closure does not change
```

```rust
// from crates/isograph_compiler/src/schema.rs, before, in loadable_literals
    source_iso_literal_items(db, client)
        .filter_map(|source| {
            // the closure does not change
        })
        .collect()
// after
    literals_declaring(db, client, DeclaredName::Loadable)
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference()))
        .filter_map(|source| {
            // the closure does not change
        })
        .collect()
```

The functions that list names read the index:

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[memo]
fn field_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableName> {
    declaration_index(db, client)
        .keys()
        .filter_map(|name| match name {
            DeclaredName::Selectable(name) => name.dereference().wrap_some(),
            DeclaredName::Entity(_) | DeclaredName::Loadable => None,
        })
        .collect()
}

#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName> {
    let declared = declaration_index(db, client)
        .keys()
        .filter_map(|name| match name {
            DeclaredName::Entity(name) => name.dereference().wrap_some(),
            DeclaredName::Selectable(_) | DeclaredName::Loadable => None,
        });
    BUILT_INS
        .iter()
        .map(|entry| entry.name)
        .chain(declared)
        .collect()
}
```

`embedded_entity_names` returns the keyword of the first declaration of each entity that is embedded in a host file. It reads `entity_names`, and for each name the declarations of `source_entity_definitions` up to the first one whose extraction has a `context`. A name without such a declaration, such as a built-in entity, is not in the result.

```rust
// from crates/isograph_compiler/src/schema.rs, before
#[memo]
pub fn embedded_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, EntityKeyword> {
    let mut names = BTreeMap::new();
    source_iso_literal_items(db, client)
        .filter(|source| source.extraction.context.is_some())
        .for_each(|source| {
            if let IsoLiteralItem::Entity(declaration) = source.item {
                names
                    .entry(declaration.name.item.0)
                    .or_insert_with(|| keyword_of(declaration));
            }
        });
    names
}
```

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[memo]
pub fn embedded_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, EntityKeyword> {
    entity_names(db, client)
        .iter()
        .filter_map(|name| {
            let source = source_entity_definitions(db, client, name.dereference())
                .find(|source| source.extraction.context.is_some())?;
            (name.dereference(), keyword_of(source.item)).wrap_some()
        })
        .collect()
}
```

`selectables_for_entity` is the only reader that looks for a parent. Completion calls it when the type of the parent does not resolve, as in `to User<Missing>`. It reads every field and compares the parent that the author wrote, as it does today:

```rust
// from crates/isograph_compiler/src/schema.rs, before, in selectables_for_entity
    source_iso_literal_items(db, client).for_each(|source| {
        let IsoLiteralItem::Selectable(declaration) = source.item else {
            return;
        };
        if declaration.parent_name().item.0 != entity_name {
            return;
        }
        // the rest of the closure does not change
// after
    declaration_index(db, client)
        .iter()
        .filter(|(name, _)| matches!(name, DeclaredName::Selectable(_)))
        .flat_map(|(_, literals)| literals)
        .filter_map(|literal| literal_item(db, literal.dereference())?.selectable())
        .filter(|source| source.item.parent_name().item.0 == entity_name)
        .for_each(|source| {
            let declaration = source.item;
            // the rest of the closure does not change
```

A second map from each parent to its fields would save at most 2 ms of such a completion at 1000 files (2.7 ms where it takes 0.9), so the index has one map.

### pico.md

In "Key", the sentences from "A vec index of a literal in a file" to "`iso_literal_at_lsp_position`." become:

"`LiteralId` is the client, the path and the index of a literal in its file. The compiler and the editor pass it between functions. A request still has a path and a position. A literal inserted above changes the `LiteralId` of each later literal in the file, so `declaration_index` runs again, and `literals_declaring` runs again for every name."

### Tests

```rust
// from crates/isograph_compiler/src/declaration_index.rs, in tests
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
        let path = "src/a.ts".intern().to();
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
        db.insert_disk_file("src/b.ts".intern().to(), "iso(`field Root.b`)".to_owned());
        literal_count(db.reference(), CLIENT, name);
        assert_eq!(LITERAL_READS.load(Ordering::SeqCst), 1);
    }
```

- The declarations of one name are in path order and then in the order of the file.
- A literal that did not parse, between two declarations, counts in the index of the second.
- `embedded_entity_names` returns the keyword of the embedded declaration when an `.iso` file that comes first declares the same name with another keyword.

## Step 3: a declaration has a `LiteralId` and no position

`fields_named` holds the position of each declaration. When a literal moves, its value changes, and every reader of the field runs. `selected_field` reads only the parents. The position goes away, and the readers that want one compute it.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, before
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FieldOfName {
    pub definition: DefinitionLocation,
    pub parent: Result<KeyedField, UnresolvedParent>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeyedField {
    pub key: SelectableKey,
    pub parent: IsoType,
    pub overlaps: Vec<DuplicateSelectableError>,
}
```

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct KeyedField {
    pub key: SelectableKey,
    pub parent: IsoType,
    pub overlaps: Vec<FieldOverlap>,
}

/// An earlier field of the same name that a record can also match.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct FieldOverlap {
    /// The position of the earlier field in the fields of the name.
    pub earlier: usize,
    /// `None` when the two fields have the same key.
    pub record: Option<iso_types::CommonRecord>,
}

/// The parent of each field of a name, or why it has none.
pub(crate) type FieldParent = Result<KeyedField, UnresolvedParent>;

/// Has one item for each literal that declares `name`, in the order of
/// `literals_declaring`.
#[memo]
pub(crate) fn fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Vec<FieldParent>;

/// Each literal that declares `name`, with its item of `fields_named`.
pub(crate) fn fields_with_literals<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> impl Iterator<Item = (LiteralId, &FieldParent)> {
    literals_declaring(db, client, DeclaredName::Selectable(name))
        .iter()
        .copied()
        .zip(fields_named(db, client, name))
}
```

The body of `fields_named` pushes `parent` where it pushed `FieldOfName { definition, parent }`. `keyed_field` takes `earlier: &[FieldParent]`, enumerates it, and makes a `FieldOverlap` where it made a `DuplicateSelectableError`. `UnresolvedParent` does not change. `field_of_key`, `selected_field` and `declared_field_keys` read `parent.as_ref()` where they read `field.parent.as_ref()`.

`FieldOverlap::earlier` is an index in the list and not a `LiteralId`, so that a literal inserted above does not change `fields_named` of a name that it does not declare. For the same reason `fields_named` does not hold the literals. `fields_with_literals` is the only function that relies on the two lists having the same order.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
pub fn overlapping_field_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
    name: SelectableName,
) -> impl Iterator<Item = DefinitionLocation> {
    let parent = field_of_key(db, client, key).map(|field| field.parent.reference());
    fields_with_literals(db, client, name).filter_map(move |(literal, other)| {
        iso_types::common_record(parent?, other.as_ref().ok()?.parent.reference())?;
        selectable_name_location(db, literal)
    })
}
```

`Entity` and `Selectable` lose `definition`.

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub keyword: EntityKeyword,
    pub description: Option<DescriptionValue>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selectable {
    pub parent_entity: EntityName,
    pub key: SelectableKey,
    pub description: Option<DescriptionValue>,
    pub kind: SelectableKind,
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error(
    "Field `{key}` is defined more than once{}.",
    common_record_text(record.as_ref())
)]
pub struct DuplicateSelectableError {
    pub key: SelectableKey,
    pub earlier: LiteralId,
    pub record: Option<iso_types::CommonRecord>,
}
```

`selectable_of_declaration` takes the declaration where it took the source, because it needs no path and no start. These functions give the locations:

```rust
// from crates/isograph_compiler/src/schema.rs, after
fn name_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: Span,
) -> Option<DefinitionLocation> {
    DefinitionLocation::of_name(literal.path, iso_literal_start(db, literal)?, name).wrap_some()
}

/// The location of each definition of `name`. A built-in entity has a
/// definition without a location, which is the first one.
pub fn entity_definition_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = Option<DefinitionLocation>> {
    built_in(name).map(|_| None).into_iter().chain(
        std::iter::once_with(move || source_entity_definitions(db, client, name))
            .flatten()
            .map(move |(literal, source)| name_location(db, literal, source.item.name.location)),
    )
}

pub fn selectable_definition_locations<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> impl Iterator<Item = DefinitionLocation> {
    source_selectable_definitions(db, client, key)
        .filter_map(move |(literal, source)| name_location(db, literal, source.item.name.location))
}

/// The location of the name that `literal` declares, when `literal` declares a
/// selectable.
pub fn selectable_name_location<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<DefinitionLocation> {
    let source = literal_item(db, literal)?.selectable()?;
    name_location(db, literal, source.item.name.location)
}
```

```rust
// from crates/isograph_compiler/src/iso_literals.rs, until step 5
pub(crate) fn iso_literal_start<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<IsoLiteralStartIndex> {
    parsed_iso_literals_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)
        .map(|(extraction, _)| extraction.iso_literal_start_index)
}
```

`source_entity_definitions` and `source_selectable_definitions` return `(LiteralId, SourceIsoLiteralItem)`. The second compares positions in a list where it compared locations:

```rust
// from crates/isograph_compiler/src/schema.rs, after
pub(crate) fn source_entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = (LiteralId, EntityLiteral<'_, TProfile::HostLanguage>)> {
    literals_declaring(db, client, DeclaredName::Entity(name))
        .iter()
        .filter_map(move |literal| {
            let source = literal_item(db, literal.dereference())?.entity()?;
            (literal.dereference(), source).wrap_some()
        })
}

pub(crate) fn source_selectable_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> impl Iterator<Item = (LiteralId, SelectableLiteral<'_, TProfile::HostLanguage>)> {
    let first = fields_named(db, client, key.selectable)
        .iter()
        .position(|parent| parent.as_ref().is_ok_and(|candidate| candidate.key == key));
    fields_with_literals(db, client, key.selectable)
        .enumerate()
        .filter_map(move |(index, (literal, parent))| {
            match first {
                Some(first) if index != first => {
                    parent
                        .as_ref()
                        .ok()?
                        .overlaps
                        .iter()
                        .find(|overlap| overlap.earlier == first)?;
                }
                None if parent.is_ok() => return None,
                _ => {}
            }
            let source = literal_item(db, literal)?.selectable()?;
            let declaration = source.item;
            if first.is_none()
                && (declaration.parent_type.item.arguments.is_some()
                    || declaration.parent_type_parameters.is_some()
                    || key != SelectableKey::bare(declaration.parent_name().item.0, key.selectable))
            {
                return None;
            }
            (literal, source).wrap_some()
        })
}
```

`entity_definitions` had three kinds of callers. Those that want locations read `entity_definition_locations`, those that ask whether a name exists read `entity_named`, and `entity_named` builds the `Entity` itself. `entity_literal`, `variants_for_entity`, `resolved_declaration` and `constructor_shape` call `first_entity_literal` too, where they took the first item of `source_entity_definitions`:

```rust
// from crates/isograph_compiler/src/schema.rs, after
pub(crate) fn first_entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityLiteral<'_, TProfile::HostLanguage>> {
    source_entity_definitions(db, client, name)
        .next()
        .map(|(_, source)| source)
}

#[memo]
pub fn entity_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<Entity> {
    if let Some(entry) = built_in(entity_name) {
        return Entity {
            name: entity_name,
            keyword: match entry.entity.shape {
                Shape::Opaque => EntityKeyword::Entity,
                Shape::Struct(_) => EntityKeyword::Struct,
                Shape::Enum(_) => EntityKeyword::Enum,
            },
            description: entry.description.wrap_some(),
        }
        .wrap_ok();
    }
    let source = first_entity_literal(db, client, entity_name)
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))?;
    Entity {
        name: entity_name,
        keyword: keyword_of(source.item),
        description: source
            .item
            .description
            .map(|description| description.item.0),
    }
    .wrap_ok()
}
```

`FieldDeclaration` holds a start and a copy of the parse. Its readers were the plan errors and `field_export`. The plan errors use `source_selectable_definitions`, `selectable_named` uses `field_literal`, and `field_export` needs the path and the context:

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub(crate) fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>> {
    source_selectable_definitions(db, client, field)
        .next()
        .map(|(_, source)| source)
}

pub fn field_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)> {
    let source = field_literal(db, client, field)?;
    (source.path, source.extraction.context.as_ref()?).wrap_some()
}
```

```rust
// from crates/typescript_artifacts/src/project.rs, after, in field_export
    let (path, context) = field_literal_context(db, client, field)
        .ok_or_else(|| field_declaration_diagnostic(field))?;
    let name = context.const_export_name.ok_or_else(|| {
        Diagnostic::new(
            format!("The `field {field}` literal is not assigned to an exported const."),
            None,
        )
    })?;
    SourceExport { name, path }.wrap_ok()
```

```rust
// from crates/isograph_compiler/src/plan_error.rs, after
#[memo]
pub fn plan_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Vec<WithFileSpan<AddressedPlanError>> {
    plan_errors_by_file(db, client)
        .get(path.reference())
        .into_iter()
        .flatten()
        .filter_map(|(literal, error)| {
            let start = iso_literal_start(db, literal.dereference())?;
            error
                .clone()
                .map_location(|span| span.in_file(start))
                .wrap_some()
        })
        .collect()
}

type PlanErrorInLiteral = (LiteralId, WithLiteralSpan<AddressedPlanError>);

#[memo]
fn plan_errors_by_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<RelativePathToSourceFile, Vec<PlanErrorInLiteral>> {
    let mut files = BTreeMap::<_, Vec<_>>::new();
    plan_errors(db, client)
        .iter()
        .filter_map(|error| match error {
            PlanError::Addressed(addressed) => literal_of_error(db, client, addressed),
            PlanError::InvalidDeclaration(_) => None,
        })
        .for_each(|(literal, error)| {
            files
                .entry(literal.path)
                .or_default()
                .push((literal, error));
        });
    files
}

fn literal_of_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    error: &WithAddress<AddressedPlanError>,
) -> Option<PlanErrorInLiteral> {
    let (literal, source) =
        source_selectable_definitions(db, client, error.location.field()).next()?;
    let span = address_span(source.item, error.location.reference())?;
    (literal, WithLiteralSpan::new(error.item.clone(), span)).wrap_some()
}
```

`iso_literal_validation_errors_in_file` enumerates the literals and makes a `LiteralId` for each. `item_validation_errors` and `selectable_declaration_errors` receive the `LiteralId` in place of `client`, next to `site`, which step 4 removes. `duplicate_entity_error` receives it in place of `client` and `site`. `unique_declaration` drops the `LiteralId` of each definition that it reads until step 4 returns it.

```rust
// from crates/isograph_compiler/src/validation.rs, after
/// The error of a declaration that is not the first definition of its name.
fn duplicate_entity_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    (built_in(name.item.0).is_some()
        || literals_declaring(db, literal.client, DeclaredName::Entity(name.item.0))
            .first()
            .is_some_and(|first| first.dereference() != literal))
    .to_option()
    .map(|()| {
        ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(name.item.0))
            .with_span(name.location)
    })
}

// in selectable_declaration_errors
    let candidate = fields_with_literals(db, client, name)
        .find(|(candidate, _)| candidate == literal.reference())
        .and_then(|(_, parent)| parent.as_ref().ok());
    if let Some(candidate) = candidate {
        problems.extend(candidate.overlaps.iter().filter_map(|overlap| {
            let duplicate = DuplicateSelectableError {
                key: candidate.key,
                earlier: fields_with_literals(db, client, name)
                    .nth(overlap.earlier)?
                    .0,
                record: overlap.record.clone(),
            };
            site.diagnostic(
                ValidationError::DuplicateDefinition(DuplicateDefinitionError::Selectable(
                    duplicate,
                ))
                .with_span(declaration.name.location),
            )
            .wrap_some()
        }));
    }
```

The editor:

```rust
// from crates/isograph_lsp/src/definition.rs, after, in definition_at_lsp_position
            ReferenceTarget::Entity(name) => entity_definition_locations(db, client, name)
                .flatten()
                .collect(),
            ReferenceTarget::Selectable(key) => {
                selectable_definition_locations(db, client, key).collect()
            }

// from crates/isograph_lsp/src/references.rs, after, in references_at_lsp_position
                ReferenceTarget::Entity(name) => {
                    entity_definition_locations(db, client, name).next()
                }
                ReferenceTarget::Selectable(key) => {
                    selectable_definition_locations(db, client, key)
                        .next()
                        .map(Some)
                }

// from crates/isograph_lsp/src/file_diagnostics.rs, after, in earlier_definition
        DuplicateDefinitionError::Entity(name) => {
            entity_definition_locations(db, client, name.dereference())
                .next()
                .flatten()
        }
        DuplicateDefinitionError::Selectable(field) => selectable_name_location(db, field.earlier),
```

In `rename.rs`, `check_parent_entity` and `rename_target` read `unique(entity_definition_locations(..))` where they read `unique(entity_definitions(..))` and its `definition`. `check_parameter` and `check_schema_name` ask only whether the name exists, and read `entity_named(..).is_err()` and `.is_ok()`. `member_definitions` calls `name_location` where it called `DefinitionLocation::of_name`.

This step deletes `FieldOfName`, `Definitions<T>`, `entity_definitions`, `selectable_definitions`, `source_iso_literal_items_in_file`, `FieldDeclaration` and `field_declaration`.

`embedded_entity_names` reads the second part of each pair of `source_entity_definitions`. `fields_named`, `entity_named` and `selectable_named` keep their values when a literal moves.

### Tests

This test fails on `i2` with 2 runs and passes with the prototype:

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, in tests
    static FIELD_READS: AtomicUsize = AtomicUsize::new(0);

    #[memo]
    fn field_count<TProfile: CompilationProfile>(
        db: &IsographDb<TProfile>,
        client: ClientId,
        name: SelectableName,
    ) -> usize {
        FIELD_READS.fetch_add(1, Ordering::SeqCst);
        fields_named(db, client, name).len()
    }

    #[test]
    fn a_reader_of_a_field_does_not_run_after_its_literal_moves() {
        let name = "a".intern().to::<SelectableName>();
        let mut db = db_with(&[("src/a.ts", "iso(`field Root.a`)")]);
        field_count(db.reference(), CLIENT, name);
        db.insert_disk_file("src/a.ts".intern().to(), "\niso(`field Root.a`)".to_owned());
        field_count(db.reference(), CLIENT, name);
        assert_eq!(FIELD_READS.load(Ordering::SeqCst), 1);
    }
```

- The same for `entity_named`.
- An entity in a file that is not a source file is not a duplicate. The index does not have such a file.
- The existing tests of go to definition, references, rename and duplicates cover the locations. The tests that build a `DuplicateSelectableError` change with the type.

## Step 4: a validation error has a position in its literal

The errors of one literal are a memo with the key `LiteralId`, and hold no position in the file. After step 5 an edit of one literal does not check the others in its file.

```rust
// from crates/isograph_compiler/src/compiler_errors.rs, before
pub type FileDiagnostic<E> = common_lang_types::Diagnostic<E, FileSpan, QuickFix>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickFix {
    pub title: StringKey,
    pub(crate) span: FileSpan,
    pub replacement: StringKey,
    pub(crate) call: LiteralSite,
    pub(crate) declaration: LiteralSite,
}

/// The literal that holds an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LiteralSite {
    pub(crate) path: RelativePathToSourceFile,
    pub(crate) span: FileSpan,
}
```

`LiteralSite` has the methods `start`, `diagnostic`, `selection_diagnostic` and `removal`.

```rust
// from crates/isograph_compiler/src/compiler_errors.rs, after
pub type FileDiagnostic<E> = common_lang_types::Diagnostic<E, FileSpan>;

/// An error in one iso literal.
pub type LiteralDiagnostic<E> = common_lang_types::Diagnostic<E, LiteralSpan, QuickFix>;

/// An edit of the literal that holds the error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuickFix {
    pub title: StringKey,
    pub(crate) span: LiteralSpan,
    pub replacement: StringKey,
    pub(crate) declaration: LiteralId,
}

impl QuickFix {
    // Recovered host syntax can support diagnostics without being safe to edit.
    pub fn editable_span<TProfile: CompilationProfile>(
        &self,
        db: &IsographDb<TProfile>,
        literal: LiteralId,
    ) -> Option<FileSpan> {
        [literal, self.declaration]
            .into_iter()
            .try_for_each(|literal| {
                let (extraction, _) =
                    parsed_iso_literals_in_file(db, literal.client, literal.path)
                        .as_ref()?
                        .get(literal.index)?;
                editable_calls(db, literal.client, literal.path)
                    .as_ref()?
                    .binary_search_by_key(extraction.span().0.reference(), |range| range.0)
                    .ok()
                    .map(|_| ())
            })?;
        self.span
            .in_file(iso_literal_start(db, literal)?)
            .wrap_some()
    }
}
```

```rust
// from crates/isograph_compiler/src/validation.rs, after
#[memo]
pub fn iso_literal_validation_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<FileDiagnostic<ValidationError>>> {
    parsed_iso_literals_in_file(db, client, path)
        .as_ref()?
        .iter()
        .enumerate()
        .flat_map(|(index, (extraction, _))| {
            let literal = LiteralId {
                client,
                path,
                index,
            };
            let start = extraction.iso_literal_start_index;
            iso_literal_validation_errors(db, literal)
                .iter()
                .map(move |error| {
                    FileDiagnostic::new(error.message.clone(), error.location.in_file(start))
                })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[memo]
pub fn iso_literal_validation_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Vec<LiteralDiagnostic<ValidationError>> {
    let literals = parsed_iso_literals_in_file(db, literal.client, literal.path);
    let Some((extraction, parsed)) = literals
        .as_ref()
        .and_then(|literals| literals.get(literal.index))
    else {
        return Vec::new();
    };
    match extraction.declaration(parsed) {
        Err(error) => literal_diagnostic(error.map(ValidationError::Standalone)).wrap_vec(),
        Ok(None) => Vec::new(),
        Ok(Some(item)) => item_validation_errors(db, literal, item, parsed).collect(),
    }
}

type ValidationErrors<'a> = Box<dyn Iterator<Item = LiteralDiagnostic<ValidationError>> + 'a>;

fn literal_diagnostic(error: WithSpan<ValidationError>) -> LiteralDiagnostic<ValidationError> {
    error.map_location(LiteralSpan).to()
}

/// `selection` is the one that a quick fix may edit.
fn selection_diagnostic<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    error: WithSpan<ValidationError>,
    selection: Option<&Selection>,
    parse_errors: &[WithSpan<ParseError>],
) -> LiteralDiagnostic<ValidationError> {
    let removal = selection.and_then(|selection| match error.item {
        ValidationError::TooManyFieldArguments(problem) => {
            problem.removal(db, client, selection, parse_errors)
        }
        ValidationError::SelectionSetOnFieldWithoutTarget(problem) => {
            problem.removal(db, client, selection, parse_errors)
        }
        _ => None,
    });
    LiteralDiagnostic {
        code_actions: removal.into_iter().collect(),
        ..literal_diagnostic(error)
    }
}

fn removal(declaration: LiteralId, span: Span, title: StringKey) -> QuickFix {
    QuickFix {
        title,
        span: LiteralSpan(span),
        replacement: "".intern(),
        declaration,
    }
}

fn unique_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<(
    LiteralId,
    SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>,
)> {
    let mut declarations = source_selectable_definitions(db, client, field);
    let first = declarations.next()?;
    declarations.next().is_none().to_option().map(|()| first)
}
```

`LiteralSite` is deleted, and three of its methods are now functions. Every `site.diagnostic(error)` becomes `literal_diagnostic(error)`, and the one `site.selection_diagnostic(..)` becomes `selection_diagnostic(..)`. `item_validation_errors` and `selectable_declaration_errors` lose the parameter `site`, and the second returns `impl Iterator<Item = LiteralDiagnostic<ValidationError>>`.

The two methods that make a quick fix lose the parameter `call`:

```rust
// from crates/isograph_compiler/src/validation/extra_arguments.rs, before, in TooManyFieldArguments::removal
        let source = unique_declaration(db, client, self.field)?;
        // the lines between do not change
        call.removal(
            source,
            span,
            format!("Remove extra arguments from `{}`", self.field.selectable).intern(),
        )
        .wrap_some()
// after
        let (declaration, source) = unique_declaration(db, client, self.field)?;
        // the lines between do not change
        removal(
            declaration,
            span,
            format!("Remove extra arguments from `{}`", self.field.selectable).intern(),
        )
        .wrap_some()

// from crates/isograph_compiler/src/validation/opaque_selection.rs, before, in SelectionSetOnFieldWithoutTargetError::removal
        let source = unique_declaration(db, client, self.0)?;
        // the lines between do not change
        call.removal(
            source,
            span,
            format!("Remove the selection set from `{}`", self.0.selectable).intern(),
        )
        .wrap_some()
// after
        let (declaration, _) = unique_declaration(db, client, self.0)?;
        // the lines between do not change
        removal(
            declaration,
            span,
            format!("Remove the selection set from `{}`", self.0.selectable).intern(),
        )
        .wrap_some()
```

The tests of these two files read `iso_literal_validation_errors`, because a `FileDiagnostic` has no quick fixes.

Only validation errors have quick fixes, so `code_actions_for_range` reads them from the literals:

```rust
// from crates/isograph_lsp/src/code_action.rs, before, in code_actions_for_range
    let errors = iso_literal_validation_errors_in_file(db, client, path).as_ref()?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    let mut actions = BTreeMap::new();
    errors
        .iter()
        .flat_map(|error| error.code_actions.iter().map(move |fix| (error, fix)))
        .filter_map(|(error, fix)| {
            let range = index.range(error.location);
            if !overlaps(params.range, range) {
                return None;
            }
            let span = fix.editable_span(db, client)?;
```

```rust
// from crates/isograph_lsp/src/code_action.rs, after, in code_actions_for_range
    let literals = parsed_iso_literals_in_file(db, client, path).as_ref()?;
    let index = iso_literal_line_index(db, client, path).as_ref()?;
    let mut actions = BTreeMap::new();
    literals
        .iter()
        .enumerate()
        .flat_map(|(literal, (extraction, _))| {
            let start = extraction.iso_literal_start_index;
            let literal = LiteralId {
                client,
                path,
                index: literal,
            };
            iso_literal_validation_errors(db, literal)
                .iter()
                .flat_map(move |error| {
                    error
                        .code_actions
                        .iter()
                        .map(move |fix| (literal, start, error, fix))
                })
        })
        .filter_map(|(literal, start, error, fix)| {
            let range = index.range(error.location.in_file(start));
            if !overlaps(params.range, range) {
                return None;
            }
            let span = fix.editable_span(db, literal)?;
```

This step saves nothing by itself, because the literal and its start are one memo until step 5. It lands only together with step 5.

### Tests

- A reader of `iso_literal_validation_errors` does not run after its literal moves.
- A quick fix requested after a blank line was added above edits the same text.
- The tests that build a `QuickFix` change with the type.

## Step 5: the literals and their starts are two memos

After this step a check, a type or a plan does not depend on where a literal is, and the position is added where an answer needs it. It lands only together with step 4. `parsed_iso_literals_in_file` is deleted. The parse of a literal is `parsed_iso_literal`, whose key is the text.

```rust
// from crates/isograph_compiler/src/iso_literals.rs, after
/// The literals of a file, in the order of the file.
#[memo]
pub fn iso_literals_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<IsoLiteral<LiteralContextOf<TProfile>>>> {
    extract_iso_literals(db, client, path)
        .as_ref()?
        .iter()
        .map(|extraction| IsoLiteral {
            iso_literal_text: extraction.iso_literal_text.clone(),
            context: extraction.context.clone(),
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

/// The start of each literal of `iso_literals_in_file`, in the same order.
#[memo]
pub fn iso_literal_starts_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<IsoLiteralStartIndex>> {
    extract_iso_literals(db, client, path)
        .as_ref()?
        .iter()
        .map(|extraction| extraction.iso_literal_start_index)
        .collect::<Vec<_>>()
        .wrap_some()
}

#[memo]
pub fn iso_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<IsoLiteral<LiteralContextOf<TProfile>>> {
    iso_literals_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)
        .cloned()
}

pub fn iso_literal_start<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<IsoLiteralStartIndex> {
    iso_literal_starts_in_file(db, literal.client, literal.path)
        .as_ref()?
        .get(literal.index)
        .copied()
}
```

```rust
// from crates/isograph_compiler/src/host_language.rs, after
/// An iso literal, without its position in the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IsoLiteral<TLiteralContext> {
    pub iso_literal_text: String,
    /// Only a declaration embedded in a host file has a host context.
    pub context: Option<TLiteralContext>,
}

impl<TLiteralContext> IsoLiteral<TLiteralContext> {
    pub fn span(&self) -> LiteralSpan {
        LiteralSpan(span::Span::from_usize(0, self.iso_literal_text.len()))
    }
}
```

`SourceIsoLiteralItem` holds the literal without its position. `extraction.declaration(parsed)` moves from `IsoLiteralExtraction` to `IsoLiteral`, with the same body.

```rust
// from crates/isograph_compiler/src/schema.rs, after
pub(crate) struct SourceIsoLiteralItem<'db, THost: HostLanguage, TItem = IsoLiteralItem> {
    pub path: RelativePathToSourceFile,
    pub literal: &'db IsoLiteral<THost::LiteralContext>,
    pub parsed: &'db ParsedIsoLiteral,
    pub item: &'db TItem,
}

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn item_of_literal<'db, TProfile: CompilationProfile>(
    db: &'db IsographDb<TProfile>,
    path: RelativePathToSourceFile,
    literal: &'db IsoLiteral<LiteralContextOf<TProfile>>,
) -> Option<SourceIsoLiteralItem<'db, TProfile::HostLanguage>> {
    let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
    SourceIsoLiteralItem {
        path,
        literal,
        parsed,
        item: literal.declaration(parsed).ok()??,
    }
    .wrap_some()
}

pub(crate) fn literal_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage>> {
    item_of_literal(db, literal.path, iso_literal(db, literal).as_ref()?)
}
```

A host error has a position in its literal:

```rust
// from crates/isograph_compiler/src/host_language.rs, before, in HostLanguage
    fn literal_errors(
        extraction: &IsoLiteralExtraction<Self>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithFileSpan<Self::Error>>;
// after
    fn literal_errors(
        literal: &IsoLiteral<Self::LiteralContext>,
        parsed: &ParsedIsoLiteral,
    ) -> Vec<WithLiteralSpan<Self::Error>>;
```

In `isograph_extract_typescript`, `literal_errors` uses `literal.span()` where it used `extraction.span()`, and `LiteralSpan(name)` where it used `LiteralSpan(name).in_file(extraction.iso_literal_start_index)`.

```rust
// from crates/isograph_compiler/src/iso_literals.rs, after
#[memo]
pub fn iso_literal_parse_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<ParseError>>> {
    let literals = iso_literals_in_file(db, client, path).as_ref()?;
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .zip(starts)
        .flat_map(|(literal, start)| {
            parsed_iso_literal(db, literal.iso_literal_text.clone())
                .errors
                .iter()
                .map(move |error| {
                    error
                        .clone()
                        .map_location(|location| LiteralSpan(location).in_file(start.dereference()))
                })
        })
        .collect::<Vec<_>>()
        .wrap_some()
}

#[memo]
pub fn iso_literal_host_errors_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> Option<Vec<WithFileSpan<<TProfile::HostLanguage as HostLanguage>::Error>>> {
    let literals = iso_literals_in_file(db, client, path).as_ref()?;
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
    literals
        .iter()
        .zip(starts)
        .flat_map(|(literal, start)| {
            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
            TProfile::HostLanguage::literal_errors(literal, parsed)
                .into_iter()
                .map(|error| error.map_location(|span| span.in_file(start.dereference())))
        })
        .collect::<Vec<_>>()
        .wrap_some()
}
```

The other readers of `parsed_iso_literals_in_file`:

```rust
// from crates/isograph_compiler/src/validation.rs, after, in iso_literal_validation_errors_in_file
    iso_literal_starts_in_file(db, client, path)
        .as_ref()?
        .iter()
        .enumerate()
        .flat_map(|(index, start)| {

// in iso_literal_validation_errors
    let Some(source) = iso_literal(db, literal) else {
        return Vec::new();
    };
    let parsed = parsed_iso_literal(db, source.iso_literal_text.clone());
    match source.declaration(parsed) {

// from crates/isograph_compiler/src/compiler_errors.rs, after, in QuickFix::editable_span
                let span = iso_literal(db, literal)
                    .as_ref()?
                    .span()
                    .in_file(iso_literal_start(db, literal)?);
                editable_calls(db, literal.client, literal.path)
                    .as_ref()?
                    .binary_search_by_key(span.0.reference(), |range| range.0)
                    .ok()
                    .map(|_| ())

// from crates/isograph_lsp/src/reference_index.rs, after, in references_in_file
    let literals = iso_literals_in_file(db, client, path).as_ref()?;
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
    let mut references = Vec::new();
    for (literal, start) in literals.iter().zip(starts) {
        let start = start.dereference();
        let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());

// from crates/isograph_lsp/src/rename.rs, after, in check_schema_name
                    iso_literals_in_file(db, client, path.dereference())
                        .iter()
                        .flatten()
                        .all(|literal| {
                            let parsed = parsed_iso_literal(db, literal.iso_literal_text.clone());
                            type_parameter_count(parsed, name.to()) == 0
                        })

// from crates/isograph_lsp/src/code_action.rs, after, in code_actions_for_range
    let starts = iso_literal_starts_in_file(db, client, path).as_ref()?;
```

In `declared_names_in_file` only the source of the item changes:

```rust
// from crates/isograph_compiler/src/declaration_index.rs, after, in declared_names_in_file
    iso_literals_in_file(db, client, path)
        .iter()
        .flatten()
        .map(|literal| {
            match item_of_literal(db, path, literal)?.item {
```

`entity_literal_context` and `field_literal_context` read `literal.context` where they read `extraction.context`.

### `extract_iso_literals` is private

`extract_iso_literals` returns a literal together with its position. It becomes private to `iso_literals.rs`, where the two memos and `editable_calls` read it, and `lib.rs` no longer exports it. A caller outside that file gets the literals of a source file and their positions only from the two memos.

`document_iso_literals` reads the two memos for a host file:

```rust
// from crates/isograph_lsp/src/markdown.rs, before, in document_iso_literals
        DocumentLanguage::HostLanguage => extract_iso_literals(db, client, path)
            .as_ref()?
            .iter()
            .map(|extraction| DocumentIsoLiteral {
                iso_literal_text: extraction.iso_literal_text.clone(),
                iso_literal_start_index: extraction.iso_literal_start_index,
            })
            .collect::<Vec<_>>(),
// after
        DocumentLanguage::HostLanguage => iso_literals_in_file(db, client, path)
            .as_ref()?
            .iter()
            .zip(iso_literal_starts_in_file(db, client, path).as_ref()?)
            .map(|(literal, start)| DocumentIsoLiteral {
                iso_literal_text: literal.iso_literal_text.clone(),
                iso_literal_start_index: start.dereference(),
            })
            .collect::<Vec<_>>(),
```

Hover, completion, formatting and semantic tokens find the literal at the cursor through `document_iso_literals`, as today.

The tests in `isograph_extract_typescript` that call `extract_iso_literals` call `TypeScriptHostLanguage::extract_iso_literals_from_text` when they assert what is extracted from a text, and the two memos when they assert what the database returns. The tests that read `parsed_iso_literals_in_file` read the two memos.

### What runs after a literal is inserted

A literal inserted above changes the `LiteralId` of each later literal of the file. I counted the memos in a project of 3 files, where a field is inserted above two others. 78 memo calls run. These run for the two moved fields:

- `iso_literal` and `iso_literal_validation_errors` for each index of the file, and the memos of the file itself.
- `fields_named` of each of the two names. Its value is equal, because it holds no `LiteralId`, so `field_parent` does not run again.
- The memos that read the literal of the field through `source_selectable_definitions`: `selectable_named`, `field_target`, `field_header`, `field_type_parameters`, `field_argument_names`, `field_argument_definitions`, `field_directive_set`, `field_validity`, `field_export` and `selectable_reader_selection_set`. Their values are equal, so the generated files of the two fields are not made again.

After a struct is inserted above three types, `resolved_declaration`, `constructor_shape`, `member_type`, `named_type_head`, `entity_export` and `literal_host_validity` run for the moved types.

`declaration_index` runs once, and `literals_declaring` runs once for each name that a memo reads, also for the names of other files. A memo in another file runs only when it reads one of the names of the edited file.

### pico.md

In "Memo", `extract_iso_literals` loses `pub`. In "Iso literals", `document_iso_literals` has these two lines in place of `+ extract_iso_literals(client, path) for a host file`, and the chain of `hover_for_position` has the two memos between `document_iso_literals` and `extract_iso_literals`:

```text
  + iso_literals_in_file(client, path) for a host file
  + iso_literal_starts_in_file(client, path) for a host file
```

The paragraph on `parsed_iso_literals_in_file` becomes:

```text
iso_literals_in_file(client, path)
  -> extract_iso_literals(client, path)
  + the text and the context of each literal

iso_literal_starts_in_file(client, path)
  -> extract_iso_literals(client, path)
  + the start of each literal

iso_literal(LiteralId)
  -> iso_literals_in_file(client, path)
  + vec[index]
```

"The compile reads `iso_literals_in_file`, which has the `context` that the schema and the host-language errors need. A function whose answer has a position in the file also reads `iso_literal_starts_in_file`, and no other function does. The document-scoped LSP methods read `DocumentIsoLiteral`, which has no `context`."

### Tests

- A reader of `iso_literals_in_file` does not run after a blank line, and the errors of the file have the new positions.
- After a literal is inserted above another, the errors equal those of a new database with the same text.

The tests that call `literal_errors` change with its type.

## Measurements

I built each step on top of the ones before it, on `0e82d592d` ([#1688](https://github.com/isographlabs/isograph/pull/1688), "The checks of a selection set do not need the position of the literal"), which lands before step 3. After each step, clippy is clean and all workspace tests pass. Steps 1 and 2 also build and pass on `9d7975186`, which does not have that commit. The new tests of this doc are not among them. I ran the tests of step 2 and the first test of step 3 separately, and they pass.

The times are medians of 5 runs of a release build with `project_errors` and `generate_artifacts`. The times of completion right after an edit are medians of 30 requests on `df7ae526e`. The times of a completion for a parent that does not resolve are medians of 30 requests on `9d7975186`, in a project with two more fields in each file. Other builds ran on the machine, with a load average of 8 to 18. Each round ran all steps in turn. At 4000 files, a blank line takes 179 ms after step 2 and 218 ms after step 5, and an inserted field 665 ms after step 2.

## Order with other docs

All five steps land before [checked-declarations.md](checked-declarations.md), and none of them needs a step of that doc. Its parser changes are to lists, optional parts and bodies. Of a declaration, the index reads only the name. I read both docs for this and did not build the two together.

Steps 1 and 2 share little with that doc. Steps 3 and 4 share most of `validation.rs` with it, and that doc deletes many of the parameters that steps 3 and 4 pass on.

Whichever of these lands second makes the change:

- [anonymous-fields.md](anonymous-fields.md): after step 2, `loadable_sites` reads `literals_declaring(db, client, DeclaredName::Loadable)`, because `source_iso_literal_items` is deleted. After step 4, `loadable_sites`, `loadable_site` and `loadable_errors` have a `LiteralId` where they have a `LiteralSite`.
- [loadable.md](../../past/language/loadable.md): the "before" of `loadable_errors` has the parameter `site: LiteralSite`, which step 4 removes.

## Properties that change

- `LiteralId` is public in `isograph_compiler`. `extract_iso_literals` is private to `iso_literals.rs`.
- `fields_named` returns parents. `KeyedField::overlaps` holds `FieldOverlap`, whose `earlier` is a position in the list of the name.
- `Entity` and `Selectable` have no location. `DuplicateSelectableError::earlier` is a `LiteralId`.
- `QuickFix::span` is relative to the literal, `call` is gone, and `declaration` is a `LiteralId`. `FileDiagnostic` has no quick fixes.
- `HostLanguage::literal_errors` receives a literal without its position and returns positions in it.
- The validation errors are a memo per literal and a memo per file. Today there is one per file.

The order of definitions, the order of errors, the first definition of a name and the text of each error stay.

## Decisions for the owner

- All five steps land before [checked-declarations.md](checked-declarations.md). This is settled.
- `LiteralId` moves to `isograph_compiler`, and a Markdown document and a source file use the same type. I hold this. A second type with the same three fields would need a conversion at each use in the editor. The cost is that the compiler does not reject the `LiteralId` of a Markdown literal, for which it reads the file as a source file.
- Validation errors are one memo per literal. I hold this. An edit checks one literal, and the quick fixes keep their type. The cost is one more memo per literal.
- The text of a literal stays a `String`. It is copied in `extract_iso_literals`, `iso_literals_in_file`, `iso_literal` and the key of `parsed_iso_literal`. An interned text would remove the copies. I hold that as a separate change, because no step depends on it.
