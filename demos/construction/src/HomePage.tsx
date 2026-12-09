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

/** Each node refers only to earlier nodes. The last node's value is the plan's value. */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | ApplySelectionSetNode | SelectionSetNode;

export type FieldNode = {
  readonly kind: 'Field';
  readonly field: () => FieldFn;
  readonly args: Args;
  /** Points to the SelectionSet node whose value the field receives as `data`. */
  readonly dataIndex: number | null;
  /** Runs on each record the field's value points to. */
  readonly nestedPlan: LoadPlan | null;
};

/** Its value is what the field's `map` returns when it picks node `selectionSetIndex` from each record's nested run. */
export type ApplySelectionSetNode = {
  readonly kind: 'ApplySelectionSet';
  /** Points to a Field node that has a nested plan. */
  readonly fieldIndex: number;
  /** Points to a SelectionSet node in that field's nested plan. */
  readonly selectionSetIndex: number;
};

export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selectionSet: SelectionSet;
};

export type SelectionSet = ReadonlyArray<{
  readonly alias: SelectionName;
  /** Points to a Field or ApplySelectionSet node. */
  readonly nodeIndex: number;
}>;

/** Takes `never` so that any field's function can be stored as a `FieldFn`. */
export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

type RunnableField = (input: {
  readonly data: unknown;
  readonly parameters: { readonly [name: ArgumentName]: ArgumentValue };
  readonly self: unknown;
}) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (
    value: unknown,
    getSelectionSet: (record: unknown) => unknown,
  ) => unknown;
}>;

type ConstructedNode = {
  readonly value: unknown;
  /** Set only for a Field node that has a nested plan. */
  readonly mapNestedNodes:
    | ((
        pick: (nestedNodes: ReadonlyArray<ConstructedNode>) => unknown,
      ) => unknown)
    | null;
};

function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<ReadonlyArray<ConstructedNode>> {
  const nodes: Array<ConstructedNode> = [];
  const cleanups: Array<() => void> = [];
  for (const node of plan) {
    switch (node.kind) {
      case 'Field': {
        const field = node.field() as unknown as RunnableField;
        const [item, cleanup] = field({
          data:
            node.dataIndex == null ? null : nodeAt(nodes, node.dataIndex).value,
          parameters: Object.fromEntries(
            node.args.map(({ name, value }) => [name, value]),
          ),
          self: record,
        });
        const nestedPlan = node.nestedPlan;
        if (nestedPlan == null) {
          nodes.push({ value: item.value, mapNestedNodes: null });
          cleanups.push(cleanup);
          break;
        }
        const nestedCleanups: Array<() => void> = [];
        const nestedNodes = item.map(item.value, (target) => {
          const [run, runCleanup] = runPlan(nestedPlan, variables, target);
          nestedCleanups.push(runCleanup);
          return run;
        });
        nodes.push({
          value: item.value,
          // This relies on `map` composing: `run` is the nested nodes of one record.
          mapNestedNodes: (pick) =>
            item.map(nestedNodes, (run) =>
              pick(run as ReadonlyArray<ConstructedNode>),
            ),
        });
        cleanups.push(() => {
          [...nestedCleanups].reverse().forEach((runCleanup) => runCleanup());
          cleanup();
        });
        break;
      }
      case 'ApplySelectionSet': {
        const mapNestedNodes = nodeAt(nodes, node.fieldIndex).mapNestedNodes;
        if (mapNestedNodes == null) {
          throw new Error(
            `runPlan: node ${node.fieldIndex} is not a field with a nested plan.`,
          );
        }
        const selectionSetIndex = node.selectionSetIndex;
        nodes.push({
          value: mapNestedNodes(
            (nestedNodes) => nodeAt(nestedNodes, selectionSetIndex).value,
          ),
          mapNestedNodes: null,
        });
        break;
      }
      case 'SelectionSet': {
        nodes.push({
          value: buildObject(node.selectionSet, nodes),
          mapNestedNodes: null,
        });
        break;
      }
    }
  }
  return [
    nodes,
    () => {
      [...cleanups].reverse().forEach((nodeCleanup) => nodeCleanup());
    },
  ];
}

function nodeAt(
  nodes: ReadonlyArray<ConstructedNode>,
  index: number,
): ConstructedNode {
  const node = nodes[index];
  if (node === undefined) {
    throw new Error(`nodeAt: no node ${index}.`);
  }
  return node;
}

function buildObject(
  selectionSet: SelectionSet,
  nodes: ReadonlyArray<ConstructedNode>,
): unknown {
  return Object.fromEntries(
    selectionSet.map(({ alias, nodeIndex }) => [
      alias,
      nodeAt(nodes, nodeIndex).value,
    ]),
  );
}

export function loadEntrypoint(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
): ItemCleanupPair<unknown> {
  const [nodes, cleanup] = runPlan(plan, variables, record);
  return [nodeAt(nodes, nodes.length - 1).value, cleanup];
}

// An entity's backing data is the `self` its fields receive. The user exports the entity's literal as a const; the
// Babel plugin does not add the export. Fields and generated files import that const as a type and write
// `typeof User` for the backing type. There is no second export of a type. The Query record is backed by null, and a
// User record by the user's JSON. Converted by hand, each literal is a declaration with no run-time value, because
// nothing reads the value.
// export const Query = iso(`entity Query`)<null>();
export declare const Query: null;

// export const User = iso(`entity User`)<{ readonly name: string; readonly email: string }>();
export declare const User: {
  readonly name: string;
  readonly email: string;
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
//   return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
// });
export const user = (): ItemCleanupPair<
  Mappable<PromiseWrapper<typeof User | null>, typeof User>
> => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [{ value: wrapper, map: mapNullablePromiseWrapper }, cancel];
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
//   return [{ value: self.name, map: applyDirectly }, () => {}];
// });
export const name = ({
  self,
}: {
  readonly self: typeof User;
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
//   readonly self: typeof User;
// }): ItemCleanupPair<Mappable<string, string>> => {
//   log('constructing email');
//   return [{ value: self.email, map: applyDirectly }, () => {}];
// });
export const email = ({
  self,
}: {
  readonly self: typeof User;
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
//   Header's braces and `user { name }` in HomePage's. Both use sites map the same constructed `user` (node 0 of the
//   plan). Its nested plan runs once on the user's record, inside user's map: `name` and `email`, merged, and then
//   each use site's selection set, `{ email }` and `{ name }`. Each use site is an ApplySelectionSet node, which
//   applies user's map again to pick its own selection set from that run, so neither reader gets the other's field.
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
