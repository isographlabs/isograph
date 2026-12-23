# An edit runs only the memos whose answer it can change

A blank line above a literal changes no declaration. Today it runs every memo that looks up a declaration by name, because the memo that holds the literals of a file also holds their positions, and because each of those memos reads every file.

```text
src/other.ts, before                       after
                                           (blank line)
iso(`field User.other`)                    iso(`field User.other`)
```

This doc changes three things:

- The literals of a file and their positions are two memos. Only a function whose answer has a position reads the positions.
- A declaration is identified by its file and its index in the file, not by its position.
- One index maps each name to its declarations. A lookup of one name reads the index and not the files.

The errors, the generated files and every answer of the editor stay the same. The author gets them sooner after an edit. [checked-declarations.md](checked-declarations.md) covers which facts a function asks for.

## Which steps give the effect

Step 2 gives almost all of the time. These are the medians for a project of 1000 files with ordinary names, where each file has 6 literals with names of their own:

- Blank line in one file: 1029 ms before, 1025 ms after step 1, 27 ms after step 2, 32 ms after step 6.
- Field inserted: 1133 ms before, 1133 ms after step 1, 133 ms after step 2, 141 ms after step 6.
- First compile: 1324 ms before, 1332 ms after step 1, 488 ms after step 2, 508 ms after step 6.

Step 1 changes only a project with plan errors. With one plan error in each of 1000 files, a blank line takes 1194 ms before, 954 ms after step 1 and 23 ms after step 2. I did not measure step 2 without step 1.

Steps 3 to 6 save no time in a project with ordinary names. They run fewer memos, 7 where step 2 runs 73 after a blank line, but the 66 calls take too little time to measure. After step 6 a blank line takes 5 ms more than after step 2 at 1000 files, and 18 ms more at 4000 (169 and 187 ms). I think that the cause is the number of memos that pico checks. I did not measure the cause.

Step 6 gives such a project nothing over step 2. Compared with step 5, an inserted field takes 141 ms where it took 142 in one series, and 134 where it took 145 in another. The spread within a series is larger than that.

Steps 3 to 6 save time in two cases, and step 3 gives most of it:

- 1000 entities have a field with the same name, such as `id`. A blank line takes 922 ms before, 74 ms after step 2, 41 ms after step 3 and 32 ms after step 6. An inserted field takes 1029, 176, 172 and 156 ms.
- One of the 1000 files has 1200 literals. A blank line in it takes 1160 ms before, 75 ms after step 2, 47 ms after step 3 and 38 ms after step 6. An inserted field takes 1236, 212, 180 and 174 ms.

So the largest gain of steps 3 to 6 is 42 ms for one edit. The reason for them that does not depend on time is that a check, a type or a plan no longer depends on where a literal is. The fields of the generated project are small. The calls that steps 3 to 6 avoid cost more in a project whose fields have large selection sets, which I did not measure.

## Order with checked-declarations.md

No step of this doc needs a step of [checked-declarations.md](checked-declarations.md), and no step of that doc needs one of this doc. Steps 1 and 2 can land before its step 1. Its parser changes are to lists, optional parts and bodies. Of a declaration, the index reads only the name, the parent and the keyword. I read both docs for this and did not build the two together.

These steps change the same functions. Whichever lands second is rebased:

