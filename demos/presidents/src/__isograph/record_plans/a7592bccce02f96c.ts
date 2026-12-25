import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember } from '@isograph/runtime';
import record_plan__46948817c9b0fada from './46948817c9b0fada';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('node'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__46948817c9b0fada,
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
