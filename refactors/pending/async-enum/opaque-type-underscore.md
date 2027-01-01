# `_` is the opaque type in the declared type of a field

This PR adds `_` to the types of iso. A field writes `_` in the type after `to` for the part of its value whose type only TypeScript knows, as in `to Async<Result<_>>`, and a field without `to` has the type `_`. It is PR 1 of [declared-type-of-a-field.md](./declared-type-of-a-field.md), which has the rules for `_`, and the first PR of the series that builds [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md). `Cell<T>` is PR 2 of that doc and no part of this PR. This PR depends on the `=>` of a field declaration (PR #2510, [field-declaration-arrow.md](../../past/async-enum/field-declaration-arrow.md)), which is built. It changes the iso syntax, so the owner approves it. It changes no behavior of an existing declaration, because the value of a field without `to` is passed on as its function returned it today. Nothing in this doc is built, and nothing has run. The generated TypeScript in it is derived from reading the code.

## The code today

- `_` is an identifier ([token_kind.rs](../../../crates/isograph_parser/src/token_kind.rs#L44-L45)), and a written type is a name with optional type arguments ([types.rs](../../../crates/isograph_parser/src/types.rs#L17-L26)). `to _` therefore parses as an entity with the name `_`, which the compiler reports as not defined ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L468-L495)). A `match` has `_` as its wildcard arm ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L353-L360)).
- A type of the compiler is an entity applied to type arguments, or a type parameter ([iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L10-L23)).
- A field without `to` has no type. `field_type` and `field_target` return `None` for it ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L641-L680)), and `Field::target` of a plugin is `None` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L551-L554)). Its kind is `SelectableKind::Opaque` ([schema.rs](../../../crates/isograph_compiler/src/schema.rs#L46-L49)).
- A selection of such a field is `SelectedTarget::Opaque` ([field_declaration.rs](../../../crates/isograph_compiler/src/field_declaration.rs#L776-L782)). Its step has no nested plan and the kind `ConstructOpaqueField` ([generated_plan.rs](../../../crates/typescript_artifacts/src/generated_plan.rs#L435-L440)), and the executor appends what the function returned ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L373-L375)). A selection set or a `match` on it is the error "Field `Root.plain` has no target to select into." ([opaque_selection.rs](../../../crates/isograph_compiler/src/validation/opaque_selection.rs#L10-L12)).
- For a field without `to`, `iso` accepts a function with any return type ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs#L175-L191)), and the reader's type is an alias of that return type ([output_type.rs](../../../crates/typescript_artifacts/src/output_type.rs#L60-L66), [zoom/output_type.ts](../../../demos/presidents/src/__isograph/entities/President/fields/zoom/output_type.ts)).
- For a field with `to T`, the function returns a `ConstructedField<T>` ([iso.rs](../../../crates/typescript_artifacts/src/iso.rs#L192-L214)). TypeScript computes the reader's type from its `readerSelectionSet`, and the compiler passes the TypeScript type of the record to it ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L219-L224), [imports.rs](../../../crates/typescript_artifacts/src/imports.rs#L292-L303)).
- The formatter prints the tokens that the parser recorded ([format_iso_literal.rs](../../../crates/isograph_parser/src/format_iso_literal.rs#L126-L136)).

## The syntax

```text
field Pet.PetCard => { name, age }
field Pet.PetCard to _ => { name, age }
field President.Biography to Async<Result<_>>
```

- A type is a name, a name with type arguments, or `_`. `_` stands where a type stands in the type after `to`, alone or as a type argument at any depth. `_` takes no type arguments.
- A declaration without `to` has the type `_`. The first two lines declare the same field, and both are valid. The PR rewrites no declaration.
- Everything around a `_` is an iso type. In `Async<Result<_>>`, `Async` and `Result` are layers, and a `match`, a block and the executor act on them.
- No field is on the type `_`, also not a field on every type, such as `field<T> T.describe`.
- `_` is an error in every other place where a type is written. These places are the type of a parameter, the type of a key, a payload or a wrapper in an entity declaration, the parent of a field, and a type argument of a selection.

## The parser and the compiler

```rust
// crates/isograph_parser/src/types.rs. `TypeAnnotation::name` is a `WithSpan<TypeName>`.
pub enum TypeName { Entity(EntityNameWrapper), Opaque(OpaqueTypeName) }
pub struct OpaqueTypeName;

// crates/iso_types/src/iso_type.rs
pub enum IsoType { Entity(EntityType), Parameter(TypeParameterName), Opaque(OpaqueType) }
#[display("_")]
pub struct OpaqueType {
    parent: ParentKeyId,
    name: SelectableName,
    index: usize,
    arguments: Vec<IsoType>,
}
impl OpaqueType {
    pub fn declared(parent: &IsoType, name: SelectableName, index: usize, type_parameters: &Slice<TypeParameterName>) -> Self;
}

// crates/isograph_compiler/src/selectable_definition.rs. Both are memos.
pub fn field_type<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> DiagnosticResult<IsoType>;
pub fn field_writes_to<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> DiagnosticResult<bool>;
```

- `TypeName` follows `ArmPattern`, which has `Wildcard` next to the name of a variant ([selections.rs](../../../crates/isograph_parser/src/selections.rs#L225-L234)). The parser records `_` as a `Type` token, so the formatter prints it as it prints a name.
- An `OpaqueType` is one `_` of one field. `parent` and `name` are the field, `index` counts the `_` of its type in written order, and `arguments` has one type for each type parameter of the field, as an `EntityType` has. Two fields never have the same `_`. A `_` can reach the type of another selection, for example through `node` of `struct Edge<T> { node: T }` below a field with `to Edge<_>`, and it is still the `_` of its field there.
- `field_type` returns the `_` of the field for a declaration without `to`, and no `Option`. `field_target` returns `None` if the type of the field is `_`, so every reader of `field_target` treats `to _` and no `to` alike. `selectable_kind` returns `SelectableKind::Opaque` for both.
- `SelectableDefinition::target` and `Field::target` of a plugin stay an `Option`, and `None` is a declaration without `to`. `field_writes_to` gives this one fact to the error message. A plugin writes a `_` inside layers with `OpaqueType::declared`.
- `substitute` replaces the type parameters in `arguments`. `check_type` accepts an `OpaqueType`. `match_parent` matches no parent of a field with a record of the type `_`.

## What TypeScript gets

`typescript_artifacts` writes one alias for each `_` into the `output_type` file of the field. `ModuleImports::iso_type` writes a reference to this alias, with the type arguments, wherever a type contains the `_`.

- For a field whose type is `_`, the alias is today's `President__zoom__output_type`, which is `ReturnType<typeof resolver>`, or the first item of the pair with `@disposable`. `iso` accepts any return type. No generated file of such a field changes.
- For a `_` inside layers, the alias is a conditional type with `infer` at the place of the `_`. It reads the record type of the `ConstructedField` that the function returns. `iso` accepts a function that returns a `ConstructedField<Async<Result<unknown>>>`, with `unknown` at the place of the `_`. A second `_` of the same type gets the alias `President__Biography__opaque_1`.

```ts
// __isograph/entities/President/fields/Biography/output_type.ts
export type President__Biography__opaque =
  Parameters<
    Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]
  >[0] extends Async<Result<infer TOpaque>>
    ? TOpaque
    : never;
```

## The plan and the executor

- No type of the run time changes. A selection of a field whose type is `_` has a `ConstructOpaqueField` step, or `ConstructDisposableOpaqueField` with `@disposable`, as today. The function returns the value as it is, and the reader gets it.
- A selection of a field with `to Async<Result<_>>` has a `ConstructField` step with a nested plan, as every field with `to` has today. Without braces, the nested plan is `wholeRecord`.
- The executor does not change. It passes a `_` on as the function returned it, today and after PR 3 of the parent doc.

## The errors and hover

```text
zoom { level }  or  match zoom { … }, with `field President.zoom`
  Field `President.zoom` declares no `to`, so its type is `_`. Nothing can be selected on a `_`.
the same, with `field President.zoom to _`
  Field `President.zoom` has type `_`. Nothing can be selected on a `_`.
match Biography { Pending => {}, Ready => match { Err => {}, Ok => { name } } }
  The payload of `Ok` has type `_`. Nothing can be selected on a `_`.
field Root.hear(voice: _)
  `_` can only stand in the type after `to` of a field.
field President.Biography to Async<Result<_<String>>>
  Wrong number of type arguments: `_` takes 0, and this type passes 1.
```

- The first two take the place of "Field `Root.plain` has no target to select into.", at the same span and with the same quick fix that removes the selection set.
- The third is at each selection in braces on a `_`, and at a `match` on a `_`. An arm has braces by its syntax. `Ok => {}` is no error and gives `{}`, so the value of a `_` reaches a reader only through a selection without braces.
- The fourth is at the `_`. The last has the form of the error for every entity ([iso_type.rs](../../../crates/iso_types/src/iso_type.rs#L31-L34)).
- Hover on a `_` shows the line `opaque type **_**` and the paragraph "Isograph does not act on a value of this type. TypeScript takes its type from the function of `President.Biography`.", in the form of the hover on an entity ([hover.rs](../../../crates/isograph_lsp/src/hover.rs#L579-L586)). Hover on a selection shows ` to Async<Result<_>>` as it shows every declared type, and no `to` for a field whose type is `_`.

## The example

The PR adds one field with layers around a `_` to `demos/presidents`. Its function loads the code of a component, and it uses `loaded` and `latestRecord` of the demo ([latestRecord.ts](../../../demos/presidents/src/data-layer/latestRecord.ts)).

```tsx
export const Biography = iso(`
  field President.Biography to Async<Result<_>>
`)(() => {
  const panel = import('./BiographyPanel').then(
    (module) => module.BiographyPanel,
  );
  return latestRecord(loaded(wrapPromise(panel)));
});

export const BiographySection = iso(`
  field President.BiographySection => {
    Biography
  }
`)(({ data }) => …);
```

```ts
// President.Biography          Async<Result<_>>, and its `_` is typeof BiographyPanel
// President.BiographySection   _, and its `_` is the component
data: ReadonlyCell<{
  Biography: ReadonlyCell<Async<Result<typeof BiographyPanel>>>;
}>;

// with `=> Async* Result* { Biography }` of the later PRs
data: ReadonlyCell<Async<Result<{ Biography: typeof BiographyPanel }>>>;
```

- The compiler passes `Async<Result<President__Biography__opaque>>` to `President__Biography__read`, and `latestRecord` puts it into a `ReadonlyCell`. The component reads `kind` of the `Async` and of the `Result`, and renders the panel. The starred enums of the later PRs remove the two layers, and the `_` stays. `loaded` returns a cell, so PR 2 of the parent doc writes `to Cell<Async<Result<_>>>` for this field.
- `President.zoom` stays as it is ([fields.ts](../../../demos/presidents/src/data-layer/fields.ts#L33-L40)). Its type is `_`, and `ZoomControls` gets the `Cell` that the function returned and calls `set` on it ([ZoomablePortrait.tsx](../../../demos/presidents/src/application/components/ZoomablePortrait.tsx#L40-L56)).

## What follows

- No declaration in the tests, the fixtures, the demos, the plugins or the docs is rewritten, and no generated file of an existing field changes. The tests and fixtures that expect "has no target to select into" get the new message.
- A type and the pattern of an arm never stand in the same place, so `_` after `to` and the wildcard arm do not meet. The message "The payload of `_` is treated as a type parameter" is about that arm ([expected_enum.rs](../../../crates/isograph_compiler/src/validation/expected_enum.rs#L41-L42)).
- In the later PRs, the walk of a starred enum ends at a `_`, and no entry before a field is for a `_` or for something inside it. An entry before a field without a layer has the error of [enum-name-usage-validation.md](./enum-name-usage-validation.md). If the field declares no `to`, that error gets a second sentence: "Field `President.zoom` declares no `to`, so its type is `_`."
- `IsoType` is part of the API for plugins, so the PR updates `plugin-api.md`, `writing-a-plugin.md` and the comment of `Field::target`. It also updates the types in `mental-model.md`.
- This PR settles "No syntax declares a value opaque yet" and "No syntax declares the layers of a scalar client field yet" of the main doc. The first two items below are the items about `_` in "Not decided" of the parent doc, and this PR has to answer them.

## Not decided

- It is not decided whether `_` can stand in the type of a parameter, of a member of a struct and of the payload of a variant. As this doc stands, it is an error in each of them. For a parameter, TypeScript would take the type from the parameter of the function, and the compiler could not check an argument against it. A member or a payload has no function that gives the type. Its `_` would need a host type from the iso call of the entity, as an `entity` has.
- It is not decided what the formatter does with a written `to _`. As this doc stands, it prints `to _` as it is written and adds none to a declaration without `to`, which needs no change of the formatter. The other options are that it removes a written `to _`, or that it adds `to _` to every declaration without `to`. With the second, `isograph format` changes every declaration without `to`.
- It is not decided whether `_` can be a type argument of a struct or of an opaque entity, as in `to Edge<_>`, and whether a type can have more than one `_`. As this doc stands, both are accepted. If `_` stands only inside enums and `Array`, and once, `OpaqueType` needs no `index`.
- `AGENTS.md` says that a scalar client field has no `to`. After this PR, a field with `to Async<_>` has a `to`, and no selection set can be on its `_`. It is not decided whether the term covers it.
