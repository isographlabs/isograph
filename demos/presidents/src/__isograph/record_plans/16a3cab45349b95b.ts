import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import record_plan__7ce9ae1471870c02 from './7ce9ae1471870c02';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('SillyMood.Hungry'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__7ce9ae1471870c02,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Hungry' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
