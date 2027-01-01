# An enum declares that it can stand in front of a selection set

This PR gives an enum of a project or of a plugin a declaration of the variant that holds the value that stays when a layer of the enum is removed. An enum with this declaration can stand in front of a selection set. `built_ins.iso` then declares the same for `Ready`, `Ok` and `Some`, and the three pairs that the PRs of the minimum wrote into the compiler go away. It comes after the minimum in [enum-block-prs.md](./enum-block-prs.md). Until it lands, only `Cell`, `Async`, `Result` and `Option` can stand in front of a selection set. The spelling of the declaration is not decided. This doc writes it as the directive `@stays` on the variant, and `@stays` stands for a name that the owner has not chosen. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) is the design, which this doc calls the main doc. Nothing in this doc is built, and nothing has run.

## The code today

- `built_ins.iso` declares `Async<T>`, `Option<T>` and `Result<T>` with `@readonly` and `@description` ([built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso#L5-L34)).
- A variant can end with directives ([types.rs](../../../crates/isograph_parser/src/types.rs#L92-L104)). Validation accepts `@description` and `@source` there ([accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L35)).
- `@id` is a directive on one key of a struct, and it states a fact about the struct. A second `@id` is an error of the declaration ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L282-L291)). A plugin states the same fact in `Struct.id` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L399-L412)), and the definition of a struct holds it in `StructBody.id` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L66-L72)).
- A plugin returns an enum as `EntityBody::Enum(BTreeMap<VariantName, Variant>)` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L394-L396)). An enum of a literal and an enum of a plugin become the same `EntityDefinitionBody::Enum` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L126-L135), [for a plugin](../../../crates/isograph_compiler/src/entity_definition.rs#L170-L179)).
- An error in a type of a plugin has the form ``The plugin `{plugin}` gives the entity `{name}` the {part}. {error}`` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L1481-L1522)).

## The declaration

```iso
enum Access<T> {
  Denied
  Granted(T) @stays
}
```

- Only a variant accepts `@stays`, and it takes no arguments.
- An enum that has a variant with `@stays` can stand in front of a selection set, as a starred enum and as an enum that introduces a name: `Access*` and `Access(*granted)`.
- The variant with `@stays` holds the object of the block, as `Ready`, `Ok` and `Some` do in the main doc. Where a layer of the enum is removed from a field, the payload of this variant is the value that stays.
- The compiler infers nothing from the variants. `Access<T>` without the declaration cannot stand in front of a selection set, although it has the shape of `Option<T>`.
- The declaration decides nothing else. Every enum with a type argument can be gone through to its type argument, and `match` and `when` work on every enum, as the main doc states.
- `built_ins.iso` gets `Ready(T) @stays`, `Ok(T) @stays` and `Some(T) @stays`.

## The conditions

The declaration is accepted under four conditions. Each enum below breaks one of them.

- `enum Access<T> { Denied(T) @stays, Granted(T) @stays }` gives ``An enum accepts `@stays` on only one variant.`` at each `@stays` after the first one.
- `enum Access<T, E> { Denied(E), Granted(T) @stays }` gives ``A variant accepts `@stays` only in an enum with exactly one type parameter, as in `enum Access<T>`.`` at the `@stays`. A block has one object, and that object is the type argument of the block's layer, as in `Access<{ … }>`. Nothing gives a second type parameter its argument.
- `enum Access<T> { Denied, Granted(Array<T>) @stays }` gives ``The payload of a variant with `@stays` is the type parameter of the enum, as in `Granted(T)`.`` at the payload, or at the `@stays` of a variant without a payload.
- `enum Access<T> { Denied(T), Granted(T) @stays }` gives ```Granted` has `@stays`, so the payload of another variant cannot contain the type parameter `T`.`` at the `T` of `Denied`. The next section gives the reason.
- `declaration_errors` reports the four errors, as it reports a second `@id` today. An `@stays` in another place or with an argument gets the errors that every directive gets ([accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L70-L104)), such as ``Record keys do not accept the directive `@stays`.``

## What each variant means for a block

The section "The value of a block" of the main doc states the rule for `Pending`, `Err` and `None`. With the declaration, the rule is the same for every enum.

- The layer of a block has the variant with `@stays` when no removed layer of the enum has another variant. Its payload is what the later enums of the block and the selection set give.
- When a removed layer of the enum has another variant, the layer of the block is the value of that removed layer, with its payload, as in `{ kind: 'Access.Denied', value: null }`.
- If `Denied` were `Denied(String)`, a removed layer with the value `{ kind: 'Access.Denied', value: 'expired' }` would give the block this same value. The removed layer has the type `Access<Root>` and the block has the type `Access<{ … }>`. One value has both types only if the payload of `Denied` does not contain `T`, which is the fourth condition.

