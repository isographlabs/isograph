import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Term__TimelineRow__output_type } from '../../../../entities/Term/fields/TimelineRow/output_type';
import type { Async, Cursor, Option, Result, TermId } from '../../../../types';
import type { Root__TimelinePage__parameters } from './parameters_type';

type Type0__Record = Record<PropertyKey, never>;
type Type1__Term = {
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
type Type2__Cursor = ReadonlyCell<
  Result<
    Async<{
      readonly loadMoreTerms: (
        after: Option<Cursor>,
      ) => ItemCleanupPair<
        ReadonlyCell<{
          /** The terms after the cursor. None starts with Washington. */
          readonly presidentsConnection: {
            readonly kind: 'Async.Pending';
            readonly value: Type0__Record;
          } | {
            readonly kind: 'Async.Ready';
            readonly value: {
              readonly kind: 'Result.Err';
              readonly value: Type0__Record;
            } | {
              readonly kind: 'Result.Ok';
              readonly value: Type1__Term;
            };
          };
        }>
      >;
      /** The terms after the cursor. None starts with Washington. */
      readonly presidentsConnection: Type1__Term;
    }>
  >
>;
export type Root__TimelinePage__param = {
  readonly data: Type2__Cursor;
  readonly parameters: Root__TimelinePage__parameters;
  readonly self: null;
};
