// Query.HomePage and every entity and field its selection reaches, written in the { value, map } design: the iso
// literals the user writes, converted by hand. Each literal sits in a comment directly above the code it turns into;
// there is no compiler and no Babel plugin, and there is no schema: every entity and every field, scalars included, is
// declared here, and so are the load plan's types and `loadEntrypoint`.
//
// A field returns `[{ value, map }, cleanup]`. When a field with braces under it is constructed, the runtime calls
// `map` to run the field's steps on each record and build each of its selection sets there. For each selection set, the
// runtime calls `map` again on that result to take that selection set's object. A use site without braces gets
// `value`. So `map` must compose: `map(map(value, f), g)` equals
// `map(value, (record) => g(f(record)))`. `map` must not mutate `value`, and the field must not call the function `map`
// is given after the field's cleanup ran. A field receives `{ data, parameters, self }`: its braces' value, its
// arguments, and its record's backing data.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type Args,
  type ArgumentName,
  type ArgumentValue,
  type PromiseWrapper,
  readPromise,
  type SelectionName,
  type Variables,
} from '@isograph/runtime';
import { Suspense } from 'react';
import type { Component } from './component';
import { log } from './log';
import { fetchDisposable, mapPromiseWrapper } from './promiseHelpers';

/**
 * What a field constructs: its value, and how a function of a record applies to that value. `R` is the record type the
 * function runs on. The result of `map` depends on `T`, which TypeScript cannot name per `map`, so it is `unknown`;
 * each reader's `data` type states it. `map` also accepts its own result as `value`, with a function of what the
 * earlier function returned.
 */
export type Mappable<V, R> = {
  readonly value: V;
  readonly map: <T>(value: V, getSelectionSet: (record: R) => T) => unknown;
};

/** The map of a value that is itself the record: `name {}` gives `{}`, and `HomePage {}` gives `{}`. */
export const applyDirectly = <V, T>(
  value: V,
  getSelectionSet: (record: V) => T,
): T => getSelectionSet(value);

/**
 * The map of a wrapper of a nullable record: the selection set runs on the record once it resolves, unless it is null.
 */
export const mapNullablePromiseWrapper = <R, T>(
  wrapper: PromiseWrapper<R | null>,
  getSelectionSet: (record: R) => T,
): PromiseWrapper<T | null> =>
  mapPromiseWrapper(wrapper, (record) =>
    record == null ? null : getSelectionSet(record),
  );

/** What one reader of a field asked for. `NoSelectionSet` is a selection of the field without braces. */
export type Reader<C> =
  | { readonly kind: 'NoSelectionSet' }
  | {
      readonly kind: 'SelectionSet';
      readonly read: (constructed: C) => unknown;
    };

/**
 * What a field constructs: a function that returns one result per reader, in order.
 *
 * `construct` constructs the fields under this field on one record. The function calls it once per record, and only
 * when some reader has a selection set.
 *
 * For a `SelectionSet` reader, the result has each record replaced by `reader.read(construct(record))`. For a
 * `NoSelectionSet` reader, the result is whatever the field gives a reader that wrote no braces.
 */
export type FieldMap<R> = <C extends object>(
  construct: (record: R) => C,
  readers: ReadonlyArray<Reader<C>>,
) => ReadonlyArray<unknown>;

/** The steps that run, in order, on one record. */
export type LoadPlan = ReadonlyArray<LoadPlanStep>;

export type LoadPlanStep = ConstructFieldStep | BuildDataStep;

/**
 * Calls a field's function once. `dataIndex` names the `BuildData` step for the field's own braces. `nested`
 * is not null when braces are written under the field: `steps` is the plan for each record the field's value leads
 * to, and `readerSelectionSets` has one entry per distinct braces written under it.
 */
export type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn;
  readonly args: Args;
  readonly dataIndex: number | null;
  readonly nested: {
    readonly steps: LoadPlan;
    readonly readerSelectionSets: ReadonlyArray<SelectionSet>;
  } | null;
};

/** Builds the object for a field's own braces, which a later `ConstructField` step receives as `data`. */
export type BuildDataStep = {
  readonly kind: 'BuildData';
  readonly selectionSet: SelectionSet;
};

export type SelectionSet = ReadonlyArray<Selection>;

/**
 * What one alias of a selection-set object gets, read from the run of the plan the selection set is built from.
 *
 * A selection without braces under it is a `FieldValue`. `fieldIndex` names a `ConstructField` step, and the alias gets
 * that field's value.
 *
 * A selection with braces under it is an `AppliedSelectionSet`. The alias gets the field's value with each record
 * replaced by the object for those braces. `appliedSelectionSetIndex` is its position among the run's applied
 * selection sets: the number of `readerSelectionSets` entries of the earlier steps of the same plan, plus the entry's
 * index within its own field.
 */
