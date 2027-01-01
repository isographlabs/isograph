import {
  createIsographStore,
  getOrInsertRecord,
  getStoreRecord,
  type StoreLayerData,
  type StoreLink,
  type StoreRecord,
} from './recordStore';

export type BaseStoreLayer = {
  readonly kind: 'StoreLayer.BaseStoreLayer';
  childStoreLayer: OptimisticStoreLayer | null;
  readonly parentStoreLayer: null;
  readonly data: StoreLayerData;
};

export type NetworkResponseStoreLayer = {
  readonly kind: 'StoreLayer.NetworkResponseStoreLayer';
  childStoreLayer: OptimisticStoreLayer | StartUpdateStoreLayer | null;
  parentStoreLayer: OptimisticStoreLayer | StartUpdateStoreLayer;
  readonly data: StoreLayerData;
};

type DataUpdate<TStoreLayer extends StoreLayer> = (
  mutableLayer: TStoreLayer,
) => void;

export type StartUpdateStoreLayer = {
  readonly kind: 'StoreLayer.StartUpdateStoreLayer';
  childStoreLayer: OptimisticStoreLayer | NetworkResponseStoreLayer | null;
  parentStoreLayer: OptimisticStoreLayer | NetworkResponseStoreLayer;
  data: StoreLayerData;
  startUpdate: DataUpdate<StartUpdateStoreLayer | BaseStoreLayer>;
};

export type OptimisticStoreLayer =
  | OptimisticUpdaterStoreLayer
  | OptimisticNetworkResponseStoreLayer;

export type OptimisticUpdaterStoreLayer = {
  readonly kind: 'StoreLayer.OptimisticUpdaterStoreLayer';
  childStoreLayer:
    | OptimisticStoreLayer
    | StartUpdateStoreLayer
    | NetworkResponseStoreLayer
    | null;
  parentStoreLayer:
    | OptimisticStoreLayer
    | StartUpdateStoreLayer
    | NetworkResponseStoreLayer
    | BaseStoreLayer;
  data: StoreLayerData;
  readonly startUpdate: DataUpdate<OptimisticUpdaterStoreLayer>;
};

export type OptimisticNetworkResponseStoreLayer = {
  readonly kind: 'StoreLayer.OptimisticNetworkResponseStoreLayer';
  childStoreLayer:
    | OptimisticStoreLayer
    | StartUpdateStoreLayer
    | NetworkResponseStoreLayer
    | null;
  parentStoreLayer:
    | OptimisticStoreLayer
    | StartUpdateStoreLayer
    | NetworkResponseStoreLayer
    | BaseStoreLayer;
  data: StoreLayerData;
};

export type StoreLayer =
  | OptimisticStoreLayer
  | NetworkResponseStoreLayer
  | StartUpdateStoreLayer
  | BaseStoreLayer;

export type StoreLayerWithData =
  | BaseStoreLayer
  | NetworkResponseStoreLayer
  | OptimisticNetworkResponseStoreLayer;

export function createBaseStoreLayer(
  data: StoreLayerData = createIsographStore(),
): BaseStoreLayer {
  return {
    kind: 'StoreLayer.BaseStoreLayer',
    data,
    parentStoreLayer: null,
    childStoreLayer: null,
  };
}

export function getStoreRecordProxy(
  layer: StoreLayer,
  link: StoreLink,
): Readonly<StoreRecord> | null | undefined {
  let current: StoreLayer | null = layer;
  while (current != null) {
    const record = getStoreRecord(current.data, link);
    if (record !== undefined) {
      return record == null ? null : getMutableStoreRecordProxy(current, link);
    }
    current = current.parentStoreLayer;
  }
  return undefined;
}

export function getMutableStoreRecordProxy(
  mutableLayer: StoreLayer,
  link: StoreLink,
): StoreRecord {
  return new Proxy<StoreRecord>(
    {},
    {
      get(_, key) {
        for (
          let layer: StoreLayer | null = mutableLayer;
          layer != null;
          layer = layer.parentStoreLayer
        ) {
          const record = getStoreRecord(layer.data, link);
          if (record === undefined) {
            continue;
          }
          if (record == null) {
            return undefined;
          }
          if (Object.hasOwn(record, key)) {
            const value: unknown = Reflect.get(record, key);
            if (value !== undefined) {
              return value;
            }
          }
        }
        return undefined;
      },
      has(_, key) {
        for (
          let layer: StoreLayer | null = mutableLayer;
          layer != null;
          layer = layer.parentStoreLayer
        ) {
          const record = getStoreRecord(layer.data, link);
          if (record === undefined) {
            continue;
          }
          if (record == null) {
            return false;
          }
          if (Object.hasOwn(record, key)) {
            return true;
          }
        }
        return false;
      },
      set(_, key, value) {
        const record = getOrInsertRecord(mutableLayer.data, link);
        if (Object.hasOwn(record, key)) return Reflect.set(record, key, value);
        return Reflect.defineProperty(record, key, {
          value,
          configurable: true,
          enumerable: true,
          writable: true,
        });
      },
    },
  );
}
