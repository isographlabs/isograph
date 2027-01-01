import {
  collectCells,
  createCell,
  flatMapCell,
  mapCell,
  type ReadonlyCell,
} from './cell';
import type { Reader, SelectionData, SelectionName } from './executionPlan';

type VariantKind = `${string}.${string}`;

type Selections = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly layers: Layers;
}>;

/**
 * `unwrapped` of a `Removed` counts the `Unwrapped` outwards, and 0 is the
 * innermost one around the layer. `index` is a position in its `unwraps`.
 */
type Layers =
  | {
      readonly kind: 'Removed';
      readonly unwrapped: number;
      readonly index: number;
      readonly payload: Layers;
    }
  | { readonly kind: 'Variants'; readonly arms: ReadonlyArray<Arm> }
  | { readonly kind: 'Cell'; readonly payload: Layers }
  | { readonly kind: 'Object'; readonly selections: Selections }
  | Unwrapped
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
    { layer: noLayer, index: 0, unwrapped: [] },
    layers,
    value,
  );
}

/** The layers of the unwraps before `index` are no longer in `value`. */
function valueFromType(
  unwrapped: Unwrapped,
  index: number,
  value: unknown,
): unknown {
  const layer = unwrapped.unwraps[index];
  return layer == null
    ? removeType(unwrapped, index, noLayer, value)
    : layerOfType(unwrapped, index, layer, value);
}

function layerOfType<TLayer>(
  unwrapped: Unwrapped,
  index: number,
  layer: LayerFunctions<TLayer>,
  value: unknown,
): TLayer {
  return mapLayer(layer, removeType(unwrapped, index, layer, value), (inside) =>
    valueFromType(unwrapped, index + 1, inside),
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
  // The unwrap of a cell comes before those of the layers inside it.
  traverse: (outer, cell) => outer.of(cell),
} satisfies UnwrapFunctions<ReadonlyCell<unknown>> as UnwrapFunctions<unknown>;

const noLayer: LayerFunctions<unknown> = {
  of: (value) => value,
  flatMap: (value, f) => f(value),
  collect: (values, f) => f(values),
};

export function enumFunctions(kind: VariantKind): UnwrapFunctions<unknown> {
  return {
    of: (value) => ({ kind, value }),
    flatMap: (layer, f) => (layer.kind === kind ? f(layer.value) : layer),
    collect: (layers, f) =>
      layers.find((layer) => layer.kind !== kind) ?? {
        kind,
        value: f(layers.map(({ value }) => value)),
      },
    traverse: (outer, layer, f) =>
      layer.kind === kind
        ? mapLayer(outer, f(layer.value), (value) => ({ kind, value }))
        : outer.of(layer),
  } satisfies UnwrapFunctions<Enum> as UnwrapFunctions<unknown>;
}

function mapLayer<TLayer>(
  { of, flatMap }: LayerFunctions<TLayer>,
  layer: TLayer,
  f: (value: unknown) => unknown,
): TLayer {
  return flatMap(layer, (value) => of(f(value)));
}

type Pass<TLayer> = {
  readonly layer: LayerFunctions<TLayer>;
  /** A position in the `unwraps` of the last of `unwrapped`. */
  readonly index: number;
  /** The innermost one is the first. */
  readonly unwrapped: ReadonlyArray<Unwrapped>;
};

function removeType<TLayer>(
  unwrapped: Unwrapped,
  index: number,
  layer: LayerFunctions<TLayer>,
  value: unknown,
): TLayer {
  return removeFromValue(
    { layer, index, unwrapped: [unwrapped] },
    unwrapped.payload,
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
  const { layer, index, unwrapped } = pass;
  if (layers?.kind === 'Unwrapped') {
    return layer === noLayer
      ? layer.of(valueFromType(layers, 0, value))
      : removeFromValue(
          { ...pass, unwrapped: [layers, ...unwrapped] },
          layers.payload,
          value,
        );
  }
  // The value of a `when` of another variant is `null`.
  if (layers == null || value == null) {
    return layer.of(value);
  }
  switch (layers.kind) {
    case 'Object':
      return removeFromObject(pass, layers.selections, value);
    case 'Variants':
      return removeFromVariant(pass, layers.arms, value as Enum);
    case 'Cell':
      // No unwrap around the cell removes a layer inside it.
      return layer.of(
        layer === noLayer
          ? mapCell(value as ReadonlyCell<unknown>, (inside) =>
              removeFromValue(pass, layers.payload, inside),
            )
          : value,
      );
    case 'Removed': {
      const removedBy = unwrapped[layers.unwrapped];
      const isOfThisPass = layers.unwrapped === unwrapped.length - 1;
      if (removedBy == null || (isOfThisPass && layers.index < index)) {
        return removeFromValue(pass, layers.payload, value);
      }
      if (isOfThisPass && layers.index === index) {
        return layer.flatMap(value as TLayer, (inside) =>
          removeFromValue(pass, layers.payload, inside),
        );
      }
      return removedBy.unwraps[layers.index]!.traverse(layer, value, (inside) =>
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
    : mapLayer(
        pass.layer,
        removeFromValue(pass, arm.payload, value.value),
        (inside) => ({ kind: arm.kind, value: inside }),
      );
}