type Selection =
  | {
      readonly kind: 'FieldValue';
      readonly alias: SelectionName;
      readonly fieldIndex: number;
    }
  | {
      readonly kind: 'AppliedSelectionSet';
      readonly alias: SelectionName;
      readonly appliedSelectionSetIndex: number;
    };

export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

type ValueAndMap = {
  readonly value: unknown;
  readonly map: (
    value: unknown,
    getSelectionSet: (record: unknown) => unknown,
  ) => unknown;
};

type RunnableField = (input: {
  readonly data: unknown;
  readonly parameters: { readonly [name: ArgumentName]: ArgumentValue };
  readonly self: unknown;
}) => ItemCleanupPair<ValueAndMap>;

/** One execution of one plan on one record. */
type Run = {
  /** By step index. */
  readonly values: ReadonlyArray<unknown>;
  /**
   * One element per entry of the `readerSelectionSets` of each field with braces under it, in step order: the field's
   * value with each record replaced by that entry's object.
   */
  readonly appliedSelectionSets: ReadonlyArray<unknown>;
};

/** Runs each step of `plan` on `record`. Appends each field's cleanup to `cleanups`. */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
  cleanups: Array<() => void>,
): Run {
  const values: Array<unknown> = [];
  const appliedSelectionSets: Array<unknown> = [];
  const run: Run = { values, appliedSelectionSets };
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructField': {
        const parameters: { [name: ArgumentName]: ArgumentValue } = {};
        for (const { name, value } of step.args) {
          parameters[name] = value;
        }
        const [item, cleanup] = (step.field as RunnableField)({
          data: step.dataIndex == null ? null : values[step.dataIndex],
          parameters,
          self: record,
        });
        if (step.nested == null) {
          cleanups.push(cleanup);
        } else {
          const {
            steps: nestedSteps,
            readerSelectionSets: nestedReaderSelectionSets,
          } = step.nested;
          // The nested runs' cleanups stay at this field's position: they run before `cleanup`, and after the
          // cleanups of the steps that run after this field.
          const nestedCleanups: Array<() => void> = [];
          cleanups.push(() => {
            disposeInReverse(nestedCleanups);
            cleanup();
          });
          // On each record the field's value leads to, run the nested steps, which construct every field of the
          // merged selection set once. Then build each reader's object from that one run.
          const objects = item.map(item.value, (target) => {
            const nestedRun = runPlan(
              nestedSteps,
              variables,
              target,
              nestedCleanups,
            );
            return nestedReaderSelectionSets.map((selectionSet) =>
              buildObject(selectionSet, nestedRun),
            );
          });
          for (
            let index = 0;
            index < nestedReaderSelectionSets.length;
            index++
          ) {
            appliedSelectionSets.push(
              // This relies on `map` composing: `objectsOfRecord` is what the function above returned for one record.
              item.map(
                objects,
                (objectsOfRecord) =>
                  (objectsOfRecord as ReadonlyArray<unknown>)[index],
              ),
            );
          }
        }
        values.push(item.value);
        break;
      }
      case 'BuildData': {
        values.push(buildObject(step.selectionSet, run));
        break;
      }
    }
  }
  return run;
}

function disposeInReverse(cleanups: ReadonlyArray<() => void>): void {
  for (let index = cleanups.length - 1; index >= 0; index--) {
    cleanups[index]!();
  }
}

function buildObject(selectionSet: SelectionSet, run: Run): unknown {
  const data: { [alias: SelectionName]: unknown } = {};
  for (const selection of selectionSet) {
    switch (selection.kind) {
      case 'FieldValue':
        data[selection.alias] = run.values[selection.fieldIndex];
        break;
      case 'AppliedSelectionSet':
        data[selection.alias] =
          run.appliedSelectionSets[selection.appliedSelectionSetIndex];
        break;
    }
  }
  return data;
}

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const cleanups: Array<() => void> = [];
  const { values } = runPlan(plan, variables, record, cleanups);
  return [values[values.length - 1], () => disposeInReverse(cleanups)];
}

// An entity's backing data is the `self` its fields receive. The user exports the entity's literal as a const; the
// Babel plugin does not add the export. Fields and generated files import that const as a type and write
// `typeof User` for the backing type. There is no second export of a type. The Query record is backed by null, and a
// User record by the user's JSON. Converted by hand, each literal is a declaration with no run-time value, because
// nothing reads the value.
// export const Query = iso(`entity Query`)<null>();
export declare const Query: null;

// export const User = iso(`entity User`)<{
//   readonly name: string;
//   readonly email: string;
//   readonly bestFriendId: string;
// }>();
export declare const User: {
  readonly name: string;
  readonly email: string;
  readonly bestFriendId: string;
};

