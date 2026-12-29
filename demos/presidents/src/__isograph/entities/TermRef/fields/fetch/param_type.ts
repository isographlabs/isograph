import type { ReadonlyCell } from '@isograph/runtime';
import type { TermId__fetch__read } from '../../../../entities/TermId/fields/fetch/output_type';
import type { Term, TermRef } from '../../../../types';

export type TermRef__fetch__param = {
  readonly data: ReadonlyCell<{
    readonly Id: {
      /** The promise rejects if no term has the ID, such as 38. */
      readonly fetch: ReturnType<typeof TermId__fetch__read<Term>>;
    } | null;
  }>;
  readonly parameters: {};
  readonly self: TermRef;
};
