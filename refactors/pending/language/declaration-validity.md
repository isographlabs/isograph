# Declaration validity

Upstream inserts built-ins before source definitions (`../isograph/crates/graphql_network_protocol/src/nested_server_schema/parse_nested_server_schema.rs:36-78`), retains the first occupied entry (`../isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:14-35`), and queries existence separately from the optional location (`../isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:51-58,79-87`). The first definition provides the name, keyword, description and optional location to hover, references and validation. Go to definition consumes the iterator of every location. The parser retains the keyword of a missing body without inventing a span. The type system borrows each declaration, context and parse errors from the parsed file. The first definition alone determines validity. The editor reports each later duplicate with the first location when one exists.

`named_type_head` answers only the arity question. `entity_dependencies` checks local members against those heads. `entity_validity` uses a worklist so a recursive declaration can never cause recursive memo evaluation. An unknown name differs from an invalid declaration. Diagnostics inspect intact siblings even after a parse error. When checking a dependency for diagnostics, the walk excludes the declaration being diagnosed. A use of a broken definition reports its name, and recursive references do not re-report the current definition's own error.

The TypeScript host continues to import opaque exports from their literal and handles primitive keywords separately. A field or entrypoint cannot name an enum, struct or unapplied generic until those references are supported. The temporary support check applies at artifact reads and in diagnostics. A declaration statement has a void overload and disappears at runtime. A statement position that requires a body keeps an empty block. Opaque entities retain the exported const call. The code excerpts below show the integration with the existing readers in i2.

## `crates/isograph_parser/src/parse_iso_literal.rs`

Before

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    pub name: WithSpan<EntityNameWrapper>,
    /// `None` for `entity`, which has no payload.
    #[resolve_field]
    pub body: Option<WithSpan<EntityBody>>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

/// The payload of a `struct` and the variants of an `enum`.
```

After

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    pub name: WithSpan<EntityNameWrapper>,
    /// `None` for `entity`, which has no payload.
    #[resolve_field]
    pub body: Option<Result<WithSpan<EntityBody>, MissingBody>>,
    #[resolve_field]
    #[parent_variant(EntityDeclaration)]
    pub directive_set: Option<WithSpan<IsographFieldDirectiveList>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingBody {
    Struct,
    Enum,
}

/// The payload of a `struct` and the variants of an `enum`.
```

Before

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    match keyword.text() {
        "entity" => IsoLiteralItem::Entity(parse_entity(cursor, |_| None.wrap_ok())?).wrap_ok(),
        "struct" => IsoLiteralItem::Entity(parse_entity(cursor, |cursor| {
            parse_struct_body(cursor).map(Postfix::wrap_some)
        })?)
        .wrap_ok(),
        "enum" => IsoLiteralItem::Entity(parse_entity(cursor, |cursor| {
            parse_enum_body(cursor).map(Postfix::wrap_some)
        })?)
        .wrap_ok(),
        "entrypoint" => IsoLiteralItem::Entrypoint(parse_entrypoint(cursor)?).wrap_ok(),
```

After

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    match keyword.text() {
        "entity" => IsoLiteralItem::Entity(parse_entity(cursor, |_| None.wrap_ok())?).wrap_ok(),
        "struct" => IsoLiteralItem::Entity(parse_entity(cursor, |cursor| {
            parse_struct_body(cursor)
                .map(Postfix::wrap_some)
                .map_err(|error| (MissingBody::Struct, error))
        })?)
        .wrap_ok(),
        "enum" => IsoLiteralItem::Entity(parse_entity(cursor, |cursor| {
            parse_enum_body(cursor)
                .map(Postfix::wrap_some)
                .map_err(|error| (MissingBody::Enum, error))
        })?)
        .wrap_ok(),
        "entrypoint" => IsoLiteralItem::Entrypoint(parse_entrypoint(cursor)?).wrap_ok(),
```

Before

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    cursor: &mut ItemCursor<'_>,
    parse_body: impl FnOnce(
        &mut ItemCursor<'_>,
    ) -> Result<Option<WithSpan<EntityBody>>, WithSpan<AstError>>,
) -> Result<EntityDeclaration, WithSpan<AstError>> {
    let name = cursor
        .require_token(
```

After

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
    cursor: &mut ItemCursor<'_>,
    parse_body: impl FnOnce(
        &mut ItemCursor<'_>,
    )
        -> Result<Option<WithSpan<EntityBody>>, (MissingBody, WithSpan<AstError>)>,
) -> Result<EntityDeclaration, WithSpan<AstError>> {
    let name = cursor
        .require_token(
```

Before

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
            IsographSemanticToken::Type(DeclarationOrReference::Declaration),
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    let body = parse_body(cursor)?;
    let directive_set = consume_directives(cursor)?;
    cursor.consume_line_breaks();
    EntityDeclaration {
```

After

```rust
// from crates/isograph_parser/src/parse_iso_literal.rs
            IsographSemanticToken::Type(DeclarationOrReference::Declaration),
        )
        .map_err(|()| cursor.expected(Expectation::Token(NonBracketTokenKind::Identifier)))?;
    let body = match parse_body(cursor) {
        Ok(body) => body.map(Postfix::wrap_ok),
        Err((missing, error)) => {
            cursor.consume_line_breaks();
            if let Some(next) = cursor.peek()
                && !matches!(
                    next.view().item,
                    ChunkContentItem::NonBracket(NonBracketToken(NonBracketTokenKind::At))
                )
            {
                return error.wrap_err();
            }
            cursor.report_error(error);
            missing.wrap_err().wrap_some()
        }
    };
    let directive_set = consume_directives(cursor)?;
    cursor.consume_line_breaks();
    EntityDeclaration {
```

## `crates/isograph_parser/src/lib.rs`

Before

```rust
// from crates/isograph_parser/src/lib.rs
pub use parse_iso_literal::{
    Description, DescriptionPath, EntityBody, EntityDeclaration, EntityDeclarationPath,
    EntityNameWrapper, EntityNameWrapperParent, EntityNameWrapperPath, EntrypointDeclaration,
    EntrypointDeclarationPath, IsoLiteralItem, IsoLiteralParse, IsoLiteralParsePath,
    ParsedIsoLiteral, SelectableDeclaration, SelectableDeclarationPath, SelectableNameWrapper,
    SelectableNameWrapperParent, SelectableNameWrapperPath, UnparsedIsoLiteral, parse_iso_literal,
    resolve_offset,
```

After

```rust
// from crates/isograph_parser/src/lib.rs
pub use parse_iso_literal::{
    Description, DescriptionPath, EntityBody, EntityDeclaration, EntityDeclarationPath,
    EntityNameWrapper, EntityNameWrapperParent, EntityNameWrapperPath, EntrypointDeclaration,
    EntrypointDeclarationPath, IsoLiteralItem, IsoLiteralParse, IsoLiteralParsePath, MissingBody,
    ParsedIsoLiteral, SelectableDeclaration, SelectableDeclarationPath, SelectableNameWrapper,
    SelectableNameWrapperParent, SelectableNameWrapperPath, UnparsedIsoLiteral, parse_iso_literal,
    resolve_offset,
```

## `crates/isograph_parser/src/iso_syntax_tests.rs`

Before

```rust
// from crates/isograph_parser/src/iso_syntax_tests.rs
/// The payload of `declaration`, which is a wrapper struct.
fn wrapper_of(declaration: &EntityDeclaration) -> &WrappedType {
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        Some(EntityBody::Wrapper(wrapped)) => wrapped,
        body => panic!("expected a wrapper declaration, got {body:?}"),
    }
```

After

```rust
// from crates/isograph_parser/src/iso_syntax_tests.rs
/// The payload of `declaration`, which is a wrapper struct.
fn wrapper_of(declaration: &EntityDeclaration) -> &WrappedType {
    match declaration
        .body
        .as_ref()
        .and_then(|body| body.as_ref().ok())
        .map(|body| body.item.reference())
    {
        Some(EntityBody::Wrapper(wrapped)) => wrapped,
        body => panic!("expected a wrapper declaration, got {body:?}"),
    }
```

Before

```rust
// from crates/isograph_parser/src/iso_syntax_tests.rs
/// The record of `declaration`, which is a record struct.
fn record_of(declaration: &EntityDeclaration) -> &RecordDeclaration {
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        Some(EntityBody::Record(record)) => record,
        body => panic!("expected a record declaration, got {body:?}"),
    }
```

After

```rust
// from crates/isograph_parser/src/iso_syntax_tests.rs
/// The record of `declaration`, which is a record struct.
fn record_of(declaration: &EntityDeclaration) -> &RecordDeclaration {
    match declaration
        .body
        .as_ref()
        .and_then(|body| body.as_ref().ok())
        .map(|body| body.item.reference())
    {
        Some(EntityBody::Record(record)) => record,
        body => panic!("expected a record declaration, got {body:?}"),
    }
```

Before

```rust
// from crates/isograph_parser/src/iso_syntax_tests.rs
/// The variants of `declaration`, which is an enum.
fn variant_list_of(declaration: &EntityDeclaration) -> &VariantList {
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        Some(EntityBody::Enum(variants)) => variants,
        body => panic!("expected an enum declaration, got {body:?}"),
    }
```

After

```rust
// from crates/isograph_parser/src/iso_syntax_tests.rs
/// The variants of `declaration`, which is an enum.
fn variant_list_of(declaration: &EntityDeclaration) -> &VariantList {
    match declaration
        .body
        .as_ref()
        .and_then(|body| body.as_ref().ok())
        .map(|body| body.item.reference())
    {
        Some(EntityBody::Enum(variants)) => variants,
        body => panic!("expected an enum declaration, got {body:?}"),
    }
```

## `crates/isograph_compiler/Cargo.toml`

Before

```toml
# from crates/isograph_compiler/Cargo.toml
derive_more = { workspace = true }
indexmap = { workspace = true }
intern = { path = "../../relay-crates/intern" }
isograph_parser = { path = "../isograph_parser" }
pico = { path = "../pico" }
pico_macros = { path = "../pico_macros" }
```

After

```toml
# from crates/isograph_compiler/Cargo.toml
derive_more = { workspace = true }
indexmap = { workspace = true }
intern = { path = "../../relay-crates/intern" }
iso_types = { path = "../iso_types" }
isograph_parser = { path = "../isograph_parser" }
pico = { path = "../pico" }
pico_macros = { path = "../pico_macros" }
```

## `crates/isograph_compiler/src/schema.rs`

Before

```rust
// from crates/isograph_compiler/src/schema.rs
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName,
};
use isograph_parser::{EntityBody, EntityDeclaration, IsoLiteralItem, SelectableDeclaration};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};

use crate::field_declaration::field_declaration_diagnostic;
use crate::validation::{SelectableKey, SelectionSetOnFieldWithoutTargetError, UnknownEntityError};
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
    DescriptionValue, Diagnostic, DiagnosticResult, EntityName, EntityNameAndSelectableName,
    RelativePathToSourceFile, SelectableName,
};
use iso_types::{EntityHead, Shape, built_in};
use isograph_parser::{
    EntityBody, EntityDeclaration, IsoLiteralItem, MissingBody, ParseError, SelectableDeclaration,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
use span::WithSpan;

use crate::field_declaration::field_declaration_diagnostic;
use crate::validation::{SelectableKey, SelectionSetOnFieldWithoutTargetError, UnknownEntityError};
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub definition: DefinitionLocation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entity {
    pub name: EntityName,
    pub keyword: EntityKeyword,
    pub description: Option<DescriptionValue>,
    pub definition: Option<DefinitionLocation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
pub fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<Definitions<Entity>> {
    Definitions::of(
        source_entity_definitions(db, client, entity_name)
            .iter()
            .copied(),
    )
}
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
pub fn entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = Entity> {
    let provided = built_in(name).map(|entry| Entity {
        name,
        keyword: match entry.entity.shape {
            Shape::Opaque => EntityKeyword::Entity,
            Shape::Struct(_) => EntityKeyword::Struct,
            Shape::Enum(_) => EntityKeyword::Enum,
        },
        description: entry.description.wrap_some(),
        definition: None,
    });
    provided.into_iter().chain(
        std::iter::once_with(move || source_entity_definitions(db, client, name))
            .flatten()
            .map(move |literal| Entity {
                name,
                keyword: keyword_of(literal.item),
                description: None,
                definition: DefinitionLocation::of_name(
                    literal.path,
                    literal.literal_start,
                    literal.item.name.location,
                )
                .wrap_some(),
            }),
    )
}
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
    entity_name: EntityName,
) -> DiagnosticResult<Entity> {
    entity_definitions(db, client, entity_name)
        .map(|definitions| definitions.first)
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))
}
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
    entity_name: EntityName,
) -> DiagnosticResult<Entity> {
    entity_definitions(db, client, entity_name)
        .next()
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))
}
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
        .collect()
}

