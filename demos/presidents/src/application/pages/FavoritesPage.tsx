import { Suspense } from 'react';
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { iso } from '../../__isograph/iso';
import type { PresidentNumber } from '../../__isograph/types';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

const loadFavorites = iso(`
  fn(numbers: Array<PresidentNumber>) => {
    presidents(numbers) {
      number
      Card
    }
  }
`);

export function loadFavoritesPage(
  numbers: ReadonlyArray<PresidentNumber>,
): ItemCleanupPair<Component<SelectProps>> {
  const [data, cleanup] = loadFavorites(numbers);
  log('constructing', `the favorites page with [${numbers.join(', ')}]`);
  function FavoritesPageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">Favorites</h2>
        <Suspense fallback={<p className="blank">Loading…</p>}>
          <ReadPromiseWrapper wrapper={data.presidents}>
            {(presidents) =>
              presidents.length === 0 ? (
                <p className="blank">
                  Choose Favorite under a portrait in the Gallery to add it
                  here.
                </p>
              ) : (
                <ol className="favorites">
                  {presidents.map(({ number, Card }) => (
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
  return [FavoritesPageComponent, cleanup];
}