- Step 1 and its step 15: `PlanError` loses `Addressed`, so `plan_errors_by_file` has no `match`.
- Step 2 and its step 5: `keyword_of` gets an arm for `MissingBody::Entity`. Step 2 only makes the function visible in the crate.
- Step 2 and its step 7: `fields_named` and `selectables_for_entity` lose the checks for text that did not parse. Step 2 changes only the loop around them.
- Step 2 and its step 10: `loadable_keys` returns a `BTreeSet`.
- Step 2 and its step 18: `first_fields_ignoring_case` and `first_entities_ignoring_case` read `declaration_index`.
- Step 3 and its steps 5 and 7: `resolved_declaration`, `constructor_shape`, `variants_for_entity` and `fields_named`.
- Step 3 and its steps 4, 7, 12, 14 and 15: `selectable_declaration_errors`, `unique_declaration`, `item_validation_errors` and `plan_errors_by_file`.
- Step 4 and its steps 4, 7, 12, 13 and 14: the functions of `validation.rs`, `extra_arguments.rs` and `opaque_selection.rs`. Its step 12 filters the result of `unique_declaration`, which is a pair after step 4, and removes the parameter `parse_errors` of `selection_diagnostic` and `errors` of the two `removal` methods.
- Step 5 and its step 10: `literal_host_validity` reads the literal, and its step 10 deletes the function.
- Step 5 and its steps 16 and 17: `iso_literals_in_file` and `iso_literal_starts_in_file` read `ExtractedIsoLiterals::literals`, and `iso_literal_host_errors_in_file` adds `ExtractedIsoLiterals::errors`.
- Step 6 and its step 10: `loadable_key` returns `Option<LoadableKey>`, and `loadable_keys` collects a `BTreeSet`.

Steps 1 and 2 share little with that doc. Steps 3 and 4 share most of `validation.rs` with it, and that doc deletes many of the parameters that steps 3 and 4 pass on.

## Measurements

I built each step on top of the ones before it, on `173ff975a` ("The checks of a selection set do not need the position of the literal"), which lands before step 1. After each step, clippy is clean and all 1791 workspace tests pass. The new tests of the section "Tests" are not among them.

The times are medians of 5 runs of a release build with `project_errors` and `generate_artifacts`. Other builds ran on the machine during the measurement, with a load average of 7 to 16. Each round ran all steps in turn, so that the load affects them alike. The call counts are exact.

Memo calls after one edit in a project of 3 files, before, after step 2, 3, 4, 5 and 6:

- A blank line at the top of a file with two fields: 58, 37, 30, 32, 7, 7.
- A blank line at the top of the file with the types: 30, 22, 19, 22, 7, 7.
- A space inside the braces of a field: 53, 32, 31, 33, 22, 23.
- A new description on a field: 54, 33, 32, 34, 23, 24.
- A field inserted above two others: 78, 71, 64, 67, 71, 53.
- A struct inserted above the types: 37, 43, 39, 43, 48, 40. After step 2 more lookups by name run, and each is one read of the index.
- All calls of the first compile: 179, 192, 184, 193, 205, 214.

The 7 calls are `file_contents`, `extract_iso_literals`, `iso_literals_in_file`, `iso_literal_starts_in_file`, and the parse, host and validation errors of that one file.

### How the work grows with the number of files

The times are for 125, 250, 500 and 1000 files with ordinary names, in a second series.

- First compile: 74, 169, 452, 1368 ms before. 64, 126, 259, 548 ms after step 2. 64, 122, 247, 510 ms after step 6.
- Blank line in one file: 18, 67, 261, 1051 ms before. 3, 7, 14, 28 ms after step 2. 3, 7, 16, 32 ms after step 6. The calls go from 881, 1691, 3316, 6566 to 73 and to 7 for every size.
- Space inside braces: 18, 66, 259, 1050 ms before. 3, 7, 13, 29 ms after step 2. 3, 7, 15, 32 ms after step 6.
- Field inserted: 29, 89, 307, 1157 ms before. 16, 31, 63, 132 ms after step 2. 15, 30, 65, 134 ms after step 6.
- An edit of the TypeScript text after the last literal, which runs 2 memos: 8, 24, 85, 333 ms before. 3, 6, 14, 27 ms after step 2. 3, 7, 14, 31 ms after step 6.

Before, the work after an edit grows with the number of names times the number of files, even when no memo runs. Pico checks each recorded dependency of each requested memo, and each lookup by name records one dependency per file. After step 2, a lookup by name has one dependency on the index and one per declaration that it reads, so the work grows with the number of names plus the number of files. At 4000 files a blank line takes 169 ms and an inserted field 603 ms after step 2, and 187 and 640 ms after step 6.

### What the index costs

`declaration_index` reads `declared_names_in_file` of every file. The names have no position and no text, so the index runs only after an edit that adds, removes, renames or reorders a declaration, changes its keyword or its parent, or adds or removes a file.

