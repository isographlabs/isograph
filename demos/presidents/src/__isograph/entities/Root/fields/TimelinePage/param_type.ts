import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { ReadonlyCell } from '@isograph/runtime';
import type { Connection__edges__read } from '../../../../entities/Connection/fields/edges/output_type';
import type { Connection__pageInfo__read } from '../../../../entities/Connection/fields/pageInfo/output_type';
import type { Edge__node__read } from '../../../../entities/Edge/fields/node/output_type';
import type { PageInfo__endCursor__read } from '../../../../entities/PageInfo/fields/endCursor/output_type';
import type { PageInfo__hasNextPage__read } from '../../../../entities/PageInfo/fields/hasNextPage/output_type';
import type { Root__presidentsConnection__read } from '../../../../entities/Root/fields/presidentsConnection/output_type';
import type { Term__TimelineRow__output_type } from '../../../../entities/Term/fields/TimelineRow/output_type';
import type { Term__number__read } from '../../../../entities/Term/fields/number/output_type';
import type { Cursor, Option, Term, TermNumber } from '../../../../types';
import type { Root__TimelinePage__parameters } from './parameters_type';

type Type0__Term = {
  readonly edges: ReturnType<
    typeof Connection__edges__read<Term, {
      readonly node: ReturnType<
        typeof Edge__node__read<Term, {
          readonly TimelineRow: Term__TimelineRow__output_type;
          readonly number: ReturnType<typeof Term__number__read<TermNumber>>;
        }>
      >;
    }>
  >;
  readonly pageInfo: ReturnType<
    typeof Connection__pageInfo__read<Term, {
      readonly endCursor: ReturnType<
        typeof PageInfo__endCursor__read<Option<Cursor>>
      >;
      readonly hasNextPage: ReturnType<
        typeof PageInfo__hasNextPage__read<boolean>
      >;
    }>
  >;
};
export type Root__TimelinePage__param = {
  readonly data: ReadonlyCell<{
    readonly firstPage: ReturnType<
      typeof Root__presidentsConnection__read<Type0__Term>
    >;
    readonly loadMoreTerms: (
      first: number,
      after: Option<Cursor>,
      attempt: number,
    ) => ItemCleanupPair<
      ReturnType<typeof Root__presidentsConnection__read<Type0__Term>>
    >;
  }>;
  readonly parameters: Root__TimelinePage__parameters;
  readonly self: null;
};
