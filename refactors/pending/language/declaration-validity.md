# Declaration validity and unsupported entity imports

This amendment governs the declaration PRs in iso-types.md and iso-types-integration.md. Upstream uses an optional result for an absent entity (`../isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:51-58`) and keeps the first definition (`../isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:14-35`). i2 distinguishes an absent name from one whose first definition has an error. The parser already returns a recovered item independently of the literal's error list (`crates/isograph_parser/src/parse_iso_literal.rs:145-151`).

`entity Clock(Number)` has trailing tokens. `struct A(,String)` has a comma without an item. Both names remain available for hover and navigation. A wrapper naming either receives an invalid-declaration diagnostic. Validation still reports independent errors on intact siblings. The rule covers missing brackets, records and enums as well. An absent entity returns `NameProblem::UnknownEntity`. An invalid definition returns `NameProblem::InvalidDeclaration` of the requested name. A valid definition returns its head. Recursive definitions retain the existing cycle handling.

Direct artifact generation for `field Option.a` reports unsupported syntax. It must never suggest exporting an entity named `Option`. The same rule covers parameter types, targets, field parents and entrypoint parents. The primitive keyword path, declared opaque exports, and navigation stay unchanged. When the TypeScript host begins importing generic opaque aliases, the temporary restriction belongs only on the remaining bare-name imports.

The following excerpts use the wrapper PR at `232b8629f` as the before version. The record and enum PRs extend its body cases as specified in the integration plan. The only additional change to their code is that their existing assertions check the returned result.

## The first definition preserves parse status

`source_iso_literal_items` projects the parser error list to the existing `PartsParse` enum. `source_entity_definitions` copies that status into each `EntityLiteral`. A later duplicate cannot invalidate the first definition.

Before

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntityLiteral<TLiteralContext> {
    pub site: LiteralSite,
    pub context: TLiteralContext,
    pub declaration: EntityDeclaration,
}
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct EntityLiteral<TLiteralContext> {
    pub site: LiteralSite,
    pub parse: PartsParse,
    pub context: TLiteralContext,
    pub declaration: EntityDeclaration,
}
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
            content: EntityContent::Declaration(EntityLiteral {
                site,
                context: source.context.clone(),
                declaration: declaration.clone(),
            }),
        }
        .wrap_some()
    });
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
            content: EntityContent::Declaration(EntityLiteral {
                site,
                parse: source.parse,
                context: source.context.clone(),
                declaration: declaration.clone(),
            }),
        }
        .wrap_some()
    });
```

Before

```rust
// from crates/isograph_compiler/src/schema.rs
pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub item: &'db IsoLiteralItem,
    pub context: &'db TLiteralContext,
}

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn source_iso_literal_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = SourceIsoLiteralItem<'_, LiteralContextOf<TProfile>>> {
    source_file_paths(db, client).iter().flat_map(move |path| {
        parsed_iso_literals_in_file(db, client, path.dereference())
            .iter()
            .flatten()
            .filter_map(move |(extraction, parsed)| match parsed.item.reference() {
                Ok(parse) => SourceIsoLiteralItem {
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index,
                    item: parse.item.item.item.reference(),
                    context: extraction.context.reference(),
                }
                .wrap_some(),
                Err(_) => None,
            })
    })
}
```

After

```rust
// from crates/isograph_compiler/src/schema.rs
pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub item: &'db IsoLiteralItem,
    pub parse: PartsParse,
    pub context: &'db TLiteralContext,
}

/// A literal with parse errors still contributes the item that it parsed.
pub(crate) fn source_iso_literal_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = SourceIsoLiteralItem<'_, LiteralContextOf<TProfile>>> {
    source_file_paths(db, client).iter().flat_map(move |path| {
        parsed_iso_literals_in_file(db, client, path.dereference())
            .iter()
            .flatten()
            .filter_map(move |(extraction, parsed)| match parsed.item.reference() {
                Ok(parse) => SourceIsoLiteralItem {
                    path: path.dereference(),
                    literal_start: extraction.iso_literal_start_index,
                    item: parse.item.item.item.reference(),
                    parse: if parsed.errors.is_empty() {
                        PartsParse::Parsed
                    } else {
                        PartsParse::Unparsed
                    },
                    context: extraction.context.reference(),
                }
                .wrap_some(),
                Err(_) => None,
            })
    })
}
```

## Whole-declaration validity

`entity_literal` borrows the first literal for `entity_declaration` and `entity_dependencies`. Only the latter needs the parse status. File diagnostics continue to run the slot checks directly. `entity_validity_without` requires the head even when skipping a name on a recursive path. The validity memos return the resolved head or the existing name error, replacing the two-state `EntityValidity` enum and the separate `valid_head` check. The compiler exports the same functions and drops that enum from its exports.

Before

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
pub fn entity_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<&EntityDeclaration> {
    match entity_definitions(db, client, entity_name)?
        .first
        .content
        .reference()
    {
        EntityContent::Declaration(literal) => literal.declaration.reference().wrap_some(),
        EntityContent::BuiltIn(_) => None,
    }
}
```

