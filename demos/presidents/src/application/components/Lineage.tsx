import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const Lineage = iso(`
  field Term.Lineage @description(
    "Each card loads its predecessor, one at a time, back to Washington."
  ) => {
    Card
    Cell* Result* Async* Option* predecessor {
      Lineage
    }
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).Lineage`);
  const { Card } = data;

  function Predecessor({ onSelect }: SelectProps) {
    const predecessor = useCell(data.predecessor);
    if (predecessor.kind === 'Result.Err') {
      return <li className="blank">The predecessor did not load.</li>;
    }
    const term = readAsync(predecessor.value);
    if (term.kind === 'Option.None') {
      return <li className="lineage-end">Someone had to be first</li>;
    }
    const { Lineage } = term.value;
    return <Lineage onSelect={onSelect} />;
  }

  return function LineageComponent({ onSelect }: SelectProps) {
    return (
      <>
        <li className="lineage-link">
          <Card onSelect={onSelect} />
        </li>
        <Suspense fallback={<li className="lineage-pending">Loading…</li>}>
          <Predecessor onSelect={onSelect} />
        </Suspense>
      </>
    );
  };
});