#[memo]
pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> DiagnosticResult<LiteralContextOf<TProfile>> {
    let contexts =
        source_iso_literal_items(db, client).filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => {
                if declaration.name.item.0 == entity_name {
                    source_item.context.clone().wrap_some()
                } else {
                    None
                }
            }
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        });
    Definitions::of(contexts)
        .map(|definitions| definitions.first)
        .ok_or_else(|| unknown_entity_diagnostic(entity_name))
}

/// The keyword of a declaration of an entity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityKeyword {
    Entity,
    Struct,
    Enum,
}

/// The keyword of the first declaration of `entity_name`, or `None` when no
/// literal declares it.
#[memo]
pub fn entity_keyword<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<EntityKeyword> {
    source_iso_literal_items(db, client).find_map(|source_item| match source_item.item {
        IsoLiteralItem::Entity(declaration) => (declaration.name.item.0 == entity_name)
            .to_option()
            .map(|()| keyword_of(declaration)),
        IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
    })
}

fn keyword_of(declaration: &EntityDeclaration) -> EntityKeyword {
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        None => EntityKeyword::Entity,
        Some(EntityBody::Wrapper(_) | EntityBody::Record(_)) => EntityKeyword::Struct,
        Some(EntityBody::Enum(_)) => EntityKeyword::Enum,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
        .collect()
}

pub fn entity_literal_context<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> DiagnosticResult<Option<(RelativePathToSourceFile, &LiteralContextOf<TProfile>)>> {
    entity_literal(db, client, name)
        .map(|source| source.map(|literal| (literal.path, literal.context)))
        .map_err(|_| unknown_entity_diagnostic(name))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
#[strum(serialize_all = "lowercase")]
pub enum EntityKeyword {
    Entity,
    Struct,
    Enum,
}

fn keyword_of(declaration: &EntityDeclaration) -> EntityKeyword {
    match declaration.body.as_ref() {
        None => EntityKeyword::Entity,
        Some(Err(MissingBody::Struct)) => EntityKeyword::Struct,
        Some(Err(MissingBody::Enum)) => EntityKeyword::Enum,
        Some(Ok(body)) => match body.item {
            EntityBody::Wrapper(_) | EntityBody::Record(_) => EntityKeyword::Struct,
            EntityBody::Enum(_) => EntityKeyword::Enum,
        },
    }
}

#[memo]
pub fn named_type_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<EntityHead> {
    EntityHead::resolve(name, || {
        source_entity_definitions(db, client, name)
            .next()
            .map(|_| indexmap::set::Slice::new())
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
        .wrap_ok()
}

#[memo]
pub(crate) fn source_entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Vec<Entity> {
    source_iso_literal_items(db, client)
        .filter_map(|source_item| match source_item.item {
            IsoLiteralItem::Entity(declaration) => (declaration.name.item.0 == entity_name)
                .to_option()
                .map(|()| Entity {
                    name: entity_name,
                    definition: DefinitionLocation::of_name(
                        source_item.path,
                        source_item.literal_start,
                        declaration.name.location,
                    ),
                }),
            IsoLiteralItem::Entrypoint(_) | IsoLiteralItem::Selectable(_) => None,
        })
        .collect()
}

#[memo]
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
        .wrap_ok()
}

type EntityLiteral<'db, TLiteralContext> =
    SourceIsoLiteralItem<'db, TLiteralContext, EntityDeclaration>;

pub(crate) fn entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<Option<EntityLiteral<'_, LiteralContextOf<TProfile>>>, UnknownEntityError> {
    if built_in(name).is_some() {
        return None.wrap_ok();
    }
    source_entity_definitions(db, client, name)
        .next()
        .map(Postfix::wrap_some)
        .ok_or(UnknownEntityError(name))
}

fn source_entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = EntityLiteral<'_, LiteralContextOf<TProfile>>> {
    source_iso_literal_items(db, client).filter_map(move |source| {
        let IsoLiteralItem::Entity(declaration) = source.item else {
            return None;
        };
        (declaration.name.item.0 == name)
            .to_option()
            .map(|()| EntityLiteral {
                item: declaration,
                path: source.path,
                literal_start: source.literal_start,
                context: source.context,
                errors: source.errors,
            })
    })
}

#[memo]
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
        .collect()
}

pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub item: &'db IsoLiteralItem,
    pub context: &'db TLiteralContext,
}
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
        .collect()
}

pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext, TItem = IsoLiteralItem> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub item: &'db TItem,
    pub errors: &'db [WithSpan<ParseError>],
    pub context: &'db TLiteralContext,
}
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index,
                    item: parse.item.item.item.reference(),
                    context: extraction.context.reference(),
                }
                .wrap_some(),
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index,
                    item: parse.item.item.item.reference(),
                    errors: parsed.errors.as_slice(),
                    context: extraction.context.reference(),
                }
                .wrap_some(),
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
        for files in [vec![], ("src/a.ts", KINDS).wrap_vec()] {
            let db = db_with(files.reference());
            assert_eq!(
                entity_definitions(db.reference(), CLIENT, "Missing".intern().to()),
                None,
                "{files:?}"
            );
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
        for files in [vec![], ("src/a.ts", KINDS).wrap_vec()] {
            let db = db_with(files.reference());
            assert_eq!(
                entity_definitions(db.reference(), CLIENT, "Missing".intern().to()).next(),
                None,
                "{files:?}"
            );
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
        name: &str,
    ) -> Option<(String, Vec<String>)> {
        let db = db_with(files);
        entity_definitions(db.reference(), CLIENT, name.intern().to()).map(|definitions| {
            (
                definitions.first.definition.path.to_string(),
                definitions
                    .later
                    .iter()
                    .map(|entity| entity.definition.path.to_string())
                    .collect(),
            )
        })
    }

    #[test]
    fn the_definitions_of_an_entity_in_one_file_are_in_position_order() {
        let text = "iso(`entity Query`) iso(`entity Query`)";
        let db = db_with(&[("src/a.ts", text)]);
        let definitions = entity_definitions(db.reference(), CLIENT, "Query".intern().to())
            .expect("the test defines Query");
        assert_eq!(
            definitions
                .iter()
                .map(|entity| entity.definition.span.0.start as usize)
                .collect::<Vec<_>>(),
            vec![
                text.find("Query").expect("the test writes Query"),
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
        name: &str,
    ) -> Option<(String, Vec<String>)> {
        let db = db_with(files);
        let mut paths = entity_definitions(db.reference(), CLIENT, name.intern().to())
            .filter_map(|entity| entity.definition.map(|location| location.path.to_string()));
        (paths.next()?, paths.collect()).wrap_some()
    }

    #[test]
    fn the_definitions_of_an_entity_in_one_file_are_in_position_order() {
        let text = "iso(`entity Query`) iso(`entity Query`)";
        let db = db_with(&[("src/a.ts", text)]);
        let definitions = entity_definitions(db.reference(), CLIENT, "Query".intern().to());
        assert_eq!(
            definitions
                .filter_map(|entity| entity.definition)
                .map(|location| location.span.0.start as usize)
                .collect::<Vec<_>>(),
            vec![
                text.find("Query").expect("the test writes Query"),
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
            "iso(`entity Query`) iso(`field Query.a to`) iso(`entity`) iso(`  `)",
        )]);
        let key = key("Query", "a");
        assert!(entity_definitions(db.reference(), CLIENT, key.entity).is_some());
        assert_eq!(
            selectable_definitions(db.reference(), CLIENT, key.entity, key.selectable),
            None
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
            "iso(`entity Query`) iso(`field Query.a to`) iso(`entity`) iso(`  `)",
        )]);
        let key = key("Query", "a");
        assert!(
            entity_definitions(db.reference(), CLIENT, key.entity)
                .next()
                .is_some()
        );
        assert_eq!(
            selectable_definitions(db.reference(), CLIENT, key.entity, key.selectable),
            None
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        let entities = declared_entity_names(db.reference(), CLIENT);
        for entity in ["Query", "President", "String", "Int", "Name"] {
            assert!(
                entities.contains(entity.intern().to::<EntityName>().reference()),
                "{entity}"
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
    fn the_keys_of_the_demo() {
        let db = db_with(&[("src/HomePage.tsx", DEMO), ("src/App.tsx", DEMO_ENTRYPOINT)]);
        let entities = declared_entity_names(db.reference(), CLIENT);
        for entity in ["Query", "President", "Int", "Name"] {
            assert!(
                entities.contains(entity.intern().to::<EntityName>().reference()),
                "{entity}"
```

## `crates/isograph_compiler/src/lib.rs`

Before

```rust
// from crates/isograph_compiler/src/lib.rs
mod artifacts;
mod compiler_errors;
mod database;
mod directive_set;
mod execution_plan;
mod field_declaration;
mod file_span;
mod host_language;
mod iso_literals;
mod plan_error;
mod references;
mod schema;
```

After

```rust
// from crates/isograph_compiler/src/lib.rs
mod artifacts;
mod compiler_errors;
mod database;
mod declaration;
mod directive_set;
mod execution_plan;
mod field_declaration;
mod file_span;
mod host_language;
mod iso_literals;
#[cfg(test)]
mod iso_type_tests;
mod plan_error;
mod references;
mod schema;
```

Before

```rust
// from crates/isograph_compiler/src/lib.rs
    FileMembership, IsographDb, SourcePathMap, artifact_folder, document_language, file_contents,
    source_file_paths,
};
pub use directive_set::{
    DirectiveSetError, DisposableDirectiveParameters, DisposableDirectiveSet, EmptyDirectiveSet,
    SelectableDeclarationDirectiveSet, UnparsedDirectiveArgumentError, directive_set,
```

After

```rust
// from crates/isograph_compiler/src/lib.rs
    FileMembership, IsographDb, SourcePathMap, artifact_folder, document_language, file_contents,
    source_file_paths,
};
pub use declaration::{NameProblem, entity_validity};
pub use directive_set::{
    DirectiveSetError, DisposableDirectiveParameters, DisposableDirectiveSet, EmptyDirectiveSet,
    SelectableDeclarationDirectiveSet, UnparsedDirectiveArgumentError, directive_set,
```

Before

```rust
// from crates/isograph_compiler/src/lib.rs
};
pub use references::{ReferenceTarget, references_in_file};
pub use schema::{
    DefinitionLocation, DuplicateSelectableError, Entity, LiteralContextOf, Selectable,
    SelectableKind, declared_entity_names, declared_field_keys, entity_definitions,
    entity_literal_context, entity_named, entrypoint_keys, selectable_definitions, selectable_kind,
    selectable_named, selectables_for_entity, selection_set_target,
};
pub use selectable_for_path::{
    entity_for_selection_set_path, selectable_for_selectable_name_path,
```

After

```rust
// from crates/isograph_compiler/src/lib.rs
};
pub use references::{ReferenceTarget, references_in_file};
pub use schema::{
    DefinitionLocation, DuplicateSelectableError, Entity, EntityKeyword, LiteralContextOf,
    Selectable, SelectableKind, declared_entity_names, declared_field_keys, entity_definitions,
    entity_literal_context, entity_named, entrypoint_keys, named_type_head, selectable_definitions,
    selectable_kind, selectable_named, selectables_for_entity, selection_set_target,
};
pub use selectable_for_path::{
    entity_for_selection_set_path, selectable_for_selectable_name_path,
```

Before

```rust
// from crates/isograph_compiler/src/lib.rs
    DuplicateArgumentDefinition, DuplicateDefinitionError, DuplicateResponseName, IsoSyntax,
    MissingFieldArgument, SelectableKey, SelectionSetOnFieldWithoutTargetError,
    TooManyFieldArguments, UnknownEntityError, UnknownSelectableError, ValidationError,
    iso_literal_validation_errors_in_file,
};
```

After

```rust
// from crates/isograph_compiler/src/lib.rs
    DuplicateArgumentDefinition, DuplicateDefinitionError, DuplicateResponseName, IsoSyntax,
    MissingFieldArgument, SelectableKey, SelectionSetOnFieldWithoutTargetError,
    TooManyFieldArguments, UnknownEntityError, UnknownSelectableError, ValidationError,
    iso_literal_validation_errors_in_file, unsupported_entity_reference,
};
```

## `crates/isograph_compiler/src/declaration.rs`

After

```rust
// from crates/isograph_compiler/src/declaration.rs
use std::collections::{BTreeMap, BTreeSet};

use common_lang_types::EntityName;
use isograph_parser::{
    EntityBody, EntityDeclaration, TypeAnnotation, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::schema::entity_literal;
use crate::{
    ClientId, CompilationProfile, IsoSyntax, IsographDb, UnknownEntityError, ValidationError,
    named_type_head,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, derive_more::From, thiserror::Error)]
pub enum NameProblem {
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
}

#[memo]
pub fn entity_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem> {
    entity_validity_without(db, client, name, BTreeSet::new())
}

fn entity_validity_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    mut visited: BTreeSet<EntityName>,
) -> Result<(), NameProblem> {
    let mut pending = name.wrap_vec();
    while let Some(current) = pending.pop() {
        if visited.insert(current) {
            let names = entity_dependencies(db, client, current)
                .as_ref()
                .map_err(|error| {
                    if current == name {
                        error.dereference()
                    } else {
                        NameProblem::InvalidDeclaration(name)
                    }
                })?;
            pending.extend(names.iter().copied());
        }
    }
    ().wrap_ok()
}

#[memo]
fn entity_dependencies<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<BTreeSet<EntityName>, NameProblem> {
    let mut names = BTreeSet::new();
    let Some(literal) = entity_literal(db, client, name)? else {
        return names.wrap_ok();
    };
    if !literal.errors.is_empty() {
        return NameProblem::InvalidDeclaration(name).wrap_err();
    }
    let mut result = ().wrap_ok();
    entity_declaration_check(db, client, literal.item, |item| match item {
        Ok(dependency) => {
            names.insert(dependency.item);
        }
        Err(_) => result = NameProblem::InvalidDeclaration(name).wrap_err(),
    });
    result.map(|()| names)
}

pub(crate) fn declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
) -> Vec<WithSpan<ValidationError>> {
    let mut errors = Vec::new();
    let mut checked = BTreeMap::new();
    entity_declaration_check(db, client, declaration, |item| match item {
        Err(error) => errors.push(error),
        Ok(dependency) => {
            let name = dependency.item;
            let result = checked.entry(name).or_insert_with(|| {
                entity_validity_without(db, client, name, BTreeSet::from([declaration.name.item.0]))
            });
            if result.is_err() {
                errors
                    .push(ValidationError::InvalidDeclaration(name).with_span(dependency.location));
            }
        }
    });
    errors
}

type DeclarationItem = Result<WithSpan<EntityName>, WithSpan<ValidationError>>;

fn entity_declaration_check<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    mut visit: impl FnMut(DeclarationItem),
) {
    let Some(Ok(body)) = declaration.body.as_ref() else {
        return;
    };
    let check_type = |annotation: &WithSpan<TypeAnnotation>| {
        let name = annotation.item.name;
        let head = named_type_head(db, client, name.item.0)
            .as_ref()
            .ok_or_else(|| {
                ValidationError::UnknownEntity(UnknownEntityError(name.item.0))
                    .with_span(name.location)
            })?;
        head.apply(Vec::new())
            .map(|ty| ty.name().with_span(name.location))
            .map_err(|error| {
                ValidationError::TypeArgumentCount(error).with_span(annotation.location)
            })
    };
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => {
            check_wrapper(wrapped, body.location, check_type.reference(), &mut visit)
        }
        EntityBody::Record(_) => visit(
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructRecord)
                .with_span(body.location)
                .wrap_err(),
        ),
        EntityBody::Enum(_) => visit(
            ValidationError::UnsupportedIsoSyntax(IsoSyntax::Enum)
                .with_span(body.location)
                .wrap_err(),
        ),
    }
}

