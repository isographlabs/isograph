import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableClearableState,
} from '@isograph/react-disposable-state';
import { readAsync, type ReadonlyCell } from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import type { Async, Name, Result } from '../../__isograph/types';
import { log } from '../../log';

export const RevealFunFact = iso(`
  field President.RevealFunFact @description(
    "Both requests start at the click."
  ) => {
    loadFacts: fn() => Cell* Result(*catch) Async(*await) {
      name
      *catch *await funFact
      *catch *await birthplace
    }
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).RevealFunFact`);
  return function RevealFunFactComponent() {
    const { loadFacts } = data;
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
            <Suspense fallback={<p className="fun-fact-pending">Loading…</p>}>
              <Facts facts={state} onTryAgain={load} />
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

function Facts({
  facts,
  onTryAgain,
}: {
  readonly facts: ReadonlyCell<
    Result<
      Async<{
        readonly name: Name;
        readonly funFact: string;
        readonly birthplace: string;
      }>
    >
  >;
  readonly onTryAgain: () => void;
}) {
  const value = useCell(facts);
  if (value.kind === 'Result.Err') {
    return (
      <>
        <p>The facts did not load.</p>
        <button type="button" className="step" onClick={onTryAgain}>
          Try again
        </button>
      </>
    );
  }
  const { name, funFact, birthplace } = readAsync(value.value);
  return (
    <>
      <p>{funFact}</p>
      <p>
        {name} was born in {birthplace}.
      </p>
    </>
  );
}
