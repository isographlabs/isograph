// Query.HomePage and every entity and field its selection reaches, written in the { value, map } design: the iso
// literals the user writes, converted by hand. Each literal sits in a comment directly above the code it turns into;
// there is no compiler and no Babel plugin, and there is no schema: every entity and every field, scalars included, is
// declared here. The load plan's types, and `loadEntrypoint`, which runs a plan, are declared here too; the runtime
// library implements the earlier design.
//
// A field returns `[{ value, map }, cleanup]`. Construction runs once per record, arguments and `data`, and owns the
// cleanup. For each use site that writes braces after the field, the runtime calls `map(value, getSelectionSet)` and
// the reader gets the result; a use site without braces gets `value`. `getSelectionSet(record)` gives the object of the
// braces written at that use site on `record`: the field's nested plan runs once per record, and each use site builds
// its own object from that run. `map` returns no cleanup. `map` must not mutate `value`, which every use site shares.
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

/**
 * A load plan: the fields of one record, merged over every use site and listed once, in construction order. Each is
 * constructed once.
 */
export type LoadPlan = ReadonlyArray<FieldNode>;

export type FieldNode = {
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /** The field's own braces, inline: what is inserted into its `data`. `null` when the field's literal has no braces. */
  readonly data: Selects | null;
  /**
   * The plan for each record the field's value points to, merged over every use site that writes braces under the
   * field. It runs once per record. `null` when nothing is selected under the field.
   */
  readonly selectionSet: LoadPlan | null;
};

/** The braces written at one use site: for each alias, what is inserted. Indices are into the enclosing plan. */
export type Selects = { readonly [alias: SelectionName]: Insert };

/**
 * With `selectionSet: null` (`name`), the object gets the node's `value`; otherwise (`name {}`), it gets
 * `map(value, getSelectionSet)`, where `getSelectionSet(record)` builds this `selectionSet`'s object from the node's
 * nested plan run on `record`. `selectionSet`'s indices are into that nested plan.
 */
export type Insert = {
  readonly node: number;
  readonly selectionSet: Selects | null;
};

/** A field's function. Any value and any map: the runtime passes `value` through and calls `map` without reading either. */
export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

/** What the executor calls a field as. `FieldFn` erases each field's input and map; this is the one place they meet. */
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

/** A constructed field, and its nested plan's nodes on a record, from the run of that plan on that record. */
type ConstructedNode = {
  readonly item: ReturnType<RunnableField>[0];
  readonly nestedNodesOn: (record: unknown) => ReadonlyArray<ConstructedNode>;
};

/**
 * Constructs each field of `plan` on `record`, in order, once. A field's nested plan runs once per record that its
 * map hands to `getSelectionSet`, whichever use site asks first; the node holds those runs, and its cleanup disposes
 * them, in reverse, before the field's own cleanup. The run's cleanup disposes the nodes in reverse.
 */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<ConstructedNode>> {
  const nodes: Array<ConstructedNode> = [];
  const cleanups: Array<() => void> = [];
  for (const node of plan) {
    // `FieldFn` takes `never` and returns a map over `never`; the plan pairs each field with its own input.
    const field = node.field() as unknown as RunnableField;
    const [item, cleanup] = field({
      data: node.data == null ? null : buildObject(node.data, nodes),
      parameters: node.args,
      self: record,
    });
    const nestedPlan = node.selectionSet;
    const runs = new Map<
      unknown,
      ItemCleanupPair<ReadonlyArray<ConstructedNode>>
    >();
    nodes.push({
      item,
      nestedNodesOn: (target) => {
        if (nestedPlan == null) {
          throw new Error(
            'runPlan: a use site selects under a field whose node has no nested plan.',
          );
        }
        const run = runs.get(target) ?? runPlan(nestedPlan, variables, target);
        runs.set(target, run);
        return run[0];
      },
    });
    cleanups.push(() => {
      [...runs.values()].reverse().forEach(([, runCleanup]) => runCleanup());
      cleanup();
    });
  }
  return [
    nodes,
    () => {
      [...cleanups].reverse().forEach((nodeCleanup) => nodeCleanup());
    },
  ];
}

/** Builds one use site's object from constructed nodes: each alias gets the node's value, or its map's result. */
function buildObject(
  selects: Selects,
  nodes: ReadonlyArray<ConstructedNode>,
): unknown {
  return Object.fromEntries(
    Object.entries(selects).map(([alias, insert]) => {
      const node = nodes[insert.node];
      if (node === undefined) {
        throw new Error(`buildObject: no node ${insert.node}.`);
      }
      const selectionSet = insert.selectionSet;
      if (selectionSet == null) {
        return [alias, node.item.value];
      }
      return [
        alias,
        node.item.map(node.item.value, (target) =>
          buildObject(selectionSet, node.nestedNodesOn(target)),
        ),
      ];
    }),
  );
}

/** Runs `plan` on `record` and returns its last node's value, with the run's cleanup. */
export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [nodes, cleanup] = runPlan(plan, variables, record);
  const last = nodes[nodes.length - 1];
  if (last === undefined) {
    throw new Error('loadEntrypoint: the plan is empty.');
  }
  return [last.item.value, cleanup];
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
// }): ItemCleanupPair<Mappable<string, string>> => {
//   log('constructing name');
//   return [{ value: self.name, map: applyDirectly }, () => {}];
// });
export const name = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string, string>> => {
  log('constructing name');
  return [{ value: self.name, map: applyDirectly }, () => {}];
};

// Selected under Header's `user`, so that Header's braces under `user` differ from HomePage's.
// export const email = iso(`
//   field User.email
// `)(({
//   self,
// }: {
//   readonly self: User;
// }): ItemCleanupPair<Mappable<string, string>> => {
//   log('constructing email');
//   return [{ value: self.email, map: applyDirectly }, () => {}];
// });
export const email = ({
  self,
}: {
  readonly self: User;
}): ItemCleanupPair<Mappable<string, string>> => {
  log('constructing email');
  return [{ value: self.email, map: applyDirectly }, () => {}];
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
//   Header's braces and `user { name }` in HomePage's. Both use sites insert the same constructed `user` (node 0 of the
//   plan). Its nested plan, `name` and `email` merged, runs once on the user's record; each use site applies user's
//   map with its own braces and builds its own object from that run, so neither reader sees the other's field.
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
