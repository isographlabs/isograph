# The Isograph config

A project that uses Isograph has a config file. The compiler, the editors and the Babel plugin read it.

## Example

```json
{
  "source_files": [
    "src/**/*.iso",
    "src/**/*.ts",
    "src/**/*.tsx",
    "!src/**/*.test.ts"
  ],
  "output_directory": "src"
}
```

With this config, the compiler reads the `iso` literals of the files in `src` and writes the generated files into `src/__isograph`.

## Name and location

The file is named `isograph.config.json`, `isograph.config.js` or `isograph.config.ts`. If one folder contains several of them, the first name in this list wins.

A command uses the nearest config in the current folder or a folder above it. `isograph config-path` prints the path of that config. The flag `--config <path>` names another file. Its name can be different, but its extension must be `.json`, `.js` or `.ts`. The Babel plugin finds only the three standard names.

## Keys

The config has four keys. The compiler rejects any other key.

### `source_files`

This key is required. It is a list of patterns, relative to the folder of the config.

- `*` matches any characters except `/`, so `src/*.ts` matches `src/name.ts` and not `src/pets/name.ts`. `**` matches any number of folders. It has to be a whole part of the path, so `src/**.ts` is an error.
- A pattern cannot start with `/`, and no segment of a pattern can be `.`, so `./src/*.ts` and `src/./*.ts` are errors.
- A pattern that starts with `!` excludes files. If several patterns match a file, the last one decides.
- A source file has the extension `.iso`, `.ts`, `.tsx`, `.mts`, `.cts`, `.js`, `.jsx`, `.mjs` or `.cjs`. The compiler ignores other files, even if a pattern matches them.
- The compiler ignores files outside the folder of the config, and the files in `__isograph`.
- The compiler skips symbolic links, so it does not read a file that only a link leads to.

### `output_directory`

This key is optional. It is a path relative to the folder of the config. The compiler creates the folder `__isograph` inside it. Without this key, `__isograph` is next to the config.

:::warning
The compiler deletes every file in `__isograph` that it did not generate from this config. Do not put your own files there, and use another `output_directory` for each config.
:::

### `plugins`

