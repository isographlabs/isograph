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
        <div className="timeline-facts">
          <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
            <ReadPromiseWrapper wrapper={birthplace}>
              {(place) => <p>Born in {place}.</p>}
            </ReadPromiseWrapper>
            <ErrorBoundary
              fallback={(reset) => (
                <>
                  <p>The fun fact did not load.</p>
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
              <ReadPromiseWrapper
                wrapper={state === UNASSIGNED_STATE ? funFact : state}
              >
                {(fact) => <p>{fact}</p>}
              </ReadPromiseWrapper>
            </ErrorBoundary>
          </Suspense>
        </div>
      </div>
    );
  };
});
