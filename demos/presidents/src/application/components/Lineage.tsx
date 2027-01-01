import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const Lineage = iso(`
  field Term.Lineage @description(
    "Each card loads its predecessor, one at a time, back to Washington."
  ) => {
    Card
    earlier: Cell* Result* Async* Option* {
      predecessor {
        Lineage
      }
    }
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).Lineage`);
  const { Card } = data;
  return function LineageComponent({ onSelect }: SelectProps) {
    const earlier = useCell(data.earlier);
    const predecessor = () => {
      if (earlier.kind === 'Result.Err') {
        return <li className="blank">The predecessor did not load.</li>;
      }
      if (earlier.value.kind === 'Async.Pending') {
        return <li className="lineage-pending">Loading…</li>;
      }
      if (earlier.value.value.kind === 'Option.None') {
        return <li className="lineage-end">Someone had to be first</li>;
      }
      const { Lineage } = earlier.value.value.value.predecessor;
      return <Lineage onSelect={onSelect} />;
    };
    return (
      <>
        <li className="lineage-link">
          <Card onSelect={onSelect} />
        </li>
        {predecessor()}
      </>
    );
  };
});
