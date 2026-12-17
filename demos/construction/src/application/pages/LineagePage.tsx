import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

// The page of the Lineage view: the president on show, then every president
// before him that the collection holds.
//
// The page selects `Lineage` once, on the president on show. `Lineage`
// selects itself on each predecessor, so the page does not say how long the
// line is.
export const LineagePage = iso(`
  field Query.LineagePage(number: Int!) {
    president(number) {
      TabTitle
      Lineage
    }
  }
`)(({ data }) => {
  log('creating', 'Query.LineagePage');
  function Line({ onSelect }: SelectProps) {
    const president = readPromise(data.president);
    return president == null ? (
      <li className="blank">This page of the Almanack is blank.</li>
    ) : (
      <president.Lineage onSelect={onSelect} />
    );
  }
  return function LineagePageComponent(props: SelectProps) {
    return (
      <main className="lineage-page">
        <h2 className="headline">Who came before, and before that</h2>
        <p className="standfirst">
          Each portrait sends for the one before it, so the line grows a link at
          a time.
        </p>
        <ol className="lineage">
          <Suspense
            fallback={
              <li className="lineage-pending">The courier is on his way…</li>
            }
          >
            <Line {...props} />
          </Suspense>
        </ol>
      </main>
    );
  };
});
