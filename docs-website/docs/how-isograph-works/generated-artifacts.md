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
    8776e1938b0f32c5.ts
  loadables/
    e41582c70e86fda3/
      loadable.ts
  sources/
    built_ins.iso
```

- `entities` has one folder for each entity that has fields. The folder of a field has the name of the field. A member of a struct has no folder.
- `every_type`, which is not in this app, has the fields that are declared on every type, such as `field<T> T.describe`. The field `describe` is in `every_type/fields/describe`.
- `record_plans` has one file for each distinct plan. The name is a hash of the selection sets that read from the record, so records with equal selection sets share a file. If a plugin adds a step to a plan or to a plan below it, only `fn`s with the same plan use the file, and the name is a hash of the plan of the `fn` and of the index of the plan below it.
- `loadables` has one folder for each distinct text of a `fn` literal. [Loadables](#loadables) explains the name.
- `plugins`, which is not in this app, has one folder for each plugin that generates files. A plugin returns the list of the files that it needs with each field and each type that it defines, and with the steps that it adds to the [plan](#record-plans) of a `fn`. The function of the field, the opaque type and the function of the step are each an export of one of these files. The list can contain other files, such as one that these files import. The compiler writes them as `plugins/<plugin>/<name>.ts`, and a `/` in the name is a folder. It writes the files of a field only if a literal selects the field. It always writes the files of a type, because `types.ts` imports an opaque type from one of them, and it always writes the files that a plugin returns for the plan of a `fn`. The plugin chooses the name of each file and of each export, and one file can have several exports. The plugin can ask the compiler to add a hash of the content to the name, as in `requests/PetPage_e7c7e121ea050df0.ts`. Such a name changes with the content. Your code can import other exports of a file without a hash, such as a function that creates a value of the type.
- `sources/built_ins.iso` declares the built-in types, such as `Option<T>`. An editor opens this file when you go to the definition of one of them.
- A field on one instance of a generic type has a suffix. `field Option<Pet>.foo` is in `entities/Option/fields/foo$Pet`.

## When the compiler writes

The compiler updates the files only if the whole project has no errors. After an error, the files of the last compilation without errors stay in place. `sources/built_ins.iso` is an exception, because it does not depend on the project.

It deletes each file in `__isograph` that it did not generate, and restores each file that somebody changed or deleted. So `__isograph` must not contain files of your own, and two configs must not share an `output_directory`.

The order of the declarations in the source does not change the generated files.

## `iso.ts`

This file exports the `iso` function. It has one overload for each literal, so TypeScript knows the type of each call.

```ts title="src/__isograph/iso.ts"
export function iso<T>(
  literal: T & MatchesWhitespaceAndString<'field Pet.Avatar', T>,
): IdentityWithInput<Pet__Avatar__param>;
// …
export function iso<T>(
  literal: T & MatchesExactString<`fn(id: PetId) => PetPage(id)`, T>,
): typeof loadable__e41582c70e86fda3;
```

The function itself throws an error. The Babel plugin replaces every call, so the app never calls it.

## `types.ts`

This file has a TypeScript type for each entity. [Types and fields](../fields.md#in-typescript) describes the types.

```ts title="src/__isograph/types.ts"
export type Kennel = {
  readonly number: number;
  /** The date in the format 2026-12-31. */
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
    readonly name: string;
    readonly photoUrl: string;
  }>;
  readonly parameters: {};
  readonly self: PetId;
};
```

`parameters_type.ts` has the type of the parameters. It exists only for a field that has parameters.

As in `types.ts`, a key has its `@description` as a comment above it. A key of `data` has the description of the field that it selects, so TypeScript shows it on hover of `name` in `useCell(data).name`. A key in `parameters_type.ts` has the description of its parameter.

`output_type.ts` has the type that a selection of the field receives. The compiler does not know what a function returns, so the file imports the function and lets TypeScript infer the type.

```ts title="src/__isograph/entities/Pet/fields/Avatar/output_type.ts"
import type { Avatar as resolver } from '../../../../../pets/Avatar.tsx';

