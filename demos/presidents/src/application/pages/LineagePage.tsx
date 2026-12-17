import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const LineagePage = iso(`
  field Root.LineagePage(number: Int!) {
    president(number) {
      TabTitle
      Lineage
    }
  }
`)(({ data }) => {
  log('constructing', 'Root.LineagePage');
  function Line({ onSelect }: SelectProps) {
    const president = readPromise(data.president);
    return president == null ? (
      <li className="blank">No such president.</li>
    ) : (
      <president.Lineage onSelect={onSelect} />
    );
  }
  return function LineagePageComponent(props: SelectProps) {
    return (
      <main className="lineage-page">
        <h2 className="headline">Predecessors</h2>
        <p className="standfirst">
          Each predecessor is requested after the one after it arrives.
        </p>
        <ol className="lineage">
          <Suspense fallback={<li className="lineage-pending">Loading…</li>}>
            <Line {...props} />
          </Suspense>
        </ol>
      </main>
    );
  };
});
