import {
  UNASSIGNED_STATE,
  useUpdatableDisposableClearableState,
} from '@isograph/react-disposable-state';
import { Suspense } from 'react';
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
    number
    president {
      facts
      loadFacts: loadable facts
    }
  }
`)(({ data }) => {
  log('constructing', `Term(${data.number}).TimelineRow`);
  const { facts, loadFacts } = data.president;
  return function TimelineRowComponent({ onSelect }: SelectProps) {
    const { state, setState } =
      useUpdatableDisposableClearableState<typeof facts>();
    return (
      <div className="timeline-row">
        <data.Card onSelect={onSelect} />
        <div className="timeline-facts">
          <ErrorBoundary
            fallback={(reset) => (
              <>
                <p>The facts did not load.</p>
                <button
                  type="button"
                  className="step"
                  onClick={() => {
                    setState(loadFacts());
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
