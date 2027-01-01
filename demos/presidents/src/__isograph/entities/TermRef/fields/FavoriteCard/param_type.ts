import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Async, Result, TermRef } from '../../../../types';

export type TermRef__FavoriteCard__param = {
  readonly data: ReadonlyCell<
    Async<
      Result<{
        /** Only an ID sends a request. A record is there at once. */
        readonly fetch: {
          /** Selecting the portrait opens that president’s gallery. */
          readonly Card: Term__Card__output_type;
        };
      }>
    >
  >;
  readonly parameters: {};
  readonly self: TermRef;
};
