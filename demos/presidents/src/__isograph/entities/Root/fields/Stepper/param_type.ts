import type { ReadonlyCell } from '@isograph/runtime';
import type { Root__neighbor__read } from '../../../../entities/Root/fields/neighbor/output_type';
import type { TermId } from '../../../../types';
import type { Root__Stepper__parameters } from './parameters_type';

type Type0__TermId = {
  readonly Some: {
    /** Washington is 1. The two Cleveland presidencies are 22 and 24. */
    readonly id: TermId;
  } | null;
};
export type Root__Stepper__param = {
  readonly data: ReadonlyCell<{
    /** The demo returns None before Washington and after Nixon. */
    readonly next: ReturnType<typeof Root__neighbor__read<Type0__TermId>>;
    /** The demo returns None before Washington and after Nixon. */
    readonly previous: ReturnType<typeof Root__neighbor__read<Type0__TermId>>;
  }>;
  readonly parameters: Root__Stepper__parameters;
  readonly self: null;
};
