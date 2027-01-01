# `_` is the opaque type in the declared type of a field

This PR adds `_` to the type after `to` of a field. A field writes `_` for the part of its value whose type only TypeScript knows, as in `to Async<Result<_>>`, and a field without `to` has the type `_`. It is PR 1 of [declared-type-of-a-field.md](../../pending/async-enum/declared-type-of-a-field.md), and the first PR of the series that builds [enum-layers-in-selection-sets.md](../../pending/async-enum/enum-layers-in-selection-sets.md). It changes the iso syntax. It changes no behavior of an existing declaration, because the value of a field without `to` is passed on as its function returns it.

## The syntax

```text
field Pet.PetCard => { name, age }
field Pet.PetCard to _ => { name, age }
field President.Biography to Async<Result<_>>
```

- `_` stands where a type stands in the type after `to`, alone or as a type argument of any type at any depth, as in `to Edge<_>`. A type can have more than one `_`. `_` takes no type arguments.
- A declaration without `to` has the type `_`. The first two lines declare the same field, and both are valid. The formatter prints a written `to _` as it is and adds none to a declaration without `to`.
- Everything around a `_` is an iso type. In `Async<Result<_>>`, `Async` and `Result` are layers, and a `match` and the executor act on them.
- No field is on the type `_`, also not a field on every type, such as `field<T> T.describe`.
- `_` is an error of the parser in every other place where a type is written. These places are the type of a parameter, the type of a key, a payload or a wrapper in an entity declaration, the parent of a field, and a type argument of a selection.

## The parser

```rust
// crates/isograph_parser/src/types.rs
pub struct TypeAnnotation<TName = EntityNameWrapper> {
    pub name: WithSpan<TName>,
    pub arguments: Option<Result<WithSpan<Box<TypeArgumentList<TName>>>, ()>>,
}
/// The type after `to` of a field, the only type that can contain a `_`.
pub type TargetType = TypeAnnotation<TypeName>;
pub enum TypeName { Entity(EntityNameWrapper), Opaque(OpaqueTypeName) }
pub struct OpaqueTypeName;
```

`SelectableDeclaration::target_type` holds a `TargetType`. Every other written type is a `TypeAnnotation`, whose name is an `EntityNameWrapper`, so it cannot hold a `_`. The parser records `_` as a `Type` token, and the formatter prints it as it prints a name.

## The types of the compiler

```rust
// crates/iso_types/src/iso_type.rs
pub enum IsoType { Entity(EntityType), Parameter(TypeParameterName) }
pub enum FieldType<TOpaque = OpaqueType> { Entity(EntityType<FieldType<TOpaque>>), Parameter(TypeParameterName), Opaque(TOpaque) }
pub struct EntityType<TArgument = IsoType> { name: EntityName, arguments: Vec<TArgument> }
impl<TOpaque> From<IsoType> for FieldType<TOpaque>;

pub struct OpaqueType {
    field: SelectableKey,
    index: usize,
    arguments: Vec<FieldType>,
}
impl FieldType<()> {
    pub fn of_field(self, field: SelectableKey, type_parameters: &Slice<TypeParameterName>) -> FieldType;
}

// crates/iso_types/src/selectable_key.rs
pub struct SelectableKey { parent: ParentKeyId, pub selectable: SelectableName }

// crates/isograph_compiler/src/plugin.rs
pub struct Field { pub target: Option<FieldType<()>>, /* and the other members */ }

// crates/isograph_compiler/src/selectable_definition.rs. Each is a memo.
pub fn field_type<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> DiagnosticResult<FieldType>;
pub fn field_target<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, field: SelectableKey) -> Option<DiagnosticResult<FieldType>>;
```

- `FieldType` is the type after `to`, and everything that can get a `_` from it: the type of a selection and of its record, and the types that a selection binds to type parameters. The type of a parameter, of a key and of a payload, and the parent of a field are an `IsoType`. `FieldType::from` takes an `IsoType`, and nothing converts a `FieldType` into an `IsoType`.
- A `FieldType<()>` is the type as a literal or a plugin declares it, and a `_` in it is `FieldType::Opaque(())`. `field_type` calls `of_field`, which gives each `_` its field, its index and the type parameters of the field. A `_` of a plugin has no place for these facts, so a plugin cannot state them wrongly.
- An `OpaqueType` is one `_` of one field. `index` counts the `_` of its type in written order, and `arguments` has one type for each type parameter of the field. Two fields never have the same `_`. A `_` can reach the type of another selection, for example through `node` of `struct Edge<T> { node: T }` below a field with `to Edge<_>`, and it is still the `_` of its field there.
- `field_type` returns the `_` of the field for a declaration without `to`. `field_target` returns `None` if the type of the field is `_`, so every reader of `field_target` treats `to _` and no `to` alike. `selectable_kind` returns `SelectableKind::Opaque` for both.
- `SelectableDefinition::target` and `Field::target` of a plugin are an `Option`, and `None` is a declaration without `to`. Only an error message distinguishes it from `to _`.
- `match_parent` takes the parent as an `IsoType` and the record as a `FieldType`. It matches no parent with a record of the type `_`. A type parameter inside a parent can be bound to a `_`, so `field<T> Edge<T>.node` is on an `Edge<_>`.

