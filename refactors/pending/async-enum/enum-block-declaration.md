# An enum declares that it can stand in front of a selection set

This PR adds the directive `@block` for a variant of an enum. An enum that has a variant with `@block` can stand in front of a selection set, and that variant holds the value that stays when a layer of the enum is removed. `built_ins.iso` gets the directive on `Ready`, `Ok` and `Some`, so the rules for a block need no list of these three enums, and an enum of a project or of a plugin declares the same fact in the same way. The PR accepts and validates the declaration and changes no other behavior. [enum-layers-in-selection-sets.md](./enum-layers-in-selection-sets.md) is the design, which this doc calls the main doc. Nothing in this doc is built, and nothing has run.

## The code today

- `built_ins.iso` declares `Async<T>`, `Option<T>` and `Result<T>` with `@readonly` and `@description` ([built_ins.iso](../../../crates/isograph_compiler/src/built_ins.iso#L5-L34)). Only the text of each description says that `Ready`, `Some` and `Ok` hold the value of type `T`.
- A variant can end with directives ([types.rs](../../../crates/isograph_parser/src/types.rs#L92-L104)). Validation accepts `@description` and `@source` there ([accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L35)).
- `@id` is a directive on one key of a struct, and it states a fact about the struct. A second `@id` is an error of the declaration ([declaration.rs](../../../crates/isograph_compiler/src/declaration.rs#L282-L291)). A plugin states the same fact in `Struct.id` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L399-L412)).
- A plugin returns an enum as `EntityBody::Enum(BTreeMap<VariantName, Variant>)` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L394-L396)). An enum of a literal and an enum of a plugin become the same `EntityDefinitionBody::Enum` ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L126-L135), [for a plugin](../../../crates/isograph_compiler/src/entity_definition.rs#L170-L179)).
- An error in a type of a plugin has the form ``The plugin `{plugin}` gives the entity `{name}` the {part}. {error}`` ([plugin.rs](../../../crates/isograph_compiler/src/plugin.rs#L1481-L1522)).

## The declaration

```iso
enum Async<T> @readonly @description(
  "A value that can still be loading. It is `Ready` with a value of type `T`, or `Pending`."
) {
  Pending
  Ready(T) @block
}
```

`Option` gets `Some(T) @block`, and `Result` gets `Ok(T) @block`. A project writes the same directive:

```iso
enum Access<T> {
  Denied
  Granted(T) @block
}
```

- `@block` takes no arguments, and only a variant accepts it.
- An enum that has a variant with `@block` can stand in front of a selection set, as a starred enum and as an enum that introduces a name: `Access*` and `Access(*granted)`.
- The variant with `@block` holds the object of the block, as `Ready`, `Ok` and `Some` do in the main doc. Where a layer of the enum is removed from a field, the payload of this variant is the value that stays.
- The compiler infers nothing from the variants. `Access<T>` without the directive cannot stand in front of a selection set, although it has the shape of `Option<T>`.
- The directive decides nothing else. Every enum with a type argument can be gone through to its type argument, and `match` and `when` work on every enum, as the main doc states.

## The conditions

The declaration is accepted under four conditions. Each enum below breaks one of them.

- `enum Access<T> { Denied(T) @block, Granted(T) @block }` gives ``An enum accepts `@block` on only one variant.`` at each `@block` after the first one.
- `enum Access<T, E> { Denied(E), Granted(T) @block }` gives ``A variant accepts `@block` only in an enum with exactly one type parameter, as in `enum Access<T>`.`` at the `@block`. A block has one object, and that object is the type argument of the block's layer, as in `Access<{ … }>`. Nothing gives a second type parameter its argument.
- `enum Access<T> { Denied, Granted(Array<T>) @block }` gives ``The payload of a variant with `@block` is the type parameter of the enum, as in `Granted(T)`.`` at the payload, or at the `@block` of a variant without a payload. The payload is the object of the block, and it is the value that stays at a field.
- `enum Access<T> { Denied(T), Granted(T) @block }` gives ```Granted` has `@block`, so the payload of another variant cannot contain the type parameter `T`.`` at the `T` of `Denied`. The next section gives the reason.
- `declaration_errors` reports the four errors, as it reports a second `@id` today. An `@block` in another place or with an argument gets the errors that every directive gets ([accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L70-L104)), such as ``Record keys do not accept the directive `@block`.``

## What each variant means for a block

The section `The value of a block` of the main doc states the rule for `Pending`, `Err` and `None`. With the declaration, the rule is the same for every enum.

- The layer of a block has the variant with `@block` when no removed layer of the enum has another variant. Its payload is what the later enums of the block and the selection set give.
- When a removed layer of the enum has another variant, the layer of the block is the value of that removed layer, with its payload. `Pending`, `Err`, `None` and `Denied` have no payload, so this value is the variant with `null`, as in `{ kind: 'Access.Denied', value: null }`.
- If `Denied` were `Denied(String)`, a removed layer with the value `{ kind: 'Access.Denied', value: 'expired' }` would give the block this same value. The removed layer has the type `Access<Root>` and the block has the type `Access<{ … }>`. One value has both types only if the payload of `Denied` does not contain `T`, which is the fourth condition.

[enum-block-syntax.md](./enum-block-syntax.md) accepts the text of this field, and [enum-block-transformation.md](./enum-block-transformation.md) gives its block the type and the values in the comments.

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

## The code that the PR adds

```rust
// crates/isograph_compiler/src/directive_set.rs
pub enum Directive {
    Block, // new
    // Description, Disposable, Global, Id, Provided, Readonly and Source as today
}

// crates/isograph_compiler/src/plugin.rs
pub enum EntityBody {
    // Opaque, Wrapper and Struct as today
    Enum(Enum), // was Enum(BTreeMap<VariantName, Variant>)
}
/// The variants of an enum, such as `enum Mood { Happy, Hungry(Food) }`.
pub struct Enum {
    /// The variant with `@block`, such as `Granted(T) @block`. With it, an
    /// author can write the enum in front of a selection set, as in
    /// `Access* { name }`. The enum then has exactly one type parameter. The
    /// payload of this variant is that parameter, and no other payload
    /// contains it.
    pub block: Option<(VariantName, Variant)>,
    /// The other variants.
    pub variants: BTreeMap<VariantName, Variant>,
}
```

- `DirectiveTarget::Variant` accepts `Directive::Block`. Its hover text is ``Only enum variants accept `@block`. It takes no arguments. The enum can stand in front of a selection set, and this variant holds the object of that selection set. An enum has at most one variant with `@block`. The enum has exactly one type parameter, and it is the payload of this variant.``
- `Enum.block` has the form of `Struct.id`, so a plugin cannot write down two variants with `@block`. The other three conditions are errors of the plugin, in the form of today and with the sentences above, such as ``The plugin `test` gives the entity `Access` the variant `Granted(String)` with `@block`. The payload of a variant with `@block` is the type parameter of the enum, as in `Granted(T)`.``

## What follows

- In this PR, only the four checks read which variant has `@block`. `definition_of_plugin_entity` puts the variant of `block` among the other variants, as it puts the member of `id` among the members today ([entity_definition.rs](../../../crates/isograph_compiler/src/entity_definition.rs#L156-L158)). [enum-block-syntax.md](./enum-block-syntax.md) adds the memo that returns the variant for one enum, together with its first reader.
- Completion offers `@block` after a variant, because it offers each accepted directive of the place ([accepted_directives.rs](../../../crates/isograph_compiler/src/validation/accepted_directives.rs#L43-L68)). Hover on `@block` shows the text above ([directive_set.rs](../../../crates/isograph_compiler/src/directive_set.rs#L44-L64)).
- The PR changes the API for plugins, so it updates `docs-website/docs/plugins/plugin-api.md` and `writing-a-plugin.md`. The test plugin and the test profile build `EntityBody::Enum` ([lib.rs](../../../crates/isograph_test_plugin/src/lib.rs#L216), [test_profile.rs](../../../crates/isograph_compiler/src/test_profile.rs#L252)), and both change to the new struct. The paragraph on directives in `mental-model.md` gets `@block`.

## Not decided

- The form of the declaration is not decided. This doc uses the directive `@block` on the variant. Each alternative changes the following.
  - Another name for the directive changes only the name.
  - A directive on the enum with the variant as its argument, as in `enum Access<T> @block("Granted")`, needs a string. An argument of a directive is a value, and a bare `Granted` is read as a variable, which a directive does not accept ([directive_set.rs](../../../crates/isograph_compiler/src/directive_set.rs#L290-L293)). This form adds an error for a string that is no variant of the enum, and a rename of the variant has to rewrite the string.
  - One directive on the enum and a second one on the variant are two places that have to agree. This form adds an error for each one without the other.
  - A syntax of its own, such as a keyword before the variant, changes the parser, the formatter and the recorded tokens. A directive needs none of these changes.
- It is not decided which removed layer gives a block its layer when two removed layers have different variants without `@block`, or the same variant with different payloads. The built-in enums have one other variant without a payload, so they do not raise the question. One option accepts `@block` only in an enum with exactly one other variant, which has no payload. This option replaces the fourth condition and rejects `Denied(String)`. The other option keeps this doc and defines an order in [enum-block-transformation.md](./enum-block-transformation.md). The written order of the selections cannot be that order, because it has no meaning today.
- It is not decided whether this PR changes a demo. `demos/presidents` and the test plugin have no enum with a type parameter. One option adds such an enum with `@block` to both, and nothing selects it until a block uses it. The other option leaves the demos as they are, and a test of the compiler covers an enum of a project and an enum of a plugin.
