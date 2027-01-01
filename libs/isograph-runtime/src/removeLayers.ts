import {
  collectCells,
  createCell,
  flatMapCell,
  mapCell,
  type NextChange,
  type ReadonlyCell,
} from './cell';
import type { Reader, SelectionData, SelectionName } from './executionPlan';

type VariantKind = `${string}.${string}`;

type Selections = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly layers: Layers;
}>;

/**
 * `unwrapped` of a `Removed` counts the `Unwrapped` inwards, and 0 is the
 * outermost one. `index` is a position in its `unwraps`.
 */
type Layers =
  | {
      readonly kind: 'Removed';
      readonly unwrapped: number;
      readonly index: number;
      readonly payload: Layers;
    }
  | { readonly kind: 'Variants'; readonly arms: ReadonlyArray<Arm> }
  | { readonly kind: 'Object'; readonly selections: Selections }
  | Unwrapped
  | { readonly kind: 'List'; readonly payload: Layers }
  | null;

type Unwrapped = {
  readonly kind: 'Unwrapped';
  readonly unwraps: ReadonlyArray<UnwrapFunctions<unknown>>;
  readonly payload: Layers;
};

type Arm = { readonly kind: VariantKind; readonly payload: Layers };

export function removeLayers<TOutput>(
  layers: Layers,
  field: (input: never) => TOutput,
): (input: { readonly data: SelectionData }) => TOutput {
  return (input) =>
    (field as (input: { readonly data: unknown }) => TOutput)({
      ...input,
      data: valueWithoutLayers(layers, input.data),
    });
}

export function readWithoutLayers(layers: Layers, read: Reader): Reader {
  return (constructedRecord) =>
    valueWithoutLayers(layers, read(constructedRecord));
}

function valueWithoutLayers(layers: Layers, value: unknown): unknown {
  return removeFromValue(
    {
      layer: noLayer,
      unwrapped: 0,
      index: 0,
      around: [],
      nextChange: null,
    },
    layers,
    value,
  );
}

/**
 * `value` is the one that the last of `around` stands before. The layers of its
 * unwraps before `index` are no longer in it.
 */
function valueFromType(
  around: ReadonlyArray<Unwrapped>,
  index: number,
  nextChange: NextChange | null,
  value: unknown,
): unknown {
  const layer = around.at(-1)!.unwraps[index];
  return layer == null
    ? removeType(around, index, noLayer, nextChange, value)
    : layer.map(
        removeType(around, index, layer, nextChange, value),
        nextChange,
        (inside, nextChange) =>
          valueFromType(around, index + 1, nextChange, inside),
      );
}

type Enum = { readonly kind: string; readonly value: unknown };

type LayerFunctions<TLayer> = {
  readonly of: (value: unknown) => TLayer;
  readonly flatMap: (layer: TLayer, f: (value: unknown) => TLayer) => TLayer;
  readonly collect: (
    layers: ReadonlyArray<TLayer>,
    f: (values: ReadonlyArray<unknown>) => unknown,
  ) => TLayer;
  /**
   * `nextChange` is of the innermost cell around `layer`, and `f` receives the
   * one of the innermost cell around the value in `layer`.
   */
  readonly map: (
    layer: TLayer,
    nextChange: NextChange | null,
    f: (value: unknown, nextChange: NextChange | null) => unknown,
  ) => TLayer;
};

type UnwrapFunctions<TLayer> = LayerFunctions<TLayer> & {
  /** `layer` stays, and the result has the layer of `outer` around it. */
  readonly traverse: <TOuter>(
    outer: LayerFunctions<TOuter>,
    layer: TLayer,
    f: (value: unknown) => TOuter,
  ) => TOuter;
};

export const cellFunctions = {
  of: createCell,
  flatMap: flatMapCell,
  collect: (cells, f) => mapCell(collectCells(cells), f),
  map: (cell, _, f) => mapCell(cell, f),
  // The unwrap of a cell comes before those of the layers inside it.
  traverse: (outer, cell) => outer.of(cell),
} satisfies UnwrapFunctions<ReadonlyCell<unknown>> as UnwrapFunctions<unknown>;

const noLayer: LayerFunctions<unknown> = {
  of: (value) => value,
  flatMap: (value, f) => f(value),
  collect: (values, f) => f(values),
  map: (value, nextChange, f) => f(value, nextChange),
};

