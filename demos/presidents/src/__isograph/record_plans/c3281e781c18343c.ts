import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember } from '@isograph/runtime';
import record_plan__5cc23d3e6f6774e5 from './5cc23d3e6f6774e5';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('node'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__5cc23d3e6f6774e5,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'node' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
