import { useCell } from '@isograph/react';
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
  return function LineageComponent({ onSelect }: SelectProps) {
    const predecessor = useCell(data.predecessor);
    const previousLink = () => {
      if (predecessor.kind === 'Result.Err') {
        return <li className="blank">The predecessor did not load.</li>;
      }
      if (predecessor.value.kind === 'Async.Pending') {
        return <li className="lineage-pending">Loading…</li>;
      }
      if (predecessor.value.value.kind === 'Option.None') {
        return <li className="lineage-end">Someone had to be first</li>;
      }
      const { Lineage } = predecessor.value.value.value;
      return <Lineage onSelect={onSelect} />;
    };
    return (
      <>
        <li className="lineage-link">
          <Card onSelect={onSelect} />
        </li>
        {previousLink()}
      </>
    );
  };
});