export function enumFunctions(
  kind: VariantKind,
  promiseKind?: VariantKind,
): UnwrapFunctions<unknown> {
  return {
    of: (value) => ({ kind, value }),
    flatMap: (layer, f) => (layer.kind === kind ? f(layer.value) : layer),
    collect: (layers, f) =>
      layers.find((layer) => layer.kind !== kind) ?? {
        kind,
        value: f(layers.map(({ value }) => value)),
      },
    map: (layer, nextChange, f) => {
      if (layer.kind === kind) {
        return { kind, value: f(layer.value, nextChange) };
      }
      return layer.kind === promiseKind && nextChange != null
        ? { kind: promiseKind, value: nextChange() }
        : layer;
    },
    traverse: (outer, layer, f) =>
      layer.kind === kind
        ? outer.map(f(layer.value), null, (value) => ({ kind, value }))
        : outer.of(layer),
  } satisfies UnwrapFunctions<Enum> as UnwrapFunctions<unknown>;
}

type Pass<TLayer> = {
  readonly layer: LayerFunctions<TLayer>;
  /** With `index`, the place of the unwrap whose layers are removed. */
  readonly unwrapped: number;
  readonly index: number;
  /** The outermost one is the first. */
  readonly around: ReadonlyArray<Unwrapped>;
  readonly nextChange: NextChange | null;
};

function removeType<TLayer>(
  around: ReadonlyArray<Unwrapped>,
  index: number,
  layer: LayerFunctions<TLayer>,
  nextChange: NextChange | null,
  value: unknown,
): TLayer {
  return removeFromValue(
    { layer, unwrapped: around.length - 1, index, around, nextChange },
    around.at(-1)!.payload,
    value,
  );
}

function removeFromObject<TLayer>(
  pass: Pass<TLayer>,
  selections: Selections,
  object: unknown,
): TLayer {
  const data = object as SelectionData;
  return pass.layer.collect(
    selections.map(({ alias, layers }) =>
      removeFromValue(pass, layers, data[alias]),
    ),
    (values) =>
      Object.fromEntries(
        selections.map(({ alias }, position) => [alias, values[position]]),
      ),
  );
}

function removeFromValue<TLayer>(
  pass: Pass<TLayer>,
  layers: Layers,
  value: unknown,
): TLayer {
  const { layer } = pass;
  if (layers?.kind === 'Unwrapped') {
    const around = [...pass.around, layers];
    return layer === noLayer
      ? layer.of(valueFromType(around, 0, pass.nextChange, value))
      : removeFromValue({ ...pass, around }, layers.payload, value);
  }
  // The value of a `when` of another variant is `null`.
  if (layers == null || value == null) {
    return layer.of(value);
  }
  switch (layers.kind) {
    case 'Object':
      return removeFromObject(pass, layers.selections, value);
    case 'List':
      return layer.collect(
        (value as ReadonlyArray<unknown>).map((item) =>
          removeFromValue(pass, layers.payload, item),
        ),
        (items) => items,
      );
    case 'Variants':
      return removeFromVariant(pass, layers.arms, value as Enum);
    case 'Removed': {
      const places = layers.unwrapped - pass.unwrapped;
      const place = places === 0 ? layers.index - pass.index : places;
      if (place < 0) {
        return removeFromValue(pass, layers.payload, value);
      }
      if (place === 0) {
        return layer.flatMap(value as TLayer, (inside) =>
          removeFromValue(pass, layers.payload, inside),
        );
      }
      const removedBy = pass.around[layers.unwrapped]!.unwraps[layers.index]!;
      return removedBy.traverse(layer, value, (inside) =>
        removeFromValue(pass, layers.payload, inside),
      );
    }
  }
}

function removeFromVariant<TLayer>(
  pass: Pass<TLayer>,
  arms: ReadonlyArray<Arm>,
  value: Enum,
): TLayer {
  const arm = arms.find(({ kind }) => kind === value.kind);
  return arm == null
    ? pass.layer.of(value)
    : pass.layer.map(
        removeFromValue(pass, arm.payload, value.value),
        null,
        (inside) => ({ kind: arm.kind, value: inside }),
      );
}
