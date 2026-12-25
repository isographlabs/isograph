import { useCell } from '@isograph/react';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const LineagePage = iso(`
  field Root.LineagePage(termNumber: TermNumber) @description(
    "The list starts with the selected president and ends with Washington."
  ) {
    term(termNumber) {
      when Some {
        president {
          TabTitle
        }
        Lineage
      }
    }
  }
`)(({ data, parameters: [termNumber] }) => {
  log('constructing', `Root.LineagePage(${termNumber})`);
  return function LineagePageComponent({ onSelect }: SelectProps) {
    const selected = useCell(data);
    return (
      <main className="lineage-page">
        <h2 className="headline">Predecessors</h2>
        <p className="standfirst">
          Each predecessor is requested after the one after it arrives.
        </p>
        <ol className="lineage">
          <Suspense fallback={<li className="lineage-pending">Loading…</li>}>
            <ReadPromiseWrapper wrapper={selected.term}>
              {({ Some: term }) =>
                term == null ? (
                  <li className="blank">No such president.</li>
                ) : (
                  <>
                    <term.president.TabTitle />
                    <term.Lineage onSelect={onSelect} />
                  </>
                )
              }
            </ReadPromiseWrapper>
          </Suspense>
        </ol>
      </main>
    );
  };
});
