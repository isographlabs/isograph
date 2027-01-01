import { useCell } from '@isograph/react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const TimelineRow = iso(`
  field Term.TimelineRow @description(
    "The card is on the left, and the facts are on the right."
  ) => {
    Card
    facts: Cell* Result* Async* {
      president {
        fetch {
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
  const { Card } = data;
  return function TimelineRowComponent({ onSelect }: SelectProps) {
    const facts = useCell(data.facts);
    const factList = () => {
      if (facts.kind === 'Result.Err') {
        return <p>The facts did not load.</p>;
      }
      if (facts.value.kind === 'Async.Pending') {
        return <p className="fun-fact-pending">Loading…</p>;
      }
      const { birthplace, funFact } = facts.value.value.president.fetch.facts;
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
