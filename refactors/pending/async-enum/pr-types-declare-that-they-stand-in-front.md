# An enum of a project or of a plugin declares the variant that holds the value that stays, and can then stand in front of a selection set

not behavior-preserving

An enum with the declaration can stand in front of a selection set, as `Async`, `Result` and `Option` can. `built_ins.iso` declares the same for these three, and the compiler no longer has their names and their variants in its code. The API for plugins changes: `EntityBody::Enum` holds a new struct. This PR comes after the minimum in [enum-block-prs.md](./enum-block-prs.md), and no PR of the minimum waits for it. The file is written with the directive `@stays` on the variant. `@stays` stands for a name that the owner has not chosen, and "The owner decides" has the name and the form as questions. Nothing in this file is built, and nothing has run.

## What

### The declaration

```iso
enum Access<T> {
  Denied
  Granted(T) @stays
}
```

- Only a variant accepts `@stays`, and it takes no arguments.
- An enum that has a variant with `@stays` can stand in front of a selection set, starred and with a name: `Access*` and `Access(*granted)`.
- The variant with `@stays` holds the value that stays. Where a layer of the enum is removed from a field, the payload of this variant is what is left of the value, and the layer that the enum puts around the object of its block has this variant while no removed layer has another one.
- The compiler infers nothing from the variants. `Access<T>` without the directive cannot stand in front of a selection set, although it has the shape of `Option<T>`.
- The declaration decides nothing else. The braces of a field go through every enum with one type argument, and `match` and `when` work on every enum, with and without the directive.
- `built_ins.iso` gets `Ready(T) @stays`, `Ok(T) @stays` and `Some(T) @stays`.
- `Cell` has no variants, so this declaration cannot state that `Cell` can stand in front of a selection set. The compiler keeps setting that fact for `Cell`. "The owner decides" has the question.

### The conditions

`declaration_errors` reports four errors, as it reports a second `@id` ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L282-L291)). Each enum below breaks one condition.

```iso
// Error at the second `@stays`: An enum accepts `@stays` on only one variant.
enum Access<T> {
  Denied(T) @stays
  Granted(T) @stays
}

// Error at `@stays`: A variant accepts `@stays` only in an enum with exactly one type parameter, as in `enum Access<T>`.
enum Access<T, E> {
  Denied(E)
  Granted(T) @stays
}

// Error at `Array<T>`: The payload of a variant with `@stays` is the type parameter of the enum, as in `Granted(T)`.
enum Access<T> {
  Denied
  Granted(Array<T>) @stays
}

// Error at the `T` of `Denied`: `Granted` has `@stays`, so the payload of another variant cannot contain the type parameter `T`.
enum Access<T> {
  Denied(T)
  Granted(T) @stays
}
```

- The first error is at each `@stays` after the first one. The other three conditions are checked for the first variant with `@stays`.
- The third error is at the `@stays` if its variant has no payload.
- The second condition holds because a block has one object, which is the type argument of the layer of the block, as in `Access<{ … }>`. Nothing gives a second type parameter its argument.
- The fourth condition holds because a removed layer with another variant gives the block that same value. With `Denied(String)`, a removed layer `{ kind: 'Access.Denied', value: 'expired' }` of the type `Access<Root>` is also the value of the block, of the type `Access<{ … }>`. One value has both types only if the payload of `Denied` does not contain `T`.
- An `@stays` in another place or with an argument gets the errors that every directive gets from `check_directives` ([accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L70-L104)), such as ``Record keys do not accept the directive `@stays`.``

### What the compiler stores

The two facts of an entity are separate. The first is whether it can stand in front of a selection set. The second is which of its variants holds the value that stays, and only an enum has it.

