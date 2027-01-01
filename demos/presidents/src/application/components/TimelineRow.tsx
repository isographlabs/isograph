import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const TimelineRow = iso(`
  field Term.TimelineRow @description(
    "The card is on the left, and the facts are on the right."
  ) => Cell* Async* Result* {
    Card
    president {
      fetch {
        facts: Async* Result* {
          facts {
            birthplace
            funFact
          }
        }
      }
    }
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).TimelineRow`);
  return function TimelineRowComponent({ onSelect }: SelectProps) {
    const row = useCell(data);
    if (row.kind === 'Async.Pending') {
      return <p className="fun-fact-pending">Loading…</p>;
    }
    if (row.value.kind === 'Result.Err') {
      return <p>The president did not load.</p>;
    }
    const { Card, president } = row.value.value;
    const { facts } = president.fetch;
    const factList = () => {
      if (facts.kind === 'Async.Pending') {
        return <p className="fun-fact-pending">Loading…</p>;
      }
      if (facts.value.kind === 'Result.Err') {
        return <p>The facts did not load.</p>;
      }
      const { birthplace, funFact } = facts.value.value.facts;
      return (
        <dl>
          <dt>Born in</dt>
          <dd>{birthplace}</dd>
          <dt>Fun fact</dt>
          <dd>{funFact}</dd>
        </dl>
      );
    };
    return (
      <div className="timeline-row">
        <Card onSelect={onSelect} />
        <div className="timeline-facts">{factList()}</div>
      </div>
    );
  };
});
