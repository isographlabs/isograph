import { Suspense } from 'react';
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { useCell } from '@isograph/react';
import type { Environment, ReadonlyCell } from '@isograph/runtime';
import { iso } from '../../__isograph/iso';
import type { PresidentIds } from '../../__isograph/types';
import { createCell } from '../../data-layer/cell';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

const loadFavorites = iso(`
  // The page waits for one request. No field that Card selects sends its own.
  fn(ids: PresidentIds) => {
    terms(ids) {
      number
      Card
    }
  }
`);

/** Each favorite appears once, under the number of their first term. */
export function loadFavoritesPage(
  environment: Environment,
  ids: PresidentIds,
): ItemCleanupPair<ReadonlyCell<Component<SelectProps>>> {
  const [data, cleanup] = loadFavorites(environment, ids);
  log('constructing', `the favorites page with [${[...ids].join(', ')}]`);
  function FavoritesPageComponent({ onSelect }: SelectProps) {
    const favorites = useCell(data);
    return (
      <main>
        <h2 className="headline">Favorites</h2>
        <Suspense fallback={<p className="blank">Loading…</p>}>
          <ReadPromiseWrapper wrapper={favorites.terms}>
            {(terms) =>
              terms.length === 0 ? (
                <p className="blank">
                  Choose Favorite under a portrait in the Gallery to add it
                  here.
                </p>
              ) : (
                <ol className="favorites">
                  {terms.map(({ number, Card }) => (
                    <li key={number}>
                      <Card onSelect={onSelect} />
                    </li>
                  ))}
                </ol>
              )
            }
          </ReadPromiseWrapper>
        </Suspense>
      </main>
    );
  }
  return [createCell(FavoritesPageComponent), cleanup];
}