```rust
// crates/isograph_compiler/src/directive_set.rs
pub enum Directive {
    Stays, // new, with the name that the owner chooses
    // Description, Disposable, Global, Id, Provided, Readonly and Source as today
}
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum VariantDirectiveSet { Stays, None }
pub(crate) fn variant_directive_set(variant: &VariantDeclaration) -> DiagnosticResult<VariantDirectiveSet>;

// crates/isograph_compiler/src/entity_definition.rs
struct EntityDefinition {
    // description, type_parameters, every_type_parameter_parsed and body as today
    /// `Err` when no variant has `@stays` and a part that could declare it did
    /// not parse.
    in_front_of_selection_set: Result<InFrontOfSelectionSet, ()>, // was InFrontOfSelectionSet
}
enum EntityDefinitionBody {
    // Opaque, Wrapper and Struct as today
    Enum(EnumBody), // was Enum(MemberNames<VariantName, Variant>)
}
#[derive(Clone, Debug, PartialEq, Eq)]
struct EnumBody {
    variants: MemberNames<VariantName, Variant>,
    /// `Err` when no variant has `@stays` and a part that could declare it did
    /// not parse.
    staying_value: Result<Option<VariantName>, ()>,
}
fn staying_value(variants: &VariantList) -> Result<Option<VariantName>, ()>;
#[memo]
pub(crate) fn in_front_of_selection_set<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, name: EntityName) -> DiagnosticResult<InFrontOfSelectionSet>; // returns Option<InFrontOfSelectionSet> in pr-enum-in-front-validation.md
#[memo]
pub(crate) fn staying_value_variant<TProfile: CompilationProfile>(db: &IsographDb<TProfile>, client: ClientId, entity: EntityName) -> DiagnosticResult<Option<VariantName>>; // the memo of pr-blocks-in-types-and-plans.md, which now returns EnumBody.staying_value
// deleted: const ALLOWED_IN_FRONT_OF_SELECTION_SET, const STAYING_VALUE_VARIANTS and the field EntityDefinition.staying_value_variant
```

`InFrontOfSelectionSet { Allowed, NotAllowed }`, the field and the memo `in_front_of_selection_set` are those of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md). This PR changes who sets the field, and no reader of the memo.

- `staying_value` has the form of `id_key` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L193-L205)). It returns the first variant that parsed and has `@stays`. Without one, it returns `Err(())` if a variant or a directive list of a variant did not parse, and `Ok(None)` otherwise.
- `definition_of_literal` sets `EnumBody.staying_value` to that result for an enum. It sets `in_front_of_selection_set` to `Ok(Allowed)` for `Ok(Some(_))`, to `Ok(NotAllowed)` for `Ok(None)`, and to `Err(())` for `Err(())`. A declaration that is no enum gets `Ok(NotAllowed)`, except `Cell`, which gets `Ok(Allowed)`.
- `definition_of_plugin_entity` sets both from `Enum.staying_value` of the API for plugins, which is below: `Ok(Allowed)` and `Ok(Some(name))` with it, `Ok(NotAllowed)` and `Ok(None)` without it. An entity of a plugin that is no enum gets `Ok(NotAllowed)`.
- The memo `in_front_of_selection_set` returns the field, and ``A variant of `Access` did not parse.`` for `Err(())`, as `id_member` does for a key ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L363-L384)).
- The memo `staying_value_variant` returns `EnumBody.staying_value` of one entity, with the same error for `Err(())`, `unknown_entity_diagnostic(entity)` for a name without a definition, and `Ok(None)` for an entity that is no enum. [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) adds this memo with a field `staying_value_variant` of `EntityDefinition`, which `definition_of_literal` sets from the constant `STAYING_VALUE_VARIANTS` for the three built-in enums. This PR deletes that field and the constant, and the memo keeps its name, its signature and its caller.
- `check_types_in_front` of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) stays the only caller of `in_front_of_selection_set`. Its message for `NotAllowed` becomes `` `Stay` cannot stand in front of a selection set. Only `Cell` and an enum that has a variant with `@stays` can.``

The three questions of [pico.md](../../../docs-website/docs/design-docs/pico.md) for the call of `in_front_of_selection_set` in `check_types_in_front`:

