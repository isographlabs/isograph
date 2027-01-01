import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import type { PresidentId } from '../../__isograph/types';
import type { ResponseCache } from '../../data-layer/fetchCache';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { PendingFrame } from '../components/Frame';

const loadFavorites = iso(`
  // The list waits for one request, and each Card then requests its president.
  fn(ids: Array<PresidentId>) => Cell* Result* Async* presidents(ids) {
    presidents {
      terms {
        FavoriteCard
      }
    }
  }
`);

export function loadFavoritesPage(
  cache: ResponseCache,
  ids: ReadonlyArray<PresidentId>,
): ItemCleanupPair<Component<SelectProps>> {
  const [data, cleanup] = loadFavorites({ cache }, ids);
  log('constructing', `the favorites page with [${ids.join(', ')}]`);

  function FavoriteList({ onSelect }: SelectProps) {
    const list = useCell(data);
    if (list.kind === 'Result.Err') {
      return <p className="blank">The presidents did not load.</p>;
    }
    const { presidents } = readAsync(list.value);
    if (presidents.length === 0) {
      return (
        <p className="blank">
          Choose Favorite under a portrait in the Gallery to add it here.
        </p>
      );
    }
    return (
      <ol className="favorites">
        {presidents
          .flatMap(({ terms }) => terms)
          .map(({ FavoriteCard }, index) => (
            <li key={index}>
              <Suspense fallback={<PendingFrame>Loading…</PendingFrame>}>
                <FavoriteCard onSelect={onSelect} />
              </Suspense>
            </li>
          ))}
      </ol>
    );
  }

  function FavoritesPageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">Favorites</h2>
        <Suspense fallback={<p className="blank">Loading…</p>}>
          <FavoriteList onSelect={onSelect} />
        </Suspense>
      </main>
    );
  }
  return [FavoritesPageComponent, cleanup];
}