I measured these times on `9f9d7c41f`, before the two commits that the other measurements include.

- After a blank line it does not run. Pico checks its dependencies in 0.7 ms at 1000 files and 5.2 ms at 4000.
- After an inserted field it runs once, in 2.1 ms at 1000 files and 13.2 ms at 4000. Each requested lookup by name then runs once, which is one read of a map. A lookup whose list did not change stops there.

Upstream has the same two parts: one map of the project, `client_selectable_declaration_map_from_iso_literals` (isograph `crates/isograph_schema/src/memoized/client_declaration_access.rs:23`), and one memo per key that reads it, `client_selectable_declaration` (`:89`). Its map holds the location of each declaration, so it runs again over every file when a literal moves. `memoized_parse_iso_literal` has the same defect, with a comment that says so (`crates/isograph_schema/src/validated_isograph_schema/isograph_literals.rs:264`). I read the upstream code and did not measure it.

### What still grows

- `project_errors` and `generate_artifacts` read a result for every file and every field after each edit. Most of the 27 to 32 ms at 1000 files is this. An edit that runs 2 memos takes the same time.
- `declared_field_keys`, `loadable_keys`, `plan_errors`, `growing_argument_check`, `iso_artifact` and `types_artifact` list the whole project.
- `fields_named` compares each field with every earlier field of the same name. With a field `id` on each of 1000 entities, an inserted field takes 1029 ms before and 156 ms after step 6. The checks of all 1000 `id` fields run, because the `LiteralId` of one of them changed. Their readers do not.

## Identity of a declaration

`LiteralId` in "Iso literals" of [pico.md](../../../docs-website/docs/design-docs/pico.md) is the client, the path and the index of a literal in its file. The compiler uses this type for declarations. The index counts all literals of the file, also those that did not parse.

- An edit inside a literal or between literals changes no `LiteralId`.
- A literal inserted above gives each later literal of that file the next index. The `LiteralId` of the second literal now names the text of the old first one. The memos keyed by `LiteralId` run again for that file. The lists of the index change for the names that the file declares.
- The change stops at `entity_source`, `field_source` and `fields_named`, which hold no `LiteralId`. The type of a field, its arguments, its plan and its files do not run again.
- Other files keep each `LiteralId`.

A `LiteralId` is correct only for the text that it was computed from. No event, state or message holds one. Each reader gets it from a memo of the same revision.

## Types and functions

