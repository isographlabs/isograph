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

Upstream projects entity data by name in `isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:50-58`. In i2 the host validates one literal with `HostLanguage::literal_errors` in `crates/isograph_compiler/src/iso_literals.rs:73-85`. A request for an alias checks only the first literal of the named declaration and the first definitions of the names it uses. A host error on a later duplicate or on another declaration in the file does not suppress the alias. For example, a missing export of `entity Clock` prevents an alias for both `Clock` and `struct Watch(Clock)`. The iso shapes of both remain available. A record's declared keys, including `kind`, all follow the same rule.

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

Upstream looks up a named entity in a memoized map at `../isograph/crates/isograph_schema/src/new_data_model/data_model_access.rs:51–58`. In i2 the compiler checks the dependencies of a single declaration on demand. Before, generating an alias asked for both host validity and iso validity.

```rust
// from crates/typescript_artifacts/src/types_artifact.rs
entity_host_validity(db, client, name).as_ref().ok()?;
let entity = entity_shape(db, client, name).ok()?;
```

After, the compiler exports `entity_host_shape`. The alias generator borrows the same local shape after checking host validity, which also checks iso validity for every reachable name. The generated file stays identical.

```rust
// from crates/isograph_compiler/src/declaration.rs
pub fn entity_host_shape<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
) -> Result<&NamedEntity, NameProblem> {
    entity_host_validity(db, client, name).dereference()?;
    local_shape(db, client, name)
}
```

The dependency walk gets each local shape with a callback. The host callback checks `literal_host_validity` first. Its per-name memo avoids repeating the host check when several aliases need a common dependency. The iso validity and declaration diagnostic callbacks read the local shape alone. The walk reports an invalid dependency as `InvalidDeclaration` of the requested name.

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
// from crates/typescript_artifacts/src/iso_type_alias.rs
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
// from crates/typescript_artifacts/src/iso_type_alias.rs
pub(crate) fn form(name: EntityName) -> TypeScriptForm;
```

```rust
// from crates/typescript_artifacts/src/types_artifact.rs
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
            let entity = entity_host_shape(db, client, name).ok()?;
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

## Step 17. Generic declarations

Upstream parses nested types at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:794-854` and represents a named or list annotation in `isograph/crates/isograph_lang_types/src/declarations/isograph_type_annotation_declaration.rs:26-30`. The i2 mental model at `docs-website/docs/design-docs/mental-model.md:150-203` makes any declared name applicable to its ordered type arguments. A type parameter in scope refers to the parameter before the global lookup. This section supersedes the type resolver signatures in `iso-types.md` for steps 17 and 19.

Before, the first definition of `struct Page<T> { items: Array<T> }` has a valid head and an unsupported parameter list. The file check reports the list and skips the body. The local shape rejects a declaration with a parameter list. A written argument list produces the other interim error. The header lookup checks names inline and accepts no malformed parameter list.

```rust
// from crates/isograph_compiler/src/validation.rs
IsoSyntax::DeclarationTypeParameters
IsoSyntax::DeclarationTypeArguments
```

After, the compiler removes those two interim variants. For `Page` it constructs one ordered type parameter and a record with one key whose type is the application of `Array` to that parameter. An alias reader receives this shape through the existing `entity_shape` query. The dependency walk includes the outer name and each entity in a nested argument, and skips parameters. It does not substitute arguments or expand a named type's body.

```rust
// from crates/isograph_compiler/src/validation.rs
#[error("The type parameter `{0}` takes no type arguments.")]
TypeParameterArguments(TypeParameterName),
#[error("The type parameter `{0}` has the name of a type, so the name would refer to two types.")]
ShadowingTypeParameter(TypeParameterName),
#[error("The type parameter `{0}` is declared more than once.")]
DuplicateTypeParameter(TypeParameterName),
```

`named_type_head` and `resolved_declaration` use the same checked scope. `declaration_errors` also needs the first parsed occurrence of each parameter when another slot failed. The ordered set supplies both the duplicate check and the parameter order for `NamedEntity`. An entity lookup checks the first occurrence of each distinct parameter for shadowing. For `struct Box<String, String>(String)` the first name shadows the built-in entity, the second is a duplicate and the payload resolves to the parameter. A parse error in the half-open list span invalidates the header. A body error leaves the header intact.

```rust
// from crates/isograph_compiler/src/declaration.rs
pub(crate) fn resolved_type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    parse_errors: &[WithSpan<ParseError>],
) -> Result<IndexSet<TypeParameterName>, NameProblem>;

fn type_parameters<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    report: impl FnMut(WithSpan<ValidationError>),
) -> IndexSet<TypeParameterName>;

fn push_type_dependencies(ty: &IsoType, pending: &mut Vec<EntityName>);
```

The file diagnostic walk replaces the `DeclarationItem` callback with per-annotation resolution. The existing item validation function receives the parsed literal's errors after the item. `declaration_errors` checks parameters and visits the parsed members of each body. The wrapper check still reports a count only when all outer slots parsed without surplus text. A parse error within an annotation suppresses that annotation's semantic checks. Independent annotations still resolve. The half-open span includes dropped commas. The compiler does not store the error list in any new memo result.

```rust
// from crates/isograph_compiler/src/validation.rs
fn item_validation_errors<'a, TProfile: CompilationProfile>(
    db: &'a IsographDb<TProfile>,
    client: ClientId,
    site: LiteralSite,
    item: &'a IsoLiteralItem,
    parse_errors: &'a [WithSpan<ParseError>],
) -> impl Iterator<Item = WithLiteralSpan<ValidationError>> + 'a;
```

```rust
// from crates/isograph_compiler/src/declaration.rs
pub(crate) fn declaration_errors<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &EntityDeclaration,
    parse_errors: &[WithSpan<ParseError>],
) -> Vec<WithSpan<ValidationError>>;

