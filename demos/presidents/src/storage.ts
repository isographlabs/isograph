import { brand, createLocalStorage } from '@isograph/runtime';
import type { PresidentId } from './__isograph/types';

const [createStoredCell, disposeStorage] = createLocalStorage();
export { disposeStorage };

const favoritePrefix = 'presidents:favorite:';

export function favorite(id: PresidentId) {
  return createStoredCell(favoritePrefix + id, 'false');
}

export function favoriteIds() {
  return Object.keys(localStorage)
    .filter(
      (key) =>
        key.startsWith(favoritePrefix) &&
        key.length > favoritePrefix.length &&
        localStorage.getItem(key) === 'true',
    )
    .sort()
    .map((key) => brand<PresidentId>(Number(key.slice(favoritePrefix.length))));
}
