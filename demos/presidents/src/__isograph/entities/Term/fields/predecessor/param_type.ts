import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__number__read } from '../../../../entities/Term/fields/number/output_type';
import type { Term, TermNumber } from '../../../../types';

export type Term__predecessor__param = {
  readonly data: ReadonlyCell<{
    readonly number: ReturnType<typeof Term__number__read<TermNumber>>;
  }>;
  readonly parameters: readonly [];
  readonly self: Term;
};
