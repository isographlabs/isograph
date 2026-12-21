import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const LineagePage = iso(`
  field Root.LineagePage(
    number: Number,
  )
  "The page traces the selected presidency back to George Washington."
  {
    president(
      number,
    ) {
      TabTitle,
      Lineage,
    },
  }
`)(({ data }) => {
  log('constructing', 'Root.LineagePage');
  return function LineagePageComponent({ onSelect }: SelectProps) {
    return (
      <main className="lineage-page">
        <h2 className="headline">Predecessors</h2>
        <p className="standfirst">
          Each predecessor is requested after the one after it arrives.
        </p>
        <ol className="lineage">
          <Suspense fallback={<li className="lineage-pending">Loading…</li>}>
            <ReadPromiseWrapper wrapper={data.president}>
              {(president) =>
                president == null ? (
                  <li className="blank">No such president.</li>
                ) : (
                  <president.Lineage onSelect={onSelect} />
                )
              }
            </ReadPromiseWrapper>
          </Suspense>
        </ol>
      </main>
    );
  };
});
