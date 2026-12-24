import type { PromiseWrapper } from '@isograph/runtime';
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
      birthplace
      funFact
      loadFunFact: loadable funFact
    }
  }
`)(({ data }) => {
  log('constructing', `Term(${data.number}).TimelineRow`);
  const { birthplace, funFact, loadFunFact } = data.president;
  return function TimelineRowComponent({ onSelect }: SelectProps) {
    const { state, setState } =
      useUpdatableDisposableClearableState<PromiseWrapper<string>>();
    return (
      <div className="timeline-row">
        <data.Card onSelect={onSelect} />
        <dl className="timeline-facts">
          <dt>Born in</dt>
          <dd>
            <Suspense fallback={loading}>
              <ReadPromiseWrapper wrapper={birthplace}>
                {(place) => place}
              </ReadPromiseWrapper>
            </Suspense>
          </dd>
          <dt>Fun fact</dt>
          <dd>
            <ErrorBoundary
              fallback={(reset) => (
                <>
                  The fun fact did not load.
                  <button
                    type="button"
                    className="step"
                    onClick={() => {
                      setState(loadFunFact());
                      reset();
                    }}
                  >
                    Try again
                  </button>
                </>
              )}
            >
              <Suspense fallback={loading}>
                <ReadPromiseWrapper
                  wrapper={state === UNASSIGNED_STATE ? funFact : state}
                >
                  {(fact) => fact}
                </ReadPromiseWrapper>
              </Suspense>
            </ErrorBoundary>
          </dd>
        </dl>
      </div>
    );
  };
});

const loading = <span className="fun-fact-pending">Loading…</span>;
