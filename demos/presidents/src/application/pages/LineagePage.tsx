import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const LineagePage = iso(`
  field Root.LineagePage(termId: TermId) @description(
    "The list starts with the selected president and ends with Washington."
  ) => Cell* Result* Async* Option* {
    term(termId) {
      president {
        fetch {
          tabTitle
        }
      }
      Lineage
    }
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.LineagePage(${termId})`);

  function SelectedTerm({ onSelect }: SelectProps) {
    const page = useCell(data);
    if (page.kind === 'Result.Err') {
      return <li className="blank">The president did not load.</li>;
    }
    const loadedPage = readAsync(page.value);
    if (loadedPage.kind === 'Option.None') {
      return <li className="blank">No such president.</li>;
    }
    const { Lineage } = loadedPage.value.term;
    return <Lineage onSelect={onSelect} />;
  }

  return function LineagePageComponent({ onSelect }: SelectProps) {
    return (
      <main className="lineage-page">
        <h2 className="headline">Predecessors</h2>
        <p className="standfirst">
          Each predecessor is requested after the one after it arrives.
        </p>
        <ol className="lineage">
          <Suspense fallback={<li className="lineage-pending">Loading…</li>}>
            <SelectedTerm onSelect={onSelect} />
          </Suspense>
        </ol>
      </main>
    );
  };
});
