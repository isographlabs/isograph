import type { CleanupFn, ItemCleanupPair } from '@isograph/disposable-types';
import {
  getStoreRecordProxy,
  subscribeToAnyChangesToRecord,
  type DataId,
  type EncounteredIds,
  type ListDepth,
  type StoreLink,
  type TypeName,
} from '@isograph/store';
import {
  mapCell,
  type ArgumentName,
  type ReadonlyCell,
} from '@isograph/runtime';
import type { Async, Result } from '../../types';
import {
  graphQLFieldKey,
  type FieldName,
  type GraphQLArguments,
  type GraphQLFieldKey,
} from './graphQLFieldKey';
import {
  graphQLRecord,
  notifyGraphQLStore,
  type ConvertInput,
  type GraphQLStore,
} from './store';
import { writeGraphQLField } from './writeGraphQLField';

export type Input = {
  readonly self: DataId | null;
  readonly parameters: GraphQLArgumentValues & {
    readonly graphqlStore: GraphQLStore;
  };
};

type GraphQLArgumentValues = Readonly<Record<ArgumentName, unknown>>;

export type GraphQLArgument = {
  readonly name: ArgumentName;
  readonly convert: ConvertInput;
};

export type GraphQLField = {
  readonly type: TypeName;
  readonly field: FieldName;
  readonly args: GraphQLArguments<GraphQLArgument>;
  readonly link: TypeName | null;
  readonly listDepth: ListDepth;
};

type StoreCell = ReadonlyCell<Async<Result<unknown>>> & {
  readonly store: GraphQLStore;
  readonly root: StoreLink;
  readonly listDepth: ListDepth;
} & GraphQLFieldKey<TypeName>;

type NestedValue<T> = T | null | undefined | ReadonlyArray<NestedValue<T>>;

function mapAtDepth<T>(
  value: unknown,
  depth: ListDepth,
  leaf: (value: unknown) => T,
): NestedValue<T> {
  if (value == null) return value;
  if (depth === 0) return leaf(value);
  return (value as ReadonlyArray<unknown>).map((item) =>
    mapAtDepth(item, (depth - 1) as ListDepth, leaf),
  );
}

export function cellOf(
  store: GraphQLStore,
  field: GraphQLField,
  id: DataId | null,
  args: GraphQLArgumentValues,
): ItemCleanupPair<StoreCell> {
  const root = graphQLRecord(field.type, id);
  const target = graphQLFieldKey(field, ({ name, convert }) =>
    convert(args[name]),
  );
  const getUnsafe = () => getStoreRecordProxy(store.store, root)?.[target.key];
  const cleanups = new Set<CleanupFn>();
  const raw: ReadonlyCell<unknown> = {
    getUnsafe,
    subscribe: (onChange) => {
      let current = getUnsafe();
      const cleanup = subscribeToAnyChangesToRecord(store, root, () => {
        const next = getUnsafe();
        if (Object.is(current, next)) return;
        current = next;
        try {
          onChange(next);
        } catch (error) {
          if (store.readerErrors == null) throw error;
          store.readerErrors.push(error);
        }
      });
      cleanups.add(cleanup);
      return [
        current,
        () => {
          cleanups.delete(cleanup);
          cleanup();
        },
      ];
    },
  };
  const projected = mapCell(raw, (raw, nextChange): Async<Result<unknown>> => {
    if (raw === undefined)
      return { kind: 'Async.Pending', value: nextChange() } as Async<
        Result<unknown>
      >;
    const value =
      field.link == null
        ? raw
        : mapAtDepth(
            raw,
            field.listDepth,
            (link) => (link as StoreLink).__link,
          );
    return {
      kind: 'Async.Ready',
      value: { kind: 'Result.Ok', value },
    } as Async<Result<unknown>>;
  });
  return [
    { ...projected, store, root, listDepth: field.listDepth, ...target },
    () => cleanups.forEach((cleanup) => cleanup()),
  ];
}

export function writeCell(cell: StoreCell, value: unknown): void {
  const { store, root, listDepth } = cell;
  const changed: EncounteredIds = new Map();
  if (cell.kind === 'StoreSelection.Scalar') {
    writeGraphQLField(
      store,
      root,
      { kind: cell.kind, key: cell.key, listDepth, value },
      changed,
    );
  } else {
    const links = mapAtDepth(value, listDepth, (id) =>
      graphQLRecord(cell.link, id as DataId),
    );
    writeGraphQLField(
      store,
      root,
      { kind: cell.kind, key: cell.key, listDepth, value: links },
      changed,
    );
  }
  if (changed.size > 0) notifyGraphQLStore(store, changed);
}