fn check_wrapper(
    wrapped: &WrappedType,
    location: span::Span,
    check_type: &impl Fn(&WithSpan<TypeAnnotation>) -> DeclarationItem,
    visit: &mut impl FnMut(DeclarationItem),
) {
    let slots = wrapped.0.as_slice();
    if slots
        .iter()
        .all(|slot| slot.item.as_ref().is_ok_and(|item| item.extra.is_none()))
    {
        match slots {
            [_] => {}
            [] => visit(
                ValidationError::WrappedTypeCount
                    .with_span(location)
                    .wrap_err(),
            ),
            [_, second, ..] => visit(
                ValidationError::WrappedTypeCount
                    .with_span(second.location)
                    .wrap_err(),
            ),
        }
    }
    items_that_parsed(slots).for_each(|item| visit(check_type(item.item.0.reference())));
}
```

## `crates/isograph_compiler/src/validation.rs`

Before

```rust
// from crates/isograph_compiler/src/validation.rs
};
use intern::Lookup;
use isograph_parser::{
    Argument, ArgumentList, EntityBody, EntityDeclaration, EntityNameWrapper,
    EntrypointDeclaration, IsoLiteralItem, IsographFieldDirectiveList, NonConstantValue,
    SelectableDeclaration, Selection, SelectionSet, Slot, UnparsedChunkItems,
    VariableDeclarationList, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
};
use intern::Lookup;
use isograph_parser::{
    Argument, ArgumentList, EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem,
    IsographFieldDirectiveList, NonConstantValue, SelectableDeclaration, Selection, SelectionSet,
    Slot, UnparsedChunkItems, VariableDeclarationList, every_item, items_that_parsed,
};
use pico_macros::memo;
use prelude::{DuplicateKey, Postfix, insert_into_set_if_unique};
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
use crate::directive_set::DirectiveSetError;
use crate::schema::{
    DefinitionLocation, DuplicateSelectableError, EntityKeyword, entity_definitions,
    entity_keyword, selectable_definitions, selectable_kind_of_declaration,
};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, EmptyDirectiveSet, IsoLiteralStartIndex,
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
use crate::directive_set::DirectiveSetError;
use crate::schema::{
    DefinitionLocation, DuplicateSelectableError, EntityKeyword, entity_named, named_type_head,
    selectable_definitions, selectable_kind_of_declaration,
};
use crate::{
    ArgumentDefinition, ClientId, CompilationProfile, EmptyDirectiveSet, IsoLiteralStartIndex,
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("{0}")]
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ValidationError {
    #[error("The declaration of `{0}` has an error.")]
    InvalidDeclaration(EntityName),
    #[error("{0}")]
    TypeArgumentCount(iso_types::TypeArgumentCountError),
    #[error("A payload in parentheses holds exactly one type, as in `(String)`.")]
    WrappedTypeCount,
    #[error("{0}")]
    UnknownEntity(UnknownEntityError),
    #[error("{0}")]
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
/// The iso syntax that the parser reads and the compiler does not support yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "a struct declaration")]
    StructWrapper,
    #[strum(to_string = "a struct or an enum named in a field or an entrypoint")]
    StructOrEnumReference,
    #[strum(to_string = "a record struct declaration")]
    StructRecord,
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
/// The iso syntax that the parser reads and the compiler does not support yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, strum::Display)]
pub enum IsoSyntax {
    #[strum(to_string = "a struct, enum or generic type named in a field or an entrypoint")]
    StructOrEnumReference,
    #[strum(to_string = "a record struct declaration")]
    StructRecord,
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    let errors: ValidationErrors<'a> = match item {
        IsoLiteralItem::Entity(declaration) => {
            duplicate_entity_error(db, client, site, declaration.name)
                .into_iter()
                .chain(entity_body_error(declaration))
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    let errors: ValidationErrors<'a> = match item {
        IsoLiteralItem::Entity(declaration) => {
            duplicate_entity_error(db, client, site, declaration.name)
                .map_or_else(
                    || crate::declaration::declaration_errors(db, client, declaration),
                    Postfix::wrap_vec,
                )
                .into_iter()
                .chain(directive_set_error::<EmptyDirectiveSet>(
                    declaration.directive_set.as_ref(),
                ))
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    ValidationError::UnsupportedIsoSyntax(syntax).with_span(location)
}

fn entity_body_error(declaration: &EntityDeclaration) -> Option<WithSpan<ValidationError>> {
    declaration.body.as_ref().map(|body| {
        let syntax = match body.item {
            EntityBody::Wrapper(_) => IsoSyntax::StructWrapper,
            EntityBody::Record(_) => IsoSyntax::StructRecord,
            EntityBody::Enum(_) => IsoSyntax::Enum,
        };
        unsupported(syntax, body.location)
    })
}

fn struct_or_enum_reference_error<TProfile: CompilationProfile>(
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    ValidationError::UnsupportedIsoSyntax(syntax).with_span(location)
}

pub fn unsupported_entity_reference<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<IsoSyntax> {
    let entity = entity_named(db, client, name).as_ref().ok()?;
    if entity.keyword == EntityKeyword::Entity
        && named_type_head(db, client, name)
            .as_ref()?
            .apply(Vec::new())
            .is_ok()
    {
        return None;
    }
    IsoSyntax::StructOrEnumReference.wrap_some()
}

fn struct_or_enum_reference_error<TProfile: CompilationProfile>(
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    match entity_keyword(db, client, name.item.0) {
        Some(EntityKeyword::Entity) | None => None,
        Some(EntityKeyword::Struct | EntityKeyword::Enum) => {
            unsupported(IsoSyntax::StructOrEnumReference, name.location).wrap_some()
        }
    }
}

/// The `StructOrEnumReference` errors of the header of `declaration`.
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    unsupported_entity_reference(db, client, name.item.0)
        .map(|syntax| unsupported(syntax, name.location))
}

/// The `StructOrEnumReference` errors of the header of `declaration`.
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    let location = DefinitionLocation::of_name(site.path, site.literal_start, name.location);
    entity_definitions(db, client, name.item.0)?
        .later
        .iter()
        .any(|entity| entity.definition == location)
        .to_option()
        .map(|()| {
            ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(name.item.0))
                .with_span(name.location)
        })
}

fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    let location = DefinitionLocation::of_name(site.path, site.literal_start, name.location);
    (entity_named(db, client, name.item.0)
        .as_ref()
        .ok()?
        .definition
        != location.wrap_some())
    .to_option()
    .map(|()| {
        ValidationError::DuplicateDefinition(DuplicateDefinitionError::Entity(name.item.0))
            .with_span(name.location)
    })
}

fn selectable_declaration_errors<'a, TProfile: CompilationProfile>(
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    declaration: &'a SelectableDeclaration,
) -> ValidationErrors<'a> {
    let entity = declaration.parent_type.item.0;
    match entity_definitions(db, client, entity) {
        None => std::iter::once(
            ValidationError::UnknownEntity(UnknownEntityError(entity))
                .with_span(declaration.parent_type.location),
        )
        .boxed(),
        Some(_) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    declaration: &'a SelectableDeclaration,
) -> ValidationErrors<'a> {
    let entity = declaration.parent_type.item.0;
    match entity_named(db, client, entity) {
        Err(_) => std::iter::once(
            ValidationError::UnknownEntity(UnknownEntityError(entity))
                .with_span(declaration.parent_type.location),
        )
        .boxed(),
        Ok(_) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    match entity_definitions(db, client, name.item.0) {
        None => ValidationError::UnknownEntity(UnknownEntityError(name.item.0))
            .with_span(name.location)
            .wrap_some(),
        Some(_) => None,
    }
}
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    match entity_named(db, client, name.item.0) {
        Err(_) => ValidationError::UnknownEntity(UnknownEntityError(name.item.0))
            .with_span(name.location)
            .wrap_some(),
        Ok(_) => None,
    }
}
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    declaration: &EntrypointDeclaration,
) -> Option<WithSpan<ValidationError>> {
    let entity = declaration.parent_type.item.0;
    match entity_definitions(db, client, entity) {
        None => ValidationError::UnknownEntity(UnknownEntityError(entity))
            .with_span(declaration.parent_type.location)
            .wrap_some(),
        Some(_) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    declaration: &EntrypointDeclaration,
) -> Option<WithSpan<ValidationError>> {
    let entity = declaration.parent_type.item.0;
    match entity_named(db, client, entity) {
        Err(_) => ValidationError::UnknownEntity(UnknownEntityError(entity))
            .with_span(declaration.parent_type.location)
            .wrap_some(),
        Ok(_) => {
            let key = SelectableKey {
                entity,
                selectable: declaration.name.item.0,
```

Before

```rust
// from crates/isograph_compiler/src/validation.rs
    nested: &'a WithSpan<SelectionSet>,
    target: EntityName,
) -> ValidationErrors<'a> {
    match entity_definitions(db, client, target) {
        Some(_) => validate_selection_set(db, client, target, nested.item.reference()).boxed(),
        None => std::iter::empty().boxed(),
    }
}
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
    nested: &'a WithSpan<SelectionSet>,
    target: EntityName,
) -> ValidationErrors<'a> {
    match entity_named(db, client, target) {
        Ok(_) => validate_selection_set(db, client, target, nested.item.reference()).boxed(),
        Err(_) => std::iter::empty().boxed(),
    }
}
```

## `crates/isograph_compiler/src/references.rs`

Before

```rust
// from crates/isograph_compiler/src/references.rs
use common_lang_types::{EntityName, RelativePathToSourceFile};
use isograph_parser::{
    EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem, SelectableDeclaration, Selection,
    SelectionSet, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
```

After

```rust
// from crates/isograph_compiler/src/references.rs
use common_lang_types::{EntityName, RelativePathToSourceFile};
use isograph_parser::{
    EntityBody, EntityDeclaration, EntityNameWrapper, EntrypointDeclaration, IsoLiteralItem,
    SelectableDeclaration, Selection, SelectionSet, WrappedType, items_that_parsed,
};
use pico_macros::memo;
use prelude::Postfix;
```

Before

```rust
// from crates/isograph_compiler/src/references.rs
    item: &'a IsoLiteralItem,
) -> impl Iterator<Item = WithLiteralSpan<ReferenceTarget>> + 'a {
    let references: ReferenceIter<'a> = match item {
        IsoLiteralItem::Entity(_) => std::iter::empty().boxed(),
        IsoLiteralItem::Entrypoint(declaration) => entrypoint_references(declaration).boxed(),
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_references(db, client, declaration)
        }
    };
    references.map(|reference| reference.map_location(LiteralSpan))
}

