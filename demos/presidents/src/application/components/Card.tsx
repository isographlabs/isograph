import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ordinal } from '../ordinal';
import { EmptyFrame, Frame, PendingFrame } from './Frame';

export const Card = iso(`
  field Term.Card @description(
    "Selecting the portrait opens that president’s gallery."
  ) => Cell* Result* Async* {
    president {
      fetch {
        Portrait
        name
        luckyNumber
      }
    }
    id
    yearsInOffice
    luckyNumber
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).Card`);

  function CardContent({ onSelect }: SelectProps) {
    const card = useCell(data);
    if (card.kind === 'Result.Err') {
      return <EmptyFrame>The president did not load.</EmptyFrame>;
    }
    const term = readAsync(card.value);
    const { id, yearsInOffice, luckyNumber } = term;
    const president = term.president.fetch;
    return (
      <button
        type="button"
        className="card"
        title={`Show ${president.name}`}
        onClick={() => onSelect(id)}
      >
        <Frame>
          <president.Portrait width={136} />
        </Frame>
        <span className="card-name">{president.name}</span>
        <span className="card-meta">
          {ordinal(id)} president, {yearsInOffice}
          <br />
          Lucky number {president.luckyNumber}, {luckyNumber} for this term
        </span>
      </button>
    );
  }

  return function CardComponent({ onSelect }: SelectProps) {
    return (
      <Suspense fallback={<PendingFrame>Loading…</PendingFrame>}>
        <CardContent onSelect={onSelect} />
      </Suspense>
    );
  };
});
