import { useCell } from '@isograph/react';
import { useEffect } from 'react';
import { iso } from '../../__isograph/iso';
import { log } from '../../log';
import type { SelectProps } from '../component';

export const Stepper = iso(`
  field Root.Stepper(termId: TermId) @description(
    "The left and right arrow keys do the same thing as Previous and Next."
  ) => Cell* {
    previous: match neighbor(termId, Neighbor.Predecessor) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            id
          }
        }
      }
    }
    next: match neighbor(termId, Neighbor.Successor) {
      Pending => {}
      Ready => match {
        Err => {}
        Ok => match {
          None => {}
          Some => {
            id
          }
        }
      }
    }
  }
`)(({ data, parameters: { termId } }) => {
  log('constructing', `Root.Stepper(${termId})`);
  return function StepperComponent({ onSelect }: SelectProps) {
    const selected = useCell(data);
    const previous = useCell(selected.previous);
    const next = useCell(selected.next);
    const stepTo = (neighbor: typeof previous) => {
      if (
        neighbor.kind === 'Async.Pending' ||
        neighbor.value.kind === 'Result.Err' ||
        neighbor.value.value.kind === 'Option.None'
      ) {
        return null;
      }
      const { id } = neighbor.value.value.value;
      return () => onSelect(id);
    };
    return (
      <div className="stepper">
        <StepButton direction="previous" step={stepTo(previous)} />
        <span className="stepper-hint">or the ← and → keys</span>
        <StepButton direction="next" step={stepTo(next)} />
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
