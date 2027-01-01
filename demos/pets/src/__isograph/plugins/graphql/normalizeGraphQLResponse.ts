import {
  getOrInsertRecord,
  getStoreRecordProxy,
  type EncounteredIds,
  type ListDepth,
  type StoreLink,
  type TypeName,
} from '@isograph/store';
import type { LinkedKey, ScalarKey } from './graphQLFieldKey';
import {
  mapLinks,
  type ResponseKey,
  type ResponseObject,
} from './graphqlLinkValues';
import { markGraphQLRecord, type GraphQLStore } from './store';
import { writeGraphQLField } from './writeGraphQLField';

export type ResolvedGraphQLSelections = ReadonlyArray<ResolvedGraphQLSelection>;
type ResolvedGraphQLSelection = {
  readonly responseKey: ResponseKey;
  readonly listDepth: ListDepth;
} & (
  | ScalarKey
  | (LinkedKey & {
      readonly type: TypeName;
      readonly selections: ResolvedGraphQLSelections;
    })
);

export function normalizeGraphQLResponse(
  mutableStore: GraphQLStore,
  root: StoreLink,
  selections: ResolvedGraphQLSelections,
  data: ResponseObject,
  mutableChanged: EncounteredIds,
): void {
  const mutableLayer = mutableStore.store;
  if (getStoreRecordProxy(mutableLayer, root) == null) {
    getOrInsertRecord(mutableLayer.data, root);
    markGraphQLRecord(mutableChanged, root);
  }
  for (const selection of selections) {
    if (!Object.hasOwn(data, selection.responseKey)) continue;
    const raw = data[selection.responseKey];
    if (raw === undefined) continue;
    const { listDepth } = selection;
    if (selection.kind === 'StoreSelection.Scalar') {
      writeGraphQLField(
        mutableStore,
        root,
        {
          kind: selection.kind,
          key: selection.key,
          listDepth,
          value: raw,
        },
        mutableChanged,
      );
    } else {
      const value = mapLinks(raw, listDepth, (object) => {
        if (!Object.hasOwn(object, 'id')) return undefined;
        const id = object.id;
        if (id === undefined) return undefined;
        const child = { __typename: selection.type, __link: id };
        normalizeGraphQLResponse(
          mutableStore,
          child,
          selection.selections,
          object,
          mutableChanged,
        );
        return child;
      });
      if (value !== undefined) {
        writeGraphQLField(
          mutableStore,
          root,
          {
            kind: selection.kind,
            key: selection.key,
            listDepth,
            value,
          },
          mutableChanged,
        );
      }
    }
  }
}
