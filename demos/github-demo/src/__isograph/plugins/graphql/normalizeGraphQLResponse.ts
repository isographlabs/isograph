import {
  getOrInsertRecord,
  getStoreRecordProxy,
  type DataId,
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
import { graphQLRecord, markGraphQLRecord, type GraphQLStore } from './store';
import type { Identity } from './validateGraphqlResponse';
import { writeGraphQLField } from './writeGraphQLField';

export type ResolvedGraphQLSelections = ReadonlyArray<ResolvedGraphQLSelection>;
type ResolvedLink = LinkedKey & {
  readonly type: TypeName;
  readonly identity: Identity;
  readonly selections: ResolvedGraphQLSelections;
};
type ResolvedGraphQLSelection = {
  readonly responseKey: ResponseKey;
  readonly listDepth: ListDepth;
} & (ScalarKey | ResolvedLink);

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
      const value = mapLinks(raw, listDepth, (object, indexes) => {
        const child = linkOfObject(root, selection, object, indexes);
        if (child === undefined) return undefined;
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

function linkOfObject(
  parent: StoreLink,
  { type, identity, key }: ResolvedLink,
  object: ResponseObject,
  indexes: ReadonlyArray<number>,
): StoreLink | undefined {
  switch (identity) {
    case 'Id':
      return Object.hasOwn(object, 'id') && object.id !== undefined
        ? graphQLRecord(type, object.id)
        : undefined;
    case 'Path': {
      const field = `${parent.__typename}:${parent.__link}.${key}`;
      return graphQLRecord(type, [field, ...indexes].join('.') as DataId);
    }
    case 'Query':
      return graphQLRecord(type, null);
  }
}
