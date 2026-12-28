import { ROOT } from './store';

/**
 * A record as the cell of a linked field holds it, and as the selection set
 * under the field receives it. The key in the store of a record with an ID is
 * the ID.
 */
export type StoredRecord =
  | { readonly id: string }
  | { readonly storeKey: string };

/**
 * The key of the record on which the function of a field is called. `self` is
 * `null` on `Root`, the ID for a type with `@id`, and the record otherwise.
 */
export function keyOfSelf(self: unknown): string {
  if (self == null) {
    return ROOT;
  }
  return typeof self === 'string' ? self : keyOfRecord(self);
}

function keyOfRecord(record: unknown): string {
  if (typeof record === 'object' && record != null) {
    if ('id' in record && typeof record.id === 'string') {
      return record.id;
    }
    if ('storeKey' in record && typeof record.storeKey === 'string') {
      return record.storeKey;
    }
  }
  throw new Error('A value of a linked field in the store is not a record.');
}

/** The keys of the records in the value of the cell of a linked field. */
export function keysOfRecords(linked: unknown): ReadonlyArray<string> {
  if (linked == null) {
    return [];
  }
  if (Array.isArray(linked)) {
    return linked.flatMap((item: unknown) => keysOfRecords(item));
  }
  return [keyOfRecord(linked)];
}
