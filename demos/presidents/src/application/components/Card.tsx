import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ordinal } from '../ordinal';
import { yearsInOffice } from '../yearsInOffice';
import { Frame } from './Frame';

export const Card = iso(`
  field President.Card
  "Selecting the portrait opens that president’s gallery."
  {
    Portrait
    name
    number
    term
  }
`)(({ data }) => {
  log('constructing', `President(${data.number}).Card`);
  return function CardComponent({ onSelect }: SelectProps) {
    return (
      <button
        type="button"
        className="card"
        title={`Show ${data.name}`}
        onClick={() => onSelect(data.number)}
      >
        <Frame>
          <data.Portrait width={136} />
        </Frame>
        <span className="card-name">{data.name}</span>
        <span className="card-meta">
          {ordinal(data.number)} president, {yearsInOffice(data.term)}
        </span>
      </button>
    );
  };
});
