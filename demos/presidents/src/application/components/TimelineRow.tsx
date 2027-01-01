import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const TimelineRow = iso(`
  field Term.TimelineRow @description(
    "The card is on the left, and the facts are on the right."
  ) => {
    Card
    Cell* Result* Async* president {
      fetch {
        facts {
          birthplace
          funFact
        }
      }
    }
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).TimelineRow`);
  const { Card } = data;

  function FactList() {
    const president = useCell(data.president);
    if (president.kind === 'Result.Err') {
      return <p>The facts did not load.</p>;
    }
    const { birthplace, funFact } = readAsync(president.value).fetch.facts;
    return (
      <dl>
        <dt>Born in</dt>
        <dd>{birthplace}</dd>
        <dt>Fun fact</dt>
        <dd>{funFact}</dd>
      </dl>
    );
  }

  return function TimelineRowComponent({ onSelect }: SelectProps) {
    return (
      <div className="timeline-row">
        <Card onSelect={onSelect} />
        <div className="timeline-facts">
          <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
            <FactList />
          </Suspense>
        </div>
      </div>
    );
  };
});
