# Generated files

:::warning
The content of the generated files can change in any version.
:::

The compiler writes its files into a folder named `__isograph`. The folder is inside the `output_directory` of [the config](../isograph-config.md#output_directory).

An app imports two of these files:

- `__isograph/iso`, for the `iso` function
- `__isograph/types`, for the types of the entities

The [Babel plugin](./babel-plugin.md) adds the imports of the files in `loadables`.

## Layout

This is a part of the folder for the app in [the introduction](../index.md):

```text
__isograph/
  iso.ts
  types.ts
  tsconfig.json
  entities/
    Pet/
      fields/
        Avatar/
          param_type.ts
          output_type.ts
    Root/
      fields/
        pet/
          param_type.ts
          parameters_type.ts
          output_type.ts
  record_plans/
    d3356a1d6c6a6799.ts
  loadables/
    e41582c70e86fda3/
      loadable.ts
```

- `entities` has one folder for each entity that has fields. The folder of a field has the name of the field.
- `every_type`, which is not in this app, has the fields that are declared on every type, such as `field<T> T.describe`. The field `describe` is in `every_type/fields/describe`.
- `record_plans` has one file for each distinct plan. The name is a hash of the plan, so equal plans share a file.
- `loadables` has one folder for each distinct text of a `fn` literal. The name is a hash of the text.
- A field on one instance of a generic type has a suffix. `field Option<Pet>.foo` is in `entities/Option/fields/foo$Pet`.

## When the compiler writes

The compiler writes files only if the whole project has no errors. After an error, the files of the last compilation without errors stay in place. If the config has no `output_directory`, the compiler checks the project and writes no files.

It deletes each file in `__isograph` that it did not generate, and restores each file that somebody changed or deleted. So `__isograph` must not contain files of your own, and two configs must not share an `output_directory`.

The order of the declarations in the source does not change the generated files.

## `iso.ts`

This file exports the `iso` function. It has one overload for each literal, so TypeScript knows the type of each call.

```ts title="src/__isograph/iso.ts"
export function iso<$3$T>(
  literal: $3$T & MatchesWhitespaceAndString<'field Pet.Avatar', $3$T>,
): IdentityWithInput<Pet__Avatar__param>;
// …
export function iso<$3$T>(
  literal: $3$T & MatchesExactString<`fn(id: PetId) => PetPage(id)`, $3$T>,
): typeof loadable__e41582c70e86fda3;
```

The function itself throws an error. The Babel plugin replaces every call, so the app never calls it.

## `types.ts`

This file has a TypeScript type for each entity. [Types and fields](../fields.md#in-typescript) describes the types.

```ts title="src/__isograph/types.ts"
export type Kennel = {
  readonly number: number;
  readonly pickup: string;
} & {
  readonly [nominal]: readonly ['Kennel'];
};
// …
export type PetId = string & {
  readonly [nominal]: readonly ['PetId'];
};
```

The `nominal` property exists only in the types. It prevents TypeScript from accepting a plain string as a `PetId`.

## The files of a field

`param_type.ts` has the type of the object that the function of the field receives.

```ts title="src/__isograph/entities/Pet/fields/Avatar/param_type.ts"
export type Pet__Avatar__param = {
  readonly data: ReadonlyCell<{
    readonly name: ReturnType<typeof Pet__name__read<string>>;
    readonly photoUrl: ReturnType<typeof Pet__photoUrl__read<string>>;
  }>;
  readonly parameters: readonly [];
  readonly self: Pet;
};
```

`parameters_type.ts` has the type of the parameters. It exists only for a field that has parameters.

`output_type.ts` has the type that a selection of the field receives. The compiler does not know what a function returns, so the file imports the function and lets TypeScript infer the type.

```ts title="src/__isograph/entities/Pet/fields/Avatar/output_type.ts"
import type { Avatar as resolver } from '../../../../../pets/Avatar.tsx';

export type Pet__Avatar__output_type = ReturnType<typeof resolver>;
```

## Record plans

A record plan lists what the runtime does with one record. `steps` has one entry for each field that the runtime constructs, in order. `selectionSets` says which of the constructed values each selection set receives. This is the plan of ``iso(`fn(id: PetId) => PetPage(id)`)``:

```ts title="src/__isograph/record_plans/d3356a1d6c6a6799.ts"
import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { pet as Root__pet__resolver } from '../../data/requests.ts';
import { PetPage as Root__PetPage__resolver } from '../../pets/PetPage.tsx';
import record_plan__f28569a434106c5e from './f28569a434106c5e';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan =>
  (recordPlan ??= {
    steps: [
      {
        kind: 'ConstructDisposableField',
        field: Root__pet__resolver,
        args: [
          {
            kind: 'Variable',
            index: 0,
          },
        ],
        data: null,
        nested: record_plan__f28569a434106c5e,
      },
      {
        kind: 'ConstructOpaqueField',
        field: Root__PetPage__resolver,
        args: [
          {
            kind: 'Variable',
            index: 0,
          },
        ],
        data: [
          {
            alias: 'pet' as SelectionName,
            valueIndex: 0,
          },
        ],
      },
    ],
    selectionSets: [
      readFields([
        {
          alias: 'value' as SelectionName,
          valueIndex: 1,
        },
      ]),
    ],
  });
```

The first step constructs `Root.pet` with the first parameter. `nested` is the plan for the pet. The second step constructs `Root.PetPage`, whose `data` has the value of the first step under the key `pet`.

There are four kinds of steps. `ConstructField` and `ConstructDisposableField` are for fields with `to`. `ConstructOpaqueField` and `ConstructDisposableOpaqueField` are for fields without `to`. The two `Disposable` kinds are for fields with `@disposable`.

A plan imports the function of each field from your source file, with the extension of the file. TypeScript needs [an option](../quickstart.md#allow-imports-with-a-typescript-extension) for such an import.

## Loadables

The file of a `fn` literal exports the function that the app calls.

```ts title="src/__isograph/loadables/e41582c70e86fda3/loadable.ts"
export default (
  environment: Environment,
  ...parameters: readonly [id: PetId]
) =>
  environment.store.execute(
    record_plan__d3356a1d6c6a6799().steps,
    parameters,
    null,
  ) as ItemCleanupPair<Root__PetPage__output_type>;
```

The name of the folder is the first 16 hexadecimal digits of the SHA-256 hash of the text of the literal. A change of whitespace changes the hash.

## `tsconfig.json`

The folder has its own `tsconfig.json`, so an editor does not report unused variables in the generated files. `tsc` uses your own `tsconfig.json`.
