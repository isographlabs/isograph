import { useCell } from '@isograph/react';
import {
  UNASSIGNED_STATE,
  useUpdatableDisposableState,
} from '@isograph/react-disposable-state';
import {
  type PromiseWrapper,
  type ReadonlyCell,
  readPromise,
} from '@isograph/runtime';
import { Suspense } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';

export const RevealHomeState = iso(`
  field VicePresident.RevealHomeState @description(
    "The request for the home state starts at the click."
  ) {
    name
    loadHomeState: fn() => {
      name
      homeState
    }
  }
`)(({ data, self }) => {
  log('constructing', `VicePresident(${self}).RevealHomeState`);
  return function RevealHomeStateComponent() {
    const { name, loadHomeState } = useCell(data);
    const { state, setState } =
      useUpdatableDisposableState<ReturnType<typeof loadHomeState>[0]>();
    const currentName = readPromise(useCell(name));
    return state === UNASSIGNED_STATE ? (
      <button
        type="button"
        className="step"
        onClick={() => setState(loadHomeState())}
      >
        Where was {currentName} from?
      </button>
    ) : (
      <Suspense fallback="Loading…">
        <HomeState {...state} />
      </Suspense>
    );
  };
});

type HomeStateProps = {
  readonly name: ReadonlyCell<PromiseWrapper<string>>;
  readonly homeState: ReadonlyCell<PromiseWrapper<string>>;
};

function HomeState({ name, homeState }: HomeStateProps) {
  const currentName = readPromise(useCell(name));
  return `${currentName} was from ${readPromise(useCell(homeState))}.`;
}