export type Pet__Avatar__output_type = ReturnType<typeof resolver>;
```

## Record plans

A record plan lists what the runtime does with one record. `steps` has one entry for each value that the runtime constructs or reads, in order. `selectionSets` says which of these values each selection set receives. This is the plan of ``iso(`fn(id: PetId) => PetPage(id)`)``:

```ts title="src/__isograph/record_plans/8776e1938b0f32c5.ts"
import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { pet as Root__pet__resolver } from '../../data/requests.ts';
import { PetPage as Root__PetPage__resolver } from '../../pets/PetPage.tsx';
import record_plan__fb78d64ed65e9e96 from './fb78d64ed65e9e96';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan =>
  (recordPlan ??= {
    steps: [
      {
        kind: 'ConstructDisposableField',
        field: Root__pet__resolver,
        selfKey: null,
        args: [
          [
            'id',
            {
              kind: 'Variable',
              index: 0 as VariableIndex,
            },
          ],
        ],
        data: null,
        nested: record_plan__fb78d64ed65e9e96,
      },
      {
        kind: 'ConstructOpaqueField',
        field: Root__PetPage__resolver,
        selfKey: null,
        args: [
          [
            'id',
            {
              kind: 'Variable',
              index: 0 as VariableIndex,
            },
          ],
        ],
        data: [
          {
            alias: 'pet' as SelectionName,
            valueIndex: 0 as ValueIndex,
          },
        ],
      },
    ],
    selectionSets: [
      readFields([
        {
          alias: 'value' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ]),
    ],
  });
```

The first step constructs `Root.pet`. `args` is a list with one pair of a name and a value for each parameter of the field, in the order of the declaration. Here `id` is the variable with the index 0, which is the first parameter of the `fn` literal. A value can also name a global, as in `{ kind: 'Global', name: 'cache' }`. The runtime reads such a value from the object of [globals](../parameters.md#globals). `nested` is the plan for the pet. The second step constructs `Root.PetPage`, whose `data` has the value of the first step under the key `pet`. `selfKey` is the name of the member with `@id`, or `null` if `self` is the whole record.

There are five kinds of steps:

- `ConstructField` and `ConstructDisposableField` are for fields with `to`. A `ConstructField` step also reads a member of a struct.
- `ConstructOpaqueField` and `ConstructDisposableOpaqueField` are for fields without `to` and for the steps that a plugin adds.
- `Loadable` is for a selection with `fn` in front. It constructs the function that the component receives.

The two `Disposable` kinds are for fields with `@disposable` and for added steps whose function returns a value and its cleanup.

A plugin of the compiler can add steps at any place in a plan. If such a step is the last one in the plan of a `fn`, the compiler adds a `ConstructOpaqueField` step after it that returns the value of the `fn`.

A plan imports the function of each field from your source file, with the extension of the file. It imports the function of a field that a plugin defines, and of a step that a plugin adds, from the folder `plugins`. TypeScript needs [an option](../quickstart.md#allow-imports-with-a-typescript-extension) for such an import.

## Loadables

The file of a `fn` literal exports the function that the app calls.

```ts title="src/__isograph/loadables/e41582c70e86fda3/loadable.ts"
export default (globals: {}, ...parameters: readonly [id: PetId]) =>
  execute(
    record_plan__8776e1938b0f32c5().steps,
    parameters,
    globals,
    null,
  ) as ItemCleanupPair<Root__PetPage__output_type>;
```

The type of `globals` has one property for each [global](../parameters.md#globals) that the page reaches. This page has none.

The name of the folder is the first 16 hexadecimal digits of the SHA-256 hash of the text of the literal. A change of whitespace changes the hash.

## `tsconfig.json`

The folder has its own `tsconfig.json`, so an editor does not report unused variables in the generated files. `tsc` uses your own `tsconfig.json`.
