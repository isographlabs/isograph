import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Async, Option, Result, TermId } from '../../../../types';
import type { Term__Lineage__output_type } from './output_type';

export type Term__Lineage__param = {
  readonly data: {
    /** Selecting the portrait opens that president’s gallery. */
    readonly Card: Term__Card__output_type;
    readonly earlier: ReadonlyCell<
      Result<
        Async<
          Option<{
            /** Washington has no predecessor, so the lookup returns None. */
            readonly predecessor: {
              /** Each card loads its predecessor, one at a time, back to Washington. */
              readonly Lineage: Term__Lineage__output_type;
            };
          }>
        >
      >
    >;
  };
  readonly parameters: {};
  readonly self: TermId;
};
