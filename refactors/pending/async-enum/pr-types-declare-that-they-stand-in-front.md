# An enum declares with `@unwrap` that it can stand in front of a selection set

not behavior-preserving

This PR is not built, and nothing in this file has run. It starts from the commits of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) and [pr-demos-use-blocks-everywhere.md](./pr-demos-use-blocks-everywhere.md), which are not built either. Its types and signatures are those of commit aebbebf2c7 on `i2`, which has `removeLayers`, and of the first of these files.

```iso
// crates/isograph_compiler/src/built_ins.iso, shown without the descriptions
enum Async<T> @readonly @unwrap("Ready", "Pending") { Pending, Ready(T) }
enum Option<T> @readonly @unwrap("Some", "None") { None, Some(T) }
enum Result<T> @readonly @unwrap("Ok", "Err") { Err, Ok(T) }

// a .iso file of a project
enum Access<T> @unwrap("Granted", "Denied") {
  Denied
  Expired
  Granted(T)
}
```

```text
// Pet.chart: Access<String>. Pet.name: String.
=> Access* { chart, name }
=> Access(*granted) { *granted chart, name }

data: Access<{ chart: string; name: string }>

chart is Granted("Healthy")    data is { kind: 'Access.Granted', value: { chart: 'Healthy', name: 'Makayla' } }
chart is Expired or Denied     data is { kind: 'Access.Denied', value: null }
```

The first argument of `@unwrap` is the ok variant, and the second one is the default variant.

## What

### What changes for an author

1. An enum with `@unwrap` can stand in front of a selection set, starred and with a name. An enum without it cannot, and `Cell` can, as on `i2`.
2. If every layer that the type removes is the ok variant, the layer around the selection set is the ok variant around its object. Otherwise that layer is the default variant, so one `Expired` gives `Denied`. The type of the selection set stays `Access<{ … }>`.
3. No reader of `Async`, `Result` or `Option` gets another type or value, because the default variant of each is its only other variant and has no payload.
4. Nothing else changes for an enum, with or without `@unwrap`. An enum is a layer as on `i2`, if each payload that contains its type parameter is the type parameter itself, so the type in front `Async*` still removes an `Async` layer inside it, an entry and `*_` still count it as a layer, and braces, `match` and `when` work on it as today.

### The rules for a declaration

`declaration_errors` reports four rules for an `enum` with `@unwrap`. Each enum below breaks one of them.

```iso
// 1. Each argument is a variant of the enum, because its name is the `kind` of a value.
// Error at `"Grantd"`: `Access<T>` declares no variant `Grantd`.
enum Access<T> @unwrap("Grantd", "Denied") { Denied, Granted(T) }

// 2. The enum has one type parameter, because the selection set is an `Access<{ … }>`.
// Error at `@unwrap`: Expected one type parameter, found 2.
enum Access<T, E> @unwrap("Granted", "Denied") { Denied, Expired(E), Granted(T) }

// 3. The payload of the ok variant is the type parameter, because it holds the object.
// Error at `"Granted"`: Expected `Granted(T)`, found `Granted(String)`.
enum Access<T> @unwrap("Granted", "Denied") { Denied, Granted(String) }

// 4. The default variant has no payload, because the selection set has no value for it.
// Error at `"Denied"`: Expected `Denied`, found `Denied(String)`.
enum Access<T> @unwrap("Granted", "Denied") { Denied(String), Granted(T) }
```

- The message of rule 1 is the one of `unknown_variant_message`, which a variant in a value and in a `match` gets today.
- A third variant can have any payload, as in `Expired(T)`. A layer of that variant gives the default variant, so its payload is in no value of the selection set.
- Rules 3 and 4 are checked only for an enum that keeps rules 1 and 2, and each rule only on text that parsed.
- `check_directives` reports every other mistake today, such as ``The directive `@unwrap` is written more than once.`` and ``Missing argument `default` for `@unwrap`.``, so no check is added for it. One variant in both arguments breaks rule 3 or rule 4.
- `plugin_entity_type_errors` reports the four rules for an enum of a plugin, with the sentence of the rule after the prefix of today, as in ``The plugin `test` gives the entity `Access` the variant `Granted(String)`. Expected `Granted(T)`, found `Granted(String)`.``

