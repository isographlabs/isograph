# Entity names and resolved shapes

Upstream combines the names of all providers and reads one entity by name in `isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:30-58`. The first definition wins in `isograph/crates/isograph_schema/src/new_data_model/insertion_methods.rs:14-35`. The i2 database memoizes the names separately from each resolved declaration. This follows the narrow keys and owned memo results in `docs-website/docs/design-docs/pico.md:437-475`. These signatures replace the entity lookup and shape sections of `iso-types.md` and `declaration-validity.md` for step 15.

The generated `types.ts` includes each name once in canonical order. For example, `struct Cursor(String)` contributes a wrapper of the primitive string type. A missing name or a malformed declaration omits that alias and each alias that needs it. An unrelated declaration in the same file still contributes its alias. Recursive references use named types without expanding a definition inside its own body.

## Names

Before, the declared names and keywords supply the overloads in `iso.ts`.

```rust
// from crates/isograph_compiler/src/schema.rs
#[memo]
pub fn declared_entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeMap<EntityName, EntityKeyword>;
```

After, the alias generator also reads this memo through the compiler crate root. A keyword change alone leaves the result equal.

```rust
// from crates/isograph_compiler/src/schema.rs
#[memo]
pub fn entity_names<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> BTreeSet<EntityName> {
    BUILT_INS
        .iter()
        .map(|entry| entry.name)
        .chain(declared_entity_names(db, client).keys().copied())
        .collect()
}
```

## Shapes

Before, the dependency walk reads the names in the first declaration without constructing its shape.

```rust
// from crates/isograph_compiler/src/declaration.rs
#[memo]
fn entity_dependencies<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<BTreeSet<EntityName>, NameProblem>;
```

After, `entity_shape` borrows a shape once `entity_validity` has checked every reachable declaration. The iterative walk reads the local shape of each name, visits each name once, and keeps its existing exclusion of the declaration being diagnosed. The local resolution of a type only reads heads. This prevents memo cycles. A built-in provides its existing shape by reference. The existing source iterator becomes visible to the declaration module. The first source declaration supplies the owned memo result of `resolved_declaration`. The compiler exports `entity_shape` at its crate root.

```rust
// from crates/isograph_compiler/src/declaration.rs
pub fn entity_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<&NamedEntity, NameProblem> {
    entity_validity(db, client, name).dereference()?;
    local_shape(db, client, name)
}

fn local_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<&NamedEntity, NameProblem>;

#[memo]
fn resolved_declaration<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<NamedEntity, NameProblem>;

fn resolve_body(
    body: &EntityBody,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<IsoType>,
) -> Option<Shape>;

fn resolve_wrapper(
    wrapped: &WrappedType,
    resolve: &impl Fn(&WithSpan<TypeAnnotation>) -> Option<IsoType>,
) -> Option<IsoType>;

fn push_dependencies(shape: &Shape, pending: &mut Vec<EntityName>);
```

`resolved_declaration` reads the first source literal. An absent source name gives `UnknownEntity`. Any parse error, unsupported parameter list, duplicate key or variant, wrong wrapper count, or unresolved type gives `InvalidDeclaration`. An opaque declaration has no body. A body resolves to a wrapper, a sorted record, or a sorted map of variants. The map receives an entry only through `vacant_entry_if_unique`. Both a wrapper and a variant payload require a single parsed type. A unit variant has no payload. The dependency walk pushes the names of each resolved type in these payloads. File diagnostics retain the independent walk of parsed siblings to report all problems with their source ranges.

Before, a closure in `entity_declaration_check` checked the written arguments, looked up the name and checked the application with zero arguments. After, both shape construction and file diagnostics use the same function. A parsed argument list produces the interim error until step 17. An unparsed list already has a parser diagnostic.

```rust
// from crates/isograph_compiler/src/declaration.rs
fn resolve_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    annotation: &WithSpan<TypeAnnotation>,
) -> Option<Result<EntityType, WithSpan<ValidationError>>>;
```

## Host validity

Upstream projects entity data by name in `isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:50-58`. In i2 the host validates one literal with `HostLanguage::literal_errors` in `crates/isograph_compiler/src/iso_literals.rs:73-85`. A request for an alias checks only the first literal of the named declaration and the first definitions of the names it uses. A host error on a later duplicate or on another declaration in the file does not suppress the alias. For example, a missing export of `entity Clock` prevents an alias for both `Clock` and `struct Watch(Clock)`. The iso shapes of both remain available. The compiler checks a record key named `kind` in the TypeScript host alone.

Before, the borrowed source view exposes parts of the extraction and parse. The dependency walk gets the local shape directly.

```rust
// from crates/isograph_compiler/src/schema.rs
pub(crate) struct SourceIsoLiteralItem<'db, TLiteralContext, TItem = IsoLiteralItem> {
    pub path: RelativePathToSourceFile,
    pub literal_start: IsoLiteralStartIndex,
    pub item: &'db TItem,
    pub errors: &'db [WithSpan<ParseError>],
    pub context: &'db TLiteralContext,
}
```