/// In `entrypoint E.x`, returns `E` and then `E.x`.
```

After

```rust
// from crates/isograph_compiler/src/references.rs
    item: &'a IsoLiteralItem,
) -> impl Iterator<Item = WithLiteralSpan<ReferenceTarget>> + 'a {
    let references: ReferenceIter<'a> = match item {
        IsoLiteralItem::Entity(declaration) => entity_declaration_references(declaration),
        IsoLiteralItem::Entrypoint(declaration) => entrypoint_references(declaration).boxed(),
        IsoLiteralItem::Selectable(declaration) => {
            selectable_declaration_references(db, client, declaration)
        }
    };
    references.map(|reference| reference.map_location(LiteralSpan))
}

fn entity_declaration_references(declaration: &EntityDeclaration) -> ReferenceIter<'_> {
    let Some(Ok(body)) = declaration.body.as_ref() else {
        return std::iter::empty().boxed();
    };
    match body.item.reference() {
        EntityBody::Wrapper(wrapped) => wrapped_type_references(wrapped).boxed(),
        EntityBody::Record(_) | EntityBody::Enum(_) => std::iter::empty().boxed(),
    }
}

fn wrapped_type_references(
    wrapped: &WrappedType,
) -> impl Iterator<Item = WithSpan<ReferenceTarget>> {
    items_that_parsed(wrapped.0.reference()).map(|item| entity_reference(item.item.0.item.name))
}

/// In `entrypoint E.x`, returns `E` and then `E.x`.
```

Before

```rust
// from crates/isograph_compiler/src/references.rs
            assert_eq!(references_beside(&[], contents), Vec::new(), "{contents:?}");
        }
    }
}
```

After

```rust
// from crates/isograph_compiler/src/references.rs
            assert_eq!(references_beside(&[], contents), Vec::new(), "{contents:?}");
        }
    }

    #[test]
    fn the_type_of_a_wrapper_that_parsed_is_an_entity_reference() {
        let contents = "iso(`struct W(Cursor)`) iso(`struct E(5)`)";
        assert_eq!(
            references_beside(&[], contents),
            named(entity("Cursor"), "Cursor").wrap_vec()
        );
    }
}
```

## `crates/isograph_lsp/src/file_diagnostics.rs`

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
        DuplicateDefinitionError::Entity(name) => entity_named(db, client, name.dereference())
            .as_ref()
            .ok()
            .map(|entity| entity.definition),
        DuplicateDefinitionError::Selectable(field) => {
            selectable_named(db, client, field.0.entity, field.0.selectable)
                .as_ref()
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
        DuplicateDefinitionError::Entity(name) => entity_named(db, client, name.dereference())
            .as_ref()
            .ok()
            .and_then(|entity| entity.definition),
        DuplicateDefinitionError::Selectable(field) => {
            selectable_named(db, client, field.0.entity, field.0.selectable)
                .as_ref()
```

Before

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    }

    #[test]
    fn a_struct_declaration_is_unsupported_at_its_payload() {
        assert_eq!(
            errors_in("iso(`struct Cursor(String)`)", &[]),
            (
                ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructWrapper),
                "(String)".to_owned()
            )
                .wrap_vec()
        );
    }

    #[test]
```

After

```rust
// from crates/isograph_lsp/src/file_diagnostics.rs
    }

    #[test]
    fn a_wrapper_declaration_resolves_its_payload() {
        assert_eq!(errors_in("iso(`struct Cursor(String)`)", &[]), vec![]);
    }

    #[test]
```

## `crates/isograph_lsp/src/entity_or_selectable.rs`

Before

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
}

impl EntityOrSelectable {
    pub(crate) fn definition(&self) -> DefinitionLocation {
        match self {
            EntityOrSelectable::Entity(entity) => entity.definition,
            EntityOrSelectable::Selectable(selectable) => selectable.definition,
        }
    }
```

After

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
}

