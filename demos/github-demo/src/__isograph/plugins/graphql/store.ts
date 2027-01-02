import {
  callSubscriptions,
  createBaseStoreLayer,
  createQueryRetention,
  type DataId,
  type EncounteredIds,
  type QueryRetention,
  type StoreLink,
  type StoreSubscriptionState,
  type TypeName,
} from '@isograph/store';

export type { DataId };

export type Convert<T> = (value: unknown) => T;
export type ConvertInput = Convert<unknown>;
export type InputConverters = ReadonlyArray<ConvertInput>;

declare const requestNumberBrand: unique symbol;
export type RequestNumber = number & { readonly [requestNumberBrand]: true };

export type GraphQLStore = StoreSubscriptionState & {
  readonly retention: QueryRetention;
  nextRequestId: RequestNumber;
  readerErrors: Array<unknown> | null;
};

export function createGraphQLStore(): GraphQLStore {
  return {
    store: createBaseStoreLayer(),
    subscriptions: new Set(),
    retention: createQueryRetention(),
    nextRequestId: 0 as RequestNumber,
    readerErrors: null,
  };
}

const rootId = '__ROOT' as DataId;

export function graphQLRecord(type: TypeName, id: DataId | null): StoreLink {
  return { __typename: type, __link: id ?? rootId };
}

export function markGraphQLRecord(
  mutableChanged: EncounteredIds,
  link: StoreLink,
): void {
  const ids = mutableChanged.get(link.__typename);
  if (ids === undefined) {
    mutableChanged.set(link.__typename, new Set([link.__link]));
  } else {
    ids.add(link.__link);
  }
}

export function notifyGraphQLStore(
  mutableStore: GraphQLStore,
  changed: EncounteredIds,
): void {
  const previous = mutableStore.readerErrors;
  const errors: Array<unknown> = [];
  mutableStore.readerErrors = errors;
  try {
    callSubscriptions(mutableStore, changed);
  } finally {
    mutableStore.readerErrors = previous;
  }
  if (errors.length !== 0) throw errors[0];
}
