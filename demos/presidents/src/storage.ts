import { brand, createLocalStorage } from '@isograph/runtime';
import type { PresidentNumber } from './__isograph/types';

const [createStoredCell, disposeStorage] = createLocalStorage();
export { disposeStorage };

const favoritePrefix = 'presidents:favorite:';

export function favorite(presidentNumber: PresidentNumber) {
  return createStoredCell(favoritePrefix + presidentNumber, 'false');
}

export function favoriteNumbers() {
  return Object.keys(localStorage)
    .filter(
      (key) =>
        key.startsWith(favoritePrefix) && localStorage.getItem(key) === 'true',
    )
    .map((key) => Number(key.slice(favoritePrefix.length)))
    .filter(Number.isInteger)
    .sort((a, b) => a - b)
    .map((favorite) => brand<PresidentNumber>(favorite));
}