// The pointer from the Query record to the signed-in user, selected at two use sites with different braces under it:
// `user { email }` in Header and `user { name bestFriend { name } }` in HomePage. It is constructed once, so /user is
// fetched once. Its map runs its steps on the user's record once, and then builds each use site's object from them.
// `/user` can answer null. A reader with a selection set then gets a wrapper that resolves to null, and `construct` is
// not called.
// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<FieldMap<typeof User>> => {
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
//   return [
//     <C extends object>(
//       construct: (record: typeof User) => C,
//       readers: ReadonlyArray<Reader<C>>,
//     ) => {
//       let constructed: PromiseWrapper<C | null> | null = null;
//       return readers.map((reader) => {
//         switch (reader.kind) {
//           case 'NoSelectionSet':
//             return wrapper;
//           case 'SelectionSet': {
//             constructed ??= mapPromiseWrapper(wrapper, (record) =>
//               record == null ? null : construct(record),
//             );
//             return mapPromiseWrapper(constructed, (fields) =>
//               fields == null ? null : reader.read(fields),
//             );
//           }
//         }
//       });
//     },
//     () => {
//       log('destroying user');
//       cancel();
//     },
//   ];
// });
export const user = (): ItemCleanupPair<FieldMap<typeof User>> => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    <C extends object>(
      construct: (record: typeof User) => C,
      readers: ReadonlyArray<Reader<C>>,
    ) => {
      let constructed: PromiseWrapper<C | null> | null = null;
      return readers.map((reader) => {
        switch (reader.kind) {
          case 'NoSelectionSet':
            return wrapper;
          case 'SelectionSet': {
            constructed ??= mapPromiseWrapper(wrapper, (record) =>
              record == null ? null : construct(record),
            );
            return mapPromiseWrapper(constructed, (fields) =>
              fields == null ? null : reader.read(fields),
            );
          }
        }
      });
    },
    () => {
      log('destroying user');
      cancel();
    },
  ];
};

// Selected under HomePage's `user`.
// export const name = iso(`
//   field User.name
// `)(({
//   self,
// }: {
//   readonly self: typeof User;
// }): ItemCleanupPair<Mappable<string, string>> => {
//   log('constructing name');
//   return [
//     { value: self.name, map: applyDirectly },
//     () => log('destroying name'),
//   ];
// });
export const name = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<Mappable<string, string>> => {
  log('constructing name');
  return [
    { value: self.name, map: applyDirectly },
    () => log('destroying name'),
  ];
};

// Selected under Header's `user`, so that Header's braces under `user` differ from HomePage's.
// export const email = iso(`
//   field User.email
// `)(({
//   self,
// }: {
//   readonly self: typeof User;
// }): ItemCleanupPair<Mappable<string, string>> => {
//   log('constructing email');
//   return [
//     { value: self.email, map: applyDirectly },
//     () => log('destroying email'),
//   ];
// });
export const email = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<Mappable<string, string>> => {
  log('constructing email');
  return [
    { value: self.email, map: applyDirectly },
    () => log('destroying email'),
  ];
};

// Selected in bestFriend's own braces.
// export const bestFriendId = iso(`
//   field User.bestFriendId
// `)(({
//   self,
// }: {
//   readonly self: typeof User;
// }): ItemCleanupPair<Mappable<string, string>> => {
//   log('constructing bestFriendId');
//   return [
//     { value: self.bestFriendId, map: applyDirectly },
//     () => log('destroying bestFriendId'),
//   ];
// });
export const bestFriendId = ({
  self,
}: {
  readonly self: typeof User;
}): ItemCleanupPair<Mappable<string, string>> => {
  log('constructing bestFriendId');
  return [
    { value: self.bestFriendId, map: applyDirectly },
    () => log('destroying bestFriendId'),
  ];
};

// A pointer from a user's record to another user's record, selected under HomePage's `user`. Its own braces,
// `{ bestFriendId }`, are built on the user's record and arrive as `data`. Its value has the same type as `user`'s, so
// it has the same map.
// export const bestFriend = iso(`
//   field User.bestFriend to User {
//     bestFriendId
//   }
// `)(({
//   data,
// }: {
//   readonly data: { readonly bestFriendId: string };
// }): ItemCleanupPair<
//   Mappable<PromiseWrapper<typeof User | null>, typeof User>
// > => {
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>(
//     `/users/${data.bestFriendId}`,
//   );
//   return [
//     { value: wrapper, map: mapNullablePromiseWrapper },
//     () => {
//       log('destroying bestFriend');
//       cancel();
//     },
//   ];
// });
export const bestFriend = ({
  data,
}: {
  readonly data: { readonly bestFriendId: string };
}): ItemCleanupPair<
  Mappable<PromiseWrapper<typeof User | null>, typeof User>
> => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>(
    `/users/${data.bestFriendId}`,
  );
  return [
    { value: wrapper, map: mapNullablePromiseWrapper },
    () => {
      log('destroying bestFriend');
      cancel();
    },
  ];
};

