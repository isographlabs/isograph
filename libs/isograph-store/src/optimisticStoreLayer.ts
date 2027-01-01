import {
  storeKeys,
  createIsographStore,
  getOrInsertObject,
  setOwn,
  type StoreLayerData,
  type DataId,
  type StoreRecord,
} from './recordStore';
import type {
  BaseStoreLayer,
  OptimisticNetworkResponseStoreLayer,
  OptimisticStoreLayer,
  OptimisticUpdaterStoreLayer,
  NetworkResponseStoreLayer,
  StartUpdateStoreLayer,
  StoreLayer,
  StoreLayerWithData,
} from './storeLayer';
import type { EncounteredIds } from './readFromStore';
import {
  callSubscriptions,
  type StoreSubscriptionState,
} from './storeSubscriptions';

type MutableLayerState = StoreSubscriptionState & { store: StoreLayer };

export function addNetworkResponseStoreLayer(
  mutableParent: StoreLayer,
): BaseStoreLayer | NetworkResponseStoreLayer {
  if (
    mutableParent.kind === 'StoreLayer.NetworkResponseStoreLayer' ||
    mutableParent.kind === 'StoreLayer.BaseStoreLayer'
  ) {
    return mutableParent;
  }
  const layer: NetworkResponseStoreLayer = {
    kind: 'StoreLayer.NetworkResponseStoreLayer',
    parentStoreLayer: mutableParent,
    childStoreLayer: null,
    data: createIsographStore(),
  };
  mutableParent.childStoreLayer = layer;
  return layer;
}

export function addStartUpdateStoreLayer(
  mutableParent: StoreLayer,
  update: StartUpdateStoreLayer['startUpdate'],
): BaseStoreLayer | StartUpdateStoreLayer {
  if (mutableParent.kind === 'StoreLayer.BaseStoreLayer') {
    update(mutableParent);
    return mutableParent;
  }
  if (mutableParent.kind === 'StoreLayer.StartUpdateStoreLayer') {
    const previous = mutableParent.startUpdate;
    mutableParent.startUpdate = (mutableLayer) => {
      previous(mutableLayer);
      update(mutableLayer);
    };
    update(mutableParent);
    return mutableParent;
  }
  const layer: StartUpdateStoreLayer = {
    kind: 'StoreLayer.StartUpdateStoreLayer',
    parentStoreLayer: mutableParent,
    childStoreLayer: null,
    data: createIsographStore(),
    startUpdate: update,
  };
  mutableParent.childStoreLayer = layer;
  update(layer);
  return layer;
}

export function startUpdate(
  mutableState: MutableLayerState,
  update: (
    mutableLayer: BaseStoreLayer | StartUpdateStoreLayer,
    mutableUpdatedIds: EncounteredIds,
  ) => void,
): void {
  const updatedIds: EncounteredIds = new Map();
  mutableState.store = addStartUpdateStoreLayer(
    mutableState.store,
    (mutableLayer) => {
      updatedIds.clear();
      update(mutableLayer, updatedIds);
    },
  );
  callSubscriptions(mutableState, updatedIds);
}

export function addOptimisticUpdaterStoreLayer(
  mutableParent: StoreLayer,
  update: OptimisticUpdaterStoreLayer['startUpdate'],
): OptimisticUpdaterStoreLayer {
  const layer: OptimisticUpdaterStoreLayer = {
    kind: 'StoreLayer.OptimisticUpdaterStoreLayer',
    parentStoreLayer: mutableParent,
    childStoreLayer: null,
    data: createIsographStore(),
    startUpdate: update,
  };
  update(layer);
  mutableParent.childStoreLayer = layer;
  return layer;
}

export function addOptimisticNetworkResponseStoreLayer(
  mutableParent: StoreLayer,
): OptimisticNetworkResponseStoreLayer {
  const layer: OptimisticNetworkResponseStoreLayer = {
    kind: 'StoreLayer.OptimisticNetworkResponseStoreLayer',
    parentStoreLayer: mutableParent,
    childStoreLayer: null,
    data: createIsographStore(),
  };
  mutableParent.childStoreLayer = layer;
  return layer;
}

function mergeDataLayer(
  mutableTarget: StoreLayerData,
  source: StoreLayerData,
): void {
  for (const type of storeKeys(source)) {
    const records = source[type];
    if (records == null) {
      setOwn(mutableTarget, type, null);
      continue;
    }
    const targetRecords = getOrInsertObject(mutableTarget, type);
    for (const id of storeKeys(records)) {
      const sourceRecord = records[id];
      if (sourceRecord == null) {
        setOwn(targetRecords, id, null);
        continue;
      }
      const targetRecord = getOrInsertObject(targetRecords, id);
      for (const key of storeKeys(sourceRecord)) {
        setOwn(targetRecord, key, sourceRecord[key]);
      }
    }
  }
}

function mergeLayersWithDataIntoBaseLayer(
  mutableState: MutableLayerState,
  layerToMerge: StoreLayer | null,
  mutableBaseLayer: BaseStoreLayer,
) {
  while (
    layerToMerge != null &&
    layerToMerge.kind !== 'StoreLayer.OptimisticUpdaterStoreLayer' &&
    layerToMerge.kind !== 'StoreLayer.OptimisticNetworkResponseStoreLayer'
  ) {
    mergeDataLayer(mutableBaseLayer.data, layerToMerge.data);
    layerToMerge = layerToMerge.childStoreLayer;
  }
  setChildOfNode(mutableState, mutableBaseLayer, layerToMerge);
}

