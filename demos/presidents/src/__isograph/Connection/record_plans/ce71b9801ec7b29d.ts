import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  edges as Connection__edges__resolver,
  pageInfo as Connection__pageInfo__resolver,
} from '../../../data-layer/connection';
import Edge__record_plan__b445c90308ef6372 from '../../Edge/record_plans/b445c90308ef6372';
import PageInfo__record_plan__cdc3b6a49de48f59 from '../../PageInfo/record_plans/cdc3b6a49de48f59';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'Connection<T0>.edges',
      field: Connection__edges__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Edge__record_plan__b445c90308ef6372,
    },
    {
      kind: 'ConstructField',
      name: 'Connection<T0>.pageInfo',
      field: Connection__pageInfo__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: PageInfo__record_plan__cdc3b6a49de48f59,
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
