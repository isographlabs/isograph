import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import record_plan__b67abc9d51bf4bf5 from './b67abc9d51bf4bf5';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__b67abc9d51bf4bf5,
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