After

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
pub fn entity_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<&EntityDeclaration> {
    entity_literal(db, client, entity_name).map(|literal| literal.declaration.reference())
}

fn entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Option<&EntityLiteral<LiteralContextOf<TProfile>>> {
    match entity_definitions(db, client, entity_name)?
        .first
        .content
        .reference()
    {
        EntityContent::Declaration(literal) => literal.wrap_some(),
        EntityContent::BuiltIn(_) => None,
    }
}
```

Before

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
#[memo]
pub(crate) fn entity_dependencies<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> EntityDependencies {
    let Some(declaration) = entity_declaration(db, client, entity_name) else {
        return EntityDependencies::Names(BTreeSet::new());
    };
    let lookup = declared_type_lookup(db, client);
    let check = entity_declaration_check(
        &|name| lookup(name).map_err(NameProblem::UnknownEntity),
        declaration,
    );
    if check.parse == PartsParse::Unparsed || !check.problems.is_empty() {
        return EntityDependencies::OwnError;
    }
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        None => EntityDependencies::Names(BTreeSet::new()),
        Some(EntityBody::Record(_) | EntityBody::Enum(_)) => EntityDependencies::OwnError,
        Some(EntityBody::Wrapper(wrapped)) => EntityDependencies::Names(
            items_that_parsed(wrapped.0.reference())
                .map(|item| item.item.0.item.name.item.0)
                .filter(|name| entity_declaration(db, client, name.dereference()).is_some())
                .collect(),
        ),
    }
}

#[memo]
pub fn entity_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> EntityValidity {
    entity_validity_without(db, client, entity_name, BTreeSet::new().reference())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntityValidity {
    Valid,
    Invalid,
}

/// An error is relevant only if a path reaches it without visiting a
/// skipped name.
pub(crate) fn entity_validity_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    skipped: &BTreeSet<EntityName>,
) -> EntityValidity {
    let mut visited = skipped.clone();
    let mut pending = entity_name.wrap_vec();
    while let Some(name) = pending.pop() {
        if !visited.insert(name) {
            continue;
        }
        match entity_dependencies(db, client, name) {
            EntityDependencies::OwnError => return EntityValidity::Invalid,
            EntityDependencies::Names(names) => pending.extend(names.iter().copied()),
        }
    }
    EntityValidity::Valid
}

#[memo]
pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<NamedEntity, NameProblem> {
    let definitions = entity_definitions(db, client, entity_name)
        .ok_or(NameProblem::UnknownEntity(UnknownEntityError(entity_name)))?;
    let invalid = NameProblem::InvalidDeclaration(entity_name);
    if entity_validity(db, client, entity_name).dereference() == EntityValidity::Invalid {
        return invalid.wrap_err();
    }
```

After

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
#[memo]
pub(crate) fn entity_dependencies<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> EntityDependencies {
    let Some(literal) = entity_literal(db, client, entity_name) else {
        return EntityDependencies::Names(BTreeSet::new());
    };
    if literal.parse == PartsParse::Unparsed {
        return EntityDependencies::OwnError;
    }
    let declaration = literal.declaration.reference();
    let lookup = declared_type_lookup(db, client);
    let check = entity_declaration_check(
        &|name| lookup(name).map_err(NameProblem::UnknownEntity),
        declaration,
    );
    if check.parse == PartsParse::Unparsed || !check.problems.is_empty() {
        return EntityDependencies::OwnError;
    }
    match declaration.body.as_ref().map(|body| body.item.reference()) {
        None => EntityDependencies::Names(BTreeSet::new()),
        Some(EntityBody::Record(_) | EntityBody::Enum(_)) => EntityDependencies::OwnError,
        Some(EntityBody::Wrapper(wrapped)) => EntityDependencies::Names(
            items_that_parsed(wrapped.0.reference())
                .map(|item| item.item.0.item.name.item.0)
                .filter(|name| entity_declaration(db, client, name.dereference()).is_some())
                .collect(),
        ),
    }
}

#[memo]
pub fn entity_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<EntityHead, NameProblem> {
    entity_validity_without(db, client, entity_name, BTreeSet::new().reference())
}

