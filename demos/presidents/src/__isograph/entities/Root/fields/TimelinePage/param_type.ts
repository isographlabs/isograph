import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Root__presidentsConnection__read } from '../../../../entities/Root/fields/presidentsConnection/output_type';
import type { Term__TimelineRow__output_type } from '../../../../entities/Term/fields/TimelineRow/output_type';
import type { Cursor, Option, TermId } from '../../../../types';
import type { Root__TimelinePage__parameters } from './parameters_type';

type Type0__Record = Record<PropertyKey, never>;
type Type1 = {
  readonly kind: 'Async.Pending';
  readonly value: Type0__Record;
};
type Type2__Term = {
  readonly kind: 'Async.Ready';
  readonly value: {
    readonly kind: 'Result.Err';
    readonly value: Type0__Record;
  } | {
    readonly kind: 'Result.Ok';
    readonly value: {
      /** The edges stay in the order of the list. */
      readonly edges: ReadonlyArray<{
        readonly node: {
          /** The card is on the left, and the facts are on the right. */
          readonly TimelineRow: Term__TimelineRow__output_type;
          /** Washington is 1. The two Cleveland presidencies are 22 and 24. */
          readonly id: TermId;
        };
      }>;
      readonly pageInfo: {
        /** The next page starts after this cursor. An empty page has none. */
        readonly endCursor: Option<Cursor>;
        /** False on the last page. */
        readonly hasNextPage: boolean;
      };
    };
  };
};
export type Root__TimelinePage__param = {
  readonly data: {
    /** The terms after the cursor. None starts with Washington. */
    readonly firstPage: ReturnType<
      typeof Root__presidentsConnection__read<Type1 | Type2__Term>
    >;
    readonly loadMoreTerms: (after: Option<Cursor>) => ItemCleanupPair<{
      /** The terms after the cursor. None starts with Washington. */
      readonly presidentsConnection: ReturnType<
        typeof Root__presidentsConnection__read<Type1 | Type2__Term>
      >;
    }>;
  };
  readonly parameters: Root__TimelinePage__parameters;
  readonly self: null;
};
