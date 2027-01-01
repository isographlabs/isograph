import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { Component, SelectProps } from '../component';
import { ReadCell } from '../ReadCell';

// TypeScript infers a field's type from its function, and `data` here holds
// this same field on another record. The annotation of the return type
// breaks that circle.
export const Lineage = iso(`
  field Term.Lineage @description(
    "Each card loads its predecessor, one at a time, back to Washington."
  ) => Cell* {
    Card
    match predecessor {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            Lineage
          }
        }
      }
    }
  }
`)(({ data, self }): Component<SelectProps> => {
  log('constructing', `Term(${self}).Lineage`);
  return function LineageComponent({ onSelect }) {
    const selected = useCell(data);
    return (
      <>
        <li className="lineage-link">
          <selected.Card onSelect={onSelect} />
        </li>
        <ReadCell cell={selected.predecessor}>
          {(predecessor) => {
            if (predecessor.kind === 'Async.Pending') {
              return <li className="lineage-pending">Loading…</li>;
            }
            if (predecessor.value.kind === 'Result.Err') {
              return <li className="blank">The predecessor did not load.</li>;
            }
            if (predecessor.value.value.kind === 'Option.None') {
              return <li className="lineage-end">Someone had to be first</li>;
            }
            const { Lineage } = predecessor.value.value.value;
            return <Lineage onSelect={onSelect} />;
          }}
        </ReadCell>
      </>
    );
  };
});
