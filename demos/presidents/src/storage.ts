import { brand, createLocalStorage } from '@isograph/runtime';
import type { PresidentId, PresidentIds } from './__isograph/types';

const [createStoredCell, disposeStorage] = createLocalStorage();
export { disposeStorage };

const favoritePrefix = 'presidents:favorite:';

export function favorite(id: PresidentId) {
  return createStoredCell(favoritePrefix + id, 'false');
}

export function favoriteIds(): PresidentIds {
  const ids = Object.keys(localStorage)
    .filter(
      (key) =>
        key.startsWith(favoritePrefix) &&
        key.length > favoritePrefix.length &&
        localStorage.getItem(key) === 'true',
    )
    .sort()
    .map((key) => brand<PresidentId>(key.slice(favoritePrefix.length)));
  return new Set(ids);
}