## What TypeScript gets

`typescript_artifacts` writes one alias for each `_` inside layers into the `output_type` file of the field. `ModuleImports::iso_type` writes a reference to this alias, with the type arguments, wherever a type contains the `_`.

For a field whose type is `_`, the alias is the `output_type` of the field, such as `President__zoom__output_type`. It is `ReturnType<typeof resolver>`, or the first item of the pair with `@disposable`. `iso` accepts any return type.

For a `_` inside layers, the alias is a conditional type with `infer` at the place of each `_`. It reads the record type of the `ConstructedField` that the function returns. The alias of the first `_` ends in `__opaque`, and the alias of the second one in `__opaque_1`.

```ts
// __isograph/entities/President/fields/Biography/output_type.ts
export type President__Biography__opaque =
  Parameters<
    Parameters<ReturnType<typeof resolver>['mergedSelectionSet']>[0]
  >[0] extends Async<Result<infer TOpaque>> ? TOpaque : never;
```

`iso` checks the layers of the function and accepts any type at a `_`:

```ts
// __isograph/iso.ts
export function iso<$T>(
  literal: $T & MatchesWhitespaceAndString<'field President.Biography', $T>,
): <F extends (input: President__Biography__param) => unknown>(
  field:
    & F
    & (F extends
      ((
        input: President__Biography__param,
      ) => ConstructedField<Async<Result<any>>>) ? unknown
      : (
        input: President__Biography__param,
      ) => ConstructedField<Async<Result<unknown>>>),
) => F;
```

- A function that returns a `ConstructedField<Async<Result<Panel>>>` is not assignable to one with `unknown` at the place of the `_`, because the `[nominal]` member of a generated type such as `Async` makes its type parameter invariant. The condition compares with `any` there. `any` is only in the condition, and the type that TypeScript expects from a function with other layers has `unknown`.
- The constraint of `F` has the parameter and no record type. If it had the record type with `any` at each `_`, the type at the `_` would become `any` without an error for some functions, such as `() => latestRecord(loaded(wrapPromise(import('./BiographyPanel').then((module) => module.BiographyPanel))))`.
- A function that returns `any` is accepted.

## The plan and the executor

- No type of the run time changes. A selection of a field whose type is `_` has a `ConstructOpaqueField` step, or `ConstructDisposableOpaqueField` with `@disposable`. The function returns the value as it is, and the reader gets it.
- A selection of a field with `to Async<Result<_>>` has a `ConstructField` step with a nested plan, as every field with a layer or a named type has. Without braces, the nested plan is `wholeRecord`.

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
withFallback(Option.Some(1)), on an `Edge<_>` and with `field<T> Edge<T>.withFallback(fallback: Option<T>)`
  The expected type is `_`. No value can be passed to a `_`.
```

- The first two have a quick fix that removes the selection set.
- The third is at each selection in braces on a `_`, and at a `match` on a `_`. An arm has braces by its syntax. `Ok => {}` is no error and gives `{}`, so the value of a `_` reaches a reader only through a selection without braces.
- The fourth is at the `_`.
- The last is at the value that stands where the type has the `_`. An undeclared variable there gets only the error for an undeclared variable. `withFallback(Option.None)` is valid.
- Hover on a `_` shows the line `opaque type **_**` and the paragraph "Isograph does not act on a value of this type. TypeScript takes its type from the function of `President.Biography`." Hover on a selection shows `: **Async<Result<_>>**` as it shows every declared type, and no type for a field whose type is `_`.

## The example

`demos/presidents` has one field with layers around a `_` ([BiographySection.tsx](../../../demos/presidents/src/application/components/BiographySection.tsx)). Its function loads the code of a component. `GalleryPage` shows the component. The field `SillyPet.birthday to Option<_>` of `isograph_test_plugin` shows the same for a plugin. Its function returns a `Date`, and `MountRushmorePage` selects it.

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
```

The compiler passes `Async<Result<President__Biography__opaque>>` to `President__Biography__read`, and `latestRecord` puts it into a `ReadonlyCell`. The component reads `kind` of the `Async` and of the `Result`, and renders the panel.

## What follows

- No declaration is rewritten, and the generated files of an existing field change only if it gets a new selection.
- A type and the pattern of an arm never stand in the same place, so `_` after `to` and the wildcard arm of a `match` do not meet.
- A scalar client field has `_` as its innermost type, and a linked client field has a named type there.
- `FieldType` is part of the API for plugins. A plugin writes a `_` as `FieldType::Opaque(())`, alone or inside layers.
