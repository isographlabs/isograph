import {
  getMutableStoreRecordProxy,
  type DataTypeValueLinked,
  type EncounteredIds,
  type ListDepth,
  type StoreLink,
} from '@isograph/store';
import { markGraphQLRecord, type GraphQLStore } from './store';
import type { ScalarKey, LinkedKey } from './graphQLFieldKey';

type GraphQLFieldWrite = { readonly listDepth: ListDepth } & (
  | (ScalarKey & { readonly value: unknown })
  | (LinkedKey & { readonly value: DataTypeValueLinked })
);

export function writeGraphQLField(
  mutableStore: GraphQLStore,
  root: StoreLink,
  write: GraphQLFieldWrite,
  mutableChanged: EncounteredIds,
): void {
  const record = getMutableStoreRecordProxy(mutableStore.store, root);
  if (
    equalFieldValues(
      record[write.key],
      write.value,
      write.kind,
      write.listDepth,
    )
  )
    return;
  if (write.kind === 'StoreSelection.Scalar') record[write.key] = write.value;
  else record[write.key] = write.value;
  markGraphQLRecord(mutableChanged, root);
}

function equalFieldValues(
  previous: unknown,
  next: unknown,
  kind: GraphQLFieldWrite['kind'],
  depth: ListDepth,
): boolean {
  if (Object.is(previous, next)) return true;
  if (previous == null || next == null) return false;
  if (depth === 0) {
    if (kind === 'StoreSelection.Scalar') return false;
    const before = previous as StoreLink;
    const after = next as StoreLink;
    return (
      before.__link === after.__link && before.__typename === after.__typename
    );
  }
  const before = previous as ReadonlyArray<unknown>;
  const after = next as ReadonlyArray<unknown>;
  return (
    before.length === after.length &&
    after.every((item, index) =>
      equalFieldValues(before[index], item, kind, (depth - 1) as ListDepth),
    )
  );
}
