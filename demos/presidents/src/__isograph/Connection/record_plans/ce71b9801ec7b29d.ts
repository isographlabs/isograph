import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectListMember, selectMember } from '@isograph/runtime';
import Edge__record_plan__b445c90308ef6372 from '../../Edge/record_plans/b445c90308ef6372';
import PageInfo__record_plan__cdc3b6a49de48f59 from '../../PageInfo/record_plans/cdc3b6a49de48f59';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('edges'),
      args: [],
      data: null,
      nested: Edge__record_plan__b445c90308ef6372,
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      args: [],
      data: null,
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
