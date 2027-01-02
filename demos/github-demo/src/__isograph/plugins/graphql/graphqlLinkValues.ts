import type {
  DataId,
  DataTypeValueLinked,
  ListDepth,
  StoreLink,
} from '@isograph/store';

declare const responseKeyBrand: unique symbol;
export type ResponseKey = string & { readonly [responseKeyBrand]: true };
export type ResponseObject = {
  readonly id?: DataId;
  readonly [responseKey: ResponseKey]: unknown;
};

export function mapLinks(
  value: unknown,
  listDepth: ListDepth,
  writeObject: (
    object: ResponseObject,
    indexes: ReadonlyArray<number>,
  ) => StoreLink | undefined,
  indexes: ReadonlyArray<number> = [],
): DataTypeValueLinked {
  if (value == null) {
    return value;
  }
  if (listDepth === 0) {
    return writeObject(value as ResponseObject, indexes);
  }
  const links = (value as ReadonlyArray<unknown>).map((item, index) =>
    mapLinks(item, (listDepth - 1) as ListDepth, writeObject, [
      ...indexes,
      index,
    ]),
  );
  return links.includes(undefined) ? undefined : links;
}
