import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  edges as Connection__edges__resolver,
  pageInfo as Connection__pageInfo__resolver,
} from '../../data-layer/connection.ts';
import record_plan__22e67e6ed29c4499 from './22e67e6ed29c4499';
import record_plan__a7592bccce02f96c from './a7592bccce02f96c';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Connection__edges__resolver,
      name: 'Connection.edges',
      args: [],
      data: null,
      nested: record_plan__a7592bccce02f96c,
    },
    {
      kind: 'ConstructField',
      field: Connection__pageInfo__resolver,
      name: 'Connection.pageInfo',
      args: [],
      data: null,
      nested: record_plan__22e67e6ed29c4499,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'edges' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'pageInfo' as SelectionName,
        valueIndex: 1,
      },
    ]),
  ],
});
