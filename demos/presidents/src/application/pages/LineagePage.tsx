import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const LineagePage = iso(`
  field Root.LineagePage(number: PresidentNumber)
  "The list starts with the selected president and ends with Washington."
  {
    president(number) {
      when Some {
        TabTitle
        Lineage
      }
    }
  }
`)(({ data, parameters: [number] }) => {
  log('constructing', `Root.LineagePage(${number})`);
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
              {({ Some: president }) =>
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
