// Query.HomePage and every entity and field its selection reaches. Each field is written as its author writes it, in
// an `iso` call that gives the field's function its types. `__isograph/iso.ts` stands in for the generated file. There
// is no compiler, no Babel plugin and no schema: every entity and every field, scalars included, is declared here, and
// so are the load plan's types and `loadEntrypoint`.
//
// A field receives `{ data, parameters, self }`: its braces' value, its arguments, and its record's backing data. It
// returns `[map, cleanup]`. `map` receives the field's readers and returns one result per reader. A reader that wrote
// braces under the field has a `read` function, which `map` calls on each record the field leads to. The runtime
// constructs the fields under this field on a record the first time a reader reads that record, and every reader's
// object for that record is built from that one construction. `map` hands every reader the same record value, and the
// field does not call `read` after its cleanup ran.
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
import { iso } from './__isograph/iso';
import { log } from './log';
import { fetchDisposable, mapPromiseWrapper } from './promiseHelpers';

/** What one reader of a field asked for. `NoSelectionSet` is a selection of the field without braces. */
export type Reader<R> =
  | { readonly kind: 'NoSelectionSet' }
  | { readonly kind: 'SelectionSet'; readonly read: (record: R) => unknown };

/**
 * What a field constructs: a function that returns one result per reader, in order. `R` is the type of the records the
 * field leads to.
 *
 * For a `SelectionSet` reader, the result has each record replaced by `reader.read(record)`. For a `NoSelectionSet`
 * reader, the result is whatever the field gives a reader that wrote no braces.
 */
export type FieldMap<R> = (
  readers: ReadonlyArray<Reader<R>>,
) => ReadonlyArray<unknown>;

/** The map of a value that is itself the record: `name {}` gives `{}`, and `HomePage {}` gives `{}`. */
export const applyDirectly =
  <V,>(value: V): FieldMap<V> =>
  (readers) =>
    readers.map((reader) => {
      switch (reader.kind) {
        case 'NoSelectionSet':
          return value;
        case 'SelectionSet':
          return reader.read(value);
      }
    });

/**
 * The map of a wrapper of a nullable record: a reader with a selection set gets a wrapper of its object, or of null
 * when the record is null.
 */
export const mapNullablePromiseWrapper =
  <R,>(wrapper: PromiseWrapper<R | null>): FieldMap<R> =>
  (readers) =>
    readers.map((reader) => {
      switch (reader.kind) {
        case 'NoSelectionSet':
          return wrapper;
        case 'SelectionSet':
          return mapPromiseWrapper(wrapper, (record) =>
            record == null ? null : reader.read(record),
          );
      }
    });

/** The steps that run, in order, on one record. */
export type LoadPlan = ReadonlyArray<LoadPlanStep>;

export type LoadPlanStep = ConstructFieldStep | BuildDataStep;

/**
 * Calls a field's function once, then calls the function it returns with the field's readers. Each reader's result is
 * appended to the plan's values. `dataIndex` is the position, among those values, of the object for the field's own
 * braces.
 *
 * `nested` is null when every reader wrote no braces under the field. The field then has one result. Otherwise `steps`
 * is the plan for each record the field leads to, and `readers` lists the distinct readers: one entry per distinct
 * braces written under the field, and a `NoSelectionSet` entry when some reader wrote none.
 */
export type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn;
  readonly args: Args;
  readonly dataIndex: number | null;
  readonly nested: {
    readonly steps: LoadPlan;
    readonly readers: ReadonlyArray<
      | { readonly kind: 'NoSelectionSet' }
      | { readonly kind: 'SelectionSet'; readonly selectionSet: SelectionSet }
    >;
  } | null;
};

/**
 * Builds the object for a field's own braces and appends it to the plan's values. A later `ConstructField` step
 * receives it as `data`.
 */
export type BuildDataStep = {
  readonly kind: 'BuildData';
  readonly selectionSet: SelectionSet;
};

export type SelectionSet = ReadonlyArray<Selection>;

/** What one alias of a selection-set object gets: the value at `valueIndex` among the values of the plan it reads. */
type Selection = {
  readonly alias: SelectionName;
  readonly valueIndex: number;
};

export type FieldFn = (
  input: never,
) => ItemCleanupPair<(readers: never) => ReadonlyArray<unknown>>;

type RunnableField = (input: {
  readonly data: unknown;
  readonly parameters: { readonly [name: ArgumentName]: ArgumentValue };
  readonly self: unknown;
}) => ItemCleanupPair<FieldMap<unknown>>;

const noSelectionSetReaders: ReadonlyArray<Reader<unknown>> = [
  { kind: 'NoSelectionSet' },
];

/**
 * Runs each step of `plan` on `record` and returns the plan's values: one per reader of each field, and one per
 * `BuildData` step, in step order. Appends each field's cleanup to `cleanups`.
 */
