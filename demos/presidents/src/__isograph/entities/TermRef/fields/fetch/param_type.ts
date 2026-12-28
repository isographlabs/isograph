import type { ReadonlyCell } from '@isograph/runtime';
import type { TermNumber__fetch__read } from '../../../../entities/TermNumber/fields/fetch/output_type';
import type { Term, TermRef } from '../../../../types';

export type TermRef__fetch__param = {
  readonly data: ReadonlyCell<{
    readonly Id: {
      readonly fetch: ReturnType<typeof TermNumber__fetch__read<Term>>;
    } | null;
  }>;
  readonly parameters: readonly [];
  readonly self: TermRef;
};
