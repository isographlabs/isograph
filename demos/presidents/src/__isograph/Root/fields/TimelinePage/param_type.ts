import type { ItemCleanupPair } from '@isograph/disposable-types';
import type { Connection__edges__read } from '../../../Connection/fields/edges/output_type';
import type { Connection__pageInfo__read } from '../../../Connection/fields/pageInfo/output_type';
import type { Edge__node__read } from '../../../Edge/fields/node/output_type';
import type { PageInfo__endCursor__read } from '../../../PageInfo/fields/endCursor/output_type';
import type { PageInfo__hasNextPage__read } from '../../../PageInfo/fields/hasNextPage/output_type';
import type { President__TimelineRow__output_type } from '../../../President/fields/TimelineRow/output_type';
import type { President__number__read } from '../../../President/fields/number/output_type';
import type { Root__presidentsConnection__read } from '../../../Root/fields/presidentsConnection/output_type';
import type {
  Cursor,
  Option,
  President,
  PresidentNumber,
} from '../../../types';
import type { Root__TimelinePage__parameters } from './parameters_type';

type Type0__President = {
  readonly edges: ReturnType<
    typeof Connection__edges__read<President, {
      readonly node: ReturnType<
        typeof Edge__node__read<President, {
          readonly TimelineRow: President__TimelineRow__output_type;
          readonly number: ReturnType<
            typeof President__number__read<PresidentNumber>
          >;
        }>
      >;
    }>
  >;
  readonly pageInfo: ReturnType<
    typeof Connection__pageInfo__read<President, {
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
  readonly data: {
    readonly firstPage: ReturnType<
      typeof Root__presidentsConnection__read<Type0__President>
    >;
    readonly loadMorePresidents: (
      first: number,
      after: Option<Cursor>,
    ) => ItemCleanupPair<
      ReturnType<typeof Root__presidentsConnection__read<Type0__President>>
    >;
  };
  readonly parameters: Root__TimelinePage__parameters;
  readonly self: null;
};
