import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import type { PresidentId } from '../../__isograph/types';
import type { ResponseCache } from '../../data-layer/fetchCache';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';

const loadFavorites = iso(`
  // The list waits for one request, and each Card then requests its president.
  fn(ids: Array<PresidentId>) => Cell* Async* Result* {
    presidents(ids) {
      presidents {
        terms {
          FavoriteCard
        }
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
  function FavoritesPageComponent({ onSelect }: SelectProps) {
    const list = useCell(data);
    const favorites = () => {
      if (list.kind === 'Async.Pending') {
        return <p className="blank">Loading…</p>;
      }
      if (list.value.kind === 'Result.Err') {
        return <p className="blank">The presidents did not load.</p>;
      }
      const { presidents } = list.value.value.presidents;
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
                <FavoriteCard onSelect={onSelect} />
              </li>
            ))}
        </ol>
      );
    };
    return (
      <main>
        <h2 className="headline">Favorites</h2>
        {favorites()}
      </main>
    );
  }
  return [FavoritesPageComponent, cleanup];
}