```rust
// from crates/isograph_compiler/src/iso_literals.rs
/// A literal of a file. The index counts the literals of the file from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LiteralId {
    pub client: ClientId,
    pub path: RelativePathToSourceFile,
    pub index: usize,
}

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
// from crates/isograph_compiler/src/host_language.rs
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

The index is a new file. `item_of_literal` is in step 5. Until then `declared_names_in_file` reads `parsed_iso_literals_in_file`, as step 2 shows.

```rust
// from crates/isograph_compiler/src/declaration_index.rs
/// The literals that declare each name, in path order and then in the order of
/// the file.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct DeclarationIndex {
    pub entities: BTreeMap<EntityName, Vec<LiteralId>>,
    pub selectables: BTreeMap<SelectableName, Vec<LiteralId>>,
    pub selectables_of_parent: BTreeMap<EntityName, Vec<LiteralId>>,
    pub loadables: Vec<LiteralId>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DeclaredName {
    Entity(DeclaredEntityName),
    Selectable(DeclaredSelectableName),
    Loadable,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredEntityName {
    pub name: EntityName,
    pub keyword: EntityKeyword,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct DeclaredSelectableName {
    pub parent: EntityName,
    pub name: SelectableName,
}

#[memo]
pub(crate) fn declaration_index<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationIndex {
    let mut declarations = DeclarationIndex::default();
    source_file_paths(db, client)
        .iter()
        .flat_map(|path| {
            declared_names_in_file(db, client, path.dereference())
                .iter()
                .map(move |(index, name)| {
                    let literal = LiteralId {
                        client,
                        path: path.dereference(),
                        index: index.dereference(),
                    };
                    (literal, name)
                })
        })
        .for_each(|(literal, name)| match name {
            DeclaredName::Entity(entity) => {
                declarations
                    .entities
                    .entry(entity.name)
                    .or_default()
                    .push(literal);
            }
            DeclaredName::Selectable(selectable) => {
                declarations
                    .selectables
                    .entry(selectable.name)
                    .or_default()
                    .push(literal);
                declarations
                    .selectables_of_parent
                    .entry(selectable.parent)
                    .or_default()
                    .push(literal);
            }
            DeclaredName::Loadable => declarations.loadables.push(literal),
        });
    declarations
}

/// The name that each literal of a file declares, by the literal's index in
/// the file.
#[memo]
pub(crate) fn declared_names_in_file<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    path: RelativePathToSourceFile,
) -> BTreeMap<usize, DeclaredName> {
    iso_literals_in_file(db, client, path)
        .iter()
        .flatten()
        .enumerate()
        .filter_map(|(index, literal)| {
            let name = match item_of_literal(db, path, literal)?.item {
                IsoLiteralItem::Entity(declaration) => DeclaredName::Entity(DeclaredEntityName {
                    name: declaration.name.item.0,
                    keyword: keyword_of(declaration),
                }),
                IsoLiteralItem::Selectable(declaration) => {
                    DeclaredName::Selectable(DeclaredSelectableName {
                        parent: declaration.parent_name().item.0,
                        name: declaration.name.item.0,
                    })
                }
                IsoLiteralItem::Loadable(_) => DeclaredName::Loadable,
            };
            (index, name).wrap_some()
        })
        .collect()
}

#[memo]
pub(crate) fn entity_literal_ids<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Vec<LiteralId> {
    declaration_index(db, client)
        .entities
        .get(name.reference())
        .cloned()
        .unwrap_or_default()
}

#[memo]
pub(crate) fn selectable_literal_ids<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Vec<LiteralId> {
    declaration_index(db, client)
        .selectables
        .get(name.reference())
        .cloned()
        .unwrap_or_default()
}

#[memo]
pub(crate) fn selectable_literal_ids_of_parent<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    parent: EntityName,
) -> Vec<LiteralId> {
    declaration_index(db, client)
        .selectables_of_parent
        .get(parent.reference())
        .cloned()
        .unwrap_or_default()
}
```

`selectables_of_parent` has the key that the author wrote as the parent, such as `Page` in `field<T> Page<T>.next`. `selectables_for_entity` compares the same name today. The per-name memos exist because the index changes after each new declaration. Without them each of their readers would run.

### Who reads what

The literals without positions:

- `declared_names_in_file` and `iso_literal`. Every lookup of a declaration by name goes through these two, and so do the checks of one literal.
- `check_schema_name` in `rename.rs`, which counts type parameters in every file.

The literals and their starts:

- `iso_literal_parse_errors_in_file` and `iso_literal_host_errors_in_file`
- `references_in_file`

The starts only:

- `iso_literal_validation_errors_in_file` and `plan_errors_in_file`, which add them to errors that have a position in their literal.
- `name_location`, and through it go to definition, find references, rename, and the "earlier definition" that a duplicate shows.
- `code_actions_for_range` and `QuickFix::editable_span`

`editable_calls` and `document_iso_literals` read `extract_iso_literals`, as today. Hover, completion, formatting and semantic tokens find the literal at the cursor through `document_iso_literals`, as today.

## Step 1: plan errors are grouped by file once

`plan_errors_in_file` goes through the plan errors of the project for each file. One memo now groups them.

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

/// The errors of `plan_errors` that have an address, in the file of the
/// address and in the order of `plan_errors`.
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

Effect: with one plan error in each of 1000 files, the first compile goes from 1160 ms to 825 ms and a blank line from 1194 ms to 954 ms. Step 2 takes them to 82 ms and 23 ms. A project without plan errors does not change.

## Step 2: the index

`LiteralId` moves from `isograph_lsp/src/markdown.rs` to `isograph_compiler/src/iso_literals.rs`, with public fields. `isograph_lsp` imports it. The file `declaration_index.rs` is new. At this step the first lines of `declared_names_in_file` read the memo that exists:

```rust
// from crates/isograph_compiler/src/declaration_index.rs, in declared_names_in_file, until step 5
    parsed_iso_literals_in_file(db, client, path)
        .iter()
        .flatten()
        .enumerate()
        .filter_map(|(index, (extraction, parsed))| {
            let name = match extraction.declaration(parsed).ok()?? {
```

`source_iso_literal_items`, which went through every literal of the project, is deleted. `literal_item` replaces it.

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
    pub(crate) fn entity(self) -> Option<EntityLiteral<'db, THost>> {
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

Its seven callers change. The rest of each body stays.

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
    entity_literal_ids(db, client, name)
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
// after
    selectable_literal_ids(db, client, name)
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference())?.selectable())
        .for_each(|source| {
            let declaration = source.item;
```

```rust
// from crates/isograph_compiler/src/schema.rs, before, in selectables_for_entity
    source_iso_literal_items(db, client).for_each(|source| {
        let IsoLiteralItem::Selectable(declaration) = source.item else {
            return;
        };
        if declaration.parent_name().item.0 != entity_name {
            return;
        }
// after
    selectable_literal_ids_of_parent(db, client, entity_name)
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference())?.selectable())
        .for_each(|source| {
            let declaration = source.item;
```

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[memo]
fn field_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<SelectableName> {
    declaration_index(db, client)
        .selectables
        .keys()
        .copied()
        .collect()
}

#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName> {
    BUILT_INS
        .iter()
        .map(|entry| entry.name)
        .chain(declaration_index(db, client).entities.keys().copied())
        .collect()
}

#[memo]
pub fn embedded_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, EntityKeyword> {
    let mut names = BTreeMap::new();
    source_file_paths(db, client)
        .iter()
        .filter(|path| IsoSourceKind::of_path(Path::new(path.lookup())) == IsoSourceKind::Embedded)
        .flat_map(|path| declared_names_in_file(db, client, path.dereference()).values())
        .for_each(|name| {
            if let DeclaredName::Entity(entity) = name {
                names.entry(entity.name).or_insert(entity.keyword);
            }
        });
    names
}
```

`embedded_entity_names` had `extraction.context.is_some()`. Only a literal of an `.iso` file has no context, so the kind of the file gives the same answer.

```rust
// from crates/isograph_compiler/src/schema.rs, before, in loadable_keys
    DeclarationKeys::of(source_iso_literal_items(db, client).filter_map(|source| {
// after
    let loadables = declaration_index(db, client)
        .loadables
        .iter()
        .filter_map(|literal| literal_item(db, literal.dereference()));
    DeclarationKeys::of(loadables.filter_map(|source| {
```

Effect: a blank line above two fields goes from 58 calls to 37. At 1000 files a blank line goes from 1029 ms to 27 ms and the first compile from 1324 ms to 488 ms.

This step comes before step 5. In the other order each lookup by name reads the text of every literal as the key of `parsed_iso_literal`, and the first compile of 1000 files takes 11.2 s (measured on `9f9d7c41f`).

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

/// Has one item for each item of `selectable_literal_ids`, in the same order.
#[memo]
pub(crate) fn fields_named<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: SelectableName,
) -> Vec<FieldParent>;
```

The body of `fields_named` pushes `parent` where it pushed `FieldOfName { definition, parent }`. `keyed_field` takes `earlier: &[FieldParent]`, enumerates it, and makes a `FieldOverlap` where it made a `DuplicateSelectableError`. `UnresolvedParent` does not change. `field_of_key`, `selected_field` and `declared_field_keys` read `parent.as_ref()` where they read `field.parent.as_ref()`.

`FieldOverlap::earlier` is an index in the list and not a `LiteralId`, so that a literal inserted above does not change `fields_named` of a name that it does not declare.

```rust
// from crates/isograph_compiler/src/resolve_selection.rs, after
pub fn overlapping_field_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
    name: SelectableName,
) -> impl Iterator<Item = DefinitionLocation> {
    let parent = field_of_key(db, client, key).map(|field| field.parent.reference());
    fields_named(db, client, name)
        .iter()
        .zip(selectable_literal_ids(db, client, name))
        .filter_map(move |(other, literal)| {
            iso_types::common_record(parent?, other.as_ref().ok()?.parent.reference())?;
            selectable_name_location(db, literal.dereference())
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
pub fn iso_literal_start<TProfile: CompilationProfile>(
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
    entity_literal_ids(db, client, name)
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
    let parents = fields_named(db, client, key.selectable);
    let first = parents
        .iter()
        .position(|parent| parent.as_ref().is_ok_and(|candidate| candidate.key == key));
    parents
        .iter()
        .zip(selectable_literal_ids(db, client, key.selectable))
        .enumerate()
        .filter_map(move |(index, (parent, literal))| {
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
            let source = literal_item(db, literal.dereference())?.selectable()?;
            let declaration = source.item;
            if first.is_none()
                && (declaration.parent_type.item.arguments.is_some()
                    || declaration.parent_type_parameters.is_some()
                    || key != SelectableKey::bare(declaration.parent_name().item.0, key.selectable))
            {
                return None;
            }
            (literal.dereference(), source).wrap_some()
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
        || entity_literal_ids(db, literal.client, name.item.0).first()
            != literal.reference().wrap_some())
    .to_option()
    .map(|()| {
        ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(name.item.0))
            .with_span(name.location)
    })
}

// in selectable_declaration_errors
    let literals = selectable_literal_ids(db, client, name);
    let candidate = literals
        .iter()
        .zip(fields_named(db, client, name))
        .find(|(candidate, _)| candidate.dereference() == literal.reference())
        .and_then(|(_, parent)| parent.as_ref().ok());
    if let Some(candidate) = candidate {
        problems.extend(candidate.overlaps.iter().filter_map(|overlap| {
            let duplicate = DuplicateSelectableError {
                key: candidate.key,
                earlier: literals.get(overlap.earlier)?.dereference(),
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

Effect: `fields_named`, `entity_named` and `selectable_named` keep their values when a literal moves. A blank line above two fields goes from 37 calls to 30. With a field `id` on each of 1000 entities it goes from 74 ms to 41 ms.

## Step 4: a validation error has a position in its literal

The errors of one literal are a memo with the key `LiteralId`, and hold no position in the file. An edit of one literal does not check the others in its file.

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

Effect: a move of a literal does not change its errors, but its checks still run, because the literal and its start are one memo until step 5. This step alone saves nothing. A blank line above two fields takes 32 calls where it took 30, and the time does not change.

## Step 5: the literals and their starts are two memos

`IsoLiteral`, `iso_literals_in_file`, `iso_literal_starts_in_file` and `iso_literal` are new, as in "Types and functions". `iso_literal_start` gets its last body. `parsed_iso_literals_in_file` is deleted. The parse of a literal is `parsed_iso_literal`, whose key is the text.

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

`declared_names_in_file` gets the body of "Types and functions". `entity_literal_context` and `field_literal_context` read `literal.context` where they read `extraction.context`.

The tests that read `parsed_iso_literals_in_file` read `iso_literals_in_file` and `iso_literal_starts_in_file`.

Effect: a blank line above two fields goes from 32 calls to 7, and a space inside braces from 33 to 22. At 1000 files with ordinary names a blank line goes from 29 ms to 36 ms. With a field `id` on each of 1000 entities it goes from 44 ms to 33 ms.

## Step 6: the source of a declaration is a memo

After step 5 a literal inserted above still runs every memo that reads a declaration below it, because the `LiteralId` of that declaration changed. Two memos hold the literal without its `LiteralId`, and the readers of a declaration read them.

```rust
// from crates/isograph_compiler/src/schema.rs, after
/// A literal and the file that holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DeclarationSource<TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal: IsoLiteral<TLiteralContext>,
}

/// The first literal that declares the entity `name`.
#[memo]
fn entity_source<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<DeclarationSource<LiteralContextOf<TProfile>>> {
    let (_, source) = source_entity_definitions(db, client, name).next()?;
    DeclarationSource {
        path: source.path,
        literal: source.literal.clone(),
    }
    .wrap_some()
}

/// The first literal that declares the field `key`.
#[memo]
pub(crate) fn field_source<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    key: SelectableKey,
) -> Option<DeclarationSource<LiteralContextOf<TProfile>>> {
    let (_, source) = source_selectable_definitions(db, client, key).next()?;
    DeclarationSource {
        path: source.path,
        literal: source.literal.clone(),
    }
    .wrap_some()
}

pub(crate) fn first_entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityLiteral<'_, TProfile::HostLanguage>> {
    let source = entity_source(db, client, name).as_ref()?;
    item_of_literal(db, source.path, source.literal.reference())?.entity()
}
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
pub(crate) fn field_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    field: SelectableKey,
) -> Option<SourceIsoLiteralItem<'_, TProfile::HostLanguage, SelectableDeclaration>> {
    let source = field_source(db, client, field).as_ref()?;
    item_of_literal(db, source.path, source.literal.reference())?.selectable()
}
```

`first_entity_literal` and `field_literal` get these bodies, and their callers do not change. The two lists of definitions stay for the readers that want every definition.

`loadable_keys` resolves every loadable again when one changes. One memo now resolves each. Its body is the closure of `loadable_keys`.

```rust
// from crates/isograph_compiler/src/schema.rs, after
#[memo]
pub fn loadable_keys<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DeclarationKeys<LoadableKey> {
    DeclarationKeys::of(
        declaration_index(db, client)
            .loadables
            .iter()
            .filter_map(|literal| loadable_key(db, literal.dereference()).clone()),
    )
}

/// `None` when `literal` does not declare a loadable.
#[memo]
fn loadable_key<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    literal: LiteralId,
) -> Option<DiagnosticResult<LoadableKey>> {
    let source = literal_item(db, literal)?;
    let IsoLiteralItem::Loadable(declaration) = source.item else {
        return None;
    };
    let unresolved = || {
        Diagnostic::new(
            format!(
                "The loadable for field `{}` could not be resolved.",
                declaration.name.item.0
            ),
            None,
        )
    };
    let mut problem = None;
    loadable_resolution(
        db,
        literal.client,
        declaration,
        source.parsed.errors.as_slice(),
        &mut |error| {
            problem.get_or_insert(error.item);
        },
    )
    .filter(|_| problem.is_none())
    .ok_or_else(|| {
        problem.map_or_else(unresolved, |error| Diagnostic::new(error.to_string(), None))
    })
    .wrap_some()
}
```

Effect: a field inserted above two others goes from 71 calls to 53. With a field `id` on each of 1000 entities, an inserted field goes from 16088 calls to 6058 and from 181 ms to 156 ms. An edit inside a literal costs one more call. With ordinary names the time does not change by more than the spread of the measurement.

## Changes to pico.md

In "Iso literals", the paragraph on `parsed_iso_literals_in_file` becomes:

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

"The compile reads `iso_literals_in_file`, which has the `context` that the schema and the host-language errors need. A function whose answer has a position in the file also reads `iso_literal_starts_in_file`, and no other function does. A declaration is identified by its `LiteralId`. For a host file and an `.iso` file, the index in `iso_literals_in_file` and in `document_iso_literals` is the same. A Markdown document has literals only in `document_iso_literals`."

The paragraph on `LiteralId` in "Key" gets the sentence: "A literal inserted above changes the `LiteralId` of each later literal in the file, so a memo that other memos read by name does not hold one." Step 5 makes these changes.

## Tests

A test of dependency tracking has a memo that reads the result and counts its own runs. This one fails on `i2` with 2 runs and passes with the prototype:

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
        db.insert_disk_file(
            "src/a.ts".intern().to(),
            SOURCE_FILE,
            "\niso(`field Root.a`)".to_owned(),
        );
        field_count(db.reference(), CLIENT, name);
        assert_eq!(FIELD_READS.load(Ordering::SeqCst), 1);
    }
```

- Step 1: two files with a plan error each. `plan_errors_in_file` returns for each file its own error.
- Step 2: a reader of `declaration_index` does not run after a new description. The lists are in path order and then in file order. A literal that did not parse, between two declarations, counts in the index of the second.
- Step 3: the test above, and the same for `entity_named`. The existing tests of go to definition, references, rename and duplicates cover the locations.
- Step 4: a reader of `iso_literal_validation_errors` does not run after its literal moves. A quick fix requested after a blank line was added above edits the same text.
- Step 5: a reader of `iso_literals_in_file` does not run after a blank line, and the errors of the file have the new positions. After a literal is inserted above another, the errors equal those of a new database with the same text.
- Step 6: a reader of `field_source` and one of `entity_source` do not run after a literal is inserted above.

The tests that build a `DuplicateSelectableError` or a `QuickFix`, or call `literal_errors`, change with the types. No expected error or position changes, and no output of the language server fixtures changes.

## Properties that change

- `fields_named` returns parents. `KeyedField::overlaps` holds `FieldOverlap`, whose `earlier` is a position in the list of the name.
- `Entity` and `Selectable` have no location. `DuplicateSelectableError::earlier` is a `LiteralId`.
- `QuickFix::span` is relative to the literal, `call` is gone, and `declaration` is a `LiteralId`. `FileDiagnostic` has no quick fixes.
- `HostLanguage::literal_errors` receives a literal without its position and returns positions in it.
- `LiteralId` is public in `isograph_compiler`.
- The validation errors are a memo per literal and a memo per file. Today there is one per file.

The order of definitions, the order of errors, the first definition of a name and the text of each error stay.

## Other docs

Whichever doc lands second makes the change.

- [anonymous-fields.md](anonymous-fields.md): `loadable_literals` reads `declaration_index(..).loadables`, because step 2 deletes `source_iso_literal_items`. After step 4, `loadable_errors` receives a `LiteralId` in place of `client` and `site`, returns `LiteralDiagnostic`, and calls the functions `literal_diagnostic` and `selection_diagnostic`. After step 5, `loadable_literals` reads `source.literal.iso_literal_text`. Step 5 of that doc deletes `loadable_keys`. `loadable_key` of step 6 is not needed after it.
- [loadable.md](loadable.md): the "before" of `loadable_errors` has the parameter `site: LiteralSite`, which step 4 removes.
- [checked-declarations.md](checked-declarations.md): see "Order with checked-declarations.md".

## Decisions for the owner

- I would land steps 1 and 2 now, and steps 3 to 6 after checked-declarations.md. Steps 1 and 2 give the time and share little with that doc. Steps 3 to 6 save at most 42 ms, in the two cases above, and change functions that it rewrites. The cost of waiting is that a blank line still runs the checks of its file.
- Steps 4 to 6 depend on each other for their effect, and step 3 does not. If the work ends after step 3, the two cases take 41 and 47 ms for a blank line in place of 32 and 38, and a project with ordinary names does not pay the 5 ms. I would still do them, because after step 3 the memos that read the declaration of a field still run when a blank line is added above it.
- `LiteralId` moves to `isograph_compiler`, and a Markdown document and a source file use the same type. I hold this. A second type with the same three fields would need a conversion at each use in the editor. The cost is that the compiler does not reject the `LiteralId` of a Markdown literal, for which `iso_literal` reads the file as a source file.
- Validation errors are one memo per literal. I hold this. An edit checks one literal, and the quick fixes keep their type. The cost is one more memo per literal.
- `field_source` and `entity_source` hold a copy of the text (step 6). I hold this, because an inserted literal then stops at them. The alternative is to end after step 5.
- The text of a literal stays a `String`. It is copied in `extract_iso_literals`, `iso_literals_in_file`, `iso_literal`, the source memos and the key of `parsed_iso_literal`. An interned text would remove the copies and is a change of its own. I hold the separate change, because steps 1 to 6 do not depend on it.
- The new names are `IsoLiteral`, `iso_literals_in_file`, `iso_literal_starts_in_file`, `iso_literal`, `iso_literal_start`, `DeclarationIndex`, `DeclaredName`, `DeclarationSource`, `FieldOverlap`, `FieldParent` and `LiteralDiagnostic`. The deleted public names are `parsed_iso_literals_in_file`, `entity_definitions`, `selectable_definitions`, `Definitions`, `FieldDeclaration` and `field_declaration`.