### The types and the signatures

```rust
// crates/isograph_compiler/src/plugin.rs, in the API for plugins
pub enum EntityBody {
    // `Opaque`, `Wrapper` and `Struct` stay.
    Enum(Enum), // was Enum(BTreeMap<VariantName, Variant>)
}

/// The variants of an enum, such as `enum Mood { Happy, Hungry(Food) }`.
pub struct Enum {
    /// With it, an author can write the enum in front of a selection set, as
    /// in `Access* { chart }`. It is the `@unwrap` of an `enum` literal.
    pub unwrap: Option<Unwrap>,
    pub variants: BTreeMap<VariantName, Variant>,
}

/// The two variants of `@unwrap("Granted", "Denied")`.
pub struct Unwrap {
    /// The variant around the object of the selection set, such as
    /// `Granted(T)`. Its payload is the one type parameter of the enum.
    pub ok: VariantName,
    /// The variant of the selection set if a layer that the enum removes is
    /// another variant than `ok`, such as `Denied`. It has no payload.
    pub default: VariantName,
}

// crates/isograph_compiler/src/execution_plan.rs, in the API for plugins
/// A type in front of a selection set: `Cell`, or an enum with `@unwrap`.
pub struct LayerType {
    pub entity: EntityName,
    /// `None` for `Cell`.
    pub unwrap: Option<Unwrap>, // was variant: Option<VariantName>
}
// `PlanVariants`, the node of an enum layer that stays, does not change.

// crates/isograph_compiler/src/directive_set.rs
Directive::Unwrap // new, with the parameters `ok: String` and `default: String`
/// `Err` when no `@unwrap` parsed and a directive did not parse, and when the
/// arguments of `@unwrap` are not two strings.
pub fn written_unwrap(directives: Option<&WithSpan<IsographFieldDirectiveList>>) -> Result<Option<Unwrap>, ()>; // new

// crates/isograph_compiler/src/entity_definition.rs
struct EntityDefinition {
    unwrap: Result<Option<Unwrap>, ()>, // replaces in_front_of_selection_set: InFrontOfSelectionSet
    // The four other fields stay.
}
#[memo]
pub(crate) fn entity_unwrap<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> Result<Option<Unwrap>, ()>; // new
#[memo]
pub(crate) fn in_front_of_selection_set<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> Option<Result<InFrontOfSelectionSet, ()>>; // returned Option<InFrontOfSelectionSet>
// deleted: const ALLOWED_IN_FRONT_OF_SELECTION_SET
```

```ts
// libs/isograph-runtime/src/removeLayers.ts
type Unwrap = { readonly ok: VariantKind; readonly default: VariantKind }; // new
type Block = {
  readonly typesInFront: ReadonlyArray<Unwrap | 'Cell'>; // was ReadonlyArray<VariantKind | 'Cell'>
  readonly selections: Selections;
};
function enumFunctions(unwrap: Unwrap): LayerFunctions<Enum>; // was (kind: VariantKind)
```

