import type { ReadonlyCell } from '@isograph/runtime';
import type { President__facts__read } from '../../../../entities/President/fields/facts/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { Term__Card__output_type } from '../../../../entities/Term/fields/Card/output_type';
import type { TermId } from '../../../../types';

type Type0__Record = Record<PropertyKey, never>;
type Type1 = {
  readonly kind: 'Async.Pending';
  readonly value: Type0__Record;
};
type Type2 = {
  readonly kind: 'Result.Err';
  readonly value: Type0__Record;
};
type Type3__President = {
  /** Only an ID sends a request. A record is there at once. */
  readonly fetch: ReturnType<
    typeof PresidentRef__fetch__read<
      Type1 | {
        readonly kind: 'Async.Ready';
        readonly value: Type2 | {
          readonly kind: 'Result.Ok';
          readonly value: {
            /** One request returns the birthplace and the fun fact. */
            readonly facts: ReturnType<
              typeof President__facts__read<
                Type1 | {
                  readonly kind: 'Async.Ready';
                  readonly value: Type2 | {
                    readonly kind: 'Result.Ok';
                    readonly value: {
                      readonly birthplace: string;
                      readonly funFact: string;
                    };
                  };
                }
              >
            >;
          };
        };
      }
    >
  >;
};
export type Term__TimelineRow__param = {
  readonly data: ReadonlyCell<{
    /** Selecting the portrait opens that president’s gallery. */
    readonly Card: Term__Card__output_type;
    /** Cleveland held office as the 22nd and 24th president. */
    readonly president: Type3__President;
  }>;
  readonly parameters: {};
  readonly self: TermId;
};
