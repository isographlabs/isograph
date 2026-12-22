import { brand, createLocalStorage } from '@isograph/runtime';
import type { PresidentId } from './__isograph/types';

const [createStoredValue, disposeStorage] = createLocalStorage();
export { disposeStorage };

const favoritePrefix = 'presidents:favorite:';

export function favorite(id: PresidentId) {
  return createStoredValue(favoritePrefix + id, 'false');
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
    .map((key) => brand<PresidentId>(key.slice(favoritePrefix.length)));
}
