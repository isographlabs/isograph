import type { ReadonlyCell } from '@isograph/runtime';
import type { TermId__fetch__read } from '../../../../entities/TermId/fields/fetch/output_type';
import type { Async, Result, Term, TermRef } from '../../../../types';

export type TermRef__fetch__param = {
  readonly data: ReadonlyCell<{
    readonly Id: {
      /** The result is Err if no term has the ID, such as 38. */
      readonly fetch: ReturnType<
        typeof TermId__fetch__read<Async<Result<Term>>>
      >;
    } | null;
  }>;
  readonly parameters: {};
  readonly self: TermRef;
};
