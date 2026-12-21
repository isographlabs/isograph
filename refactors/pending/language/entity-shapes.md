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