/// An error is relevant only if a path reaches it without visiting a
/// skipped name.
pub(crate) fn entity_validity_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
    skipped: &BTreeSet<EntityName>,
) -> Result<EntityHead, NameProblem> {
    let head = declared_type_lookup(db, client)(entity_name).map_err(NameProblem::UnknownEntity)?;
    let mut visited = skipped.clone();
    let mut pending = entity_name.wrap_vec();
    while let Some(name) = pending.pop() {
        if !visited.insert(name) {
            continue;
        }
        match entity_dependencies(db, client, name) {
            EntityDependencies::OwnError => {
                return NameProblem::InvalidDeclaration(entity_name).wrap_err();
            }
            EntityDependencies::Names(names) => pending.extend(names.iter().copied()),
        }
    }
    head.wrap_ok()
}

#[memo]
pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity_name: EntityName,
) -> Result<NamedEntity, NameProblem> {
    let definitions = entity_definitions(db, client, entity_name)
        .ok_or(NameProblem::UnknownEntity(UnknownEntityError(entity_name)))?;
    let invalid = NameProblem::InvalidDeclaration(entity_name);
    entity_validity(db, client, entity_name).dereference()?;
```

Before

```rust
// from crates/isograph_compiler/src/resolve_type.rs
pub(crate) fn type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<EntityHead, NameProblem> + '_ {
    move |name| {
        valid_head(db, client, name, || {
            entity_validity(db, client, name).dereference()
        })
    }
}

pub(crate) fn declared_type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<EntityHead, UnknownEntityError> + '_ {
    move |name| {
        named_type_head(db, client, name)
            .dereference()
            .ok_or(UnknownEntityError(name))
    }
}

/// The lookup in a declaration, ignoring errors reachable only through it.
pub(crate) fn type_lookup_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: EntityName,
) -> impl Fn(EntityName) -> Result<EntityHead, NameProblem> + '_ {
    let skipped = BTreeSet::from([declaration]);
    move |name| {
        valid_head(db, client, name, || {
            entity_validity_without(db, client, name, skipped.reference())
        })
    }
}

fn valid_head<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    validity: impl FnOnce() -> EntityValidity,
) -> Result<EntityHead, NameProblem> {
    let head = declared_type_lookup(db, client)(name).map_err(NameProblem::UnknownEntity)?;
    match validity() {
        EntityValidity::Valid => head.wrap_ok(),
        EntityValidity::Invalid => NameProblem::InvalidDeclaration(name).wrap_err(),
    }
}
```

After

```rust
// from crates/isograph_compiler/src/resolve_type.rs
pub(crate) fn type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<EntityHead, NameProblem> + '_ {
    move |name| entity_validity(db, client, name).dereference()
}

pub(crate) fn declared_type_lookup<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Fn(EntityName) -> Result<EntityHead, UnknownEntityError> + '_ {
    move |name| {
        named_type_head(db, client, name)
            .dereference()
            .ok_or(UnknownEntityError(name))
    }
}

/// The lookup in a declaration, ignoring errors reachable only through it.
pub(crate) fn type_lookup_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: EntityName,
) -> impl Fn(EntityName) -> Result<EntityHead, NameProblem> + '_ {
    let skipped = BTreeSet::from([declaration]);
    move |name| entity_validity_without(db, client, name, skipped.reference())
}
```

## Unsupported references

`struct_or_enum_reference_error` places the diagnostic at the span of the name. `entity_export` requires the same support check before reading a TypeScript export. The compiler returns the final `ValidationError` from `unsupported_entity_reference`. The file pass adds a span and the artifact reader converts the error to a diagnostic. The export memo applies to the imports from every field and entrypoint artifact.

Before

```rust
// from crates/isograph_compiler/src/validation.rs
fn struct_or_enum_reference_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    let entity = entity_named(db, client, name.item.0).as_ref().ok()?;
    if entity.keyword == EntityKeyword::Opaque
        && named_type_head(db, client, entity.name).as_ref()?.arity == 0
    {
        return None;
    }
    unsupported(IsoSyntax::StructOrEnumReference, name.location).wrap_some()
}
```

After

```rust
// from crates/isograph_compiler/src/validation.rs
fn struct_or_enum_reference_error<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: WithSpan<EntityNameWrapper>,
) -> Option<WithSpan<ValidationError>> {
    unsupported_entity_reference(db, client, name.item.0)
        .map(|error| error.with_span(name.location))
}

