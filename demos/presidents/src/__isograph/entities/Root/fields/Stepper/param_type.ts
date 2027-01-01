import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Option, Result, TermId } from '../../../../types';
import type { Root__Stepper__parameters } from './parameters_type';

type Type0__TermId = Result<
  Async<
    Option<{
      /** Washington is 1. The two Cleveland presidencies are 22 and 24. */
      readonly id: TermId;
    }>
  >
>;
export type Root__Stepper__param = {
  readonly data: ReadonlyCell<{
    /** The demo returns None before Washington and after Nixon. */
    readonly next: Type0__TermId;
    /** The demo returns None before Washington and after Nixon. */
    readonly previous: Type0__TermId;
  }>;
  readonly parameters: Root__Stepper__parameters;
  readonly self: null;
};
