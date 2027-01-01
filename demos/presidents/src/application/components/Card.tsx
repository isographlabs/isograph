import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ordinal } from '../ordinal';
import { EmptyFrame, Frame, PendingFrame } from './Frame';

export const Card = iso(`
  field Term.Card @description(
    "Selecting the portrait opens that president’s gallery."
  ) => Cell* {
    president {
      match fetch {
        Pending => {}
        Ready => match {
          Err => {}
          Ok => {
            Portrait
            name
            luckyNumber
          }
        }
      }
    }
    id
    yearsInOffice
    luckyNumber
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).Card`);
  return function CardComponent({ onSelect }: SelectProps) {
    const selected = useCell(data);
    const fetch = useCell(selected.president.fetch);
    if (fetch.kind === 'Async.Pending') {
      return <PendingFrame>Loading…</PendingFrame>;
    }
    if (fetch.value.kind === 'Result.Err') {
      return <EmptyFrame>The president did not load.</EmptyFrame>;
    }
    const president = fetch.value.value;
    const { id, yearsInOffice, luckyNumber } = selected;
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
  };
});
