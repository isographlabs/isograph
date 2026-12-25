import { useCell } from '@isograph/react';
import { Suspense, useEffect } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';
import { ReadPromiseWrapper } from '../ReadPromiseWrapper';

export const Stepper = iso(`
  field Root.Stepper(termNumber: TermNumber) @description(
    "The left and right arrow keys do the same thing as Previous and Next."
  ) {
    previous: neighbor(termNumber, Neighbor.Predecessor) {
      when Some {
        number
      }
    }
    next: neighbor(termNumber, Neighbor.Successor) {
      when Some {
        number
      }
    }
  }
`)(({ data, parameters: [termNumber] }) => {
  log('constructing', `Root.Stepper(${termNumber})`);
  return function StepperComponent({ onSelect }: SelectProps) {
    const selected = useCell(data);
    return (
      <div className="stepper">
        <Suspense fallback={<StepButton direction="previous" step={null} />}>
          <ReadPromiseWrapper wrapper={selected.previous}>
            {({ Some: previous }) => (
              <StepButton
                direction="previous"
                step={previous == null ? null : () => onSelect(previous.number)}
              />
            )}
          </ReadPromiseWrapper>
        </Suspense>
        <span className="stepper-hint">or the ← and → keys</span>
        <Suspense fallback={<StepButton direction="next" step={null} />}>
          <ReadPromiseWrapper wrapper={selected.next}>
            {({ Some: next }) => (
              <StepButton
                direction="next"
                step={next == null ? null : () => onSelect(next.number)}
              />
            )}
          </ReadPromiseWrapper>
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
