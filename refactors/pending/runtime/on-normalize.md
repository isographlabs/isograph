# `onNormalize`

A file can be registered for an entity. The runtime calls its function once for each record of that entity that it constructs, and runs the cleanup that the function returned when that construction is cleaned up. For now nothing registers a file, so nothing runs.

This doc is not approved, and nothing is built.

## What an author writes

```ts
// a file that is registered for `President`
import type { CleanupFn } from '@isograph/disposable-types';
import type { PresidentId } from './__isograph/types';

export default ({ self }: { readonly self: PresidentId }): CleanupFn => {
  const unsubscribe = subscribeToPresident(self);
  return unsubscribe;
};
```

- The function receives `self`, the same value that the function of `field President.x` receives. See "The model" in [runtime-stores.md](runtime-stores.md). For a struct with an `@id` key it is the ID. For any other record it is the record.
- It runs before the fields of the record are constructed. Its cleanup runs after theirs.
- It must not throw, like the function of a field.
- It returns nothing that a component can read.

## When it runs

`term(26) { president { name } }` constructs one `Term` and one `President`, so each registered function runs once.

- Each item of a list is a record.
- The payload of a variant is a record when the variant is the active one.
- A record that is selected without braces counts too.
- A `fn` in a selection set runs a plan on a record that is already constructed, so the function does not run again for that record. It runs for the records that this plan reaches.
- It does not run for `Root`, because no step points to `Root`.

How often a record is constructed is up to the store:

- The no-op store constructs a record for each selection that reaches it. The cleanup of the page runs the cleanups.
- The get-or-create store constructs a record once for each plan and its variables, and never runs a cleanup.
- The Pico store has one node for each record and distinct selection set. It has to call the function once for the record and not once for each node. It has no rule yet for when it drops a record, so the cleanup does not run until it has one.

## The plan

A step that points to records gets the property `onNormalize`. The type of these records is a fact of the step and not of the nested plan, because one nested plan serves every type with the same selections.

```ts
// from libs/isograph-runtime/src/executionPlan.ts
type OnNormalize = {
  readonly call: (input: { readonly self: never }) => CleanupFn;
  /** The key of the record that holds its ID. `null` passes the record. */
  readonly selfKey: string | null;
};

type ConstructFieldStep = {
  readonly kind: 'ConstructField';
  readonly field: FieldFn<never, never>;
  readonly selfKey: string | null;
  readonly args: Args;
  readonly data: SelectionSet | null;
  readonly nested: () => NestedPlan;
  readonly onNormalize: OnNormalize | null;
};
```

`ConstructDisposableFieldStep` gets the same property.

```ts
// from demos/presidents/src/__isograph/loadables/<hash>/loadable.ts, if a file were registered
import President__onNormalize from '../../../data-layer/onPresident';

{
  kind: 'ConstructField',
  // ...
  onNormalize: { call: President__onNormalize, selfKey: 'id' },
}
```

The import is a normal import. A lazy import would arrive after the record is constructed. Only the files with a plan that reaches a `President` import it.

The runtime calls it in `pushSelectionSetResults`, where a step constructs its records:

```ts
// from libs/isograph-runtime/src/executionPlan.ts, before
const [constructed, dispose] = constructedField.mergedSelectionSet((record) =>
  runPlan(steps, variables, globals, record, []),
);

// after
const [constructed, dispose] = constructedField.mergedSelectionSet((record) => {
  const cleanup = step.onNormalize?.call({
    self: selfOf(record, step.onNormalize.selfKey),
  });
  const [values, disposeFields] = runPlan(steps, variables, globals, record, []);
  return [
    values,
    () => {
      disposeFields();
      cleanup?.();
    },
  ];
});
```

## The compiler

```rust
// from crates/isograph_compiler/src/host_language.rs
pub trait CompilationProfile: Sized + 'static {
    /// The file whose default export runs for each constructed record of
    /// `entity`.
    fn on_normalize(
        _db: &IsographDb<Self>,
        _client: ClientId,
        _entity: EntityName,
    ) -> DiagnosticResult<Option<ArtifactPath>> {
        None.wrap_ok()
    }
}
```

The planner calls it for the entity of the records of a step, and the generator prints the import and the property.

## Order of work

1. A plan step states the type of the record that it constructs. This is approved and not built. Without it, `source<Term>` and `source<President>` of `field<T> Root.source to T` share one step, and that step could name only one function.
2. `self` is the ID (#1993 to #2000), which adds `selfKey` to the plan. This is done.
3. The runtime calls `onNormalize`. The plans have `null`.
4. The compiler asks `on_normalize`, which returns `None`.

## Open

How a project registers a file for an entity.
