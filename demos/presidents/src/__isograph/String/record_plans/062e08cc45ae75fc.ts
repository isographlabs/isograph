import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { uppercase as String__uppercase__resolver } from '../../../data-layer/fields';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      name: 'String.uppercase',
      field: String__uppercase__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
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
