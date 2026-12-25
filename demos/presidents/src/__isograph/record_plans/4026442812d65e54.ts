import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import record_plan__78101ea195140a86 from './78101ea195140a86';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__78101ea195140a86,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