- `definition_of_literal` sets `unwrap` to `written_unwrap` of the directives of an `enum`, and `definition_of_plugin_entity` sets it to `Ok(Enum.unwrap)`. Every other declaration gets `Ok(None)`.
- `entity_unwrap` returns the field, and `Err(())` for a name without a definition. `in_front_of_selection_set` returns `Allowed` for `Cell`, which it knows by `OpaqueBuiltIn::of_entity` as `type_layers` does, `Allowed` for `Ok(Some(_))`, `NotAllowed` for `Ok(None)` and `Err(())` for `Err(())`.
- `check_types_in_front` reports ``Expected `Cell` or an enum with `@unwrap`, found `Stay`.`` for `NotAllowed`. For `Err(())` it reports nothing, because the declaration has the error, and it does not check the entries.
- The code of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) builds the `LayerType` of a type in front with the answer of `entity_unwrap`, where it derives `variant` from the payloads, and `block_expression` writes it as `{ ok: 'Access.Granted', default: 'Access.Denied' }`. `type_layers`, `entry_layers` and the `PlanVariants` of an enum layer that stays do not ask for `@unwrap` and do not change.
- In `enumFunctions`, `of(value)` is `{ kind: ok, value }`. `flatMap(layer, f)` is `f(layer.value)` for a layer of the kind `ok` and `{ kind: default, value: null }` for every other layer, which `i2` passes on as it is. `collect(layers, f)` is `{ kind: default, value: null }` if a layer has another kind than `ok`, where `i2` returns the first such layer. Where `removeFromValue` goes through the layer of a later type of the block, the `kind` of its one arm is the `ok` of that type.

The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for the two memos:

- `check_types_in_front` uses the whole answer of `in_front_of_selection_set`, and a `LayerType` holds both variants of `entity_unwrap`.
- Each call asks for one entity.
- Both answers come from the directives of the declaration, so a type parameter, a variant or a payload that did not parse does not change them. Both memos read one field of `entity_definition`, as `entity_description` does.

### From the declaration to the value

The definition of `Access` has `unwrap: Ok(Some(Unwrap { ok: Granted, default: Denied }))`. For `field Pet.PetChart => Access* { chart, name }`, `check_types_in_front` gets `Allowed` for `Access`, where `i2` reports ``Expected `Async`, `Result`, `Option` or `Cell`, found `Access`.`` `type_layers` returns the layer `Access` for `chart`, the `LayerType` of the block gets the `Unwrap` from `entity_unwrap`, and the step of `PetChart` has this `field`:

```ts
removeLayers(
  {
    typesInFront: [{ ok: 'Access.Granted', default: 'Access.Denied' }],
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

At run time, `chart` is `{ kind: 'Access.Expired', value: null }`. `flatMap` returns `{ kind: 'Access.Denied', value: null }` for it, `collect` returns the same for the object, and that is `data`.

## Why

On `i2`, the compiler has the names `Async`, `Result`, `Option` and `Cell` in a constant, [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) derives the variant of a type in front from the payloads, and an enum of a project or of a plugin cannot stand in front of a selection set. With `@unwrap`, `built_ins.iso` states both variants of its three enums as a project states them for its own, and the compiler has only `Cell` in its code.

## Changes

1. The code changes as "What" says. `Directive::Unwrap` gets a hover text, and `written_unwrap` has the form of `written_description` with `find_directive`.
2. In [accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs), `DirectiveTarget::Entity(EntityKeyword::Enum)` gets an arm of its own with `Directive::Unwrap`, so completion offers `@unwrap` after the name of an enum.
3. The four places that build an `EntityBody::Enum` build an `Enum`: `isograph_test_plugin`, `test_profile.rs`, `lsp_test_profile.rs`, and `entity_of_literal` of `iso_plugin.rs`, which calls `written_unwrap`.
4. In [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso), `Async`, `Option` and `Result` get their `@unwrap` after `@readonly`.
5. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md) shows `Enum(Enum)` and the new `LayerType`, gets the sections `Enum` and `Unwrap`, and lists the four errors. [writing-a-plugin.md](../../../docs-website/docs/plugins/writing-a-plugin.md) builds no enum and reads no `LayerType`, so it does not change.
6. `fields.md` and `isograph-rules.md` of `docs-website/docs` get one line for `@unwrap` after the one for `@id`, and the line of `isograph-rules.md` about the four types says `Cell` and an enum with `@unwrap`. `design-docs/mental-model.md` gets `@unwrap` among its directives, and `presidents-demo.md` says `SillyMood<T>`.
7. The commands of "Checks" write `built_ins.iso` and each plan with an enum in front of a selection set in both demos, and the expected files of the fixtures.
8. `~/code/pico/plan-iso/i2/known-bugs.md` gets one line: "A rename of a variant does not change its name in the string of `@unwrap`. `crates/isograph_lsp/src/rename`".

## Tests and demo

- Four tests in `iso_type_tests/declarations.rs`, one for each rule, assert the message and the text at the span.
- In `iso_type_tests/types_in_front.rs`, the test of `Stay*` asserts the new message, and a new test asserts no error for `field Pet.PetChart => Access* { chart }`.
- A test in `generate_artifacts.rs` asserts the type of `data` and the `typesInFront` of the example, and a test in `removeLayers.test.ts` asserts its value. Each enum item of a `typesInFront` in the other tests of that file becomes an object.
- The new case `plugin/enum-with-unwrap` under `crates/isograph_cli/tests/fixtures`, in the form of `plugin/struct-with-id`, compiles `Access<T>` and `PetChart` as literals and as definitions of a plugin. `plugin/wrong-definitions` gets one enum for each rule, and `lsp/hover-directive-names` a hover on an `@unwrap`.

`demos/presidents` shows the PR with the enum of its plugin, `isograph_test_plugin`. The plugin defines `SillyMood` as `enum SillyMood<T> @unwrap("Hungry", "Happy") { Happy, Hungry(T) }`, with an `Enum.unwrap` of `Unwrap { ok: Hungry, default: Happy }`, and the member `SillyPet.mood` has `SillyMood<SillyFood>` where it has `SillyMood`.

```tsx
// demos/presidents/src/application/pages/MountRushmorePage.tsx, inside `sillyPet { … }`,
// in place of `mood { when Hungry { wants } }`
      hunger: SillyMood* {
        mood {
          wants
        }
      }
