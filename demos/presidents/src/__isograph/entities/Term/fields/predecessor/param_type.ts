import type { ReadonlyCell } from '@isograph/runtime';
import type { TermNumber } from '../../../../types';

export type Term__predecessor__param = {
  readonly data: ReadonlyCell<{
    readonly number: TermNumber;
  }>;
  readonly parameters: readonly [];
  readonly self: TermNumber;
};
