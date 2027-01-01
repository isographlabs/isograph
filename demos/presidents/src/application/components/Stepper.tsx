import { useCell } from '@isograph/react';
import { readAsync } from '@isograph/runtime';
import { Suspense, useEffect } from 'react';
import type { Root__Stepper__param } from '../../__isograph/entities/Root/fields/Stepper/param_type';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const Stepper = iso(`
  field Root.Stepper(termId: TermId) @description(
    "The left and right arrow keys do the same thing as Previous and Next."
  ) => Cell* {
    previous: Result* Async* Option* neighbor(termId, Neighbor.Predecessor) {
      id
    }
    next: Result* Async* Option* neighbor(termId, Neighbor.Successor) {
      id
    }
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.Stepper(${termId})`);
  return function StepperComponent({ onSelect }: SelectProps) {
    const { previous, next } = useCell(data);
    return (
      <div className="stepper">
        <Suspense fallback={<StepButton direction="previous" step={null} />}>
          <NeighborButton
            direction="previous"
            neighbor={previous}
            onSelect={onSelect}
          />
        </Suspense>
        <span className="stepper-hint">or the ← and → keys</span>
        <Suspense fallback={<StepButton direction="next" step={null} />}>
          <NeighborButton
            direction="next"
            neighbor={next}
            onSelect={onSelect}
          />
        </Suspense>
      </div>
    );
  };
});

type Direction = 'previous' | 'next';

const labels: { readonly [D in Direction]: string } = {
  previous: '‹ Previous',
  next: 'Next ›',
};

const keys: { readonly [D in Direction]: string } = {
  previous: 'ArrowLeft',
  next: 'ArrowRight',
};

type Neighbors = ReturnType<Root__Stepper__param['data']['getUnsafe']>;

function NeighborButton({
  direction,
  neighbor,
  onSelect,
}: SelectProps & {
  readonly direction: Direction;
  readonly neighbor: Neighbors[keyof Neighbors];
}) {
  const term =
    neighbor.kind === 'Result.Ok' ? readAsync(neighbor.value).value : null;
  return (
    <StepButton
      direction={direction}
      step={term == null ? null : () => onSelect(term.id)}
    />
  );
}

function StepButton({
  direction,
  step,
}: {
  readonly direction: Direction;
  readonly step: (() => void) | null;
}) {
  useEffect(() => {
    if (step == null) {
      return;
    }
    const onKeyDown = (event: KeyboardEvent): void => {
      const modified = event.altKey || event.ctrlKey || event.metaKey;
      if (event.key === keys[direction] && !modified && !event.repeat) {
        step();
      }
    };
    window.addEventListener('keydown', onKeyDown);
    return () => window.removeEventListener('keydown', onKeyDown);
  }, [direction, step]);
  return (
    <button
      type="button"
      className={`step step-${direction}`}
      disabled={step == null}
      onClick={step ?? undefined}
    >
      {labels[direction]}
    </button>
  );
}
