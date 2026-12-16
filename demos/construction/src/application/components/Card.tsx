import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ordinal } from '../ordinal';
import { Frame } from './Frame';

// A president as a small framed portrait with a caption. Selecting the card
// puts that president on show.
//
// `Card` selects `Portrait` by name. It does not know what `Portrait`
// selects, and `data.Portrait` is a component, not Portrait's data.
export const Card = iso(`
  field President.Card {
    Portrait
    name
    number
    yearsInOffice
  }
`)(({ data }) => {
  log('creating', 'President.Card');
  return function CardComponent({ onSelect }: SelectProps) {
    return (
      <button
        type="button"
        className="card"
        title={`Put ${data.name} on show`}
        onClick={() => onSelect(data.number)}
      >
        <Frame>
          <data.Portrait />
        </Frame>
        <span className="card-name">{data.name}</span>
        <span className="card-meta">
          {ordinal(data.number)} president, {data.yearsInOffice}
        </span>
      </button>
    );
  };
});
