import { createStore, type Construct, type Store } from './executionPlan';

/**
 * Keeps the first value for a record, a field and its arguments, and releases
 * nothing. A plan runs on each call and reads these values. The function of a
 * field receives the ID of the record or the record itself as `self`, and the
 * store finds the record by the same value. Two of these values are equal when
 * they are the same object or the same primitive value. Arguments that are
 * arrays or plain objects are compared by content, so two mutable objects with
 * equal contents are equal, and an object that contains itself overflows the
 * stack.
 *
 * Contract: the function of a field does not throw.
 */
export function createGetOrCreateStore(): Store {
  const root = emptyEntry();
  const construct: Construct = (self, name, args, create) => {
    const entry = args.reduce<Entry>(
      childByContent,
      child(child(root, self), name),
    );
    switch (entry.state.kind) {
      case 'Constructed':
        // The path of an entry contains the name of the field, which decides
        // the type of its value.
        return entry.state.value as ReturnType<typeof create>;
      case 'UnderConstruction':
        throw new Error(
          `The field ${name} was constructed again on the same record with equal arguments during its own construction.`,
        );
      case 'Empty': {
        entry.state = { kind: 'UnderConstruction' };
        const value = create();
        entry.state = { kind: 'Constructed', value };
        return value;
      }
    }
  };
  return createStore({ kind: 'Forever', construct });
}

/** The results form a tree, and the parts of a key lead to its entry. */
type Entry = {
  readonly children: Map<unknown, Entry>;
  state: EntryState;
};

type EntryState =
  | { readonly kind: 'Empty' }
  | { readonly kind: 'UnderConstruction' }
  | { readonly kind: 'Constructed'; readonly value: unknown };

const emptyEntry = (): Entry => ({
  children: new Map(),
  state: { kind: 'Empty' },
});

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
    // `Array.from` turns a hole into `undefined`, which `reduce` would skip.
    return Array.from<unknown>(value).reduce<Entry>(
      childByContent,
      child(child(mutableEntry, 'Array'), value.length),
    );
  }
  if (isPlainObject(value)) {
    const names = Object.keys(value).sort();
    return names.reduce(
      (entry, name) => childByContent(child(entry, name), value[name]),
      child(child(mutableEntry, 'Object'), names.length),
    );
  }
  return child(child(mutableEntry, 'Value'), value);
}

function isPlainObject(
  value: unknown,
): value is { readonly [name: string]: unknown } {
  if (typeof value !== 'object' || value == null) {
    return false;
  }
  const prototype: unknown = Object.getPrototypeOf(value);
  return prototype == null || prototype === Object.prototype;
}
