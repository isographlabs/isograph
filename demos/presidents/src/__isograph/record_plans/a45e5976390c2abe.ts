import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import record_plan__aad2220934a2964a from './aad2220934a2964a';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__aad2220934a2964a,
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