pub fn unsupported_entity_reference<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Option<ValidationError> {
    let entity = entity_named(db, client, name).as_ref().ok()?;
    if entity.keyword == EntityKeyword::Opaque
        && named_type_head(db, client, entity.name).as_ref()?.arity == 0
    {
        return None;
    }
    ValidationError::UnsupportedIsoSyntax(IsoSyntax::StructOrEnumReference).wrap_some()
}
```

Before

```rust
// from crates/typescript_artifacts/src/project.rs
#[memo]
pub(crate) fn entity_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    entity_literal_context(db, client, entity)?
        .and_then(|(path, context)| {
            context
                .const_export_name
                .map(|name| SourceExport { name, path })
        })
        .ok_or_else(|| {
            Diagnostic::new(
                format!("The `entity {entity}` literal is not assigned to an exported const."),
                None,
            )
        })
}
```

After

```rust
// from crates/typescript_artifacts/src/project.rs
#[memo]
pub(crate) fn entity_export<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
) -> DiagnosticResult<SourceExport>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    if let Some(error) = unsupported_entity_reference(db, client, entity) {
        return Diagnostic::new(error.to_string(), None).wrap_err();
    }
    entity_literal_context(db, client, entity)?
        .and_then(|(path, context)| {
            context
                .const_export_name
                .map(|name| SourceExport { name, path })
        })
        .ok_or_else(|| {
            Diagnostic::new(
                format!("The `entity {entity}` literal is not assigned to an exported const."),
                None,
            )
        })
}
```

## Module declarations

Upstream folds every module item in `../isograph/crates/swc_isograph_plugin/src/lib.rs:438-442`. The i2 transform can remove a struct or enum statement. It preserves each module declaration and folds its contents. After the statement case, the remaining item is a `ModuleDecl`.

```rust
// from crates/swc_isograph_plugin/src/lib.rs (before)
                _ => item.fold_children_with(self).wrap_some(),
```

```rust
// from crates/swc_isograph_plugin/src/lib.rs (after)
                ModuleItem::ModuleDecl(declaration) => {
                    ModuleItem::ModuleDecl(declaration.fold_with(self)).wrap_some()
                }
```

## Resolution before generic declarations

Upstream looks up one entity by name in `../isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:51-58`. At steps 10 through 16 the compiler resolves only a bare entity name. The declaration check handles malformed slots before resolution and reports each intact sibling independently. From step 16 it also reports unsupported parameter and argument lists before resolution. A bare annotation can have one lookup error or one arity error. For `struct A(Missing)` the compiler reports an unknown entity at `Missing`. For `struct A(Array)` it reports the missing type argument at `Array`.

`resolve_type` returns the resolved type or a single `WithSpan<TypeProblem>`. `entity_shape` maps the failure to the declaration's invalidity. The declaration check pushes each failed resolution at its original span. Only step 17 needs the type parameter scope, the conversion of a name to `TypeParameterName` and `CheckFailure` with `nonempty` for nested argument errors. The compiler first adds its direct `nonempty` dependency at that step.

The following excerpts replace the corresponding parts of the wrapper change at `cbf426786` and the record change at `110d95151`. Enum payloads share the record check's `check_type` method. The parser change for generic declarations keeps the unsupported-syntax check before the call to `resolve_type`.

### Bare annotations

Before

```rust
// from crates/isograph_compiler/src/resolve_type.rs
use std::collections::BTreeSet;

use common_lang_types::EntityName;
use iso_types::{EntityHead, IsoType, TypeArgumentCountError, TypeParameterName};
use isograph_parser::TypeAnnotation;
use nonempty::NonEmpty;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::entity_declaration::{entity_validity, entity_validity_without, named_type_head};
use crate::{ClientId, CompilationProfile, IsographDb, UnknownEntityError};

