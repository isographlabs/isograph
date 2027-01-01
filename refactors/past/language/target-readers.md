# Field targets and their readers

This amendment specifies [step 21](iso-types-integration.md#pr-21-the-type-after-to-is-an-iso-type) after [parameter resolution](iso-parameter-readers.md) and [field lookup with a missing parent](../lsp-narrow-reads.md#field-lookup-with-a-missing-parent-declaration). The i2 references use `191d830b4`.

Upstream keeps a fallible target beside the name and arguments in `isograph/crates/isograph_schema/src/new_data_model/data_model_items.rs:82-94`. It looks up the target in `isograph/crates/isograph_schema/src/process_client_field_declaration.rs:91-126`. i2 accepts a complete application after `to`. A field has no type parameters in scope yet. `field Root.first to Page<Number>` has the target `Page<Number>`. The compiler uses the outer name `Page` to look up selections until the parent matching change in step 38. The record type in the TypeScript overload retains the argument. The execution plan and the runtime keep their current keys and values, as described in `docs-website/docs/design-docs/mental-model.md:150-203,241-260`.

## Read the role independently

Upstream resolves a parent before field lookup at `isograph/crates/isograph_lsp/src/goto_definition.rs:76-84` and `completion.rs:50-57`. In i2 the editor can find `Ghost.item` before the user declares `Ghost`. `Selectable.kind` and the `selectable_kind` memo therefore keep a syntax projection. This supersedes the single resolved `SelectableKind` in the overview. Reading a field definition, the semantic token for a selection or the role of a field in a return type must never validate an entity graph.

```rust
// from crates/isograph_compiler/src/schema.rs, before
pub enum SelectableKind {
    Opaque,
    To(Result<EntityName, TargetTypeError>),
}
```

```rust
// from crates/isograph_compiler/src/schema.rs, after
pub enum SelectableKind {
    Opaque,
    To(Option<EntityName>),
}

pub fn selectable_kind_of_declaration(
    declaration: &SelectableDeclaration,
) -> SelectableKind
```

`Opaque` means no clause. `To(None)` means the clause has no parsed name. `To(Some(name))` gives the written outer name even when the application is incomplete. A user who has typed `to Page<` can still navigate to fields declared on `Page`. The token and lookup readers keep their original signatures. Only the compiler reader needs the error slice to reject an incomplete application.

`selectable_target` converts a missing annotation into the existing parse diagnostic. The reference walk follows the same written target as definition and completion. The existing recursive walk of annotation names continues to visit each argument independently. A semantic token for a field written with `to` retains its role even when the name is absent.

```rust
// from crates/isograph_compiler/src/references.rs, before
selection_set_target(db, client, key.entity, key.selectable)
    .iter()
```

```rust
// from crates/isograph_compiler/src/references.rs, after
selectable_kind(db, client, key.entity, key.selectable)
    .iter()
    .filter_map(|kind| kind.target_entity())
```

The TypeScript output type needs the directive and the role. `output_type_module` currently requests `declared_field`, which checks the target. It will use the existing `field_directive_set` memo directly and switch on the syntax memo. The entrypoint and parameter readers already use the syntax memo for a selection without children. This narrow output reader can ship separately.

```rust
// from crates/typescript_artifacts/src/output_type.rs, before
let declared = declared_field(db, client, field.entity, field.selectable).clone_err()?;
```

```rust
// from crates/typescript_artifacts/src/output_type.rs, after
let kind = selectable_kind(db, client, field.entity, field.selectable).clone_err()?;
let directives = field_directive_set(db, client, EntityNameAndSelectableName {
    parent_entity_name: field.entity,
    selectable_name: field.selectable,
}).clone_err()?;
```

## Constrain resolution in an empty scope

In `crates/isograph_compiler/src/declaration.rs:401-480`, `resolve_type` receives an empty parameter set at every call. The declared parameter type remains an `IsoType`, which can be compared with a nested argument. A target needs its outer name. The empty scope gives a stronger result than the resolver used inside a generic declaration.

```rust
// from crates/isograph_compiler/src/declaration.rs, before
pub(crate) fn resolve_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<IsoType, TypeResolutionError>;
```

```rust
// from crates/isograph_compiler/src/declaration.rs, after
pub(crate) fn resolve_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    annotation: &WithSpan<TypeAnnotation>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<EntityType, TypeResolutionError>;

fn resolve_entity_type_with<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    type_parameters: &Slice<TypeParameterName>,
    annotation: &WithSpan<TypeAnnotation>,
    check: &mut impl FnMut(EntityName) -> Result<(), NameProblem>,
    report: &mut impl FnMut(WithSpan<ValidationError>),
) -> Result<EntityType, TypeResolutionError>;
```

The extraction moves the name and argument reads and the block starting at `let head = named_type_head` from `resolve_type_with` into `resolve_entity_type_with`. The scoped resolver handles a parameter locally. For an entity it calls the extracted function and wraps the result in `IsoType::Entity`. The empty-scope wrapper passes `Slice::new()` and the full validity lookup directly to the extracted function. The parameter reader wraps a successful result in `IsoType::Entity`. Both resolvers preserve [the two type resolution errors](resolved-entity-shapes.md#type-resolution-errors). The parameter and target readers map each failure to the corresponding variant of `ParameterTypeError` and `TargetTypeError` respectively. The diagnostic walk keeps the errors with their source locations.

## Resolve an application on demand

The declaration reader currently rejects every argument list. The new reader borrows the first field and its errors using `field_literal`, as `field_argument_definitions` does at `crates/isograph_compiler/src/field_declaration.rs:197-220`. The memo owns only the resolved application or a diagnostic. A valid field without a clause returns `Ok(None)`. Unknown fields retain the field lookup diagnostic. A written target cannot resolve to a type parameter. The outer type is an `EntityType`, whose arguments are `IsoType`s.

```rust
// from crates/isograph_compiler/src/schema.rs, before
Some(Ok(_)) => TargetTypeError::TypeArguments.wrap_err(),
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum TargetTypeError {
    #[error("The type after `to` did not parse.")]
    Unparsed,
    #[error("The type after `to` has an error.")]
    Invalid,
}

pub fn target_type<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    declaration: &SelectableDeclaration,
    errors: &[WithSpan<ParseError>],
) -> Result<Option<EntityType>, TargetTypeError>

#[memo]
pub fn field_target<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    entity: EntityName,
    selectable: SelectableName,
) -> DiagnosticResult<Option<EntityType>>
```

Both the local document reader and the project memo use `target_type`. The reader rejects an unparsed clause or an annotation with an error in its span. It uses `resolve_type` in the same empty scope as a parameter. `selection_set_target` reads the full memo and returns the outer name or the existing error for a field without a target. `declared_field` reads the same memo and projects a valid application to `DeclaredFieldTarget::To(target.name())`. The plan can still distinguish a valid opaque field from failure.

```rust
// from crates/isograph_compiler/src/execution_plan.rs, before
SelectableKind::To(target) => DeclaredFieldTarget::To(target?),
```

```rust
// from crates/isograph_compiler/src/execution_plan.rs, after
let target = match field_target(db, client, entity, selectable).clone_err()? {
    None => DeclaredFieldTarget::Opaque,
    Some(target) => DeclaredFieldTarget::To(target.name()),
};
```

For file diagnostics, `field_header_check` visits the annotation in each occurrence, including duplicate fields. `check_parsed_annotations` preserves diagnostics in intact arguments when a sibling fails. An unknown name reports at the name. An arity mismatch reports at the application. This replaces the target checks in `struct_or_enum_reference_errors` and `pointer_target_error`, and removes `IsoSyntax::TargetTypeArguments`. The field and entrypoint parent checks remain. `validate_selection` looks up the role by key instead of copying the entire field. A nested set on an opaque field has its own diagnostic. A nested set under a failed application stops there. The declaration reports the target problem. Independent name, argument and directive errors remain.

```rust
// from crates/isograph_compiler/src/field_declaration.rs, before
.for_each(|slot| {
    check_parsed_annotations(slot.item.item.type_.reference(), errors, &mut |parsed| {
```

```rust
// from crates/isograph_compiler/src/field_declaration.rs, after
.map(|slot| slot.item.item.type_.reference())
.chain(declaration.target_type.iter().flatten())
.for_each(|annotation| {
    check_parsed_annotations(annotation, errors, &mut |parsed| {
```

## Show the resolved type

Upstream resolves the selected item for hover at `isograph/crates/isograph_lsp/src/hover.rs:72-78`. Hover and completion fall back to the written outer name when the target cannot resolve. A bare `to` has no name to display. The field name and description remain available in both cases. For a resolved target hover shows `field **Root.first**: **Page<Number>**` and completion shows `Page<Number>` in the detail. In a Markdown or out-of-glob buffer the field declaration comes from the current document and its target names resolve in the project. A project field uses the first visible declaration. Completion asks only for the fields left after filtering siblings.

```rust
// from crates/isograph_lsp/src/hover.rs, before
selectable.target_entity(),
```

```rust
// from crates/isograph_lsp/src/hover.rs, after
fn entity_or_selectable_hover_markdown<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    item: &EntityOrSelectable,
) -> String

fn selectable_hover_markdown(
    parent: EntityName,
    name: SelectableName,
    target: Option<String>,
    description: Option<DescriptionValue>,
) -> String

pub(crate) fn target_detail<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selectable: &Selectable,
) -> Option<String>
```

```rust
// from crates/isograph_lsp/src/completion.rs, before
detail: selectable.target_entity().map(|target| target.to_string()),
```

```rust
// from crates/isograph_lsp/src/completion.rs, after
fn completion_item<TProfile: CompilationProfile>(
    db: &IsographDb<TProfile>,
    client: ClientId,
    selectable: &Selectable,
) -> lsp_types::CompletionItem
```

## Generate the record type

Upstream recursively converts annotations in `isograph/crates/artifact_content/src/format_parameter_type.rs:5-40`. i2 uses the same conversion as a parameter tuple. The entity arm of `typescript_type` becomes `typescript_entity_type` with the same alias callback. The overload uses the resolved target from `field_target` while the plan keeps its projection. A target of `Page<Number>` yields `IdentityWithInputTo<Root__first__param, Page<number>>`. A target of `Number` yields `number`. A named alias comes from `./types` after host validity succeeds.

```rust
// from crates/typescript_artifacts/src/iso.rs, before
DeclaredFieldTarget::To(name) => {
    imports.bare_entity_type(db, client, name)?.wrap_some()
}
```

```rust
// from crates/typescript_artifacts/src/iso_type_alias.rs, after
pub(crate) fn typescript_entity_type(
    entity: &EntityType,
    alias: &mut impl FnMut(EntityName) -> Result<Identifier, IdentifierError>,
) -> Result<TypeScriptType, IdentifierError>
```

```rust
// from crates/typescript_artifacts/src/imports.rs, after
pub(crate) fn iso_type(
    &mut self,
    target: &EntityType,
    bindings: &BTreeSet<Identifier>,
) -> Result<TypeScriptType, IdentifierError>

pub(crate) fn iso_type_alias(
    &mut self,
    entity: EntityName,
    conflict: impl FnOnce(Identifier) -> Option<()>,
) -> Result<Identifier, IdentifierError>

pub(crate) fn runtime_type_identifier(
    &mut self,
    name: RuntimeTypeName,
) -> Result<Identifier, IdentifierError>
```

Each parameter tuple checks its declared alias. In `iso.ts`, `T`, `iso` and the actual imported bindings are in scope. A conflicting alias receives a `$` prefix. The existing `type_identifier` rules still handle TypeScript operators. A suffix by itself cannot force a rename. In particular, `Root__first__param` conflicts only when the module imports that parameter type. The generator records the normal imports in the existing field, entity and entrypoint walks. It resolves alias names after these walks, before sorting the overloads. This makes collision handling independent of declaration order. The generator retains the existing canonical ordering of imports.

```rust
// from crates/typescript_artifacts/src/iso.rs, after
struct FieldOverload<'a> {
    key: SelectableKey,
    identity: Identifier,
    param: TypeScriptType,
    target: Option<&'a EntityType>,
    checked: Option<(Identifier, Vec<TypeScriptType>)>,
}

fn field_overload<'a>(
    key: SelectableKey,
    directive_set: SelectableDeclarationDirectiveSet,
    target: Option<&'a EntityType>,
    mismatches: Vec<TypeScriptType>,
    imports: &mut ModuleImports,
) -> Result<FieldOverload<'a>, IdentifierError>

impl FieldOverload<'_> {
    fn finish(
        self,
        imports: &mut ModuleImports,
        bindings: &BTreeSet<Identifier>,
    ) -> Result<Overload, IdentifierError>
}
```

`field_overload` registers the identity, parameter type and the optional argument check. `finish` builds the return type with the final local names. The module computes the occupied names from the active imports, including `MatchesWhitespaceAndString` when a field signature needs it.

```rust
// from crates/typescript_artifacts/src/imports.rs, after
pub(crate) fn local_bindings<TProfile: CompilationProfile>(
    &self,
    db: &IsographDb<TProfile>,
    client: ClientId,
    importer: &ArtifactPath,
) -> DiagnosticResult<BTreeSet<Identifier>>
where
    TProfile::HostLanguage: HostLanguage<LiteralContext = TypeScriptLiteralContext>
```

## Opaque targets and TypeScript inference

Upstream matches literals with a type parameter `T` in `isograph/crates/artifact_content/src/iso_overload_file.rs:45-47,100-102`. i2 also allows a user-defined generic backing type. In the example below, TypeScript needs the inferred type of `Handle` to check the return type of a field overload while it is resolving the overloads of `iso` for the declaration of `Handle`. TypeScript 5.6.3 reports TS2456 and TS7022 for a direct target and for a target with the application inside another type's arguments.

```ts
// from src/root.ts
export const Handle = iso(`entity Handle<T>`)<<T>() => { readonly value: T }>();
export const first = iso(`field Root.first to Handle<Number>`)(() => applyDirectly(1, { value: 1 }));
```

The generated alias remains `type Handle<T> = ReturnType<typeof Handle__entity<T>>`. The overload defers instantiation until its literal type parameter has been inferred. The check type `never` is assignable to every type, including `never`. The conditional does not distribute over the literal type. TypeScript checks the actual backing type for the selected overload and reports an error if the returned record has the wrong type.

```ts
// generated by crates/typescript_artifacts/src/iso.rs, before
IdentityWithInputTo<Root__first__param, Handle<number>>
```

```ts
// generated by crates/typescript_artifacts/src/iso.rs, after
IdentityWithInputTo<Root__first__param, never extends T ? Handle<number> : never>
```

`iso_module` shares the existing `declared_entity_names` map with `FieldOverload::finish`. A bare opaque type also requires the inferred export. The presidents demo reproduces TS2456 and TS7022 on `Name` and `President` once the backing type of `President` uses the generated alias `Term`. A struct or enum name alone refers to a structural alias. Only a target with an `entity` in its explicit type tree needs the conditional. `opaque_application` answers this question using the outer keyword and the same question on each argument. It returns `Some(())` on the first match.

```rust
// from crates/typescript_artifacts/src/iso.rs, after
impl FieldOverload<'_> {
    fn finish(
        self,
        imports: &mut ModuleImports,
        bindings: &BTreeSet<Identifier>,
        entities: &BTreeMap<EntityName, EntityKeyword>,
    ) -> Result<Overload, IdentifierError>
}

fn opaque_application(
    target: &EntityType,
    entities: &BTreeMap<EntityName, EntityKeyword>,
) -> Option<()>
```

The module representation gains a conditional type. Its four operands correspond to the four operands of SWC's `TsConditionalType`. The box breaks recursion, as for `IndexedAccess`. The existing `ts_type` walk converts each child.

```rust
// from crates/typescript_artifacts/src/module.rs, before
Function(Box<FunctionType>),
```

```rust
// from crates/typescript_artifacts/src/module.rs, after
Function(Box<FunctionType>),
Conditional(Box<ConditionalType>),

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ConditionalType {
    pub check: TypeScriptType,
    pub extends: TypeScriptType,
    pub true_type: TypeScriptType,
    pub false_type: TypeScriptType,
}
```
