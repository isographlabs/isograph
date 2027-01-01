import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { Async, Option, Result } from '../../../../types';

type Type0__Term = Async<
  Result<
    Option<{
      /** The demo ends with Nixon (37). Looking up 38 returns None. */
      readonly term: {
        /** Selecting the portrait opens that president’s gallery. */
        readonly Card: Term__Card__output_type;
      };
    }>
  >
>;
export type Root__MountRushmorePage__param = {
  readonly data: ReadonlyCell<{
    readonly jefferson: Type0__Term;
    readonly lincoln: Type0__Term;
    readonly roosevelt: Type0__Term;
    readonly washington: Type0__Term;
  }>;
  readonly parameters: {};
  readonly self: null;
};
