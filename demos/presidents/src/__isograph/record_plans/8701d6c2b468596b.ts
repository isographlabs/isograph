import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { uppercase as String__uppercase__resolver } from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: String__uppercase__resolver,
      name: 'String.uppercase',
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'uppercase' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
