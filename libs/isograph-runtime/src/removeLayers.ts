import {
  collectCells,
  createCell,
  flatMapCell,
  mapCell,
  type ReadonlyCell,
} from './cell';
import type { Reader, SelectionData, SelectionName } from './executionPlan';

type VariantKind = `${string}.${string}`;

type Block = {
  readonly typesInFront: ReadonlyArray<VariantKind | 'Cell'>;
  readonly selections: Selections;
};

type Selections = ReadonlyArray<{
  readonly alias: SelectionName;
  readonly layers: Layers;
}>;

/**
 * `block` of a `Removed` counts the blocks outwards, and 0 is the innermost one
 * around the layer. `index` is a position in the `typesInFront` of that block.
 */
type Layers =
  | {
      readonly kind: 'Removed';
      readonly block: number;
      readonly index: number;
      readonly payload: Layers;
    }
  | { readonly kind: 'Variants'; readonly arms: ReadonlyArray<Arm> }
  | { readonly kind: 'Cell'; readonly payload: Layers }
  | { readonly kind: 'Object'; readonly selections: Selections }
  | { readonly kind: 'Block'; readonly block: Block }
  | null;

type Arm = { readonly kind: VariantKind; readonly payload: Layers };

export function removeLayers<TOutput>(
  block: Block,
  field: (input: never) => TOutput,
): (input: { readonly data: SelectionData }) => TOutput {
  return (input) =>
    (field as (input: { readonly data: unknown }) => TOutput)({
      ...input,
      data: valueOfBlock(block, input.data),
    });
}

export function readWithoutLayers(block: Block, read: Reader): Reader {
  return (constructedRecord) => valueOfBlock(block, read(constructedRecord));
}

function valueOfBlock(block: Block, object: unknown): unknown {
  return valueFromType(block, 0, object);
}

/** The layers of the types before `index` are no longer in `object`. */
function valueFromType(block: Block, index: number, object: unknown): unknown {
  const type = block.typesInFront[index];
  if (type == null) {
    return removeType(block, index, noLayer, object);
  }
  return type === 'Cell'
    ? layerOfType(block, index, cellFunctions, object)
    : layerOfType(block, index, enumFunctions(type), object);
}

function layerOfType<TLayer>(
  block: Block,
  index: number,
  layer: LayerFunctions<TLayer>,
  object: unknown,
): TLayer {
  return mapLayer(layer, removeType(block, index, layer, object), (inside) =>
    valueFromType(block, index + 1, inside),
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
  /** A position in the `typesInFront` of the last of `blocks`. */
  readonly index: number;
  /** The innermost block is the first. */
  readonly blocks: ReadonlyArray<Block>;
};

function removeType<TLayer>(
  block: Block,
  index: number,
  layer: LayerFunctions<TLayer>,
  object: unknown,
): TLayer {
  return removeFromObject(
    { layer, index, blocks: [block] },
    block.selections,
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
  const { layer, index, blocks } = pass;
  if (layers == null || value == null) {
    return layer.of(value);
  }
  switch (layers.kind) {
    case 'Object':
      return removeFromObject(pass, layers.selections, value);
    case 'Block':
      return layer === noLayer
        ? layer.of(valueOfBlock(layers.block, value))
        : removeFromObject(
            { ...pass, blocks: [layers.block, ...blocks] },
            layers.block.selections,
            value,
          );
    case 'Variants':
      return removeFromVariant(pass, layers.arms, value as Enum);
    case 'Cell':
      // No type in front around the cell removes a layer inside it.
      return layer.of(
        layer === noLayer
          ? mapCell(value as ReadonlyCell<unknown>, (inside) =>
              removeFromValue(pass, layers.payload, inside),
            )
          : value,
      );
    case 'Removed': {
      const block = blocks[layers.block];
      const isOfThisBlock = layers.block === blocks.length - 1;
      if (block == null || (isOfThisBlock && layers.index < index)) {
        return removeFromValue(pass, layers.payload, value);
      }
      if (isOfThisBlock && layers.index === index) {
        return layer.flatMap(value as TLayer, (inside) =>
          removeFromValue(pass, layers.payload, inside),
        );
      }
      const kind = block.typesInFront[layers.index]!;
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
