import type { ReadonlyCell } from '@isograph/runtime';
import type { President__tabTitle__output_type } from '../../../../entities/President/fields/tabTitle/output_type';
import type { PresidentRef__fetch__read } from '../../../../entities/PresidentRef/fields/fetch/output_type';
import type { Root__term__read } from '../../../../entities/Root/fields/term/output_type';
import type { Term__Lineage__output_type } from '../../../../entities/Term/fields/Lineage/output_type';
import type { Root__LineagePage__parameters } from './parameters_type';

type Type0__Record = Record<PropertyKey, never>;
type Type1 = {
  readonly kind: 'Async.Pending';
  readonly value: Type0__Record;
};
type Type2 = {
  readonly kind: 'Result.Err';
  readonly value: Type0__Record;
};
type Type3__Term = {
  readonly kind: 'Result.Ok';
  readonly value: {
    readonly kind: 'Option.None';
    readonly value: Type0__Record;
  } | {
    readonly kind: 'Option.Some';
    readonly value: {
      /** Each card loads its predecessor, one at a time, back to Washington. */
      readonly Lineage: Term__Lineage__output_type;
      /** Cleveland held office as the 22nd and 24th president. */
      readonly president: {
        /** Only an ID sends a request. A record is there at once. */
        readonly fetch: ReturnType<
          typeof PresidentRef__fetch__read<
            Type1 | {
              readonly kind: 'Async.Ready';
              readonly value: Type2 | {
                readonly kind: 'Result.Ok';
                readonly value: {
                  /** Leaving the page restores the original browser tab title. */
                  readonly tabTitle: President__tabTitle__output_type;
                };
              };
            }
          >
        >;
      };
    };
  };
};
export type Root__LineagePage__param = {
  readonly data: ReadonlyCell<{
    /** The demo ends with Nixon (37). Looking up 38 returns None. */
    readonly term: ReturnType<
      typeof Root__term__read<
        Type1 | {
          readonly kind: 'Async.Ready';
          readonly value: Type2 | Type3__Term;
        }
      >
    >;
  }>;
  readonly parameters: Root__LineagePage__parameters;
  readonly self: null;
};
