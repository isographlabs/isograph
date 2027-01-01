import type { ItemCleanupPair } from '@isograph/disposable-types';
import { iso } from '../../__isograph/iso';
import type { PresidentId } from '../../__isograph/types';
import type { ResponseCache } from '../../data-layer/fetchCache';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { EmptyFrame, PendingFrame } from '../components/Frame';
import { ReadCell } from '../ReadCell';

const loadFavorites = iso(`
  // The list waits for one request, and each Card then requests its president.
  fn(ids: Array<PresidentId>) => Cell* {
    match presidents(ids) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => {
          presidents {
            terms {
              match fetch {
                Pending => {}
                Ready => match {
                  Err => {}
                  Ok => {
                    Card
                  }
                }
              }
            }
          }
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
    return (
      <main>
        <h2 className="headline">Favorites</h2>
        <ReadCell cell={data.presidents}>
          {(list) => {
            if (list.kind === 'Async.Pending') {
              return <p className="blank">Loading…</p>;
            }
            if (list.value.kind === 'Result.Err') {
              return <p className="blank">The presidents did not load.</p>;
            }
            const { presidents } = list.value.value;
            if (presidents.length === 0) {
              return (
                <p className="blank">
                  Choose Favorite under a portrait in the Gallery to add it
                  here.
                </p>
              );
            }
            return (
              <ol className="favorites">
                {presidents
                  .flatMap(({ terms }) => terms)
                  .map(({ fetch }, index) => (
                    <li key={index}>
                      <ReadCell cell={fetch}>
                        {(term) => {
                          if (term.kind === 'Async.Pending') {
                            return <PendingFrame>Loading…</PendingFrame>;
                          }
                          if (term.value.kind === 'Result.Err') {
                            return (
                              <EmptyFrame>The term did not load.</EmptyFrame>
                            );
                          }
                          const { Card } = term.value.value;
                          return <Card onSelect={onSelect} />;
                        }}
                      </ReadCell>
                    </li>
                  ))}
              </ol>
            );
          }}
        </ReadCell>
      </main>
    );
  }
  return [FavoritesPageComponent, cleanup];
}
