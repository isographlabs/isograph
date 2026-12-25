import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableClearableState,
} from '@isograph/react-disposable-state';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ReadRequest } from '../ReadRequest';
import { ErrorBoundary } from './ErrorBoundary';

export const RevealFunFact = iso(`
  field President.RevealFunFact @description(
    "Both requests start at the click."
  ) {
    loadFacts: fn() => {
      name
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
    return (
      <div className="fun-fact">
        {state === UNASSIGNED_STATE ? (
          <button
            type="button"
            className="step"
            onClick={() => setState(loadFacts())}
          >
            Reveal fun fact
          </button>
        ) : (
          <>
            <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
              <ErrorBoundary
                fallback={(reset) => (
                  <>
                    <p>The fun fact did not load.</p>
                    <button
                      type="button"
                      className="step"
                      onClick={() => {
                        state.funFact.retry();
                        reset();
                      }}
                    >
                      Try again
                    </button>
                  </>
                )}
              >
                <ReadRequest request={state.funFact}>
                  {(funFact) => <p>{funFact}</p>}
                </ReadRequest>
              </ErrorBoundary>
              <ErrorBoundary
                fallback={(reset) => (
                  <>
                    <p>The birthplace did not load.</p>
                    <button
                      type="button"
                      className="step"
                      onClick={() => {
                        state.birthplace.retry();
                        reset();
                      }}
                    >
                      Try again
                    </button>
                  </>
                )}
              >
                <ReadRequest request={state.birthplace}>
                  {(birthplace) => (
                    <p>
                      {state.name} was born in {birthplace}.
                    </p>
                  )}
                </ReadRequest>
              </ErrorBoundary>
            </Suspense>
            <button type="button" className="step" onClick={clearState}>
              Hide fun fact
            </button>
          </>
        )}
      </div>
    );
  };
});
