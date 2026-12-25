import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import { Suspense, useState } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';
import { ErrorBoundary } from './ErrorBoundary';

export const TimelineRow = iso(`
  field Term.TimelineRow
  "The card is on the left, and the facts are on the right."
  {
    Card
    president {
      facts(0)
      loadFacts: fn(attempt: Number) => facts(attempt)
    }
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self.number}).TimelineRow`);
  return function TimelineRowComponent({ onSelect }: SelectProps) {
    const { Card, president } = useCell(data);
    const { facts, loadFacts } = president;
    const { state, setState } = useUpdatableDisposableState<typeof facts>();
    const [attempt, setAttempt] = useState(0);
    return (
      <div className="timeline-row">
        <Card onSelect={onSelect} />
        <div className="timeline-facts">
          <ErrorBoundary
            fallback={(reset) => (
              <>
                <p>The facts did not load.</p>
                <button
                  type="button"
                  className="step"
                  onClick={() => {
                    setState(loadFacts(attempt + 1));
                    setAttempt(attempt + 1);
                    reset();
                  }}
                >
                  Try again
                </button>
              </>
            )}
          >
            <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
              <ReadPromiseWrapper
                wrapper={state === UNASSIGNED_STATE ? facts : state}
              >
                {({ birthplace, funFact }) => (
                  <dl>
                    <dt>Born in</dt>
                    <dd>{birthplace}</dd>
                    <dt>Fun fact</dt>
                    <dd>{funFact}</dd>
                  </dl>
                )}
              </ReadPromiseWrapper>
            </Suspense>
          </ErrorBoundary>
        </div>
      </div>
    );
  };
});
