import type { CleanupFn } from '@isograph/disposable-types';

declare const typeNameBrand: unique symbol;
export type TypeName = string & { readonly [typeNameBrand]: true };

declare const dataIdBrand: unique symbol;
export type DataId = string & { readonly [dataIdBrand]: true };

declare const fieldNameBrand: unique symbol;
export type FieldName = string & { readonly [fieldNameBrand]: true };

declare const argumentNameBrand: unique symbol;
export type ArgumentName = string & { readonly [argumentNameBrand]: true };

declare const parentRecordKeyBrand: unique symbol;
export type ParentRecordKey = string & {
  readonly [parentRecordKeyBrand]: true;
};

export type StoreLink = {
  readonly __link: DataId;
  readonly __typename: TypeName;
};

export type StoreRecord = { [key: ParentRecordKey]: unknown };

export type GraphQLStore = {
  readonly data: { [typename: TypeName]: { [id: DataId]: StoreRecord } };
  readonly subscriptions: Set<{
    readonly link: StoreLink;
    readonly callback: () => void;
  }>;
};

export type EncounteredIds = Map<TypeName, Set<DataId>>;

export const ROOT_ID = '__ROOT' as DataId;

export const createGraphQLStore = (): GraphQLStore => ({
  data: Object.create(null),
  subscriptions: new Set(),
});

export function getOrInsertRecord(
  mutableStore: GraphQLStore,
  { __link, __typename }: StoreLink,
): StoreRecord {
  const recordsById = (mutableStore.data[__typename] ??= Object.create(null));
  return (recordsById[__link] ??= Object.create(null));
}

export function subscribeToAnyChangesToRecord(
  { subscriptions: mutableSubscriptions }: GraphQLStore,
  link: StoreLink,
  callback: () => void,
): CleanupFn {
  const subscription = { link, callback };
  mutableSubscriptions.add(subscription);
  return () => {
    mutableSubscriptions.delete(subscription);
  };
}

export function callSubscriptions(
  { subscriptions }: GraphQLStore,
  encounteredIds: EncounteredIds,
): void {
  subscriptions.forEach(({ link, callback }) => {
    if (encounteredIds.get(link.__typename)?.has(link.__link) === true) {
      callback();
    }
  });
}

export type ArgumentValues = ReadonlyArray<
  readonly [name: ArgumentName, value: unknown]
>;

export const getParentRecordKey = (
  field: FieldName,
  args: ArgumentValues,
): ParentRecordKey =>
  [field, ...args.map(getStoreKeyChunkForArgument)].join('') as ParentRecordKey;

export const getStoreKeyChunkForArgument = ([
  name,
  value,
]: ArgumentValues[number]): string =>
  `____${name}___${JSON.stringify(value ?? null)}`;