impl EntityOrSelectable {
    pub(crate) fn definition(&self) -> Option<DefinitionLocation> {
        match self {
            EntityOrSelectable::Entity(entity) => entity.definition,
            EntityOrSelectable::Selectable(selectable) => selectable.definition.wrap_some(),
        }
    }
```

Before

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
    ) -> Vec<DefinitionLocation> {
        match self {
            EntityOrSelectable::Entity(entity) => entity_definitions(db, client, entity.name)
                .iter()
                .flat_map(|definitions| definitions.iter().map(|entity| entity.definition))
                .collect(),
            EntityOrSelectable::Selectable(selectable) => {
                selectable_definitions(db, client, selectable.parent_entity, selectable.name)
```

After

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
    ) -> Vec<DefinitionLocation> {
        match self {
            EntityOrSelectable::Entity(entity) => entity_definitions(db, client, entity.name)
                .filter_map(|entity| entity.definition)
                .collect(),
            EntityOrSelectable::Selectable(selectable) => {
                selectable_definitions(db, client, selectable.parent_entity, selectable.name)
```

Before

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
        let selectable_definition = location("src/Pet.ts", 20, 25);
        let entity = EntityOrSelectable::Entity(Entity {
            name: "Pet".intern().to(),
            definition: entity_definition,
        });
        let selectable = EntityOrSelectable::Selectable(Selectable {
            name: "owner".intern().to(),
```

After

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
        let selectable_definition = location("src/Pet.ts", 20, 25);
        let entity = EntityOrSelectable::Entity(Entity {
            name: "Pet".intern().to(),
            keyword: isograph_compiler::EntityKeyword::Entity,
            description: None,
            definition: entity_definition.wrap_some(),
        });
        let selectable = EntityOrSelectable::Selectable(Selectable {
            name: "owner".intern().to(),
```

Before

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
            definition: selectable_definition,
            kind: SelectableKind::To("User".intern().to::<EntityName>()),
        });
        assert_eq!(entity.definition(), entity_definition);
        assert_eq!(selectable.definition(), selectable_definition);
    }
}
```

After

```rust
// from crates/isograph_lsp/src/entity_or_selectable.rs
            definition: selectable_definition,
            kind: SelectableKind::To("User".intern().to::<EntityName>()),
        });
        assert_eq!(entity.definition(), entity_definition.wrap_some());
        assert_eq!(selectable.definition(), selectable_definition.wrap_some());
    }
}
```

## `crates/isograph_lsp/src/definition.rs`

Before

```rust
// from crates/isograph_lsp/src/definition.rs
                entity_named(&db, client(), entity("Pet"))
                    .clone_err()
                    .map(|entity| entity.definition),
                definitions[0].wrap_ok()
            );
        }
    }
```

After

```rust
// from crates/isograph_lsp/src/definition.rs
                entity_named(&db, client(), entity("Pet"))
                    .clone_err()
                    .map(|entity| entity.definition),
                definitions[0].wrap_some().wrap_ok()
            );
        }
    }
```

Before

```rust
// from crates/isograph_lsp/src/definition.rs
            error("Entity `Pet` is not defined.").wrap_err()
        );
    }
}
```

After

```rust
// from crates/isograph_lsp/src/definition.rs
            error("Entity `Pet` is not defined.").wrap_err()
        );
    }

    #[test]
    fn a_type_in_a_payload_hovers_as_its_struct_and_leads_to_every_declaration() {
        let structs = "iso(`struct Cursor(String)`) iso(`struct W(Cursor)`)";
        let later = "iso(`entity Cursor`)";
        let db = db_with(&[("src/a.ts", structs), ("src/z.ts", later)]);
        let at = Position::new(
            0,
            structs.rfind("Cursor").expect("the fixture names Cursor") as u32,
        );
        assert_eq!(
            hover_text(db.reference(), "src/a.ts", at),
            "struct **Cursor**".to_owned().wrap_some()
        );
        assert_eq!(
            definition(db.reference(), "src/a.ts", at),
            vec![
                located("src/a.ts", structs, "Cursor"),
                located("src/z.ts", later, "Cursor"),
            ]
        );
    }

    #[test]
    fn a_builtin_keeps_its_hover_and_only_literals_have_locations() {
        let contents = "iso(`struct Cursor(Option)`)";
        let at = position_of(contents, "Option");
        let later = "iso(`struct Option(String)`)";
        for (files, locations) in [
            (("src/a.ts", contents).wrap_vec(), vec![]),
            (
                vec![("src/a.ts", contents), ("src/z.ts", later)],
                located("src/z.ts", later, "Option").wrap_vec(),
            ),
        ] {
            let db = db_with(files.as_slice());
            assert_eq!(
                hover_text(db.reference(), "src/a.ts", at),
                "enum **Option**\n\nThe built-in enum of `Some(T)` and `None`."
                    .to_owned()
                    .wrap_some()
            );
            assert_eq!(definition(db.reference(), "src/a.ts", at), locations);
        }
    }
}
```

## `crates/isograph_lsp/src/references.rs`

Before

```rust
// from crates/isograph_lsp/src/references.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct References {
    pub declaration: DefinitionLocation,
    /// A file with no reference has no entry.
    pub references: BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Range>>,
}
```

After

```rust
// from crates/isograph_lsp/src/references.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct References {
    pub declaration: Option<DefinitionLocation>,
    /// A file with no reference has no entry.
    pub references: BTreeMap<RelativePathToSourceFile, Vec<lsp_types::Range>>,
}
```

## `crates/isograph_cli/src/adapter.rs`

Before

```rust
// from crates/isograph_cli/src/adapter.rs
                    .context
                    .include_declaration
                    .to_option()
                    .map(|()| references.declaration),
                references.references,
            ),
            isograph_lsp::ReferencesUnderCursor::NoTarget => Vec::new().wrap_ok(),
```

After

```rust
// from crates/isograph_cli/src/adapter.rs
                    .context
                    .include_declaration
                    .to_option()
                    .and(references.declaration),
                references.references,
            ),
            isograph_lsp::ReferencesUnderCursor::NoTarget => Vec::new().wrap_ok(),
```

## `crates/isograph_lsp/src/hover.rs`

Before

```rust
// from crates/isograph_lsp/src/hover.rs
}

fn entity_hover_markdown(entity: &Entity) -> String {
    format!("entity **{}**", entity.name)
}

fn selectable_hover_markdown(selectable: &Selectable) -> String {
```

After

```rust
// from crates/isograph_lsp/src/hover.rs
}

fn entity_hover_markdown(entity: &Entity) -> String {
    let description = entity
        .description
        .map(|description| format!("\n\n{description}"))
        .unwrap_or_default();
    format!("{} **{}**{description}", entity.keyword, entity.name)
}

fn selectable_hover_markdown(selectable: &Selectable) -> String {
```

Before

```rust
// from crates/isograph_lsp/src/hover.rs
    fn entity_hover_names_the_entity() {
        let entity = isograph_compiler::Entity {
            name: "Pet".intern().to(),
            definition: definition(),
        };
        assert_eq!(entity_hover_markdown(entity.reference()), "entity **Pet**");
    }
```

After

```rust
// from crates/isograph_lsp/src/hover.rs
    fn entity_hover_names_the_entity() {
        let entity = isograph_compiler::Entity {
            name: "Pet".intern().to(),
            keyword: isograph_compiler::EntityKeyword::Entity,
            description: None,
            definition: definition().wrap_some(),
        };
        assert_eq!(entity_hover_markdown(entity.reference()), "entity **Pet**");
    }
```

## `crates/typescript_artifacts/src/project.rs`

Before

```rust
// from crates/typescript_artifacts/src/project.rs
};
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, HostLanguage, IsographDb, artifact_folder,
    entity_literal_context, entity_named, field_declaration, field_declaration_diagnostic,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
```

After

```rust
// from crates/typescript_artifacts/src/project.rs
};
use intern::Lookup;
use isograph_compiler::{
    ClientId, CompilationProfile, HostLanguage, IsographDb, ValidationError, artifact_folder,
    entity_literal_context, field_declaration, field_declaration_diagnostic,
    unsupported_entity_reference,
};
use pico_macros::memo;
use prelude::{ErrClone, Postfix};
```

Before

```rust
// from crates/typescript_artifacts/src/project.rs
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let path = entity_named(db, client, entity)
        .clone_err()?
        .definition
        .path;
    let name = entity_literal_context(db, client, entity)
        .clone_err()?
        .const_export_name
        .ok_or_else(|| {
            Diagnostic::new(
                format!("The `entity {entity}` literal is not assigned to an exported const."),
                None,
            )
        })?;
    SourceExport { name, path }.wrap_ok()
}
```

After

```rust
// from crates/typescript_artifacts/src/project.rs
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    if let Some(syntax) = unsupported_entity_reference(db, client, entity) {
        return Diagnostic::new(
            ValidationError::UnsupportedIsoSyntax(syntax).to_string(),
            None,
        )
        .wrap_err();
    }
    let (path, context) = entity_literal_context(db, client, entity)?
        .ok_or_else(|| Diagnostic::new(format!("Type `{entity}` has no source export."), None))?;
    let name = context.const_export_name.ok_or_else(|| {
        Diagnostic::new(
            format!("The `entity {entity}` literal is not assigned to an exported const."),
            None,
        )
    })?;
    SourceExport { name, path }.wrap_ok()
}
```

## `crates/typescript_artifacts/src/iso.rs`

Before

```rust
// from crates/typescript_artifacts/src/iso.rs
use intern::Lookup;
use isograph_compiler::{
    ArgumentValue, ArtifactPath, ClientId, CompilationProfile, DeclaredField, DeclaredFieldTarget,
    HostLanguage, IsographDb, ReaderSelection, ReaderSelectionSet,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names, declared_field,
    declared_field_keys, entrypoint_keys, field_argument_definitions,
    selectable_reader_selection_set, selection_set_target,
};
use isograph_parser::Boolean;
```

After

```rust
// from crates/typescript_artifacts/src/iso.rs
use intern::Lookup;
use isograph_compiler::{
    ArgumentValue, ArtifactPath, ClientId, CompilationProfile, DeclaredField, DeclaredFieldTarget,
    Entity, EntityKeyword, HostLanguage, IsographDb, ReaderSelection, ReaderSelectionSet,
    SelectableDeclarationDirectiveSet, SelectableKey, declared_entity_names, declared_field,
    declared_field_keys, entity_named, entrypoint_keys, field_argument_definitions,
    selectable_reader_selection_set, selection_set_target,
};
use isograph_parser::Boolean;
```

Before

```rust
// from crates/typescript_artifacts/src/iso.rs
    overloads.extend(
        declared_entity_names(db, client)
            .iter()
            .map(|entity| entity_overload(entity.dereference(), &mut imports))
            .collect::<Result<Vec<_>, IdentifierError>>()?,
    );
    overloads.extend(
        entrypoint_keys(db, client)
```

After

```rust
// from crates/typescript_artifacts/src/iso.rs
    overloads.extend(
        declared_entity_names(db, client)
            .iter()
            .map(|name| {
                let entity = entity_named(db, client, name.dereference()).clone_err()?;
                entity_overload(entity, &mut imports).map_err(Diagnostic::from)
            })
            .collect::<DiagnosticResult<Vec<_>>>()?,
    );
    overloads.extend(
        entrypoint_keys(db, client)
```

Before

```rust
// from crates/typescript_artifacts/src/iso.rs
}

fn entity_overload(
    entity: EntityName,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    Overload {
        literal: format!("entity {entity}"),
        returns: imports.runtime_type(RuntimeTypeName::Entity)?,
    }
    .wrap_ok()
}
```

After

```rust
// from crates/typescript_artifacts/src/iso.rs
}

fn entity_overload(
    entity: &Entity,
    imports: &mut ModuleImports,
) -> Result<Overload, IdentifierError> {
    Overload {
        literal: format!("{} {}", entity.keyword, entity.name),
        returns: match entity.keyword {
            EntityKeyword::Entity => imports.runtime_type(RuntimeTypeName::Entity)?,
            EntityKeyword::Struct | EntityKeyword::Enum => {
                TypeScriptType::Keyword(TypeScriptKeyword::Void)
            }
        },
    }
    .wrap_ok()
}
```

## `crates/typescript_artifacts/src/module.rs`

Before

```rust
// from crates/typescript_artifacts/src/module.rs
    Null,
    Unknown,
    Never,
    Object,
}
```

After

```rust
// from crates/typescript_artifacts/src/module.rs
    Null,
    Unknown,
    Never,
    Void,
    Object,
}
```

## `crates/typescript_artifacts/src/swc.rs`

Before

```rust
// from crates/typescript_artifacts/src/swc.rs
                TypeScriptKeyword::String => TsKeywordTypeKind::TsStringKeyword,
                TypeScriptKeyword::Null => TsKeywordTypeKind::TsNullKeyword,
                TypeScriptKeyword::Unknown => TsKeywordTypeKind::TsUnknownKeyword,
                TypeScriptKeyword::Never => TsKeywordTypeKind::TsNeverKeyword,
                TypeScriptKeyword::Object => TsKeywordTypeKind::TsObjectKeyword,
            },
```

After

```rust
// from crates/typescript_artifacts/src/swc.rs
                TypeScriptKeyword::String => TsKeywordTypeKind::TsStringKeyword,
                TypeScriptKeyword::Null => TsKeywordTypeKind::TsNullKeyword,
                TypeScriptKeyword::Unknown => TsKeywordTypeKind::TsUnknownKeyword,
                TypeScriptKeyword::Void => TsKeywordTypeKind::TsVoidKeyword,
                TypeScriptKeyword::Never => TsKeywordTypeKind::TsNeverKeyword,
                TypeScriptKeyword::Object => TsKeywordTypeKind::TsObjectKeyword,
            },
```

## `demos/presidents/src/data-layer/entities.ts`

Before

```ts
// from demos/presidents/src/data-layer/entities.ts
 */
export const Name = iso(`entity Name`)<string>();

export const StringEntity = iso(`entity String`)<string>();

export const Int = iso(`entity Int`)<number>();
```

After

```ts
// from demos/presidents/src/data-layer/entities.ts
 */
export const Name = iso(`entity Name`)<string>();

export const Int = iso(`entity Int`)<number>();
```

## `crates/isograph_compiler/src/test_profile.rs`

Before

```rust
// from crates/isograph_compiler/src/test_profile.rs
/// The iso literals of a project about presidents. `HomePage` and `Header`
/// both select `featuredPresident`, each with a selection set of its own.
pub(crate) const DEMO: &str = "
    iso(`entity Query`) iso(`entity President`) iso(`entity String`) iso(`entity Int`)
    iso(`entity Name`)
    iso(`field Query.featuredPresident to President @disposable`)
    iso(`field President.name to Name`)
```

After

```rust
// from crates/isograph_compiler/src/test_profile.rs
/// The iso literals of a project about presidents. `HomePage` and `Header`
/// both select `featuredPresident`, each with a selection set of its own.
pub(crate) const DEMO: &str = "
    iso(`entity Query`) iso(`entity President`) iso(`entity Int`)
    iso(`entity Name`)
    iso(`field Query.featuredPresident to President @disposable`)
    iso(`field President.name to Name`)
```

## `crates/swc_isograph_plugin/src/lib.rs`

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
});

static ENTITY_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^entity\s+\S").expect("ENTITY_REGEX is a valid regex"));

/// The subset of `isograph.config.json` the transform reads.
#[derive(Deserialize, Debug)]
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
});

static ENTITY_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^(entity|struct)\s+\S").expect("ENTITY_REGEX is a valid regex"));

/// The subset of `isograph.config.json` the transform reads.
#[derive(Deserialize, Debug)]
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
#[derive(Error, Clone, Debug, Eq, PartialEq)]
enum IsographTransformError {
    #[error("Invalid iso tag usage. Expected 'entity', 'entrypoint' or 'field'.")]
    InvalidIsoKeyword,

    #[error(
        "Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>()."
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
#[derive(Error, Clone, Debug, Eq, PartialEq)]
enum IsographTransformError {
    #[error("Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'.")]
    InvalidIsoKeyword,
    #[error(
        "Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);"
    )]
    DeclarationNotStatement,

    #[error(
        "Invalid iso tag usage. An entity literal must be called with no arguments: iso(`entity Name`)<BackingType>()."
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
enum IsoLiteral {
    /// `entity Owner`: its call, `iso(...)<BackingType>()`, is replaced with `undefined`.
    Entity,
    /// `field Type.name`: its call is replaced with the call's argument.
    Field,
    /// `entrypoint Type.name`: replaced with a reference to its artifact. A call of it stays.
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
enum IsoLiteral {
    /// `entity Owner`: its call, `iso(...)<BackingType>()`, is replaced with `undefined`.
    Entity,
    Declaration,
    /// `field Type.name`: its call is replaced with the call's argument.
    Field,
    /// `entrypoint Type.name`: replaced with a reference to its artifact. A call of it stays.
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
impl IsoLiteral {
    fn parse(text: &str) -> Option<IsoLiteral> {
        if ENTITY_REGEX.is_match(text) {
            return IsoLiteral::Entity.wrap_some();
        }
        let capture_group = OPERATION_REGEX.captures(text)?;
        match capture_group.name("entrypoint") {
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
impl IsoLiteral {
    fn parse(text: &str) -> Option<IsoLiteral> {
        if let Some(captures) = ENTITY_REGEX.captures(text) {
            return if &captures[1] == "entity" {
                IsoLiteral::Entity
            } else {
                IsoLiteral::Declaration
            }
            .wrap_some();
        }
        let capture_group = OPERATION_REGEX.captures(text)?;
        match capture_group.name("entrypoint") {
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
        };

        match parse_iso_template_literal(first)? {
            IsoLiteral::Entity => match outer_call.map(|call| call.args.as_slice()) {
                // iso(...)()
                Some([]) => (*Expr::undefined(DUMMY_SP)).wrap_ok(),
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
        };

        match parse_iso_template_literal(first)? {
            IsoLiteral::Declaration => IsographTransformError::DeclarationNotStatement.wrap_err(),
            IsoLiteral::Entity => match outer_call.map(|call| call.args.as_slice()) {
                // iso(...)()
                Some([]) => (*Expr::undefined(DUMMY_SP)).wrap_ok(),
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    }
}

impl Fold for IsoLiteralCompilerVisitor<'_> {
    noop_fold_type!();

    fn fold_expr(&mut self, expr: Expr) -> Expr {
        if let Some(IsoCall {
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    }
}

fn declaration_statement(statement: &Stmt) -> Option<&ExprStmt> {
    let Stmt::Expr(statement) = statement else {
        return None;
    };
    let IsoCall {
        iso_args: [arg],
        outer_call: None,
        ..
    } = iso_call(statement.expr.unwrap_parens())?
    else {
        return None;
    };
    matches!(parse_iso_template_literal(arg), Ok(IsoLiteral::Declaration))
        .to_option()
        .map(|()| statement)
}

impl Fold for IsoLiteralCompilerVisitor<'_> {
    noop_fold_type!();

    fn fold_stmts(&mut self, statements: Vec<Stmt>) -> Vec<Stmt> {
        statements
            .into_iter()
            .filter(|statement| declaration_statement(statement).is_none())
            .map(|statement| statement.fold_children_with(self))
            .collect()
    }

    fn fold_stmt(&mut self, statement: Stmt) -> Stmt {
        if declaration_statement(statement.reference()).is_some() {
            return Stmt::Block(BlockStmt::default());
        }
        statement.fold_children_with(self)
    }

    fn fold_expr(&mut self, expr: Expr) -> Expr {
        if let Some(IsoCall {
```

Before

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    fn fold_module_items(&mut self, items: Vec<ModuleItem>) -> Vec<ModuleItem> {
        let mut items = items
            .into_iter()
            .map(|item| item.fold_children_with(self))
            .collect::<Vec<_>>();
```

After

```rust
// from crates/swc_isograph_plugin/src/lib.rs
    fn fold_module_items(&mut self, items: Vec<ModuleItem>) -> Vec<ModuleItem> {
        let mut items = items
            .into_iter()
            .filter(|item| !matches!(item, ModuleItem::Stmt(statement) if declaration_statement(statement).is_some()))
            .map(|item| item.fold_children_with(self))
            .collect::<Vec<_>>();
```

## `libs/isograph-babel-plugin/compileTag.js`

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
  const callee = path.node.callee;
  if (t.isIdentifier(callee) && callee.name === 'iso') {
    const literal = parseIsoLiteral(path);
    if (literal.kind === 'entity') {
      const call = path.parentPath;
      if (
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
  const callee = path.node.callee;
  if (t.isIdentifier(callee) && callee.name === 'iso') {
    const literal = parseIsoLiteral(path);
    if (literal.kind === 'declaration') {
      const statement = path.parentPath;
      if (!statement.isExpressionStatement()) {
        throw new Error(
          'Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);',
        );
      } else if (statement.inList) {
        statement.remove();
      } else {
        statement.replaceWith(t.blockStatement([]));
      }
      return;
    }
    if (literal.kind === 'entity') {
      const call = path.parentPath;
      if (
```

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
  }
}

const entityRegex = /^\s*entity\s+\S/;

const parentObjectEntityNameAndSelectableNameRegex = new RegExp(
  '^\\s*(entrypoint|field)\\s+([^\\.\\s]+)\\.([^\\s\\(]+)',
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
  }
}

const entityRegex = /^\s*(entity|struct)\s+\S/;

const parentObjectEntityNameAndSelectableNameRegex = new RegExp(
  '^\\s*(entrypoint|field)\\s+([^\\.\\s]+)\\.([^\\s\\(]+)',
```

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {{ kind: 'entity' } | { kind: 'selectable', keyword: 'entrypoint' | 'field', parentObjectEntityName: string, selectableName: string }}
 **/
function parseIsoLiteral(path) {
  const firstArg = path.node.arguments[0];
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
/**
 * @param {babel.NodePath<babel.types.CallExpression>} path
 * @returns {{ kind: 'entity' } | { kind: 'declaration' } | { kind: 'selectable', keyword: 'entrypoint' | 'field', parentObjectEntityName: string, selectableName: string }}
 **/
function parseIsoLiteral(path) {
  const firstArg = path.node.arguments[0];
```

Before

```js
// from libs/isograph-babel-plugin/compileTag.js
  }

  const content = firstQuasi.value.raw;
  if (entityRegex.test(content)) {
    return { kind: 'entity' };
  }
  const typeAndField =
    parentObjectEntityNameAndSelectableNameRegex.exec(content);
```

After

```js
// from libs/isograph-babel-plugin/compileTag.js
  }

  const content = firstQuasi.value.raw;
  const declaration = entityRegex.exec(content);
  if (declaration) {
    return declaration[1] === 'entity'
      ? { kind: 'entity' }
      : { kind: 'declaration' };
  }
  const typeAndField =
    parentObjectEntityNameAndSelectableNameRegex.exec(content);
```

## `crates/swc_isograph_plugin/tests/transform.rs`

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`pointer Query.p to Pet { id }`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`pointer Query.p to Pet { id }`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    );
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    );
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`unknown fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`unknown fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'entrypoint' or 'field'."]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
    let errors = transform_errors("export const p = iso(`fieldx.y`)(f);");
    assert_eq!(
        errors,
        ["Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'."]
    );
}
```

Before

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
        ]
    );
}
```

After

```rust
// from crates/swc_isograph_plugin/tests/transform.rs
        ]
    );
}

#[test]
fn a_struct_statement_is_removed() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "iso(`struct Cursor(String)`);\nconst a = 1;\nfunction f() {\n  iso(`struct Range(Number)`);\n}",
        "const a = 1;\nfunction f() {}",
    );
}

#[test]
fn a_struct_statement_that_is_the_body_of_another_statement_becomes_an_empty_block() {
    assert_transform(
        no_output_directory().reference(),
        FILE,
        SourceType::Module,
        "if (x) (iso(`struct Cursor(String)`));",
        "if (x) {}",
    );
}

#[test]
fn a_struct_literal_that_is_not_a_statement_is_an_error() {
    assert_eq!(
        transform_errors("const a = iso(`struct Cursor(String)`);"),
        [
            "Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);"
        ]
    );
}
```

## `libs/isograph-swc-plugin/__test__/wasm.test.ts`

Before

```ts
// from libs/isograph-swc-plugin/__test__/wasm.test.ts
        config: {},
      }),
    ).rejects.toThrow(
      "Invalid iso tag usage. Expected 'entity', 'entrypoint' or 'field'.",
    );
  });
});
```

After

```ts
// from libs/isograph-swc-plugin/__test__/wasm.test.ts
        config: {},
      }),
    ).rejects.toThrow(
      "Invalid iso tag usage. Expected 'entity', 'struct', 'entrypoint' or 'field'.",
    );
  });
});
```

## `crates/typescript_artifacts/tests/generate_artifacts.rs`

Before

```rust
// from crates/typescript_artifacts/tests/generate_artifacts.rs
        "Field `Query.nope` is not defined."
    );
}
```

After

```rust
// from crates/typescript_artifacts/tests/generate_artifacts.rs
        "Field `Query.nope` is not defined."
    );
}

