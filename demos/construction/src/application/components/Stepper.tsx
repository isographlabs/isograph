import { type PromiseWrapper, readPromise } from '@isograph/runtime';
import { Suspense, useEffect } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

// The Previous and Next buttons under the portrait on show.
//
// `previous` and `next` are aliases: the Stepper reads `data.previous`, not
// `data.predecessor`. The Gallery page selects `predecessor` too, with
// another selection set. The predecessor is still requested once, and each
// of the two readers gets the object for its own selection set.
export const Stepper = iso(`
  field President.Stepper {
    previous: predecessor {
      number
    }
    next: successor {
      number
    }
  }
`)(({ data }) => {
  log('creating', 'President.Stepper');
  return function StepperComponent({ onSelect }: SelectProps) {
    return (
      <div className="stepper">
        <Suspense fallback={<StepButton direction="previous" step={null} />}>
          <Step
            direction="previous"
            neighbour={data.previous}
            onSelect={onSelect}
          />
        </Suspense>
        <span className="stepper-hint">or the ← and → keys</span>
        <Suspense fallback={<StepButton direction="next" step={null} />}>
          <Step direction="next" neighbour={data.next} onSelect={onSelect} />
        </Suspense>
      </div>
    );
  };
});

/** The Stepper's place while the president on show has not arrived. */
export function PendingStepper() {
  return (
    <div className="stepper">
      <StepButton direction="previous" step={null} />
      <span className="stepper-hint">or the ← and → keys</span>
      <StepButton direction="next" step={null} />
    </div>
  );
}

type Direction = 'previous' | 'next';

const labels: { readonly [D in Direction]: string } = {
  previous: '‹ Previous',
  next: 'Next ›',
};

const keys: { readonly [D in Direction]: string } = {
  previous: 'ArrowLeft',
  next: 'ArrowRight',
};

// Suspends until the neighbour's request is answered. The button has no step
// when the answer is null.
function Step({
  direction,
  neighbour,
  onSelect,
}: SelectProps & {
  readonly direction: Direction;
  readonly neighbour: PromiseWrapper<{ readonly number: number } | null>;
}) {
  const number = readPromise(neighbour)?.number;
  return (
    <StepButton
      direction={direction}
      step={number == null ? null : () => onSelect(number)}
    />
  );
}

// A button that calls `step`, and the arrow key that does the same. The
// button is disabled while `step` is null.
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
