// Query.HomePage and every entity and field its selection reaches, written in the { value, map } design: the iso
// literals the user writes, converted by hand. Each literal sits in a comment directly above the code it turns into;
// there is no compiler and no Babel plugin, and there is no schema: every entity and every field, scalars included, is
// declared here. The load plan's types, and `loadEntrypoint`, which runs a plan, are declared here too; the runtime
// library implements the earlier design.
//
// A field returns `[{ value, map }, cleanup]`. Construction runs once per record, arguments and `data`, and owns the
// cleanup. For each use site that writes braces after the field, the runtime calls `map(value, getSelectionSet)` and
// the reader gets the result; a use site without braces gets `value`. `getSelectionSet(record)` runs the braces written
// at that use site on `record`. `map` returns no cleanup. `map` must not mutate `value`, which every use site shares.
// The maps are a library, not the runtime: each belongs to the type of a value, not to a field. A field receives
// `{ data, parameters, self }`: its own braces' value, its arguments, and the backing data of its record.
import type { ItemCleanupPair } from '@isograph/disposable-types';
import {
  type Args,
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
 * What a field constructs: its value, and how a selection set written under the field at a use site applies to that
 * value. `R` is the record type that `getSelectionSet` runs on. The result of `map` depends on `T`, which TypeScript
 * cannot name per `map`, so it is `unknown`; each reader's `data` type states it.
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

/** A load plan: each array is one run on one record, constructed from start to finish. */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | SelectionSetNode;

/** Constructs a field. It carries no selection set: the selection sets written under the field are on `selects`. */
export type FieldNode = {
  readonly kind: 'Field';
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /** The index of the field's own selection set, whose value becomes `data`. `null` when the field's literal has no braces. */
  readonly data: number | null;
};

/** Builds an object from earlier nodes' values. */
export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selects: Selects;
};

/**
 * For each alias, the node whose value is inserted, and the selection set written under it at this use site. With
 * `selectionSet: null` (`name`), the object gets the node's `value`; otherwise (`name {}`), it gets
 * `map(value, getSelectionSet)`.
 */
export type Selects = {
  readonly [alias: SelectionName]: {
    readonly node: number;
    readonly selectionSet: LoadPlan | null;
  };
};

/** A field's function. Any value and any map: the runtime passes `value` through and calls `map` without reading either. */
export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

/** What `loadEntrypoint` calls a field as. `FieldFn` erases each field's input and map; this is the one place they meet. */
type RunnableField = (input: {
  readonly data: unknown;
  readonly parameters: Args;
  readonly self: unknown;
}) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (
    value: unknown,
    getSelectionSet: (record: unknown) => unknown,
  ) => unknown;
}>;

/** A constructed node: a Field node's item, or a SelectionSet node's object. */
type NodeResult =
  | { readonly kind: 'Field'; readonly item: ReturnType<RunnableField>[0] }
  | { readonly kind: 'SelectionSet'; readonly object: unknown };

/**
 * Runs `plan` on `record`, from start to finish, and returns its last node's value: the item's `value` of a Field node,
 * the object of a SelectionSet node. A run owns the runs that the maps it applies start through `getSelectionSet`, so
 * its cleanup disposes them, then every field it constructed, in reverse order.
 */
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const results: Array<NodeResult> = [];
  const cleanups: Array<() => void> = [];
  const fieldAt = (index: number) => {
    const result = results[index];
    if (result?.kind !== 'Field') {
      throw new Error(`loadEntrypoint: node ${index} is not a Field node.`);
    }
    return result.item;
  };
  const objectAt = (index: number) => {
    const result = results[index];
    if (result?.kind !== 'SelectionSet') {
      throw new Error(
        `loadEntrypoint: node ${index} is not a SelectionSet node.`,
      );
    }
    return result.object;
  };
  for (const node of plan) {
    if (node.kind === 'Field') {
      // `FieldFn` takes `never` and returns a map over `never`; the plan pairs each field with its own input.
      const field = node.field() as unknown as RunnableField;
      const [item, cleanup] = field({
        data: node.data == null ? null : objectAt(node.data),
        parameters: node.args,
        self: record,
      });
      cleanups.push(cleanup);
      results.push({ kind: 'Field', item });
    } else {
      const object = Object.fromEntries(
        Object.entries(node.selects).map(([alias, select]) => {
          const item = fieldAt(select.node);
          const selectionSet = select.selectionSet;
          if (selectionSet == null) {
            return [alias, item.value];
          }
          return [
            alias,
            item.map(item.value, (target) => {
              const [value, cleanup] = loadEntrypoint(
                selectionSet,
                variables,
                target,
              );
              cleanups.push(cleanup);
              return value;
            }),
          ];
        }),
      );
      results.push({ kind: 'SelectionSet', object });
    }
  }
  const last = results[results.length - 1];
  if (last === undefined) {
    throw new Error('loadEntrypoint: the plan is empty.');
  }
  return [
    last.kind === 'Field' ? last.item.value : last.object,
    () => {
      [...cleanups].reverse().forEach((cleanup) => cleanup());
    },
  ];
}

// A User record's backing data, the `self` its fields receive, is the user's JSON.
// iso(`entity Query`)<null>()
// iso(`entity User`)<User>()
export type User = {
  readonly name: string;
  readonly email: string;
};

// The pointer from the Query record to the signed-in user, selected at two use sites with different braces under it:
// `user { email }` in Header and `user { name }` in HomePage. It is constructed once, so /user is fetched once, and its
// map applies each use site's braces to that one wrapper. `/user` can answer null; the value then resolves to null, on
// which `map` runs no selection set.
// export const user = iso(`
//   field Query.user to User
// `)((): ItemCleanupPair<
//   Mappable<PromiseWrapper<User | null>, User>
// > => {
//   const [wrapper, cancel] = fetchDisposable<User | null>('/user');
//   return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
// });
export const user = (): ItemCleanupPair<
  Mappable<PromiseWrapper<User | null>, User>
> => {
  const [wrapper, cancel] = fetchDisposable<User | null>('/user');
  return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
};

// Selected under HomePage's `user`.
// export const name = iso(`
//   field User.name
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<Mappable<string, string>> => [
//   { value: self.name, map: applyDirectly },
//   () => {},
// ]);
export const name = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string, string>> => [
  { value: self.name, map: applyDirectly },
  () => {},
];

// Selected under Header's `user`, so that Header's braces under `user` differ from HomePage's.
// export const email = iso(`
//   field User.email
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<Mappable<string, string>> => [
//   { value: self.email, map: applyDirectly },
//   () => {},
// ]);
export const email = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string, string>> => [
  { value: self.email, map: applyDirectly },
  () => {},
];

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
//   Header's braces and `user { name }` in HomePage's. Both use sites insert the same constructed `user` (node 0 of the
//   plan); each applies user's map with its own braces, so neither reader sees the other's field.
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
//     }
//   }
// `)(({
//   data,
// }: {
//   readonly data: {
//     readonly Header: Component<{}>;
//     readonly user: PromiseWrapper<{ readonly name: string } | null>;
//   };
// }): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
//   log('creating HomePage');
//   const Name = () => readPromise(data.user)?.name ?? 'No user';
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
    readonly user: PromiseWrapper<{ readonly name: string } | null>;
  };
}): ItemCleanupPair<Mappable<Component<{}>, Component<{}>>> => {
  log('creating HomePage');
  const Name = () => readPromise(data.user)?.name ?? 'No user';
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
        </main>
      ),
      map: applyDirectly,
    },
    () => log('destroying HomePage'),
  ];
};
