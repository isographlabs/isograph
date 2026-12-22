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
        match reason {
          Assassination => {
            assassin: asString
          }
          ReportedPneumonia => {
          }
          Gastroenteritis => {
          }
          HeartAttack => {
          }
          CerebralHemorrhage => {
          }
        }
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
      case 'TermEnd.DiedInOffice': {
        const { date, successorName, reason } = termEnd.value;
        const note = (cause: string) =>
          `Died ${date} · ${cause} · Succeeded by ${successorName}`;
        switch (reason.kind) {
          case 'DeathReason.Assassination':
            return note(`Assassinated by ${reason.value.assassin}`);
          case 'DeathReason.ReportedPneumonia':
            return note('His doctors diagnosed pneumonia');
          case 'DeathReason.Gastroenteritis':
            return note('His doctors diagnosed acute gastroenteritis');
          case 'DeathReason.HeartAttack':
            return note('Likely a heart attack');
          case 'DeathReason.CerebralHemorrhage':
            return note('Cerebral hemorrhage');
        }
      }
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
