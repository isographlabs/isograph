import type { ReadonlyCell } from '@isograph/runtime';
import type { Term, Year } from '../../../../types';

export type Term__yearsInOffice__param = {
  readonly data: ReadonlyCell<{
    readonly end: Year;
    readonly start: Year;
  }>;
  readonly parameters: readonly [];
  readonly self: Term;
};
