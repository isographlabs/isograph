# The `data` of a field is the object of its selection set, with no cell around it

The function of a field receives the object of its selection set as `data`, and each field in that object keeps its cells. `data` is `null` if the field has no selection set.

```ts
// libs/isograph-runtime/src/executionPlan.ts
type FieldInput = {
  readonly data: SelectionData | null;
  readonly parameters: { readonly [name: string]: unknown };
  readonly self: unknown;
};

export const returnData = <D>({ data }: { readonly data: D }): D => data;
```

## The example

```tsx
export const ZoomControls = iso(`
  field President.ZoomControls => {
    zoom
  }
`)(({ data }) => {
  return function ZoomControlsComponent() {
    const zoom = useCell(data.zoom);
    return <button onClick={() => data.zoom.set(zoom + 0.5)}>+</button>;
  };
});
```

```ts
// demos/presidents/src/__isograph/entities/President/fields/ZoomControls/param_type.ts
export type President__ZoomControls__param = {
  readonly data: {
    readonly zoom: President__zoom__output_type;
  };
  readonly parameters: {};
  readonly self: PresidentId;
};
```

1. `runPlan` runs the step of `zoom`. Its value is the cell that the function of `zoom` returned.
2. For the step of `ZoomControls`, `selectionData` builds the object `{ zoom }` from this value, and `runPlan` passes it as `data` ([executionPlan.ts](../../../libs/isograph-runtime/src/executionPlan.ts#L343-L344)).
3. The function of `ZoomControls` returns the component. The component calls `useCell` on the cell, and renders again when the zoom changes.

## What follows

- The executor builds no cell, and the runtime has no function for a cell that never changes. The PR of [pr-remove-layers-in-runtime.md](../../pending/async-enum/pr-remove-layers-in-runtime.md) adds `createConstantCell` with its caller.
- A generated plan passes `returnData` as the `field` of a step whose value is its `data`, such as the step of an aliased selection set.
- `param_type.rs` writes the type of the selection set as the type of `data` ([param_type.rs](../../../crates/typescript_artifacts/src/param_type.rs#L53-L56)).
- A function that is not a component reads a selected value directly. `President.tabTitle` of `demos/presidents` sets the title from `data.name` once, because `name` is a plain string ([tabTitle.ts](../../../demos/presidents/src/application/tabTitle.ts#L18-L32)).