#[test]
fn a_struct_literal_has_an_overload_keyed_by_its_header_that_returns_void() {
    let artifacts = generated(&[(HOME_PAGE, "iso(`struct Cursor(String)`);")]);
    let iso = without_whitespace(text_at(artifacts.as_slice(), "iso.ts"));
    assert!(
        iso.contains("MatchesWhitespaceAndString<'structCursor',T>,):void;"),
        "{iso}"
    );
}
```

## `libs/isograph-babel-plugin/BabelPluginIsograph.test.js`

Before

```js
// from libs/isograph-babel-plugin/BabelPluginIsograph.test.js
    ).toThrow(message);
  });

  test('should reject an unknown keyword', () => {
    const code = 'const a = iso(`unknown Query.HomeRoute`);';
```

After

```js
// from libs/isograph-babel-plugin/BabelPluginIsograph.test.js
    ).toThrow(message);
  });

  test('should remove a struct statement', () => {
    const code =
      'iso(`struct Cursor(String)`); const a = 1; function f() { iso(`struct Range(Number)`); }';

    expect(transformIn(code, project)).toBe(
      ['const a = 1;', 'function f() {}'].join('\n'),
    );
  });

  test('should replace a struct statement that is the body of another statement with an empty block', () => {
    expect(transformIn('if (x) iso(`struct Cursor(String)`);', project)).toBe(
      'if (x) {}',
    );
  });

  test('should reject a struct literal that is not a statement', () => {
    expect(() =>
      transformIn('const a = iso(`struct Cursor(String)`);', project),
    ).toThrow(
      'Invalid iso tag usage. A struct literal must be a statement like iso(`struct Name(String)`);',
    );
  });

  test('should reject an unknown keyword', () => {
    const code = 'const a = iso(`unknown Query.HomeRoute`);';
```

## `crates/isograph_cli/src/state.rs`

Before

```rust
// from crates/isograph_cli/src/state.rs
    }

    #[test]
    fn a_literal_with_only_a_host_language_problem_publishes_that_problem() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
```

After

```rust
// from crates/isograph_cli/src/state.rs
    }

    #[test]
    fn a_redeclared_name_publishes_the_earlier_declaration_as_related_information() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
        let text = "iso(`struct Cursor(String)`); iso(`struct Cursor(String)`);";
        let armed = handle(&mut state, did_open(client_1, X_URI, text));
        let effects = fire(&mut state, armed);
        let first = text.find("Cursor").expect("the fixture declares Cursor") as u32;
        let sent = published(effects, rx.reference());
        let diagnostics = sent.get(X_URI).expect("the open file is published");
        assert_eq!(
            diagnostics[0].related_information,
            lsp_types::DiagnosticRelatedInformation {
                location: lsp_types::Location {
                    uri: X_URI.parse().expect("X_URI is a URI"),
                    range: lsp_types::Range::new(
                        lsp_types::Position::new(0, first),
                        lsp_types::Position::new(0, first + "Cursor".len() as u32)
                    ),
                },
                message: "The earlier declaration.".to_owned(),
            }
            .wrap_vec()
            .wrap_some()
        );
    }

    #[test]
    fn a_literal_with_only_a_host_language_problem_publishes_that_problem() {
        let mut state = with_config();
        let (client_1, rx) = diagnostics_client(&mut state);
```

## `crates/isograph_compiler/src/iso_type_tests/mod.rs`

After

```rust
// from crates/isograph_compiler/src/iso_type_tests/mod.rs
mod declarations;

use common_lang_types::RelativePathToSourceFile;
use intern::string_key::Intern;
use prelude::Postfix;

use crate::test_profile::{CLIENT, TestProfile, db_with};
use crate::{IsographDb, ValidationError, file_contents, iso_literal_validation_errors_in_file};

const FIXTURE: &str = "src/fixture.ts";

fn fixture_path() -> RelativePathToSourceFile {
    FIXTURE.intern().to()
}

fn db_with_fixture(fixture: &str) -> IsographDb<TestProfile> {
    db_with(&[(FIXTURE, fixture)])
}

/// Each validation error of `src/fixture.ts`, with the text at its span.
fn fixture_errors(db: &IsographDb<TestProfile>) -> Vec<(String, ValidationError)> {
    let contents = file_contents(db, CLIENT, fixture_path())
        .as_ref()
        .expect("the test writes the fixture");
    iso_literal_validation_errors_in_file(db, CLIENT, fixture_path())
        .clone()
        .expect("the test writes the fixture")
        .into_iter()
        .map(|error| {
            (
                contents[error.location.0.as_usize_range()].to_owned(),
                error.item,
            )
        })
        .collect()
}
```

## `crates/isograph_compiler/src/iso_type_tests/declarations.rs`

After

```rust
// from crates/isograph_compiler/src/iso_type_tests/declarations.rs
use common_lang_types::EntityName;
use intern::string_key::Intern;
use iso_types::TypeArgumentCountError;
use prelude::Postfix;

use super::{db_with_fixture, fixture_errors};
use crate::test_profile::CLIENT;
use crate::{NameProblem, UnknownEntityError, ValidationError, entity_validity};

fn name(text: &str) -> EntityName {
    text.intern().to()
}

fn unknown(text: &str) -> ValidationError {
    ValidationError::UnknownEntity(UnknownEntityError(name(text)))
}

fn invalid(text: &str) -> ValidationError {
    ValidationError::InvalidDeclaration(name(text))
}

#[test]
fn wrappers_of_primitives_a_declared_entity_and_an_empty_enum_compile() {
    let db = db_with_fixture(
        "iso(`struct Cursor(String)`) iso(`struct Score(Number)`) \
         iso(`struct Flag(Boolean)`) iso(`struct UserId(Clock)`) iso(`entity Clock`) \
         iso(`struct Empty(Never)`)",
    );
    assert_eq!(fixture_errors(db.reference()), vec![]);
}

#[test]
fn a_bare_generic_type_has_the_wrong_argument_count() {
    let db = db_with_fixture("iso(`struct A(Array)`)");
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        (
            "Array".to_owned(),
            ValidationError::TypeArgumentCount(TypeArgumentCountError {
                entity: name("Array"),
                declared: 1,
                passed: 0
            })
        )
            .wrap_vec()
    );
    assert_eq!(
        errors[0].1.to_string(),
        "Wrong number of type arguments: `Array` takes 1, and this type passes 0."
    );
}

