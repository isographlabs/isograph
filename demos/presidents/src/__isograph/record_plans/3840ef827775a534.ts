import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectListMember } from '@isograph/runtime';
import record_plan__38864884ac991af8 from './38864884ac991af8';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('terms'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__38864884ac991af8,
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
