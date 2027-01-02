# A GraphQL input object can be an argument

This is built, as [PR 2577](https://github.com/isographlabs/isograph/pull/2577).

An input object of the schema is an iso struct with the same name, and a literal can select a field that has the input object, or lists of it, as an argument. This example uses the [schema of Pets](../../../demos/pets/schema.graphql).

```ts
export const DogCount = iso(`
  field Root.DogCount(age: Number) => {
    Cell* Result* Async* pets(
      Option.Some(
        PetFilter {
          species: Option.Some([Species.DOG])
          minimumAge: age
          hasBestFriend: Option.None
        }
      )
      PetOrder.NAME
      10
      Option.None
    ) {
      totalCount
    }
  }
`)(({ data }) => data);
```

The plugin writes the known members into the query and sends the parameter as a variable. The alias is shortened here.

```graphql
query ($v0: Int!) {
  pets____filter___o_…: pets(
    filter: { minimumAge: $v0, species: [DOG] }
    orderBy: NAME
    first: 10
  ) {
    totalCount
  }
}
```

A parameter can also supply the whole filter. The variable then has the type `PetFilter`, and its value is an object such as `{ minimumAge: 8, species: ['DOG'] }`. Both conversions sort the members by name, so equal values read the same field of the store in whatever order the author or the app writes the members.

## The definition

```iso
struct PetFilter {
  hasBestFriend: Option<Boolean>
  minimumAge: Number
  species: Option<Array<Species>>
}
```

- The members are the fields of the input object, also those from `extend input`. They have the types that arguments have, and the descriptions of the schema.
- A value has every member, also one with a default such as `minimumAge: Int! = 0`. `Option.None` [leaves a member out](./pr-graphql-argument-omission.md), and the server applies its default.
- An input object can contain itself, as in `or: [PetFilter]`.
- An input object exists in iso only if the plugin supports the type of every member. If one of them is a [custom scalar](../../pending/graphql-plugin/pr-graphql-scalars.md), a selection of a field with this argument keeps the error `… which the GraphQL plugin does not support yet.`

One memo finds the supported types. It starts with all supported [enums](./pr-graphql-enum-arguments.md) and all input objects, and removes each input object with an unsupported member until nothing changes. The plugin reads one name from the result.

```rust
#[memo]
fn supported_inputs(db, client, config) -> BTreeSet<EntityName>;

#[memo]
fn is_supported_input(db, client, config, name: EntityName) -> bool;
```

## The conversion of a variable

```ts
// entities/PetFilter/input.ts
export const PetFilter$input: ConvertInput = (value) =>
  inputObject(value, [
    { name: 'hasBestFriend' as ArgumentName, convert: inputOption((value) => value) },
    { name: 'minimumAge' as ArgumentName, convert: (value) => value },
    { name: 'species' as ArgumentName, convert: inputOption(inputList(Species$input)) },
  ]);
```

[inputObject](../../../crates/graphql_plugin/src/inputObject.ts) converts each listed member and leaves out a member whose result is `undefined`. An item that is `Option.None` in a list stays null.

`Plugin::field` returns the files of all enums and input objects that the arguments of the field reach, and `Plugin::entity` returns none for them. The compiler writes the files of the selected fields, so an input object that no selection needs has no file.

```rust
#[memo]
fn reached_input_files(db, client, config, name: EntityName)
    -> Vec<PluginFile<TypeScriptHostLanguage>>;
```

## Pets and verification

[HomePage](../../../demos/pets/src/HomePage.tsx) selects its six pets with `pets(Option.None, PetOrder.NAME, 6, Option.None)` and sends one request.

The fixture [graphql-input-object-arguments](../../../crates/isograph_cli/tests/fixtures/compile/graphql-input-object-arguments) runs against a server with nested and recursive input objects, parameters in members, omitted members, null items and default values. In [graphql-unsupported-arguments](../../../crates/isograph_cli/tests/fixtures/compile/graphql-unsupported-arguments), an input object with a custom scalar, and one that contains it, give the error.
