import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  edges as Connection__edges__resolver,
  pageInfo as Connection__pageInfo__resolver,
} from '../../data-layer/connection.ts';
import record_plan__b445c90308ef6372 from './b445c90308ef6372';
import record_plan__cdc3b6a49de48f59 from './cdc3b6a49de48f59';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Connection__edges__resolver,
      args: [],
      data: null,
      nested: record_plan__b445c90308ef6372,
    },
    {
      kind: 'ConstructField',
      field: Connection__pageInfo__resolver,
      args: [],
      data: null,
      nested: record_plan__cdc3b6a49de48f59,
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