- Does the caller use everything that it gets? It reports the error, reports the message for `NotAllowed`, and reports nothing for `Allowed`.
- Does the caller need one item? It asks for one entity.
- If another part of the definition is broken, does the caller still get its answer? An enum with a variant that parsed and has `@stays` gives `Allowed`, whatever else in it is broken. A type parameter or a payload that did not parse does not change the answer. If no variant that parsed has `@stays` and a variant or its directives did not parse, the caller gets the error in place of an answer, because the text that did not parse can hold the directive. Before this PR, the answer came from the name of the declaration, and nothing in the declaration could change it.

The same questions for the call of `staying_value_variant` by the code of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md):

- The caller, `plan_block`, writes the one variant into the `PlanBlockEntry` of the type, and the result has no other part.
- It asks for one entity.
- The third answer is the one above. The caller builds a plan only for a project without errors, and an enum with text that did not parse has an error.

The same questions for the call of `entity_definition` in both memos:

- Each memo reads one field of the definition. It exists so that its result changes only when that fact changes.
- Each asks for the definition of one entity.
- `entity_definition` returns a definition for every declaration of a literal that has a name, whatever else in it is broken.

### The API for plugins

```rust
// crates/isograph_compiler/src/plugin.rs
pub enum EntityBody {
    // Opaque, Wrapper and Struct as today
    /// One of several variants, such as `enum Mood { Happy, Hungry(Food) }`.
    /// The compiler writes the TypeScript type.
    Enum(Enum), // was Enum(BTreeMap<VariantName, Variant>)
}

/// The variants of an enum, such as `enum Mood { Happy, Hungry(Food) }`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enum {
    /// The variant that holds the value that stays when a layer of the enum
    /// is removed, such as `Granted(T)`. With it, an author can write the
    /// enum in front of a selection set, as in `Access* { name }`. The enum
    /// then has exactly one type parameter. The payload of this variant is
    /// that parameter, and no other payload contains it.
    pub staying_value: Option<(VariantName, Variant)>,
    /// The other variants.
    pub variants: BTreeMap<VariantName, Variant>,
}
```

`Enum.staying_value` has the form of `Struct.id` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L399-L412)), so a plugin cannot write down two such variants. `plugin_entity_type_errors` reports the other three conditions at the plugin in the config, in the form of today and with the sentences of a literal:

```text
The plugin `test` gives the entity `Access` the variant `Granted(T)` with `@stays`. A variant accepts `@stays` only in an enum with exactly one type parameter, as in `enum Access<T>`.
The plugin `test` gives the entity `Access` the variant `Granted(String)` with `@stays`. The payload of a variant with `@stays` is the type parameter of the enum, as in `Granted(T)`.
The plugin `test` gives the entity `Access` the variant `Denied(T)`. `Granted` has `@stays`, so the payload of another variant cannot contain the type parameter `T`.
```

### An example from start to end

`Access<T>` is the enum of "The declaration", in a `.iso` file of the project.

```tsx
// Root.admin: Access<Root>. Root.favoritePet: Async<Pet>. Pet.name: String.
export const AdminPage = iso(`
  field Root.AdminPage => Access* Async* {
    admin {
      favoritePet {
        name
      }
    }
  }
`)(({ data }) => …);
```

```ts
data: Access<
  Async<{ readonly admin: { readonly favoritePet: { readonly name: string } } }>
>;
```

