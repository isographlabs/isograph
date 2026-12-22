import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ordinal } from '../ordinal';
import { yearsInOffice } from '../yearsInOffice';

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
    term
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
        <span className="nameplate-years">{yearsInOffice(data.term)}</span>
        <span className="nameplate-credit">{data.portraitCredit}.</span>
        <data.NameplateControls />
      </figcaption>
    );
  };
});
