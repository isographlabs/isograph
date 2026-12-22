import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const FavoritesPage = iso(`
  field Root.FavoritesPage(ids: Array<PresidentId>)
  "Each favorite appears once, under the number of their first term."
  {
    terms(ids) {
      number
      Card
    }
  }
`)(({ data, parameters: [ids] }) => {
  log('constructing', `Root.FavoritesPage([${ids.join(', ')}])`);
  return function FavoritesPageComponent({ onSelect }: SelectProps) {
    return (
      <main>
        <h2 className="headline">Favorites</h2>
        <Suspense fallback={<p className="blank">Loading…</p>}>
          <ReadPromiseWrapper wrapper={data.terms}>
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
  };
});