1. `definition_of_literal` builds the definition of `Access`. `staying_value` finds `Granted`, so `EnumBody.staying_value` is `Ok(Some(Granted))` and `in_front_of_selection_set` is `Ok(Allowed)`. It builds the definition of `Async` from `built_ins.iso` in the same way, with `Ready`.
2. `declaration_errors` reports nothing for `Access`, because the four conditions hold.
3. `check_types_in_front` calls `in_front_of_selection_set` for `Access` and for `Async`, gets `Allowed` twice, and reports nothing. Before this PR, the author gets an error at `Access`.
4. The code of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) calls `staying_value_variant` for both, and `plan_block` writes `Access.Granted` and `Async.Ready` into the `types_in_front` of the `PlanBlock`. `block_type` writes the type of `data` above.
5. The step of the field has `field: removeLayers(adminPageBlock, Root__AdminPage)`. The compiler has not written this plan.

   ```ts
   const adminPageBlock = {
     typesInFront: ['Access.Granted', 'Async.Ready'],
     selections: [
       {
         alias: 'admin',
         layers: {
           kind: 'Removed',
           block: 0,
           index: 0,
           payload: {
             kind: 'Object',
             selections: [
               {
                 alias: 'favoritePet',
                 layers: { kind: 'Removed', block: 0, index: 1, payload: null },
               },
             ],
           },
         },
       },
     ],
   };
   ```

6. `admin` is `{ kind: 'Access.Denied', value: null }`. The walk of `valueOfBlock` records it for the entry `'Access.Granted'`, and `data` is `{ kind: 'Access.Denied', value: null }`.
7. `admin` is `Granted`, and `favoritePet` is `Pending`. The walk records the `Pending` for the entry `'Async.Ready'`, and `data` is `{ kind: 'Access.Granted', value: { kind: 'Async.Pending', value: null } }`.
8. `favoritePet` is `Ready` with Mimi. Nothing is recorded, and `data` is `{ kind: 'Access.Granted', value: { kind: 'Async.Ready', value: { admin: { favoritePet: { name: 'Mimi' } } } } }`.

`removeLayers` of [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md) takes the `kind` of each entry as a string, so no file of `libs` changes.

## Why

After the minimum, the compiler has the names `Async`, `Result`, `Option` and `Cell` in a constant and the variants `Ready`, `Ok` and `Some` in a second constant, and an enum of a project or of a plugin cannot stand in front of a selection set. With the declaration, `built_ins.iso` states both facts for the three enums as a project states them for its own, so the three are declared like every other enum. A plugin can define what an author can write in iso, so `Enum.staying_value` is part of the same PR. The PR is late in the order because the PRs of the minimum work with the facts that the compiler sets itself.

## Changes

The line numbers are those of commit f801893686 on `i2`, before the PRs that this one depends on are built.

