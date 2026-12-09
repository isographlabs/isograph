// Query.HomePage and every entity and field its selection reaches, written in the { value, map } design: the iso
// literals the user writes, converted by hand. Each literal sits in a comment directly above the code it turns into;
// there is no compiler and no Babel plugin, and there is no schema: every entity and every field, scalars included, is
// declared here. The load plan's types, and `loadEntrypoint`, which runs a plan, are declared here too; the runtime
// library implements the earlier design.
//
// A field returns `[{ value, map }, cleanup]`. Construction runs once per record, arguments and `data`, and owns the
// cleanup. The runtime calls a field's `map` at two kinds of place. Once, when the field is constructed, `map` runs the
// field's nested plan on each record the value points to. That plan holds every node on the record: every field
// selected under the field, merged over every use site and constructed once, and after them the selection set of each
// use site. Then once per use site that writes braces after the field, over the first call's result, `map` picks that
// use site's selection set out of the nodes the first call constructed on each record. The reader gets the second
// call's result; a use site without braces gets `value`. So `map` must compose: `map(map(value, f), g)` gives what
// `map(value, (record) => g(f(record)))` gives. `map` returns no cleanup, and must not mutate `value`, which every use
// site shares. A field must not call the function `map` is given after the field's cleanup ran; the runtime does not
// check. The maps are a library, not the runtime: each belongs to the type of a value, not to a field. A field receives
// `{ data, parameters, self }`: its own braces' value, its arguments, and the backing data of its record.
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

/**
 * A load plan: the nodes of one record, in construction order. A node refers only to earlier nodes of its own plan. The
 * plan's value is its last node's value.
 */
export type LoadPlan = ReadonlyArray<LoadPlanNode>;

export type LoadPlanNode = FieldNode | ApplySelectionSetNode | SelectionSetNode;

/** Its value is the constructed field's `value`. */
export type FieldNode = {
  readonly kind: 'Field';
  /** Called when the node is constructed, not when the load plan's module is evaluated. */
  readonly field: () => FieldFn;
  readonly args: Args;
  /**
   * The index, in this plan, of the SelectionSet node whose value becomes `data`: the field's own braces. `null` when
   * its literal has no braces.
   */
  readonly dataIndex: number | null;
  /**
   * The plan for each record the field's value points to: every field selected under the field, merged over every
   * use site, and each use site's selection set. The field's `map` runs it once per record. `null` when no use site
   * writes braces under the field.
   */
  readonly nestedPlan: LoadPlan | null;
};

/**
 * One use site that writes braces under a field. Its value is the field's `map` over the nodes that the field's nested
 * plan constructed on each record, picking the value of node `selectionSetIndex` from them.
 */
export type ApplySelectionSetNode = {
  readonly kind: 'ApplySelectionSet';
  /** The index, in this plan, of the field's Field node. */
  readonly fieldIndex: number;
  /** The index, in that field's nested plan, of the SelectionSet node for this use site's braces. */
  readonly selectionSetIndex: number;
};

/** One set of braces on the record. Its value is an object: for each alias, the value of a node. */
export type SelectionSetNode = {
  readonly kind: 'SelectionSet';
  readonly selectionSet: SelectionSet;
};

/**
 * One element per alias. `nodeIndex` is the index, in the plan that holds the SelectionSet node, of the node whose
 * value the alias gets.
 */
export type SelectionSet = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly nodeIndex: number;
}>;

/** A field's function. Any value and any map: the runtime passes `value` through and calls `map` without reading either. */
export type FieldFn = (input: never) => ItemCleanupPair<{
  readonly value: unknown;
  readonly map: (value: never, getSelectionSet: never) => unknown;
}>;

/** What the executor calls a field as. `FieldFn` erases each field's input and map; this is the one place they meet. */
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

/** A node of a plan run on one record. */
type ConstructedNode = {
  readonly value: unknown;
  /**
   * The field's `map` over the nodes its nested plan constructed on each record, with `pick` applied to each record's
   * nodes. `null` for a node that is not a field and for a field without a nested plan.
   */
  readonly mapNestedNodes:
    | ((
        pick: (nestedNodes: ReadonlyArray<ConstructedNode>) => unknown,
      ) => unknown)
    | null;
};

/**
 * Constructs each node of `plan` on `record`, in order, once. A field's `map` runs the field's nested plan on each
 * record it hands over; the field's cleanup disposes those runs, in reverse, before the field's own cleanup. The run's
 * cleanup disposes the nodes in reverse.
 */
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
        // `FieldFn` takes `never` and returns a map over `never`; the plan pairs each field with its own input.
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
          // `map` composes, so the function it is given here receives what the function above returned.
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

/** Builds a selection set's object: each alias gets the value of the node it names. */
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

/** Runs `plan` on `record` and returns its last node's value, with the run's cleanup. */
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
