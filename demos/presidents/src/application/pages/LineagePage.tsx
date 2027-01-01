import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadCell } from '../ReadCell';

export const LineagePage = iso(`
  field Root.LineagePage(termId: TermId) @description(
    "The list starts with the selected president and ends with Washington."
  ) => Cell* {
    match term(termId) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            president {
              match fetch {
                Pending => {}
                Ready => match {
                  Err => {}
                  Ok => {
                    tabTitle
                  }
                }
              }
            }
            Lineage
          }
        }
      }
    }
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.LineagePage(${termId})`);
  return function LineagePageComponent({ onSelect }: SelectProps) {
    const selected = useCell(data);
    return (
      <main className="lineage-page">
        <h2 className="headline">Predecessors</h2>
        <p className="standfirst">
          Each predecessor is requested after the one after it arrives.
        </p>
        <ol className="lineage">
          <ReadCell cell={selected.term}>
            {(term) => {
              if (term.kind === 'Async.Pending') {
                return <li className="lineage-pending">Loading…</li>;
              }
              if (term.value.kind === 'Result.Err') {
                return <li className="blank">The term did not load.</li>;
              }
              if (term.value.value.kind === 'Option.None') {
                return <li className="blank">No such president.</li>;
              }
              const { Lineage } = term.value.value.value;
              return <Lineage onSelect={onSelect} />;
            }}
          </ReadCell>
        </ol>
      </main>
    );
  };
});