1. [directive_set.rs](../../../crates/isograph_compiler/src/directive_set.rs#L22-L33): `Directive` gets `Stays`. `hover_text` (lines 44 to 64) gets the text ``Only enum variants accept `@stays`. It takes no arguments. The enum can stand in front of a selection set, and this variant holds the object of that selection set. An enum has at most one variant with `@stays`. The enum has exactly one type parameter, and it is the payload of this variant.`` `parameters` gets `Self::Stays` in the arm of line 86. `VariantDirectiveSet` and `variant_directive_set` stand after `record_key_directive_set` (lines 118 to 135) and have its form.
2. [accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L35): `Self::Variant` also accepts `Directive::Stays`. Completion then offers `@stays` after a variant, because `directives_to_add` offers each accepted directive of the place (lines 43 to 68).
3. [entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L50-L64): `in_front_of_selection_set` of `EntityDefinition` gets its new type, `EntityDefinitionBody::Enum` holds an `EnumBody`, and the file gets `EnumBody` and `staying_value`. The memo `staying_value_variant` of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) returns `EnumBody.staying_value`. `definition_of_literal` (lines 126 to 135) and `definition_of_plugin_entity` (lines 170 to 179) set the two fields as "What the compiler stores" says. `definition_of_plugin_entity` chains `staying_value` to `variants` as it chains `id` to `members` for a struct (lines 156 to 169). `definition_of_literal` knows `Cell` with `OpaqueBuiltIn::of_entity`, as `type_layers` of [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md) does. The memo `in_front_of_selection_set` maps `Err(())` to the error. The constants `ALLOWED_IN_FRONT_OF_SELECTION_SET` and `STAYING_VALUE_VARIANTS` and the field `staying_value_variant` of `EntityDefinition` are deleted. The five readers of `EntityDefinitionBody::Enum` take `variants` of the `EnumBody`: lines 94 to 99, 269, 286, 344 and 377.
4. `plan_block` of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), the caller of `staying_value_variant`, does not change, because the memo keeps its signature.
5. [declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L293-L326): the arm for an enum in `declaration_errors` reports the four errors after its loop over the variants. It finds each `@stays` with `directive_named`, as lines 282 to 291 find each `@id`. It reports the second condition only if the type parameters parsed, and the third and the fourth only for a payload that parsed. It does not report the fourth at a variant that has an `@stays` itself.
6. [validation.rs](../../../crates/isograph_compiler/src/validation.rs#L889-L909): `check_types_in_front` reports the new message for `NotAllowed`.
7. [plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L379-L412): `EntityBody::Enum` holds an `Enum`, and `Enum` stands after `Struct` with the `///` comments above. In `plugin_entity_type_errors`, the arm of lines 1500 to 1506 also checks the payload of `staying_value`, and the function reports the three errors of "The API for plugins". It finds the type parameter in a payload with `type_parameters_in` ([selectable_definition.rs](../../../crates/isograph_compiler/src/selectable_definition.rs#L221)). [lib.rs](../../../crates/isograph_compiler/src/lib.rs#L94-L96) exports `Enum`.
8. The four places that build an `EntityBody::Enum` build an `Enum`: [lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L198-L216) of the test plugin, [test_profile.rs](../../../crates/isograph_compiler/src/test_profile.rs#L235), [lsp_test_profile.rs](../../../crates/isograph_lsp/src/lsp_test_profile.rs#L140-L150) and [iso_plugin.rs](../../../crates/isograph_cli/src/state/tests/iso_plugin.rs#L299-L310). `entity_of_literal` in `iso_plugin.rs` puts the first variant with `@stays` into `staying_value`, with `has_directive(…, "stays")`, as it reads `@id` in line 290. `test_profile.rs` and `lsp_test_profile.rs` pass `staying_value: None`, and the test plugin builds the `Enum` of "Tests and demo".
9. [built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso#L9) gets `@stays` in lines 9, 26 and 33: `Ready(T) @stays`, `Some(T) @stays` and `Ok(T) @stays`. `target/debug/isograph compile --config demos/pets/isograph.config.json` and `target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json` write `src/__isograph/sources/built_ins.iso` of both demos again.
10. Fixtures under `crates/isograph_cli/tests/fixtures`. The PR adds the case `plugin/enum-in-front-of-a-selection-set` in the form of `plugin/struct-with-id`: its `a.ts` declares `Access<T>` with `Granted(T) @stays`, `Root.admin to Access<Root>` and `Root.motto to String`, and its `src/page.ts` has `field Root.AdminPage => Access* { admin { motto } }`. `plugin/wrong-definitions/a.ts` gets one enum for each of the three errors of a plugin. `lsp/hover-directive-names/model.iso.input` gets the enum `Access<T>` and a hover request on its `@stays`, and `lsp/directive-completion/main.ts.input` gets a literal `enum Access<T> { Granted(T) @ }` and a completion request after its `@`. `./scripts/regenerate-lsp-fixtures.sh` writes every expected file, also those of the cases that show a built-in enum or the old message.
11. Docs for the API of plugins. [plugin-api.md](../../../docs-website/docs/plugins/plugin-api.md#L1271-L1287): `EntityBody::Enum` (line 1286) shows `Enum(Enum)`, the example of lines 1292 to 1313 builds an `Enum` with `staying_value: None`, and a section `Enum` after the one of `Struct` (lines 1334 to 1353) shows the struct with its comments and the enum `Access<T>` as a second example. The list of errors (lines 1191 to 1202) gets the three errors. `writing-a-plugin.md` builds no enum, so it does not change.
12. Docs for authors. [fields.md](../../../docs-website/docs/fields.md#L41-L43) gets one line for `@stays` after the one for `@id`, and lines 49 to 51 say that `Some`, `Ok` and `Ready` have it. [isograph-rules.md](../../../docs-website/docs/isograph-rules.md#L38) gets one rule after the one for `@id`, and the section that [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) adds says which types can stand in front of a selection set. The guide `docs-website/docs/blocks.md` of [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) gets a section with `Access<T>` and `AdminPage`. In [mental-model.md](../../../docs-website/docs/design-docs/mental-model.md#L469), `@stays` joins the directives without parameters. [presidents-demo.md](../../../docs-website/docs/presidents-demo.md#L31) says in line 31 that `SillyMood<T>` has a type parameter and can stand in front of a selection set.
13. [MountRushmorePage.tsx](../../../demos/presidents/src/application/pages/MountRushmorePage.tsx#L62-L75) gets the selection of "Tests and demo", and line 125 reads it. The compile command of change 9 writes `types.ts`, the generated files of `Root.MountRushmorePage` and the files of the plugin under `demos/presidents/src/__isograph` again, and `./scripts/regenerate-demo-graphs.sh` writes `graph.dot` and `graph.mmd`.
14. The PR adds and deletes no line of `~/code/pico/plan-iso/i2/known-bugs.md`. No file of the parser, of the formatter and of `libs` changes.

## Tests and demo

- Four tests in [declarations.rs](../../../crates/isograph_compiler/src/iso_type_tests/declarations.rs), one for each condition, assert the message and the text at the span for the enum of "The conditions" that breaks it.
- A test in [members.rs](../../../crates/isograph_compiler/src/iso_type_tests/members.rs#L358), next to the one of `id_member`, asserts that `staying_value_variant` returns `Granted` for an enum `Access<T>` with `Granted(T) @stays` and a second variant that does not parse. A second one asserts the error ``A variant of `Access` did not parse.`` for the same enum without the `@stays`.
- In `crates/isograph_compiler/src/iso_type_tests/types_in_front.rs`, the test of [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) for an enum `Stay` in front of a selection set asserts the new message. A new test asserts no error for `field Root.AdminPage => Access* { admin { motto } }` with the `Access<T>` of "The declaration".
- A test in `param_type.rs` asserts the `data` type of the `AdminPage` of the example, and a test in `generated_plan.rs` asserts `'Access.Granted'` in the `typesInFront` of its block.
- The case `plugin/enum-in-front-of-a-selection-set` shows that the enum compiles as a literal and as a definition of a plugin with an empty `differences.expected`. `plugin/wrong-definitions` shows the three errors of a plugin in `compile.expected`.
- The two changed cases of `lsp` show the hover text and the completion of `@stays`.

Both demos use the directive of a literal through `built_ins.iso`: each `Async*`, `Result*` and `Option*` of a demo is accepted because of the `@stays` in that file. The new ability of plugins is in `demos/presidents`, whose plugin is `isograph_test_plugin`. `SillyMood` gets a type parameter and `staying_value`.

```rust
// crates/isograph_test_plugin/src/lib.rs, the arm for "SillyMood", as the enum
// enum SillyMood<T> { Happy, Hungry(T) @stays }
let type_parameter = "T".intern().to();
let happy = Variant { payload: None, description: description("The pet needs nothing.") };
let hungry = Variant { payload: IsoType::Parameter(type_parameter).wrap_some(), description: description("The pet wants something.") };
let body = EntityBody::Enum(Enum {
    staying_value: ("Hungry".intern().to(), hungry).wrap_some(),
    variants: BTreeMap::from([("Happy".intern().to(), happy)]),
});
("How a pet feels.", type_parameter.wrap_vec(), body, Vec::new())
// the member of SillyPet in line 192: mood has the type SillyMood<SillyFood>
```

```tsx
// demos/presidents/src/application/pages/MountRushmorePage.tsx, inside `sillyPet { … }`
// before: the value is sillyPet.mood, and line 125 reads sillyPet.mood.Hungry?.wants
      mood {
        when Hungry {
          wants
        }
      }
// after: hunger has the type SillyMood<{ readonly mood: { readonly wants: string } }>
      hunger: SillyMood* {
        mood {
          wants
        }
      }
// line 125 after
{sillyPet.hunger.kind === 'SillyMood.Hungry' ? sillyPet.hunger.value.mood.wants : 'nothing'}
```

The page shows the same text, because the pet of the plugin, Henry, is `Hungry` and wants a bone. The text `SILLY` of the plugin, which builds that value ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L403-L414)), does not change. The rest of `MountRushmorePage` is what `pr-demos-use-blocks-everywhere.md` of [enum-block-prs.md](./enum-block-prs.md) leaves, and that file is not written.

## Checks

`cargo` is the one of `~/code/pico/plan-iso/scripts/limited_cargo.py`.

```sh
cargo fmt -- --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test
./scripts/regenerate-lsp-fixtures.sh
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/pets/isograph.config.json
cargo run --locked -p ts_graphql_react_isograph_cli --bin isograph -- format --check --config demos/presidents/isograph.config.json
target/debug/isograph compile --config demos/pets/isograph.config.json
target/debug/isograph-test-plugin compile --config demos/presidents/isograph.config.json
./scripts/regenerate-demo-graphs.sh
pnpm --filter presidents-demo typecheck && pnpm --filter presidents-demo test && pnpm --filter presidents-demo build
pnpm --filter pets-demo typecheck && pnpm --filter pets-demo test
pnpm run lint --deny-warnings && pnpm run format-prettier
./scripts/check-file-names.sh && ./scripts/check-git-status.sh
```

## Depends on

Of these PRs, only [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md) is on `i2`.

- [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md), for `InFrontOfSelectionSet`, the field of `EntityDefinition`, the constant, the memo `in_front_of_selection_set` and `check_types_in_front`.
- [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md), for the memo `staying_value_variant`, the field and the constant that it reads, and `plan_block` and `block_type`.
- [pr-cell-is-a-built-in-type.md](../../past/async-enum/pr-cell-is-a-built-in-type.md), for `OpaqueBuiltIn::Cell`.
- [pr-explicit-enum-syntax.md](../../past/async-enum/pr-explicit-enum-syntax.md), [pr-entry-validation.md](../../past/async-enum/pr-entry-validation.md), [pr-blocks-in-types-and-plans.md](./pr-blocks-in-types-and-plans.md) and [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md), for the block `hunger: SillyMood* { mood { wants } }` of the demo and for the example.

It does not depend on [pr-stays-entry.md](./pr-stays-entry.md), and the two can land in either order.

## Approval

The owner approves it, after a subagent that did not write the PR has reviewed it. The iso syntax grows by a directive, the API for plugins changes, and the compiler accepts literals that it rejects before. It changes no core library.

## Decisions needed before the build

### The owner decides

1. What is the name of the directive? The file is written with `@stays` as a placeholder. Another name changes the variant of `Directive`, the texts of the messages and of the hover, the string in `iso_plugin.rs`, and the docs. It changes no structure.
2. Which form does the declaration have?
   - A directive on the variant, as in `Granted(T) @stays`. This file is written with this option.
   - A directive on the enum with the variant as its argument, as in `enum Access<T> @stays("Granted")`. Changes 1 and 2 then give the directive a parameter and put it on `DirectiveTarget::Entity`. The first condition goes away, and a new error reports a string that is no variant of the enum. A rename of the variant has to rewrite the string, which is a change of the language server. The plugin API of change 7 stays.
   - A syntax of its own before the variant. It adds changes of the parser, of the formatter and of the recorded tokens, and changes 1 and 2 go away.
3. How does a type without variants state that it can stand in front of a selection set? `Cell` is the one such type. A directive on a variant cannot state it, so the first fact has no declaration of its own. Under every option below, `type_layers`, `plan_block` and `block_type` know `Cell` by name, for its layer, its entry `'Cell'` in a plan and its TypeScript type.
   - The compiler sets it. `definition_of_literal` gives `Allowed` to the entity `Cell`, which it knows by `OpaqueBuiltIn`. This file is written with this option. The constant with the four names is deleted, and the name `Cell` stays in this function.
   - A second directive on the declaration states only the first fact, as in `entity Cell<T> @readonly @provided @name`. Changes 1, 2 and 9 then get that directive, `definition_of_literal` reads it, and `Entity` of the API for plugins gets a field for it. The owner then also decides which declarations accept it, and what it means on an `entity` of a project, for which `removeLayers` has no code.
   - With the second form of question 2, the same directive without an argument states the first fact alone, as in `entity Cell<T> @stays` next to `enum Async<T> @stays("Ready")`. The same two questions follow.
4. Which removed layer gives a block its layer if two removed layers have different variants without `@stays`, or the same such variant with different payloads? The built-in enums have one other variant without a payload, so they do not raise the question.
   - The value that the walk of `valueOfBlock` records first counts, in the order of the aliases, as [pr-remove-layers-in-runtime.md](../../past/async-enum/pr-remove-layers-in-runtime.md#decisions-needed-before-the-build) builds it. This file is written with this option.
   - An enum accepts `@stays` only if it has exactly one other variant, and that variant has no payload. This condition replaces the fourth one in "The conditions", in change 5, in change 7 and in the tests, and it rejects `Denied(String)`.
5. Which enum of a demo gets the declaration? `demos/presidents` and the test plugin have no enum with a type parameter today.
   - `SillyMood<T>` of the test plugin gets `staying_value`, and `MountRushmorePage` gets one block, as written above. No enum that a project declares itself has the directive in a demo. The built-in enums have it, and the fixtures and the tests have `Access<T>`. An app would select the one field `mood` with `when Hungry`, as the page does today, so the block is there to show the ability.
   - In addition, `demos/presidents/src/data-layer/entities.iso` gets an enum with the directive, and a field of the demo gets it as its type. Change 13 and "Tests and demo" then have that enum, its field and the component that reads it. The owner says which field.

### Built as written

- `EntityDefinition.in_front_of_selection_set` becomes a `Result`, because a variant that did not parse can hold the directive, and [isograph-standards.md](../../../docs-website/docs/design-docs/isograph-standards.md) asks for an `Err` in its own field for a part that did not parse. [pr-enum-in-front-validation.md](../../past/async-enum/pr-enum-in-front-validation.md) has the plain enum.
- An author who writes `Access*` while a variant of `Access` does not parse gets ``A variant of `Access` did not parse.`` at `Access`, next to the error of the parser at the declaration. The other option gives the memo the result `Option<Result<InFrontOfSelectionSet, ()>>`, in the form of `type_parameters`, and `check_types_in_front` then reports nothing for `Err`.
- The definition of an enum holds its fact twice: `in_front_of_selection_set` is `Ok(Allowed)` exactly if `staying_value` is `Ok(Some(_))`. The field of the definition is the one that an entity without variants has too.
- `staying_value_variant` is a memo of its own, so that a caller that needs the variant does not get the definition.
- The three conditions after the first are checked for the first variant with `@stays`, and the fourth is not reported at a variant that has an `@stays` itself. Each enum of "The conditions" then has exactly one error.
- The errors of a plugin say "with `@stays`", although a plugin sets `Enum.staying_value` and writes no directive.
- The message of `check_types_in_front` says `Cell` by name.
- `writing-a-plugin.md` does not change. `AGENTS.md` asks for an update of both pages with a change of the API, and this page shows no enum.
- `EnumBody`, `Enum`, `VariantDirectiveSet`, `variant_directive_set`, `staying_value`, `staying_value_variant`, the name of the fixture case and the texts of the messages are proposals.
