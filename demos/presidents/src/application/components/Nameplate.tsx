import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ordinal } from '../ordinal';

export const Nameplate = iso(`
  field Term.Nameplate @description(
    "The caption shows who held office, when and how the term ended."
  ) {
    president {
      fetch {
        name {
          asString {
            uppercase
          }
        }
        portraitCredit
        NameplateControls
      }
    }
    number
    yearsInOffice
    match termEnd {
      Completed => {}
      DiedInOffice => {
        date
        successorName
        match reason {
          Assassination => {
            assassin
          }
          Medical => {
            reason
          }
        }
      }
      Resigned => {
        effectiveDate
        letterUrl
      }
    }
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).Nameplate`);

  return function NameplateComponent() {
    const {
      president: { fetch },
      number,
      yearsInOffice,
      termEnd,
    } = useCell(data);
    const president = readPromise(fetch);

    function termEndNote() {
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
            case 'DeathReason.Medical':
              return note(reason.value.reason);
          }
        }
        case 'TermEnd.Resigned':
          return (
            <>
              Resigned on {termEnd.value.effectiveDate}.{' '}
              <a
                href={termEnd.value.letterUrl}
                target="_blank"
                rel="noreferrer"
              >
                Resignation letter
              </a>
            </>
          );
      }
    }

    return (
      <figcaption className="nameplate">
        <span className="nameplate-engraving">
          {president.name.asString.uppercase}
        </span>
        <span className="nameplate-office">
          {ordinal(number)} President of the United States
        </span>
        <span className="nameplate-years">{yearsInOffice}</span>
        <span className="nameplate-outcome">{termEndNote()}</span>
        <span className="nameplate-credit">{president.portraitCredit}.</span>
        <president.NameplateControls />
      </figcaption>
    );
  };
});