```ts
// Root.admin Access<Root>, Root.pets Async<Array<Pet>>, Pet.name String
// the block: Access<Async<{ admin: { pets: ReadonlyArray<{ name: string }> } }>>
// admin is Denied: { kind: 'Access.Denied', value: null }
// admin is Granted, and pets is Pending: { kind: 'Access.Granted', value: { kind: 'Async.Pending', value: null } }
export const AdminPage = iso(`
  field Root.AdminPage => Access* Async* {
    admin {
      pets {
        name
      }
    }
  }
`)(({ data }) => …);
```

## The code that the PR changes

```rust
// crates/isograph_compiler/src/directive_set.rs
pub enum Directive {
    Stays, // new, with the name that the owner chooses
    // Description, Disposable, Global, Id, Provided, Readonly and Source as today
}

// crates/isograph_compiler/src/entity_definition.rs
// `EntityDefinitionBody::Enum` holds an `EnumBody`, in the form of `StructBody`.
struct EnumBody {
    variants: MemberNames<VariantName, Variant>,
    /// `Err` when no variant has `@stays` and a part that could declare it did
    /// not parse.
    staying_value: Result<Option<VariantName>, ()>,
}

// crates/isograph_compiler/src/plugin.rs
pub enum EntityBody {
    // Opaque, Wrapper and Struct as today
    Enum(Enum), // was Enum(BTreeMap<VariantName, Variant>)
}
/// The variants of an enum, such as `enum Mood { Happy, Hungry(Food) }`.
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

- The memo of [pr-enum-in-front-validation.md](./pr-enum-in-front-validation.md) that says whether an entity can stand in front of a selection set keeps its signature, and it returns the fact from `EnumBody.staying_value`. `built_in_staying_value_variant` is deleted. No reader of the memo changes.
- The message of that doc for an enum that cannot stand in front of a selection set becomes `` `Stay` cannot stand in front of a selection set. Only an enum that has a variant with `@stays` can.``
- `DirectiveTarget::Variant` accepts the new directive. Its hover text is ``Only enum variants accept `@stays`. It takes no arguments. The enum can stand in front of a selection set, and this variant holds the object of that selection set. An enum has at most one variant with `@stays`. The enum has exactly one type parameter, and it is the payload of this variant.``
- `Enum.staying_value` has the form of `Struct.id`, so a plugin cannot write down two such variants. The other three conditions are errors of the plugin, in the form of today and with the sentences above, such as ``The plugin `test` gives the entity `Access` the variant `Granted(String)` with `@stays`. The payload of a variant with `@stays` is the type parameter of the enum, as in `Granted(T)`.``

## What follows

- Completion offers `@stays` after a variant, because it offers each accepted directive of the place ([accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L43-L68)). Hover on `@stays` shows the text above ([directive_set.rs](../../../crates/isograph_compiler/src/directive_set.rs#L44-L64)).
- The PR changes the API for plugins, so it updates `docs-website/docs/plugins/plugin-api.md` and `writing-a-plugin.md`. The test plugin and the test profile build `EntityBody::Enum` ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L214), [test_profile.rs](../../../crates/isograph_compiler/src/test_profile.rs#L235)), and both change to the new struct. The paragraph on directives in `mental-model.md` gets the directive.

## Not decided

1. The spelling of the declaration is not decided. Three options remain.
   - A directive on the variant, with a name that the owner chooses. This doc is written with this option. Another name changes only the name.
   - A directive on the enum with the variant as its argument, as in `enum Access<T> @stays("Granted")`. This form adds an error for a string that is no variant of the enum, and a rename of the variant has to rewrite the string.
   - A syntax of its own before the variant. It changes the parser, the formatter and the recorded tokens, and a directive needs none of these changes.
2. It is not decided which removed layer gives a block its layer when two removed layers have different variants without `@stays`, or the same variant with different payloads. The built-in enums have one other variant without a payload, so they do not raise the question. One option accepts `@stays` only in an enum with exactly one other variant, which has no payload. This option replaces the fourth condition and rejects `Denied(String)`. The other option keeps this doc. The walk of `valueOfBlock` in [pr-remove-layers-in-runtime.md](./pr-remove-layers-in-runtime.md) then decides. The value that the walk records first counts, and the walk follows the selections in the order of their aliases.
3. It is not decided which enum of a demo gets the declaration. `demos/presidents` and the test plugin have no enum with a type parameter today.
