import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const LineagePage = iso(`
  field Root.LineagePage(termId: TermId) @description(
    "The list starts with the selected president and ends with Washington."
  ) => Cell* Async* Result* Option* {
    term(termId) {
      title: Async* Result* {
        president {
          fetch {
            tabTitle
          }
        }
      }
      Lineage
    }
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.LineagePage(${termId})`);
  return function LineagePageComponent({ onSelect }: SelectProps) {
    const page = useCell(data);
    const lineage = () => {
      if (page.kind === 'Async.Pending') {
        return <li className="lineage-pending">Loading…</li>;
      }
      if (page.value.kind === 'Result.Err') {
        return <li className="blank">The term did not load.</li>;
      }
      if (page.value.value.kind === 'Option.None') {
        return <li className="blank">No such president.</li>;
      }
      const { Lineage } = page.value.value.value.term;
      return <Lineage onSelect={onSelect} />;
    };
    return (
      <main className="lineage-page">
        <h2 className="headline">Predecessors</h2>
        <p className="standfirst">
          Each predecessor is requested after the one after it arrives.
        </p>
        <ol className="lineage">{lineage()}</ol>
      </main>
    );
  };
});
