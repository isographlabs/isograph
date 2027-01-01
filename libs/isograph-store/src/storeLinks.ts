import type { ListDepth } from './storeSelection';
import type {
  DataTypeValueLinked,
  LinkedStoreValues,
  StoreLink,
} from './recordStore';

export function* storeLinks(
  value: DataTypeValueLinked,
  depth: ListDepth,
): Generator<StoreLink> {
  if (value == null) return;
  if (depth === 0) {
    yield value as StoreLink;
  } else {
    for (const item of value as LinkedStoreValues) {
      yield* storeLinks(item, (depth - 1) as ListDepth);
    }
  }
}
