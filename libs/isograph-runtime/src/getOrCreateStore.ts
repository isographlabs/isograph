import { createPlanCleanups, createStore, type Store } from './executionPlan';

/**
 * Keeps the first result for a record, a field and its arguments, and for a
 * record, a plan and its variables. It releases nothing. Two records are equal
 * when they are the same object or the same primitive value, and so are two
 * arguments.
 *
 * Contract: the function of a field does not throw.
 */
export function createGetOrCreateStore(): Store {
  const root = emptyEntry();
  return createStore((record, key, args, _mutableCleanups, create) => {
    const entry = args.reduce<Entry>(child, child(child(root, record), key));
    switch (entry.state.kind) {
      case 'Constructed':
        // The path of an entry contains the name of the field or the plan,
        // which decides the type of its result.
        return entry.state.value as ReturnType<typeof create>;
      case 'UnderConstruction':
        throw new Error(
          `${typeof key === 'string' ? `The field ${key}` : 'A plan'} was constructed again on the same record with equal arguments during its own construction.`,
        );
      case 'Empty': {
        entry.state = { kind: 'UnderConstruction' };
        const value = create(createPlanCleanups());
        entry.state = { kind: 'Constructed', value };
        return value;
      }
    }
  });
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
