import { useCell } from '@isograph/react';
import { readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadRequest } from '../ReadRequest';
import { ErrorBoundary } from './ErrorBoundary';

export const TimelineRow = iso(`
  field Term.TimelineRow @description(
    "The card is on the left, and the facts are on the right."
  ) {
    Card
    president {
      fetch {
        facts
      }
    }
  }
`)(({ data, self }) => {
  log('constructing', `Term(${self}).TimelineRow`);
  return function TimelineRowComponent({ onSelect }: SelectProps) {
    const {
      Card,
      president: { fetch },
    } = useCell(data);
    const { facts } = readPromise(fetch);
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
                    facts.retry();
                    reset();
                  }}
                >
                  Try again
                </button>
              </>
            )}
          >
            <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
              <ReadRequest request={facts}>
                {({ birthplace, funFact }) => (
                  <dl>
                    <dt>Born in</dt>
                    <dd>{birthplace}</dd>
                    <dt>Fun fact</dt>
                    <dd>{funFact}</dd>
                  </dl>
                )}
              </ReadRequest>
            </Suspense>
          </ErrorBoundary>
        </div>
      </div>
    );
  };
});
