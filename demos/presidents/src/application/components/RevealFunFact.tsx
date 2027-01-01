import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableClearableState,
} from '@isograph/react-disposable-state';
import type { ReadonlyCell } from '@isograph/runtime';
import { iso } from '../../__isograph/iso';
import type { Async, Name, Result } from '../../__isograph/types';
import { log } from '../../log';

export const RevealFunFact = iso(`
  field President.RevealFunFact @description(
    "Both requests start at the click."
  ) => {
    loadFacts: fn() => Cell* Async(*await) Result(*catch) {
      name
      *catch *await funFact
      *catch *await birthplace
    }
  }
`)(({ data, self }) => {
  log('constructing', `President(${self}).RevealFunFact`);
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
            <FunFact funFact={state.funFact} onTryAgain={load} />
            <Birthplace
              name={state.name}
              birthplace={state.birthplace}
              onTryAgain={load}
            />
            <button type="button" className="step" onClick={clearState}>
              Hide fun fact
            </button>
          </>
        )}
      </div>
    );
  };
});

function FunFact({
  funFact,
  onTryAgain,
}: {
  readonly funFact: ReadonlyCell<Async<Result<string>>>;
  readonly onTryAgain: () => void;
}) {
  const value = useCell(funFact);
  if (value.kind === 'Async.Pending') {
    return <p className="fun-fact-pending">Loading…</p>;
  }
  if (value.value.kind === 'Result.Err') {
    return (
      <>
        <p>The fun fact did not load.</p>
        <button type="button" className="step" onClick={onTryAgain}>
          Try again
        </button>
      </>
    );
  }
  return <p>{value.value.value}</p>;
}

function Birthplace({
  name,
  birthplace,
  onTryAgain,
}: {
  readonly name: Name;
  readonly birthplace: ReadonlyCell<Async<Result<string>>>;
  readonly onTryAgain: () => void;
}) {
  const value = useCell(birthplace);
  if (value.kind === 'Async.Pending') {
    return <p className="fun-fact-pending">Loading…</p>;
  }
  if (value.value.kind === 'Result.Err') {
    return (
      <>
        <p>The birthplace did not load.</p>
        <button type="button" className="step" onClick={onTryAgain}>
          Try again
        </button>
      </>
    );
  }
  return (
    <p>
      {name} was born in {value.value.value}.
    </p>
  );
}
