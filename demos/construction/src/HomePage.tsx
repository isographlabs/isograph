// Query.HomePage and every entity and field its selection reaches, written in the { value, map } design: the iso
// literals the user writes, converted by hand. Each literal sits in a comment directly above the code it turns into;
// there is no compiler and no Babel plugin, and there is no schema: every entity and every field, scalars included, is
// declared here, and so are the load plan's types and `loadEntrypoint`.
//
// A field returns `[{ value, map }, cleanup]`. When the field is constructed, the runtime calls `map` to run the
// field's nested plan on each record: the merged selection set under the field, then each use site's SelectionSet node.
// For each use site with braces, the runtime calls `map` again on that result to pick the use site's SelectionSet node.
// A use site without braces gets `value`. So `map` must compose: `map(map(value, f), g)` equals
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

/** The map of a wrapper of a nullable record: the selection set runs on the record once it resolves, unless it is null. */
export const mapNullablePromiseWrapper = <R, T>(
  wrapper: PromiseWrapper<R | null>,
  getSelectionSet: (record: R) => T,
): PromiseWrapper<T | null> =>
  mapPromiseWrapper(wrapper, (record) =>
    record == null ? null : getSelectionSet(record),
  );

export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | ApplySelectionSetNode | SelectionSetNode;

export type FieldNode = {
  readonly kind: 'Field';
  readonly field: () => FieldFn;
  readonly args: Args;
  readonly dataIndex: number | null;
  readonly nestedPlan: LoadPlan | null;
};

export type ApplySelectionSetNode = {
  readonly kind: 'ApplySelectionSet';
  readonly fieldIndex: number;
  readonly selectionSetIndex: number;
};

export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selectionSet: SelectionSet;
};

export type SelectionSet = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly nodeIndex: number;
}>;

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

/**
 * Returns the value of each node of `plan`, constructed on `record`. Appends each field's cleanup to `cleanups`.
 */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
  cleanups: Array<() => void>,
): ReadonlyArray<unknown> {
  const values: Array<unknown> = [];
  /**
   * Indexed by node index, with an element only for a field that has a nested plan. `nestedNodes` is the field's
   * value with each record replaced by its nested run.
   */
  const fieldsWithNestedPlan: Array<{
    readonly item: ValueAndMap;
    readonly nestedNodes: unknown;
  }> = [];
  for (const node of plan) {
    switch (node.kind) {
      case 'Field': {
        const field = node.field() as unknown as RunnableField;
        const parameters: { [name: ArgumentName]: ArgumentValue } = {};
        for (const { name, value } of node.args) {
          parameters[name] = value;
        }
        const [item, cleanup] = field({
          data: node.dataIndex == null ? null : values[node.dataIndex],
          parameters,
          self: record,
        });
        const nestedPlan = node.nestedPlan;
        if (nestedPlan == null) {
          cleanups.push(cleanup);
        } else {
          // The nested runs' cleanups stay at this field's position: they run before `cleanup`, and after the
          // cleanups of the nodes constructed after this field.
          const nestedCleanups: Array<() => void> = [];
          cleanups.push(() => {
            disposeInReverse(nestedCleanups);
            cleanup();
          });
          fieldsWithNestedPlan[values.length] = {
            item,
            nestedNodes: item.map(item.value, (target) =>
              runPlan(nestedPlan, variables, target, nestedCleanups),
            ),
          };
        }
        values.push(item.value);
        break;
      }
      case 'ApplySelectionSet': {
        const { item, nestedNodes } = fieldsWithNestedPlan[node.fieldIndex]!;
        values.push(
          // This relies on `map` composing: `run` is the nested run of one record.
          item.map(
            nestedNodes,
            (run) => (run as ReadonlyArray<unknown>)[node.selectionSetIndex],
          ),
        );
        break;
      }
      case 'SelectionSet': {
        values.push(buildObject(node.selectionSet, values));
        break;
      }
    }
  }
  return values;
}

function disposeInReverse(cleanups: ReadonlyArray<() => void>): void {
  for (let index = cleanups.length - 1; index >= 0; index--) {
    cleanups[index]!();
  }
}

function buildObject(
  selectionSet: SelectionSet,
  values: ReadonlyArray<unknown>,
): unknown {
  const data: { [alias: SelectionName]: unknown } = {};
  for (const { alias, nodeIndex } of selectionSet) {
    data[alias] = values[nodeIndex];
  }
  return data;
}

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const cleanups: Array<() => void> = [];
  const values = runPlan(plan, variables, record, cleanups);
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
// `user { email }` in Header and `user { name }` in HomePage. It is constructed once, so /user is fetched once. Its
// map constructs `name` and `email` on the user's record once, and then builds each use site's object from them.
// `/user` can answer null; the value then resolves to null, on which `map` calls no function.
// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<
//   Mappable<PromiseWrapper<typeof User | null>, typeof User>
// > => {
//   const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
//   return [
//     { value: wrapper, map: mapNullablePromiseWrapper },
//     () => {
//       log('destroying user');
//       cancel();
//     },
//   ];
// });
export const user = (): ItemCleanupPair<
  Mappable<PromiseWrapper<typeof User | null>, typeof User>
> => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    { value: wrapper, map: mapNullablePromiseWrapper },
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
//   Header's braces and `user { name }` in HomePage's. Both use sites map the same constructed `user` (node 0 of the
//   plan). Its nested plan runs once on the user's record, inside user's map: `name` and `email`, merged, and then
//   each use site's selection set, `{ email }` and `{ name }`. Each use site is an ApplySelectionSet node, which
//   applies user's map again to pick its own selection set from that run, so neither reader gets the other's field.
// - The same structure one level down: `bestFriend { name }` under `user`. `bestFriend` sits on the user's record, has
//   braces of its own, and has braces under it.
// - A client field on Query selected by another: HomePage selects Header, which is constructed before HomePage's braces.
//
// `data.Header` is Header's component. `data.user` is what user's map returned for `{ name }`: the name is read inside
// its own boundary, which suspends until /user answers. HomePage's value is its component, and `applyDirectly` makes
// `HomePage {}` give `{}`.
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
