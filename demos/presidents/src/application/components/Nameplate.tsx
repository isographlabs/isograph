import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ordinal } from '../ordinal';

export const Nameplate = iso(`
  field President.Nameplate
  "The caption shows the name, number, years in office and portrait credit."
  {
    name {
      asString {
        uppercase
      }
    }
    number
    term {
      yearsInOffice
    }
    portraitCredit
    NameplateControls
  }
`)(({ data }) => {
  log('constructing', `President(${data.number}).Nameplate`);
  return function NameplateComponent() {
    return (
      <figcaption className="nameplate">
        <span className="nameplate-engraving">
          {data.name.asString.uppercase}
        </span>
        <span className="nameplate-office">
          {ordinal(data.number)} President of the United States
        </span>
        <span className="nameplate-years">{data.term.yearsInOffice}</span>
        <span className="nameplate-credit">{data.portraitCredit}.</span>
        <data.NameplateControls />
      </figcaption>
    );
  };
});
