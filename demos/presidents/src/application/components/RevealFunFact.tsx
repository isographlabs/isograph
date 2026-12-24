import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableClearableState,
} from '@isograph/react-disposable-state';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';
import { ErrorBoundary } from './ErrorBoundary';

export const RevealFunFact = iso(`
  field President.RevealFunFact
  "Both requests start at the click."
  {
    loadFacts: fn() => {
      funFact
      birthplace
    }
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).RevealFunFact`);
  return function RevealFunFactComponent() {
    const { loadFacts } = useCell(data);
    const { state, setState, clearState } =
      useUpdatableDisposableClearableState<ReturnType<typeof loadFacts>[0]>();
    const load = () => setState(loadFacts());
    return (
      <div className="fun-fact">
        {state === UNASSIGNED_STATE ? (
          <button type="button" className="step" onClick={load}>
            Reveal fun fact
          </button>
        ) : (
          <>
            <ErrorBoundary
              fallback={(reset) => (
                <>
                  <p>The fun fact did not load.</p>
                  <button
                    type="button"
                    className="step"
                    onClick={() => {
                      load();
                      reset();
                    }}
                  >
                    Try again
                  </button>
                </>
              )}
            >
              <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
                <ReadPromiseWrapper wrapper={state.funFact}>
                  {(funFact) => <p>{funFact}</p>}
                </ReadPromiseWrapper>
                <ReadPromiseWrapper wrapper={state.birthplace}>
                  {(birthplace) => <p>Born in {birthplace}.</p>}
                </ReadPromiseWrapper>
              </Suspense>
            </ErrorBoundary>
            <button type="button" className="step" onClick={clearState}>
              Hide fun fact
            </button>
          </>
        )}
      </div>
    );
  };
});
