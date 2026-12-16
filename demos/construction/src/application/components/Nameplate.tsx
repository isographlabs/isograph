import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ordinal } from '../ordinal';

// The plate under the portrait on show: the name engraved in capitals, the
// number, the years in office and the painter.
//
// `name` leads to a Name record, so a selection set can go under it.
// `asString` leads from the name to a String, and `uppercase` is a field on
// String. `Portrait` selects the same `name` with no selection set and gets
// the string.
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
  log('creating', 'President.Nameplate');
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