/// Why a type or a selection has no result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckFailure<TProblem> {
    #[expect(
        dead_code,
        reason = "PR 17 resolves type arguments, whose slots may not parse"
    )]
    Unparsed,
    Problems(NonEmpty<WithSpan<TProblem>>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TypeProblem {
    Name(NameProblem),
    TypeArgumentCount(TypeArgumentCountError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    UnknownEntity(UnknownEntityError),
    InvalidDeclaration(EntityName),
}

/// A type parameter in scope takes precedence over an entity name.
pub(crate) fn resolve_type(
    lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
    type_parameters: &BTreeSet<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, CheckFailure<TypeProblem>> {
    let name = annotation.item.name;
    let parameter = name.item.0.unchecked_conversion::<TypeParameterName>();
    if type_parameters.contains(parameter.reference()) {
        return IsoType::parameter(parameter).wrap_ok();
    }
    let head = lookup(name.item.0)
        .map_err(|problem| problems(TypeProblem::Name(problem).with_span(name.location)))?;
    IsoType::apply(head, Vec::new()).map_err(|mismatch| {
        problems(TypeProblem::TypeArgumentCount(mismatch).with_span(annotation.location))
    })
}

fn problems(problem: WithSpan<TypeProblem>) -> CheckFailure<TypeProblem> {
    CheckFailure::Problems(NonEmpty::new(problem))
}
```

After

```rust
// from crates/isograph_compiler/src/resolve_type.rs
use std::collections::BTreeSet;

use common_lang_types::EntityName;
use iso_types::{EntityHead, IsoType, TypeArgumentCountError};
use isograph_parser::TypeAnnotation;
use prelude::Postfix;
use span::{WithSpan, WithSpanPostfix};

use crate::entity_declaration::{entity_validity, entity_validity_without, named_type_head};
use crate::{ClientId, CompilationProfile, IsographDb, UnknownEntityError};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum TypeProblem {
    Name(NameProblem),
    TypeArgumentCount(TypeArgumentCountError),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameProblem {
    UnknownEntity(UnknownEntityError),
    InvalidDeclaration(EntityName),
}

pub(crate) fn resolve_type(
    lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
    annotation: &WithSpan<TypeAnnotation>,
) -> Result<IsoType, WithSpan<TypeProblem>> {
    let name = annotation.item.name;
    let head = lookup(name.item.0)
        .map_err(|problem| TypeProblem::Name(problem).with_span(name.location))?;
    IsoType::apply(head, Vec::new())
        .map_err(|mismatch| TypeProblem::TypeArgumentCount(mismatch).with_span(annotation.location))
}
```

### Wrapper payloads

Before

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
            let payload = resolve_type(
                type_lookup(db, client).reference(),
                BTreeSet::new().reference(),
                item.item.0.reference(),
            )
            .map_err(|_| invalid)?;
```

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
    let scope = BTreeSet::new();
    wrapped
        .0
        .iter()
        .filter_map(|item| item.item.as_ref().ok().filter(|slot| slot.extra.is_none()))
        .for_each(|slot| {
            match resolve_type(lookup, scope.reference(), slot.item.item.0.reference()) {
                Ok(_) => {}
                Err(CheckFailure::Unparsed) => check.parse = PartsParse::Unparsed,
                Err(CheckFailure::Problems(problems)) => check.problems.extend(
                    problems
                        .into_iter()
                        .map(|problem| problem.map(DeclarationProblem::Type)),
                ),
            }
        });
```

After

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
            let payload =
                resolve_type(type_lookup(db, client).reference(), item.item.0.reference())
                    .map_err(|_| invalid)?;
```

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
    wrapped
        .0
        .iter()
        .filter_map(|item| item.item.as_ref().ok().filter(|slot| slot.extra.is_none()))
        .for_each(|slot| {
            if let Err(problem) = resolve_type(lookup, slot.item.item.0.reference()) {
                check.problems.push(problem.map(DeclarationProblem::Type));
            }
        });
```

### Record keys and wrapper payloads

Before

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
    let lookup = type_lookup(db, client);
    let scope = BTreeSet::new();
    let resolve = |annotation: &WithSpan<TypeAnnotation>| {
        resolve_type(lookup.reference(), scope.reference(), annotation).map_err(|_| invalid)
    };
```

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
    fn check_type(
        &mut self,
        lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
        annotation: &WithSpan<TypeAnnotation>,
    ) {
        match resolve_type(lookup, BTreeSet::new().reference(), annotation) {
            Ok(_) => {}
            Err(CheckFailure::Unparsed) => self.parse = PartsParse::Unparsed,
            Err(CheckFailure::Problems(problems)) => self.problems.extend(
                problems
                    .into_iter()
                    .map(|problem| problem.map(DeclarationProblem::Type)),
            ),
        }
    }
```

After

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
    let lookup = type_lookup(db, client);
    let resolve = |annotation: &WithSpan<TypeAnnotation>| {
        resolve_type(lookup.reference(), annotation).map_err(|_| invalid)
    };
```

```rust
// from crates/isograph_compiler/src/entity_declaration.rs
    fn check_type(
        &mut self,
        lookup: &impl Fn(EntityName) -> Result<EntityHead, NameProblem>,
        annotation: &WithSpan<TypeAnnotation>,
    ) {
        if let Err(problem) = resolve_type(lookup, annotation) {
            self.problems.push(problem.map(DeclarationProblem::Type));
        }
    }
```
