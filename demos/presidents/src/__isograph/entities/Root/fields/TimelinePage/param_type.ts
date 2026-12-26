import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { DataCell, ReadonlyCell } from '@isograph/runtime';
import type { Root__presidentsConnection__read } from '../../../../entities/Root/fields/presidentsConnection/output_type';
import type { Term__TimelineRow__output_type } from '../../../../entities/Term/fields/TimelineRow/output_type';
import type { Cursor, Option, TermNumber } from '../../../../types';
import type { Root__TimelinePage__parameters } from './parameters_type';

type Type0__Term = {
  readonly edges: ReadonlyArray<{
    readonly node: {
      readonly TimelineRow: Term__TimelineRow__output_type;
      readonly number: TermNumber;
    };
  }>;
  readonly pageInfo: {
    readonly endCursor: Option<Cursor>;
    readonly hasNextPage: boolean;
  };
};
export type Root__TimelinePage__param = {
  readonly data: DataCell<{
    readonly firstPage: ReturnType<
      typeof Root__presidentsConnection__read<Type0__Term>
    >;
    readonly loadMoreTerms: (
      after: Option<Cursor>,
      attempt: number,
    ) => ItemCleanupPair<
      ReadonlyCell<
        ReturnType<typeof Root__presidentsConnection__read<Type0__Term>>
      >
    >;
  }>;
  readonly parameters: Root__TimelinePage__parameters;
  readonly self: null;
};
