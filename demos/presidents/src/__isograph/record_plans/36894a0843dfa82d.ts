import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember } from '@isograph/runtime';
import record_plan__6c544ab6cb2f31b4 from './6c544ab6cb2f31b4';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('node'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__6c544ab6cb2f31b4,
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
