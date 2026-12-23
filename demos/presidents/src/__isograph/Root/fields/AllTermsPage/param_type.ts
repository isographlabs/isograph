import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Connection__edges__read } from '../../../Connection/fields/edges/output_type';
import type { Connection__pageInfo__read } from '../../../Connection/fields/pageInfo/output_type';
import type { Edge__cursor__no_selection_set } from '../../../Edge/fields/cursor/output_type';
import type { Edge__node__read } from '../../../Edge/fields/node/output_type';
import type { PageInfo__endCursor__no_selection_set } from '../../../PageInfo/fields/endCursor/output_type';
import type { PageInfo__hasNextPage__no_selection_set } from '../../../PageInfo/fields/hasNextPage/output_type';
import type { Root__allTerms__read } from '../../../Root/fields/allTerms/output_type';
import type { Term__Card__output_type } from '../../../Term/fields/Card/output_type';
import type { Cursor, Option, PageSize, Term } from '../../../types';
import type { Root__AllTermsPage__parameters } from './parameters_type';

type Type0__Term = {
  readonly edges: ReturnType<
    typeof Connection__edges__read<Term, {
      readonly cursor: ReturnType<typeof Edge__cursor__no_selection_set<Term>>;
      readonly node: ReturnType<
        typeof Edge__node__read<Term, {
          readonly Card: Term__Card__output_type;
        }>
      >;
    }>
  >;
  readonly pageInfo: ReturnType<
    typeof Connection__pageInfo__read<Term, {
      readonly endCursor: ReturnType<
        typeof PageInfo__endCursor__no_selection_set
      >;
      readonly hasNextPage: ReturnType<
        typeof PageInfo__hasNextPage__no_selection_set
      >;
    }>
  >;
};
export type Root__AllTermsPage__param = {
  readonly data: {
    readonly firstPage: ReturnType<typeof Root__allTerms__read<Type0__Term>>;
    readonly moreTerms: (
      first: PageSize,
      after: Option<Cursor>,
    ) => ItemCleanupPair<ReturnType<typeof Root__allTerms__read<Type0__Term>>>;
  };
  readonly parameters: Root__AllTermsPage__parameters;
  readonly self: null;
};
