import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectListMember } from '@isograph/runtime';
import record_plan__8367af97717dc5cc from './8367af97717dc5cc';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('terms'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__8367af97717dc5cc,
      additions: [],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'terms' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
