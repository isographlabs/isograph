import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ordinal } from '../ordinal';
import { Frame } from './Frame';

export const Card = iso(`
  field Term.Card
  "Selecting the portrait opens that president’s gallery."
  {
    president {
      Portrait
      name
    }
    number
    yearsInOffice
  }
`)(({ data }) => {
  log('constructing', `Term(${data.number}).Card`);
  return function CardComponent({ onSelect }: SelectProps) {
    return (
      <button
        type="button"
        className="card"
        title={`Show ${data.president.name}`}
        onClick={() => onSelect(data.number)}
      >
        <Frame>
          <data.president.Portrait width={136} />
        </Frame>
        <span className="card-name">{data.president.name}</span>
        <span className="card-meta">
          {ordinal(data.number)} president, {data.yearsInOffice}
        </span>
      </button>
    );
  };
});