function reexecuteUpdatesAndMergeData(
  mutableLayer:
    | OptimisticStoreLayer
    | NetworkResponseStoreLayer
    | StartUpdateStoreLayer
    | null,
  mutableOldData: StoreLayerData,
  mutableNewData: StoreLayerData,
): void {
  while (mutableLayer != null) {
    mergeDataLayer(mutableOldData, mutableLayer.data);
    switch (mutableLayer.kind) {
      case 'StoreLayer.OptimisticNetworkResponseStoreLayer':
      case 'StoreLayer.NetworkResponseStoreLayer':
        break;
      case 'StoreLayer.StartUpdateStoreLayer': {
        mutableLayer.data = createIsographStore();
        mutableLayer.startUpdate(mutableLayer);
        break;
      }
      case 'StoreLayer.OptimisticUpdaterStoreLayer': {
        mutableLayer.data = createIsographStore();
        mutableLayer.startUpdate(mutableLayer);
        break;
      }
    }
    mergeDataLayer(mutableNewData, mutableLayer.data);

    mutableLayer = mutableLayer.childStoreLayer;
  }
}

function setChildOfNode<TStoreLayer extends StoreLayer>(
  mutableState: MutableLayerState,
  mutableParent: TStoreLayer,
  newChildStoreLayer: TStoreLayer['childStoreLayer'],
) {
  mutableParent.childStoreLayer = newChildStoreLayer;
  if (newChildStoreLayer != null) {
    newChildStoreLayer.parentStoreLayer = mutableParent;
  } else {
    mutableState.store = mutableParent;
  }
}

export function revertOptimisticStoreLayerAndMaybeReplace(
  mutableState: MutableLayerState,
  mutableOptimistic: OptimisticStoreLayer,
  normalizeData: null | ((mutableLayer: StoreLayerWithData) => void),
): void {
  const mutableOldData = mutableOptimistic.data;
  mutableOptimistic.data = createIsographStore();

  const mutableNewData: StoreLayerData = createIsographStore();
  let childNode = mutableOptimistic.childStoreLayer;
  if (normalizeData != null) {
    const networkResponseStoreLayer: NetworkResponseStoreLayer = {
      kind: 'StoreLayer.NetworkResponseStoreLayer',
      data: createIsographStore(),
      parentStoreLayer: mutableOptimistic,
      childStoreLayer: null,
    };
    normalizeData(networkResponseStoreLayer);

    if (childNode?.kind === 'StoreLayer.NetworkResponseStoreLayer') {
      mergeDataLayer(networkResponseStoreLayer.data, childNode.data);
      mergeDataLayer(mutableOldData, childNode.data);
      childNode = childNode.childStoreLayer;
    }
    mergeDataLayer(mutableNewData, networkResponseStoreLayer.data);
    setChildOfNode(mutableState, networkResponseStoreLayer, childNode);
    mutableOptimistic.childStoreLayer = networkResponseStoreLayer;
  }

  reexecuteUpdatesAndMergeData(childNode, mutableOldData, mutableNewData);

  if (mutableOptimistic.parentStoreLayer.kind === 'StoreLayer.BaseStoreLayer') {
    mergeLayersWithDataIntoBaseLayer(
      mutableState,
      mutableOptimistic.childStoreLayer,
      mutableOptimistic.parentStoreLayer,
    );
  } else if (
    mutableOptimistic.parentStoreLayer.kind ===
      'StoreLayer.NetworkResponseStoreLayer' &&
    mutableOptimistic.childStoreLayer?.kind ===
      'StoreLayer.NetworkResponseStoreLayer'
  ) {
    mergeDataLayer(
      mutableOptimistic.parentStoreLayer.data,
      mutableOptimistic.childStoreLayer.data,
    );

    setChildOfNode(
      mutableState,
      mutableOptimistic.parentStoreLayer,
      mutableOptimistic.childStoreLayer.childStoreLayer,
    );
  } else {
    setChildOfNode(
      mutableState,
      mutableOptimistic.parentStoreLayer,
      mutableOptimistic.childStoreLayer,
    );
  }

  callSubscriptions(mutableState, compareData(mutableOldData, mutableNewData));
}

function compareData(
  oldData: StoreLayerData,
  newData: StoreLayerData,
): EncounteredIds {
  const changed: EncounteredIds = new Map();
  for (const type of storeKeys(oldData)) {
    const oldRecords = oldData[type];
    const newRecords = Object.hasOwn(newData, type) ? newData[type] : null;
    let changedIds: Set<DataId> | undefined;
    if (oldRecords != null) {
      for (const id of storeKeys(oldRecords)) {
        const next =
          newRecords != null && Object.hasOwn(newRecords, id)
            ? newRecords[id]
            : undefined;
        if (!samePatch(oldRecords[id], next)) {
          (changedIds ??= new Set()).add(id);
        }
      }
    }
    if (newRecords != null) {
      for (const id of storeKeys(newRecords)) {
        if (oldRecords == null || !Object.hasOwn(oldRecords, id)) {
          (changedIds ??= new Set()).add(id);
        }
      }
    }
    if (changedIds !== undefined) changed.set(type, changedIds);
  }
  for (const type of storeKeys(newData)) {
    if (Object.hasOwn(oldData, type)) continue;
    const records = newData[type];
    if (records != null) {
      const ids = storeKeys(records);
      if (ids.length > 0) changed.set(type, new Set(ids));
    }
  }
  return changed;
}

function samePatch(
  previous: StoreRecord | null | undefined,
  next: StoreRecord | null | undefined,
): boolean {
  if (previous === next) return true;
  if (previous == null || next == null) return false;
  const keys = storeKeys(previous);
  return (
    keys.length === Object.keys(next).length &&
    keys.every((key) => Object.hasOwn(next, key) && next[key] === previous[key])
  );
}