This key is optional. It contains one key for each plugin that the project uses, and the plugin decides what the value can be. A key in the value that the plugin does not know is an error. A plugin is compiled into the compiler, and a name that the compiler does not have is an error. The compiler `isograph` has the plugin [`graphql`](#the-plugin-graphql). To use a plugin of your own, [build a compiler that contains it](./plugins/writing-a-plugin.md).

A plugin can need files, such as a schema. A relative path of such a file starts at the folder of the config.

- A file that does not exist or that cannot be read is an error at the value of the plugin.
- An error that the plugin finds in a file is reported at its place in that file. While there is one, the compiler does not write generated files.
- Do not put such a file in `__isograph`. The compiler deletes every file there that it did not generate.
- The file can be outside the folder of the config, and it can be a link. The running compiler notices a change of it there too.
- `isograph format` does not change the files of plugins.

#### The plugin `graphql`

This plugin reads a GraphQL schema and reports the first syntax error of each definition. It defines these types and fields:

- An object type with a field `id: ID!` is a struct with the member `id`. Its other fields are fields on the struct.
- The fields of the query type are fields on `Root`. This type is `Query`, unless a `schema` definition has another one.
- `String` and `ID` are `string` in TypeScript, `Int` and `Float` are `number`, and `Boolean` is `boolean`. A list is a `ReadonlyArray`. A type that can be null is an `Option`, so the value of `nickname: String` is an `Option<string>`.
- If `T` is a type with an ID, a field of type `T!` or `[T!]!` is a field `to T`, and a field of type `T` is a field `to Option<T>`.
- An argument is a parameter, such as `id: String` for `id: ID!` and `first: Option<Number>` for `first: Int`. A selection passes every argument, and the plugin ignores a default value in the schema.
- The description of a field in the schema is the description of the field in iso. The editor shows it on hover.

It does not define a field of any other type, or a field with an argument that is not made of these scalars, yet. A selection of such a field is an error with that type.

Go to definition on a type, a member or a field that the plugin defines opens its name in the schema. A rename of one of them is refused.

The value of each field is a `ReadonlyCell<PromiseWrapper<...>>`, which reads from the global `graphqlStore`. It is pending until the store has a value, and a later value reaches the components that read the field. The file `__isograph/plugins/graphql/store.ts` exports `createGraphQLStore`. A call of a `fn` that constructs a field of the query type sends one request for the GraphQL fields that the call constructs. It calls the global `graphqlFetch` with the text and the variables, and writes the response into the store. If the request fails, each of its fields that has no value throws the error, until the next request for that field. The app passes both globals:

```ts
const graphqlStore = createGraphQLStore();
const graphqlFetch: GraphQLFetch = (query, variables) =>
  fetch('/graphql', {
    method: 'POST',
    headers: { 'content-type': 'application/json' },
    body: JSON.stringify({ query, variables }),
  }).then((response) => response.json());

const [Page, cleanup] = iso(`fn(id: String) => VicePresidentsPage(id)`)(
  { graphqlStore, graphqlFetch },
  '3',
);
```

A nested `fn` [captures](./loadable-fields.md) a field that the enclosing selection set selects with the same arguments and the same selection set. In `field Root.Page { vicePresidents { name }, refresh: fn() => vicePresidents { name } }`, a call of `refresh` therefore sends no request and does not fetch again.

A nested `fn` on an object sends a request for the fields of this object that it constructs. The request finds the object with `node(id)`. In `field VicePresident.Card { name, load: fn() => { name, homeState } }`, a call of `load` captures `name` and sends this request:

```graphql
query ($id: ID!) {
  node(id: $id) {
    ... on VicePresident {
      id
      homeState
    }
  }
}
```

The query type needs the field `node(id: ID!): Node`, and the type of the object has to implement the interface `Node`. If the server returns `null` for `node`, the request has failed.

The plugin does not support every selection yet. A page waits forever for a field of the schema that no request contains, and the compiler reports no error. This happens in these cases:

- A field that is not from the plugin leads to an object of the schema. No query contains the fields of that object, also if the field is selected inside a query. Only a nested `fn` on that object requests the fields that it constructs.
- A nested `fn` is on an object whose type does not implement `Node`, or the query type does not have the field `node(id: ID!): Node`. The nested `fn` sends no request for the object.
- A nested `fn` is around the `when` of a link that can be `null`, as in `vicePresident(id) { load: fn() => when Some { homeState } }`. This nested `fn` is on the `Option` and not on the object, and sends no request. In `vicePresident(id) { when Some { load: fn() => homeState } }`, the nested `fn` is on the object and sends one.
- A component contains itself through a link, such as `field Person.Tree { name, friend { Tree } }`. The query covers one level: it has the fields of the person, and only the ID of the friend.
- Another request changes a link to an object, or adds an object to a list, without the fields that a mounted page reads from that object.

This is a config with the plugin:

```json
{
  "source_files": ["src/**/*.ts", "src/**/*.tsx"],
  "plugins": {
    "graphql": {
      "schema": "schema.graphql",
      "schema_extensions": ["schema-extension.graphql"]
    }
  }
}
```

- `schema` is required. It is the path of the schema in the GraphQL schema language.
- `schema_extensions` is optional. It is a list of paths of files that add to the schema, for example with `extend type`.

### `$schema`

This key is optional. It is the path or the URL of a JSON schema, and an editor uses it to complete and check the config. The compiler ignores its value. The schema is [`libs/isograph-compiler/isograph-config-schema.json`](https://github.com/isographlabs/isograph/blob/i2/libs/isograph-compiler/isograph-config-schema.json) in the Isograph repository.

## A config in JavaScript or TypeScript

The file exports the config as its default export. This is an `isograph.config.ts`:

```ts
const folder: string = 'src';

export default {
  source_files: [`${folder}/**/*.ts`, `${folder}/**/*.tsx`],
  output_directory: folder,
};
```

The compiler runs the file with the first of these programs that it finds on your `PATH`: `bun`, `deno` and `node`. If the package `tsx` is installed in the project, `node` uses it. Without `tsx`, a config in TypeScript needs Node 22.18 or later. Of version 23, it needs 23.6 or later. This command installs `tsx`:

```sh
pnpm add --save-dev tsx
```

## Changing the config

The daemon reads the config again when the file changes. If the new config is not valid, `isograph errors` prints the reason, for example for the key `output_dir`:

```text
isograph.config.json:1:47: The config is not valid: unknown field `output_dir`, expected one of `$schema`, `source_files`, `output_directory`, `plugins` at line 1 column 47
{ "source_files": ["src/**/*.ts"], "output_dir": "src" }
                                              ^

1 error
```

After a change of `output_directory`, the compiler writes a new `__isograph` folder and leaves the old one in place. Delete the old folder yourself.