// the component, in place of `sillyPet.mood.Hungry?.wants`
{sillyPet.hunger.kind === 'SillyMood.Hungry' ? sillyPet.hunger.value.mood.wants : null}
```

The page shows the same text, because Henry, the pet of the plugin, is `Hungry` and wants a bone.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm compile-libs && pnpm --filter @isograph/runtime test
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

- [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) and [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), which are on `i2`, for `InFrontOfSelectionSet`, its memo and `check_types_in_front`.
- [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md), which is on `i2`, for `removeLayers.ts` and its tests.
- The two files of the first paragraph, for `LayerType` and `block_expression`, and for the `MountRushmorePage` that the demo change starts from.
- [pr-braces-are-on-the-type-without-removed-layers.md](../../past/async-enum/pr-braces-are-on-the-type-without-removed-layers.md), for the braces of `mood` under `SillyMood*`.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. It changes no core library, and three things grow.

- The iso syntax grows by the directive `@unwrap` on an `enum` declaration, with two strings.
- The API for plugins grows by `Enum` and `Unwrap`. `EntityBody::Enum` holds an `Enum`, and `LayerType` holds an `Option<Unwrap>` in place of an `Option<VariantName>`.
- In the generated plan, the item of an enum in `typesInFront` is an object with two kinds, `{ ok: 'Async.Ready', default: 'Async.Pending' }`, in place of the string `'Async.Ready'`. No step and no other node changes.

## Decisions needed before the build

### The owner decides

No question of this PR needs the owner before the build.

### Built as written

- `Cell` stays hard-coded. The compiler keeps the fact that `Cell` can stand in front of a selection set, and `cell.ts` has the functions of its layer.
- The arguments of `@unwrap` are strings, because the parser reads a name without quotes in an argument as a variable.
- No `.iso` file of a demo declares an enum with `@unwrap`, and the tests and the fixture have `Access<T>`. An app would select `mood` with `when Hungry`, as the page does today, so the block of `hunger` is there to show the ability.
- `Unwrap`, `Enum`, `ok`, `default`, `entity_unwrap`, `written_unwrap`, the name of the fixture case and the texts of the messages are proposals.
