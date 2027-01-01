import {
  storeKeys,
  getStoreRecord,
  type StoreLink,
  type StoreRecord,
  type TypeName,
} from './recordStore';
import type { StoreLayer } from './storeLayer';
import type { EncounteredIds } from './readFromStore';
import { storeLinks } from './storeLinks';
import type { StoreSelections } from './storeSelection';

export type RetainedQuery = {
  readonly root: StoreLink;
  readonly selections: StoreSelections | null;
};

declare const gcBufferSizeBrand: unique symbol;
export type GcBufferSize = number & { readonly [gcBufferSizeBrand]: true };

type RetainedQueryBuffer = Array<RetainedQuery>;

export type QueryRetention = {
  readonly retainedQueries: Set<RetainedQuery>;
  readonly gcBuffer: RetainedQueryBuffer;
  readonly gcBufferSize: GcBufferSize;
};

export function createQueryRetention(
  gcBufferSize: GcBufferSize = 10 as GcBufferSize,
): QueryRetention {
  return { retainedQueries: new Set(), gcBuffer: [], gcBufferSize };
}

export function retainQuery(
  mutableRetention: QueryRetention,
  query: RetainedQuery,
) {
  mutableRetention.retainedQueries.add(query);
}

export function unretainQuery(
  mutableRetention: QueryRetention,
  query: RetainedQuery,
): boolean {
  if (!mutableRetention.retainedQueries.delete(query)) return false;
  mutableRetention.gcBuffer.push(query);
  if (mutableRetention.gcBuffer.length <= mutableRetention.gcBufferSize) {
    return false;
  }
  mutableRetention.gcBuffer.shift();
  return true;
}

export function garbageCollect(
  retention: QueryRetention,
  mutableLayer: StoreLayer,
) {
  if (mutableLayer.kind !== 'StoreLayer.BaseStoreLayer') return;

  const data = mutableLayer.data;
  const retained: EncounteredIds = new Map();
  for (const query of [...retention.retainedQueries, ...retention.gcBuffer]) {
    const selections = query.selections;
    if (selections == null) return;
    mark(query.root, selections);
  }

  for (const type of storeKeys(data)) {
    const records = data[type];
    if (records == null) continue;
    const ids = retained.get(type);
    if (ids != null) {
      for (const id of storeKeys(records)) {
        if (!ids.has(id)) delete records[id];
      }
      if (Object.keys(records).length !== 0) continue;
    }
    delete data[type];
  }

  function mark(link: StoreLink, selections: StoreSelections) {
    const record = getStoreRecord(data, link);
    if (record === undefined) return;
    const ids = retained.get(link.__typename);
    if (ids == null) retained.set(link.__typename, new Set([link.__link]));
    else ids.add(link.__link);
    if (record != null) visitSelections(link.__typename, record, selections);
  }

  function visitSelections(
    type: TypeName,
    record: StoreRecord,
    selections: StoreSelections,
  ) {
    for (const selection of selections) {
      switch (selection.kind) {
        case 'StoreSelection.Scalar':
          break;
        case 'StoreSelection.InlineFragment':
          if (selection.type === type)
            visitSelections(type, record, selection.selections);
          break;
        case 'StoreSelection.Linked':
          if (!Object.hasOwn(record, selection.key)) break;
          for (const link of storeLinks(
            record[selection.key],
            selection.listDepth,
          )) {
            mark(link, selection.selections);
          }
          break;
      }
    }
  }
}
