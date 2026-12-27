import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectListMember, selectMember } from '@isograph/runtime';
import record_plan__b0f709cbc29f4ac3 from './b0f709cbc29f4ac3';
import record_plan__d98f927b72f55e0b from './d98f927b72f55e0b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('edges'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__b0f709cbc29f4ac3,
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__d98f927b72f55e0b,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'edges' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'pageInfo' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