#[test]
fn a_wrapper_with_no_types_reports_the_empty_parentheses() {
    let db = db_with_fixture("iso(`struct Cursor()`)");
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        ("()".to_owned(), ValidationError::WrappedTypeCount).wrap_vec()
    );
    assert_eq!(
        errors[0].1.to_string(),
        "A payload in parentheses holds exactly one type, as in `(String)`."
    );
}

#[test]
fn a_wrapper_with_two_types_reports_the_second_type() {
    let db = db_with_fixture("iso(`struct Pair(Number, String)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("String".to_owned(), ValidationError::WrappedTypeCount).wrap_vec()
    );
}

#[test]
fn a_wrapper_checks_each_type_even_when_the_count_is_wrong() {
    let db = db_with_fixture("iso(`struct Pair(Number, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("Missing".to_owned(), ValidationError::WrappedTypeCount),
            ("Missing".to_owned(), unknown("Missing")),
        ]
    );
}

#[test]
fn an_unparsed_slot_suppresses_the_count_but_other_types_still_resolve() {
    let db = db_with_fixture("iso(`struct Pair(5, Missing)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        ("Missing".to_owned(), unknown("Missing")).wrap_vec()
    );
}

#[test]
fn a_malformed_payload_defines_an_invalid_entity_without_a_count_error() {
    for source in [
        "iso(`struct Cursor(5)`)",
        "iso(`struct Cursor(String String)`)",
    ] {
        let db = db_with_fixture(source);
        assert_eq!(fixture_errors(db.reference()), vec![]);
        assert_eq!(
            entity_validity(db.reference(), CLIENT, name("Cursor")),
            NameProblem::InvalidDeclaration(name("Cursor"))
                .wrap_err()
                .reference()
        );
    }
}

#[test]
fn an_error_invalidates_only_the_wrappers_that_reach_it() {
    let db = db_with_fixture(
        "iso(`struct A(Int)`) iso(`struct B(A)`) iso(`struct C(B)`) iso(`struct D(Number)`)",
    );
    let errors = fixture_errors(db.reference());
    assert_eq!(
        errors,
        vec![
            ("Int".to_owned(), unknown("Int")),
            ("A".to_owned(), invalid("A")),
            ("B".to_owned(), invalid("B")),
        ]
    );
    assert_eq!(
        errors[1].1.to_string(),
        "The declaration of `A` has an error."
    );
    assert_eq!(
        entity_validity(db.reference(), CLIENT, name("C")),
        NameProblem::InvalidDeclaration(name("C"))
            .wrap_err()
            .reference()
    );
    assert!(entity_validity(db.reference(), CLIENT, name("D")).is_ok());
}

#[test]
fn recursive_wrappers_are_valid() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A)`)");
    assert_eq!(fixture_errors(db.reference()), vec![]);
    assert!(entity_validity(db.reference(), CLIENT, name("A")).is_ok());
}

#[test]
fn an_error_in_a_cycle_is_not_reported_back_to_its_source() {
    let db = db_with_fixture("iso(`struct A(B)`) iso(`struct B(A, Number)`)");
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("B".to_owned(), invalid("B")),
            ("Number".to_owned(), ValidationError::WrappedTypeCount),
        ]
    );
}

#[test]
fn a_field_cannot_yet_use_an_enum_or_a_generic_entity() {
    let db = db_with_fixture("iso(`field String.empty to Never`) iso(`field Array.size`)");
    let error = ValidationError::UnsupportedIsoSyntax(crate::IsoSyntax::StructOrEnumReference);
    assert_eq!(
        fixture_errors(db.reference()),
        vec![
            ("Never".to_owned(), error.clone()),
            ("Array".to_owned(), error)
        ]
    );
}
```
