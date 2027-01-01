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
  writeObject: (object: ResponseObject) => StoreLink | undefined,
): DataTypeValueLinked {
  if (value == null) {
    return value;
  }
  if (listDepth === 0) {
    return writeObject(value as ResponseObject);
  }
  const links = (value as ReadonlyArray<unknown>).map((item) =>
    mapLinks(item, (listDepth - 1) as ListDepth, writeObject),
  );
  return links.includes(undefined) ? undefined : links;
}
