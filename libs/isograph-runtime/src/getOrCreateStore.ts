import type { ItemCleanupPair } from '@isograph/disposable-types';
import { noCleanup, type Store } from './executionPlan';
import { type ConstructionKey, createStore, type RecordKey } from './store';

/**
 * Keeps the first result for each key and never runs a cleanup. Arguments that
 * are arrays or plain objects are compared by content. Every other argument and
 * every record is compared by identity.
 */
export function createGetOrCreateStore(): Store {
  const mutableEntries: Entries = { root: emptyEntry(), byKey: new WeakMap() };
  return createStore(
    <T>(
      key: ConstructionKey,
      construct: () => ItemCleanupPair<T>,
    ): ItemCleanupPair<T> => {
      const entry = entryOf(mutableEntries, key);
      entry.constructed ??= { item: construct()[0] };
      return [entry.constructed.item as T, noCleanup];
    },
  );
}

type Entry = {
  readonly children: Map<unknown, Entry>;
  constructed: { readonly item: unknown } | null;
};

const emptyEntry = (): Entry => ({ children: new Map(), constructed: null });

/**
 * A key holds the keys of the records above it. `byKey` holds the entry of each
 * key object, so that a search does not start at the root each time.
 */
type Entries = {
  readonly root: Entry;
  readonly byKey: WeakMap<ConstructionKey | RecordKey, Entry>;
};

function entryOf(
  mutableEntries: Entries,
  key: ConstructionKey | RecordKey,
): Entry {
  const known = mutableEntries.byKey.get(key);
  if (known != null) {
    return known;
  }
  const entry = findEntry(mutableEntries, key);
  mutableEntries.byKey.set(key, entry);
  return entry;
}

function findEntry(
  mutableEntries: Entries,
  key: ConstructionKey | RecordKey,
): Entry {
  switch (key.kind) {
    case 'Field':
      return childByContent(
        child(child(entryOf(mutableEntries, key.record), key.field), key.name),
        key.parameters,
      );
    case 'Selected':
      return childByContent(
        child(child(entryOf(mutableEntries, key.field), 'Selected'), key.plan),
        key.variables,
      );
    case 'Root':
      return mutableEntries.root;
    case 'FromField':
      return child(
        child(entryOf(mutableEntries, key.field), 'FromField'),
        key.record,
      );
    case 'Payload':
      return child(entryOf(mutableEntries, key.of), key.variant);
  }
}

function child(mutableEntry: Entry, key: unknown): Entry {
  const found = mutableEntry.children.get(key);
  if (found != null) {
    return found;
  }
  const created = emptyEntry();
  mutableEntry.children.set(key, created);
  return created;
}

function childByContent(mutableEntry: Entry, value: unknown): Entry {
  if (Array.isArray(value)) {
    return value.reduce<Entry>(
      childByContent,
      child(child(mutableEntry, 'Array'), value.length),
    );
  }
  if (isPlainObject(value)) {
    const names = Object.keys(value).sort();
    return names.reduce(
      (found, name) => childByContent(child(found, name), value[name]),
      child(child(mutableEntry, 'Object'), names.length),
    );
  }
  return child(child(mutableEntry, 'Identity'), value);
}

const isPlainObject = (
  value: unknown,
): value is { readonly [name: string]: unknown } =>
  value != null && Object.getPrototypeOf(value) === Object.prototype;
