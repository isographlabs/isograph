import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import {
  edges as Connection__edges__resolver,
  pageInfo as Connection__pageInfo__resolver,
} from '../../../data-layer/connection';
import Edge__record_plan__5b19c4c63bf85255 from '../../Edge/record_plans/5b19c4c63bf85255';
import PageInfo__record_plan__cdc3b6a49de48f59 from '../../PageInfo/record_plans/cdc3b6a49de48f59';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Connection__edges__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Edge__record_plan__5b19c4c63bf85255,
    },
    {
      kind: 'ConstructField',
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
