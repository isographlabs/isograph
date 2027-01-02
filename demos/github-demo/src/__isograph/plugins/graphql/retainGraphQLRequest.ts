import {
  garbageCollect,
  getMutableStoreRecordProxy,
  retainQuery,
  unretainQuery,
  type DataId,
  type LinkedParentRecordKey,
  type ListDepth,
  type RetainedQuery,
  type ScalarParentRecordKey,
  type StoreLink,
  type StoreSelections,
  type TypeName,
} from '@isograph/store';
import type { GraphQLStore, RequestNumber } from './store';

const requestType = '$Request' as TypeName;
const stateKey = 'state' as ScalarParentRecordKey;
const rootKey = 'root' as LinkedParentRecordKey;

export function retainGraphQLRequest(
  mutableStore: GraphQLStore,
  root: StoreLink,
  selections: StoreSelections,
): RetainedQuery {
  mutableStore.nextRequestId = (mutableStore.nextRequestId +
    1) as RequestNumber;
  const link: StoreLink = {
    __typename: requestType,
    __link: String(mutableStore.nextRequestId) as DataId,
  };
  const record = getMutableStoreRecordProxy(mutableStore.store, link);
  record[stateKey] = 'Pending';
  record[rootKey] = root;
  const query: RetainedQuery = {
    root: link,
    selections: [
      {
        kind: 'StoreSelection.Scalar',
        key: stateKey,
        listDepth: 0 as ListDepth,
      },
      {
        kind: 'StoreSelection.Linked',
        key: rootKey,
        listDepth: 0 as ListDepth,
        selections,
      },
    ],
  };
  retainQuery(mutableStore.retention, query);
  return query;
}

export function settleGraphQLRequest(
  mutableStore: GraphQLStore,
  query: RetainedQuery,
  state: 'Success' | 'Failure',
): void {
  const record = getMutableStoreRecordProxy(mutableStore.store, query.root);
  record[stateKey] = state;
}

export function releaseGraphQLRequest(
  mutableStore: GraphQLStore,
  query: RetainedQuery,
): void {
  if (!unretainQuery(mutableStore.retention, query)) return;
  garbageCollect(mutableStore.retention, mutableStore.store);
}
