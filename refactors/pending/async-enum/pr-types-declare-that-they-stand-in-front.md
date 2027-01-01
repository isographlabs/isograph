# An enum with `@unwrappable` can stand in front of a selection set

not behavior-preserving

An enum declares with the directive `@unwrappable`, which has no arguments, that it can stand in front of a selection set.

```iso
// crates/isograph_compiler/src/built_ins.iso, shown without the descriptions
enum Async<T> @readonly @unwrappable { Pending, Ready(T) }
enum Option<T> @readonly @unwrappable { None, Some(T) }
enum Result<T> @readonly @unwrappable { Err, Ok(T) }

// a .iso file of a project
enum Access<T> @unwrappable { Denied(String), Granted(T) }
```

```text
// Pet.chart: Access<String>. Pet.name: String.
=> Access* { chart, name }
=> Access(*granted) { *granted chart, name }

data: Access<{ chart: string; name: string }>

chart is Granted("Healthy")       data is { kind: 'Access.Granted', value: { chart: 'Healthy', name: 'Makayla' } }
chart is Denied("Ask the vet.")   data is { kind: 'Access.Denied', value: 'Ask the vet.' }
```

## What

### The rules for a declaration

The unwrapped variant is the one whose payload is the type parameter, such as `Granted`. The payload of the other variant has the same type in `Access<String>` and in `Access<{ … }>`, so a value of that variant becomes the value of the selection set without a change.

Each enum breaks one rule:

```iso
// Error at `@unwrappable`: Expected one type parameter, found 2.
enum Access<T, E> @unwrappable { Denied(String), Granted(T) }

// Error at `@unwrappable`: Expected two variants, found 3.
enum Access<T> @unwrappable { Denied, Expired, Granted(T) }

// Error at `@unwrappable`: Expected one variant with the payload `T`, found 0.
enum Access<T> @unwrappable { Denied, Granted(String) }

// Error at `Denied`: Expected a type without `T`, found `Option<T>`.
enum Access<T> @unwrappable { Denied(Option<T>), Granted(T) }
```

- A rule is checked only if the enum keeps the rules before it and its declaration has no other error, and only on text that parsed.
- The other variant can have any other payload, also an opaque entity, as in `Pending(Promise)`.
- An enum of a plugin gets the same errors at the plugin in the config, as in ``The plugin `test` gives the entity `Access` the variant `Denied`. Expected a type without `T`, found `Option<T>`.``

### A type in front without the directive

`=> Stay* { name }` gives ``Expected `Cell` or an enum with `@unwrappable`, found `Stay`.`` `Cell` stays in the code of the compiler. If the enum has no `@unwrappable` and one of its directives did not parse, the type in front gets no error, and its entries are not checked.

### The types and the signatures

```rust
// crates/isograph_compiler/src/plugin.rs, in the API for plugins
pub enum EntityBody {
    // `Opaque`, `Wrapper` and `Struct` stay.
    Enum(Enum), // was Enum(BTreeMap<VariantName, Variant>)
}
pub struct Enum { // new
    pub directive_set: EnumDirectiveSet,
    pub variants: BTreeMap<VariantName, Variant>,
}

// crates/isograph_compiler/src/directive_set.rs
pub enum EnumDirectiveSet { Unwrappable, None } // new, in the API for plugins
Directive::Unwrappable // new
pub(crate) fn enum_directive_set(declaration: &EntityDeclaration) -> DiagnosticResult<EnumDirectiveSet>; // new

// crates/isograph_compiler/src/entity_definition.rs
pub(crate) struct EntityDefinition { // was private, and its fields stay private
    in_front_of_selection_set: Result<InFrontOfSelectionSet, ()>, // was InFrontOfSelectionSet
    // The four other fields stay.
}
impl EntityDefinition {
    /// The first rule of `@unwrappable` that the enum breaks. Without a
    /// variant, the error is about the directive.
    pub(crate) fn unwrappable_error(&self) -> Option<(Option<VariantName>, String)>; // new
}
#[memo]
pub(crate) fn in_front_of_selection_set<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> Option<Result<InFrontOfSelectionSet, ()>>; // returned Option<InFrontOfSelectionSet>
// deleted: const ALLOWED_IN_FRONT_OF_SELECTION_SET

// crates/isograph_compiler/src/declaration.rs
pub(crate) fn unwrappable_error(declaration: &EntityDeclaration) -> Option<Diagnostic<LiteralSpan>>; // new
```

`definition_of_literal` and `definition_of_plugin_entity` derive `in_front_of_selection_set` of an enum from its `EnumDirectiveSet`. `item_validation_errors` asks for the `unwrappable_error` of a literal, and `plugin_entity_type_errors` for that of a plugin.

### From the declaration to the value

For `field Pet.PetChart => Access* { chart, name }`, `in_front_of_selection_set` returns `Allowed` for `Access`, and the step of `PetChart` has this `field`:

```ts
removeLayers(
  {
    typesInFront: ['Access.Granted'],
    selections: [
      {
        alias: 'chart' as SelectionName,
        layers: { kind: 'Removed', block: 0, index: 0, payload: null },
      },
      { alias: 'name' as SelectionName, layers: null },
    ],
  },
  Pet__PetChart__resolver,
);
```

`removeLayers` does not change. If `chart` is `{ kind: 'Access.Denied', value: 'Ask the vet.' }`, `removeLayers` returns this value as `data`.

## Why

The compiler has the names `Async`, `Result`, `Option` and `Cell` in a constant, so an enum of a project or of a plugin cannot stand in front of a selection set.

## Tests and demo

- The tests in `iso_type_tests/declarations.rs` have one enum for each message.
- A test in `generate_artifacts.rs` has an enum with `Pending(Promise)` and asserts the type of `data` and the plan. A test in `removeLayers.test.ts` asserts that `Access.Denied` is the value of the selection set, with its string.
- The case `plugin/enum-with-unwrappable` under `crates/isograph_cli/tests/fixtures` compiles `Access<T>` from a literal and from a plugin.
- In `demos/presidents`, the plugin defines `enum SillyMood<T> @unwrappable { Happy, Hungry(T) }`, and `MountRushmorePage` selects `hunger: SillyMood* { mood { wants } }`.

## Depends on

[pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) and [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md).
