import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Async, Result, TermId } from '../../../../types';

export type Term__TimelineRow__param = {
  readonly data: ReadonlyCell<
    Async<
      Result<{
        /** Selecting the portrait opens that president’s gallery. */
        readonly Card: Term__Card__output_type;
        /** Cleveland held office as the 22nd and 24th president. */
        readonly president: {
          /** Only an ID sends a request. A record is there at once. */
          readonly fetch: {
            readonly facts: Async<
              Result<{
                /** One request returns the birthplace and the fun fact. */
                readonly facts: {
                  readonly birthplace: string;
                  readonly funFact: string;
                };
              }>
            >;
          };
        };
      }>
    >
  >;
  readonly parameters: {};
  readonly self: TermId;
};
