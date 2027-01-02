import type { ReadonlyCell } from '@isograph/runtime';
import type { Async, Result, Term, TermRef } from '../../../../types';

export type TermRef__fetch__param = {
  readonly data: {
    readonly Id: {
      /** The result is Err if no term has the ID, such as 38. */
      readonly fetch: ReadonlyCell<Async<Result<Term>>>;
    } | null;
  };
  readonly parameters: {};
  readonly self: TermRef;
};
