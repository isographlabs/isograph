import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import record_plan__f59ff27bdeab6741 from './f59ff27bdeab6741';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__f59ff27bdeab6741,
      additions: [],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
