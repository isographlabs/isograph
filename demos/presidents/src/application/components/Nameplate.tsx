import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ordinal } from '../ordinal';

export const Nameplate = iso(`
  field Term.Nameplate
  "The caption shows who held office, when and how the term ended."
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
    match termEnd {
      Completed => {
      }
      DiedInOffice => {
        date
        successorName
      }
      Resigned => {
        effectiveDate
        letterUrl
      }
    }
  }
`)(({ data }) => {
  log('constructing', `Term(${data.number}).Nameplate`);

  function termEndNote() {
    const { termEnd } = data;
    switch (termEnd.kind) {
      case 'TermEnd.Completed':
        return 'Completed the term.';
      case 'TermEnd.DiedInOffice':
        return `Died in office on ${termEnd.value.date}. ${termEnd.value.successorName} succeeded him.`;
      case 'TermEnd.Resigned':
        return (
          <>
            Resigned on {termEnd.value.effectiveDate}.{' '}
            <a href={termEnd.value.letterUrl} target="_blank" rel="noreferrer">
              Resignation letter
            </a>
          </>
        );
    }
  }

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
        <span className="nameplate-outcome">{termEndNote()}</span>
        <span className="nameplate-credit">
          {data.president.portraitCredit}.
        </span>
        <data.president.NameplateControls />
      </figcaption>
    );
  };
});
