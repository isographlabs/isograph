import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ordinal } from '../ordinal';

export const Nameplate = iso(`
  field President.Nameplate {
    name {
      asString {
        uppercase
      }
    }
    number
    yearsInOffice
    portraitCredit
  }
`)(({ data }) => {
  log('constructing', 'President.Nameplate');
  return function NameplateComponent() {
    return (
      <figcaption className="nameplate">
        <span className="nameplate-engraving">
          {data.name.asString.uppercase}
        </span>
        <span className="nameplate-office">
          {ordinal(data.number)} President of the United States
        </span>
        <span className="nameplate-years">{data.yearsInOffice}</span>
        <span className="nameplate-credit">{data.portraitCredit}.</span>
      </figcaption>
    );
  };
});