function runPlan(
  plan: LoadPlan,
  variables: Variables,
  record: unknown,
  cleanups: Array<() => void>,
): ReadonlyArray<unknown> {
  const values: Array<unknown> = [];
  for (const step of plan) {
    switch (step.kind) {
      case 'ConstructField': {
        const parameters: { [name: ArgumentName]: ArgumentValue } = {};
        for (const { name, value } of step.args) {
          parameters[name] = value;
        }
        const [map, cleanup] = (step.field as RunnableField)({
          data: step.dataIndex == null ? null : values[step.dataIndex],
          parameters,
          self: record,
        });
        if (step.nested == null) {
          cleanups.push(cleanup);
          values.push(map(noSelectionSetReaders)[0]);
        } else {
          const { steps: nestedSteps, readers: nestedReaders } = step.nested;
          // The nested runs' cleanups stay at this field's position: they run before `cleanup`, and after the
          // cleanups of the steps that run after this field.
          const nestedCleanups: Array<() => void> = [];
          cleanups.push(() => {
            disposeInReverse(nestedCleanups);
            cleanup();
          });
          // The nested steps run on a record the first time a reader reads it. Every reader's object for that record
          // is built from that one run.
          const nestedValuesByRecord = new Map<
            unknown,
            ReadonlyArray<unknown>
          >();
          const nestedValuesOf = (target: unknown): ReadonlyArray<unknown> => {
            let nestedValues = nestedValuesByRecord.get(target);
            if (nestedValues === undefined) {
              nestedValues = runPlan(
                nestedSteps,
                variables,
                target,
                nestedCleanups,
              );
              nestedValuesByRecord.set(target, nestedValues);
            }
            return nestedValues;
          };
          values.push(
            ...map(
              nestedReaders.map((reader): Reader<unknown> => {
                switch (reader.kind) {
                  case 'NoSelectionSet':
                    return reader;
                  case 'SelectionSet': {
                    const { selectionSet } = reader;
                    return {
                      kind: 'SelectionSet',
                      read: (target) =>
                        buildObject(selectionSet, nestedValuesOf(target)),
                    };
                  }
                }
              }),
            ),
          );
        }
        break;
      }
      case 'BuildData': {
        values.push(buildObject(step.selectionSet, values));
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
  for (const { alias, valueIndex } of selectionSet) {
    data[alias] = values[valueIndex];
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
// `user { email }` in Header and `user { name bestFriend { name } }` in HomePage. It is constructed once, so /user is
// fetched once. Its map gets two readers. The fields under `user` are constructed on the user's record once, when the
// first reader reads it, and each reader's object is built from them.
// `/user` can answer null. A reader with a selection set then gets a wrapper that resolves to null, and nothing is
// constructed under `user`.
export const user = iso(`
  field Query.user to User
`)(() => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>('/user');
  return [
    mapNullablePromiseWrapper(wrapper),
    () => {
      log('destroying user');
      cancel();
    },
  ];
});

// Selected under HomePage's `user`.
export const name = iso(`
  field User.name
`)(({ self }) => {
  log('constructing name');
  return [applyDirectly(self.name), () => log('destroying name')];
});

// Selected under Header's `user`, so that Header's braces under `user` differ from HomePage's.
export const email = iso(`
  field User.email
`)(({ self }) => {
  log('constructing email');
  return [applyDirectly(self.email), () => log('destroying email')];
});

// Selected in bestFriend's own braces.
export const bestFriendId = iso(`
  field User.bestFriendId
`)(({ self }) => {
  log('constructing bestFriendId');
  return [
    applyDirectly(self.bestFriendId),
    () => log('destroying bestFriendId'),
  ];
});

// A pointer from a user's record to another user's record, selected under HomePage's `user`. Its own braces,
// `{ bestFriendId }`, are built on the user's record and arrive as `data`. Its value has the same type as `user`'s, so
// it has the same map.
export const bestFriend = iso(`
  field User.bestFriend to User {
    bestFriendId
  }
`)(({ data }) => {
  const [wrapper, cancel] = fetchDisposable<typeof User | null>(
    `/users/${data.bestFriendId}`,
  );
  return [
    mapNullablePromiseWrapper(wrapper),
    () => {
      log('destroying bestFriend');
      cancel();
    },
  ];
});

// A client field on Query that HomePage selects. It is the first use site of `user`: `data.user` is the result of
// user's map for the reader `{ email }`. The email is read inside its own boundary.
export const Header = iso(`
  field Query.Header {
    user {
      email
    }
  }
`)(({ data }) => {
  log('creating Header');
  const Email = () => readPromise(data.user)?.email ?? 'No user';
  return [
    applyDirectly(() => (
      <p>
        Header:{' '}
        <Suspense fallback="Loading user...">
          <Email />
        </Suspense>
      </p>
    )),
    () => log('destroying Header'),
  ];
});

// The entrypoint. Its selection tests:
// - One field constructed once and selected at two use sites with different braces under it: `user { email }` in
//   Header's braces and `user { name bestFriend { name } }` in HomePage's. Both use sites read the same constructed
//   `user`. Its steps run once on the user's record and construct each field selected there once. Each reader's
//   object is built from that run, so neither reader gets the other's field.
// - The same structure one level down: `bestFriend { name }` under `user`. `bestFriend` sits on the user's record, has
//   braces of its own, and has braces under it.
// - A client field on Query selected by another: HomePage selects Header, which is constructed before HomePage's
//   braces.
//
// `data.Header` is Header's component. `data.user` is the result of user's map for HomePage's braces: the name is read
// inside its own boundary, which suspends until /user answers. HomePage gives a reader without braces its component.
export const HomePage = iso(`
  field Query.HomePage {
    Header
    user {
      name
      bestFriend {
        name
      }
    }
  }
`)(({ data }) => {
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
    applyDirectly(() => (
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
    )),
    () => log('destroying HomePage'),
  ];
});
