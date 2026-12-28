import { Suspense } from 'react';
import type { ItemCleanupPair } from '@isograph/disposable-types';
import { iso } from '../../__isograph/iso';
import type { PresidentId } from '../../__isograph/types';
import type { ResponseCache } from '../../data-layer/fetchCache';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { PendingFrame } from '../components/Frame';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

const loadFavorites = iso(`
  // The list waits for one request, and each Card then requests its president.
  fn(ids: Array<PresidentId>) => {
    presidents(ids) {
      terms {
        fetch {
          Card
        }
      }
    }
  }
`);

/** Each favorite has a card for each of their terms. */
export function loadFavoritesPage(
  cache: ResponseCache,
  ids: ReadonlyArray<PresidentId>,
): ItemCleanupPair<Component<SelectProps>> {
  const [data, cleanup] = loadFavorites({ cache }, ids);
  log('constructing', `the favorites page with [${ids.join(', ')}]`);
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
                  {presidents
                    .flatMap(({ terms }) => terms)
                    .map(({ fetch }, index) => (
                      <li key={index}>
                        <Suspense
                          fallback={<PendingFrame>Loading…</PendingFrame>}
                        >
                          <ReadPromiseWrapper wrapper={fetch}>
                            {({ Card }) => <Card onSelect={onSelect} />}
                          </ReadPromiseWrapper>
                        </Suspense>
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
