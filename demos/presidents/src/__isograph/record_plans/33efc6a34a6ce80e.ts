import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { uppercase as String__uppercase__resolver } from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: String__uppercase__resolver,
      identity: {
        name: 'String.uppercase',
        equal: [],
      },
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'uppercase' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