fn check_wrapper(
    wrapped: &WrappedType,
    location: Span,
    check: &mut impl FnMut(&WithSpan<TypeAnnotation>, &mut Vec<WithSpan<ValidationError>>),
    errors: &mut Vec<WithSpan<ValidationError>>,
);

pub(crate) fn annotation_is_unparsed(
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
) -> Option<()>;

fn parse_error_in(span: Span, parse_errors: &[WithSpan<ParseError>]) -> Option<()>;
```

### Type resolution errors

`resolve_type_with` and `resolve_type_arguments` return a failure category to readers that need a type. The `report` callback receives each semantic error at its source span. The parameter reader can distinguish a failed parse from an invalid type even when it discards the detailed diagnostics.

```rust
// from crates/isograph_compiler/src/declaration.rs
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub(crate) enum TypeResolutionError {
    #[error("The type did not parse.")]
    Unparsed,
    #[error("The type has an error.")]
    Invalid,
}
```

`resolve_type_arguments` visits the slots in source order. A failed slot or a slot with trailing tokens contributes `Unparsed`. A name or arity error contributes `Invalid`. The fold continues after each failure so it reports errors in later arguments. If the resolver encounters both categories, `Invalid` takes precedence regardless of order. The same rule applies when the outer name is invalid and a nested slot fails to parse. Only a fully resolved argument list yields a vector.

`resolve_type_with` replaces the bare `resolve_type` in step 15. The same resolver accepts a dependency check and an error reporter. Local shape resolution checks only the named head and passes an empty diagnostic callback. The closure passed to `resolve_body` converts the result with `.ok()` because either failure invalidates the declaration. File validation reads the validity of a dependency without visiting the declaration being diagnosed, caching the answer for repeated uses. In parameter validation the dependency check reads `entity_validity`. These callbacks keep the resolution independent of whether a reader needs located errors or only failure. A parsed annotation with an invalid name and a missing argument type reports both problems at their own names. A type parameter with arguments reports the error at the entire annotation. When the name and arguments resolve, `EntityHead::apply` reports the wrong argument count at the annotation. A malformed declaration header cannot create a resolved head. For an invalid header with a nonempty list, a diagnostic can still count all written slots, including duplicates and failed slots.

```rust
// from crates/isograph_compiler/src/declaration.rs
pub(crate) fn resolve_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    check: &mut impl FnMut(EntityName) -> Result<(), NameProblem>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<IsoType, TypeResolutionError>;

fn resolve_type_arguments(
    arguments: &TypeArgumentList,
    resolve: impl FnMut(&WithSpan<TypeAnnotation>) -> Result<IsoType, TypeResolutionError>,
) -> Result<Vec<IsoType>, TypeResolutionError>;

fn invalid_header_count<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    name: EntityName,
    passed: usize,
) -> Option<TypeArgumentCountError>;
```

The two existing LSP diagnostic fixtures for unsupported declaration lists now check the unresolved nested argument names and the valid use of a declared parameter.

### Diagnostics for intact arguments of a malformed application

Upstream propagates a failed child parse at `isograph/crates/isograph_lang_parser/src/parse_iso_literal.rs:833`. The i2 parser retains separate argument slots in `crates/isograph_parser/src/types.rs:229`. In `struct Example(Result<Missing, 5>)`, the editor reports both the unknown `Missing` and the unexpected `5`. The malformed application supplies no resolved type or argument count diagnostic. A dropped comma also invalidates the containing application.

Before, the check in `declaration_errors` skips all the arguments if any one fails.

```rust
// from crates/isograph_compiler/src/declaration.rs
        if annotation_is_unparsed(annotation, parse_errors).is_none() {
            resolve_type_with(
                db,
                client,
                parameters.as_slice(),
                annotation,
                &mut check,
                &mut |error| errors.push(error),
            );
        }
```

After, `check_parsed_annotations` invokes the resolver once per intact subtree, in source order and in the enclosing scope. For an application with a parse error, the walk descends through each parsed slot without surplus tokens. Failed slots and slots with surplus tokens supply no type. The existing resolver handles all descendants of a clean annotation. The same walk applies to wrappers, record members and enum payloads.

```rust
// from crates/isograph_compiler/src/declaration.rs
        check_parsed_annotations(annotation, parse_errors, &mut |parsed| {
            let _ = resolve_type_with(
                db,
                client,
                parameters.as_slice(),
                parsed,
                &mut check,
                &mut |error| errors.push(error),
            );
        });

fn check_parsed_annotations(
    annotation: &WithSpan<TypeAnnotation>,
    parse_errors: &[WithSpan<ParseError>],
    check: &mut impl FnMut(&WithSpan<TypeAnnotation>),
) {
    if annotation_is_unparsed(annotation, parse_errors).is_none() {
        check(annotation);
        return;
    }
    let Some(Ok(arguments)) = annotation.item.arguments.as_ref() else {
        return;
    };
    arguments
        .item
        .0
        .iter()
        .filter_map(|slot| slot.item.as_ref().ok())
        .filter(|slot| slot.extra.is_none())
        .for_each(|slot| check_parsed_annotations(slot.item.reference(), parse_errors, check));
}
```
