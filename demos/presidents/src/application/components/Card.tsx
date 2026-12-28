import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ordinal } from '../ordinal';
import { Frame } from './Frame';

export const Card = iso(`
  field Term.Card @description(
    "Selecting the portrait opens that president’s gallery."
  ) {
    president {
      fetch {
        Portrait
        name
        luckyNumber
      }
    }
    number
    yearsInOffice
    luckyNumber
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).Card`);
  return function CardComponent({ onSelect }: SelectProps) {
    const {
      president: { fetch },
      number,
      yearsInOffice,
      luckyNumber,
    } = useCell(data);
    const president = readPromise(fetch);
    return (
      <button
        type="button"
        className="card"
        title={`Show ${president.name}`}
        onClick={() => onSelect(number)}
      >
        <Frame>
          <president.Portrait width={136} />
        </Frame>
        <span className="card-name">{president.name}</span>
        <span className="card-meta">
          {ordinal(number)} president, {yearsInOffice}
          <br />
          Lucky number {president.luckyNumber}, {luckyNumber} for this term
        </span>
      </button>
    );
  };
});
