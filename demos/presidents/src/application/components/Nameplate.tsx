import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ordinal } from '../ordinal';

export const Nameplate = iso(`
  field Term.Nameplate
  "The caption shows the name, number, years in office and portrait credit."
  {
    president {
      name {
        asString {
          uppercase
        }
      }
      portraitCredit
      NameplateControls
    }
    number
    yearsInOffice
  }
`)(({ data }) => {
  log('constructing', `Term(${data.number}).Nameplate`);
  return function NameplateComponent() {
    return (
      <figcaption className="nameplate">
        <span className="nameplate-engraving">
          {data.president.name.asString.uppercase}
        </span>
        <span className="nameplate-office">
          {ordinal(data.number)} President of the United States
        </span>
        <span className="nameplate-years">{data.yearsInOffice}</span>
        <span className="nameplate-credit">
          {data.president.portraitCredit}.
        </span>
        <data.president.NameplateControls />
      </figcaption>
    );
  };
});
