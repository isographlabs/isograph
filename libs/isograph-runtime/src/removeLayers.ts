import {
  collectCells,
  createCell,
  flatMapCell,
  mapCell,
  type ReadonlyCell,
} from './cell';
import type { Reader, SelectionData, SelectionName } from './executionPlan';

type VariantKind = `${string}.${string}`;

type SelectionSetLayers = {
  readonly unwraps: ReadonlyArray<VariantKind | 'Cell'>;
  readonly selections: Selections;
};

type Selections = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly layers: Layers;
}>;

/**
 * `selectionSet` of a `Removed` counts the selection sets with an unwrap
 * outwards, and 0 is the innermost one around the layer. `index` is a position
 * in the `unwraps` of that selection set.
 */
type Layers =
  | {
      readonly kind: 'Removed';
      readonly selectionSet: number;
      readonly index: number;
      readonly payload: Layers;
    }
  | { readonly kind: 'Variants'; readonly arms: ReadonlyArray<Arm> }
  | { readonly kind: 'Cell'; readonly payload: Layers }
  | { readonly kind: 'Object'; readonly selections: Selections }
  | {
      readonly kind: 'UnwrappedSelectionSet';
      readonly selectionSetLayers: SelectionSetLayers;
    }
  | null;

type Arm = { readonly kind: VariantKind; readonly payload: Layers };

export function removeLayers<TOutput>(
  selectionSetLayers: SelectionSetLayers,
  field: (input: never) => TOutput,
): (input: { readonly data: SelectionData }) => TOutput {
  return (input) =>
    (field as (input: { readonly data: unknown }) => TOutput)({
      ...input,
      data: valueOfSelectionSet(selectionSetLayers, input.data),
    });
}

export function readWithoutLayers(
  selectionSetLayers: SelectionSetLayers,
  read: Reader,
): Reader {
  return (constructedRecord) =>
    valueOfSelectionSet(selectionSetLayers, read(constructedRecord));
}

function valueOfSelectionSet(
  selectionSetLayers: SelectionSetLayers,
  object: unknown,
): unknown {
  return valueFromType(selectionSetLayers, 0, object);
}

/** The layers of the unwraps before `index` are no longer in `object`. */
function valueFromType(
  selectionSetLayers: SelectionSetLayers,
  index: number,
  object: unknown,
): unknown {
  const type = selectionSetLayers.unwraps[index];
  if (type == null) {
    return removeType(selectionSetLayers, index, noLayer, object);
  }
  return type === 'Cell'
    ? layerOfType(selectionSetLayers, index, cellFunctions, object)
    : layerOfType(selectionSetLayers, index, enumFunctions(type), object);
}

function layerOfType<TLayer>(
  selectionSetLayers: SelectionSetLayers,
  index: number,
  layer: LayerFunctions<TLayer>,
  object: unknown,
): TLayer {
  return mapLayer(
    layer,
    removeType(selectionSetLayers, index, layer, object),
    (inside) => valueFromType(selectionSetLayers, index + 1, inside),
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

const cellFunctions: LayerFunctions<ReadonlyCell<unknown>> = {
  of: createCell,
  flatMap: flatMapCell,
  collect: (cells, f) => mapCell(collectCells(cells), f),
};

const noLayer: LayerFunctions<unknown> = {
  of: (value) => value,
  flatMap: (value, f) => f(value),
  collect: (values, f) => f(values),
};

function enumFunctions(kind: VariantKind): LayerFunctions<Enum> {
  return {
    of: (value) => ({ kind, value }),
    flatMap: (layer, f) => (layer.kind === kind ? f(layer.value) : layer),
    collect: (layers, f) =>
      layers.find((layer) => layer.kind !== kind) ?? {
        kind,
        value: f(layers.map(({ value }) => value)),
      },
  };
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
  /** A position in the `unwraps` of the last of `selectionSets`. */
  readonly index: number;
  /** The innermost selection set is the first. */
  readonly selectionSets: ReadonlyArray<SelectionSetLayers>;
};

function removeType<TLayer>(
  selectionSetLayers: SelectionSetLayers,
  index: number,
  layer: LayerFunctions<TLayer>,
  object: unknown,
): TLayer {
  return removeFromObject(
    { layer, index, selectionSets: [selectionSetLayers] },
    selectionSetLayers.selections,
    object,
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
  const { layer, index, selectionSets } = pass;
  if (layers == null || value == null) {
    return layer.of(value);
  }
  switch (layers.kind) {
    case 'Object':
      return removeFromObject(pass, layers.selections, value);
    case 'UnwrappedSelectionSet':
      return layer === noLayer
        ? layer.of(valueOfSelectionSet(layers.selectionSetLayers, value))
        : removeFromObject(
            {
              ...pass,
              selectionSets: [layers.selectionSetLayers, ...selectionSets],
            },
            layers.selectionSetLayers.selections,
            value,
          );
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
      const selectionSetLayers = selectionSets[layers.selectionSet];
      const isOfThisSelectionSet =
        layers.selectionSet === selectionSets.length - 1;
      if (
        selectionSetLayers == null ||
        (isOfThisSelectionSet && layers.index < index)
      ) {
        return removeFromValue(pass, layers.payload, value);
      }
      if (isOfThisSelectionSet && layers.index === index) {
        return layer.flatMap(value as TLayer, (inside) =>
          removeFromValue(pass, layers.payload, inside),
        );
      }
      const kind = selectionSetLayers.unwraps[layers.index]!;
      return kind === 'Cell'
        ? layer.of(value)
        : removeFromVariant(
            pass,
            [{ kind, payload: layers.payload }],
            value as Enum,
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