```rust
// from crates/isograph_compiler/src/declaration.rs
fn entity_validity_without<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    visited: BTreeSet<EntityName>,
) -> Result<(), NameProblem>;
```

After, the source view borrows the same extraction and parse that file diagnostics pass to the host. The entity iterator carries both references into its projection. Existing readers use `source.extraction.iso_literal_start_index`, `source.extraction.context` and `source.parsed.errors`. The field declaration memo still owns just its context, declaration, path and offset.

```rust
// from crates/isograph_compiler/src/schema.rs
pub(crate) struct SourceIsoLiteralItem<'db, THost: HostLanguage, TItem = IsoLiteralItem> {
    pub path: RelativePathToSourceFile,
    pub extraction: &'db IsoLiteralExtraction<THost>,
    pub parsed: &'db ParsedIsoLiteral,
    pub item: &'db TItem,
}

type EntityLiteral<'db, THost> = SourceIsoLiteralItem<'db, THost, EntityDeclaration>;

pub(crate) fn source_iso_literal_items<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> impl Iterator<Item = SourceIsoLiteralItem<'_, TProfile::HostLanguage>>;

pub(crate) fn source_entity_definitions<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> impl Iterator<Item = EntityLiteral<'_, TProfile::HostLanguage>>;

pub(crate) fn entity_literal<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<Option<EntityLiteral<'_, TProfile::HostLanguage>>, UnknownEntityError>;
```

The alias generator calls `entity_host_validity`, exported from the compiler. The dependency walk gets each local shape with a callback. The host callback checks `literal_host_validity` first. Its per-name memo avoids repeating the host check when several aliases need a common dependency. The iso validity and declaration diagnostic callbacks read the local shape alone. The walk reports an invalid dependency as `InvalidDeclaration` of the requested name.

```rust
// from crates/isograph_compiler/src/declaration.rs
#[memo]
pub fn entity_host_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem>;

#[memo]
fn literal_host_validity<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<(), NameProblem>;

fn entity_validity_without<'db>(
    name: EntityName,
    visited: BTreeSet<EntityName>,
    lookup: impl Fn(EntityName) -> Result<&'db NamedEntity, NameProblem>,
) -> Result<(), NameProblem>;
```

## The generated types module

Upstream prints a parameter type at its point of use in `../isograph/crates/artifact_content/src/format_parameter_type.rs:5-20`. The shared TypeScript module in i2 gives each named entity a single importable alias, including recursive entities. The generator uses the module printer and import collector from `crates/typescript_artifacts/src/iso.rs:33-43`. An invalid declaration excludes dependent aliases. A printer or import error remains an artifact diagnostic.

Before, the artifact iterator starts with one shared module. The form of a type is private to the conversion.

```rust
// from crates/typescript_artifacts/src/lib.rs
std::iter::once(iso::iso_artifact(db, client).clone_err())
    .chain(fields)
```

```rust
// from crates/typescript_artifacts/src/iso_type.rs
fn form(name: EntityName) -> TypeScriptForm;
```

After, the iterator starts with both shared modules. The conversion and the generator use the same classification. The generator skips primitives and arrays because their TypeScript representations have no alias.

```rust
// from crates/typescript_artifacts/src/lib.rs
[
    iso::iso_artifact(db, client).clone_err(),
    types::types_artifact(db, client).clone_err(),
]
.into_iter()
.chain(fields)
```

```rust
// from crates/typescript_artifacts/src/iso_type.rs
pub(crate) fn form(name: EntityName) -> TypeScriptForm;
```

```rust
// from crates/typescript_artifacts/src/types.rs
use common_lang_types::DiagnosticResult;
use isograph_compiler::{
    ArtifactPath, ClientId, CompilationProfile, HostLanguage, IsographDb, entity_host_validity,
    entity_names, entity_shape,
};
use pico_macros::memo;
use prelude::Postfix;

use crate::built_in::TypeScriptForm;
use crate::imports::ModuleImports;
use crate::iso_type::{form, iso_type_alias};
use crate::module::TypeScriptModule;
use crate::{TypeScriptLiteralContext, printed};

#[memo]
pub(crate) fn types_artifact<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
) -> DiagnosticResult<(ArtifactPath, String)>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>,
{
    let mut imports = ModuleImports::default();
    let items = entity_names(db, client)
        .iter()
        .copied()
        .filter(|name| form(name.dereference()) == TypeScriptForm::Alias)
        .filter_map(|name| {
            entity_host_validity(db, client, name).as_ref().ok()?;
            let entity = entity_shape(db, client, name).ok()?;
            iso_type_alias(name, entity, &mut imports).wrap_some()
        })
        .collect::<Result<Vec<_>, _>>()?;
    let path = ArtifactPath::try_from("types.ts".to_owned())?;
    printed(TypeScriptModule {
        imports: imports.statements(db, client, path.reference())?,
        path,
        items,
    })
}
```
