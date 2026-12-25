import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember } from '@isograph/runtime';
import record_plan__205e5431f07ded80 from './205e5431f07ded80';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('node'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__205e5431f07ded80,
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