// A client field on Query that HomePage selects. It is the first use site of `user`: `data.user` is what user's map
// returned for `{ email }`. The email is read inside its own boundary.
// export const Header = iso(`
//   field Query.Header {
//     user {
//       email
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly user: PromiseWrapper<{ readonly email: string } | null>;
//   };
// }): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
//   log('creating Header');
//   const Email = () => readPromise(data.user)?.email ?? 'No user';
//   return [
//     {
//       value: () => (
//         <p>
//           Header:{' '}
//           <Suspense fallback="Loading user...">
//             <Email />
//           </Suspense>
//         </p>
//       ),
//       map: applyDirectly,
//     },
//     () => log('destroying Header'),
//   ];
// });
export const Header = ({
  data,
}: {
  readonly data: {
    readonly user: PromiseWrapper<{ readonly email: string } | null>;
  };
}): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
  log('creating Header');
  const Email = () => readPromise(data.user)?.email ?? 'No user';
  return [
    {
      value: () => (
        <p>
          Header:{' '}
          <Suspense fallback="Loading user...">
            <Email />
          </Suspense>
        </p>
      ),
      map: applyDirectly,
    },
    () => log('destroying Header'),
  ];
};

// The entrypoint. Its selection tests:
// - One field constructed once and selected at two use sites with different braces under it: `user { email }` in
//   Header's braces and `user { name bestFriend { name } }` in HomePage's. Both use sites read the same constructed
//   `user` (step 0 of the plan). Its steps run once on the user's record, inside user's map, and construct each field
//   selected there once. Its two selection sets are built from that run, and user's map is applied once more per
//   selection set, so neither reader gets the other's field.
// - The same structure one level down: `bestFriend { name }` under `user`. `bestFriend` sits on the user's record, has
//   braces of its own, and has braces under it.
// - A client field on Query selected by another: HomePage selects Header, which is constructed before HomePage's
//   braces.
//
// `data.Header` is Header's component. `data.user` is what user's map returned for HomePage's braces: the name is read
// inside its own boundary, which suspends until /user answers. HomePage's value is its component, and `applyDirectly`
// makes `HomePage {}` give `{}`.
// export const HomePage = iso(`
//   field Query.HomePage {
//     Header
//     user {
//       name
//       bestFriend {
//         name
//       }
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly Header: Component<{}>;
//     readonly user: PromiseWrapper<{
//       readonly name: string;
//       readonly bestFriend: PromiseWrapper<{ readonly name: string } | null>;
//     } | null>;
//   };
// }): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
//   log('creating HomePage');
//   const Name = () => readPromise(data.user)?.name ?? 'No user';
//   const BestFriendName = () => {
//     const userData = readPromise(data.user);
//     if (userData == null) {
//       return 'No user';
//     }
//     return readPromise(userData.bestFriend)?.name ?? 'No best friend';
//   };
//   return [
//     {
//       value: () => (
//         <main>
//           <data.Header />
//           <p>
//             User:{' '}
//             <Suspense fallback="Loading user...">
//               <Name />
//             </Suspense>
//           </p>
//           <p>
//             Best friend:{' '}
//             <Suspense fallback="Loading best friend...">
//               <BestFriendName />
//             </Suspense>
//           </p>
//         </main>
//       ),
//       map: applyDirectly,
//     },
//     () => log('destroying HomePage'),
//   ];
// });
export const HomePage = ({
  data,
}: {
  readonly data: {
    readonly Header: Component<{}>;
    readonly user: PromiseWrapper<{
      readonly name: string;
      readonly bestFriend: PromiseWrapper<{ readonly name: string } | null>;
    } | null>;
  };
}): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
  log('creating HomePage');
  const Name = () => readPromise(data.user)?.name ?? 'No user';
  const BestFriendName = () => {
    const userData = readPromise(data.user);
    if (userData == null) {
      return 'No user';
    }
    return readPromise(userData.bestFriend)?.name ?? 'No best friend';
  };
  return [
    {
      value: () => (
        <main>
          <data.Header />
          <p>
            User:{' '}
            <Suspense fallback="Loading user...">
              <Name />
            </Suspense>
          </p>
          <p>
            Best friend:{' '}
            <Suspense fallback="Loading best friend...">
              <BestFriendName />
            </Suspense>
          </p>
        </main>
      ),
      map: applyDirectly,
    },
    () => log('destroying HomePage'),
  ];
};
