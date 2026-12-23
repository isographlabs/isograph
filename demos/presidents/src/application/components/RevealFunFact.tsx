import {
  UNASSIGNED_STATE,
  useUpdatableDisposableClearableState,
} from '@isograph/react-disposable-state';
import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import { ErrorBoundary } from './ErrorBoundary';

export const RevealFunFact = iso(`
  field President.RevealFunFact
  "The request starts at the click."
  {
    loadable funFact
  }
`)(({ data, self }) => {
  log('constructing', `President(${self.name}).RevealFunFact`);
  return function RevealFunFactComponent() {
    const { state, setState, clearState } =
      useUpdatableDisposableClearableState<PromiseWrapper<string>>();
    const load = () => setState(data.funFact());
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
                <LoadedFunFact wrapper={state} />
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

function LoadedFunFact({
  wrapper,
}: {
  readonly wrapper: PromiseWrapper<string>;
}) {
  return <p>{readPromise(wrapper)}</p>;
}
