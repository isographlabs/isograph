import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { uppercase as String__uppercase__resolver } from '../../../HomePage';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  selectionSets: [
    [
      {
        alias: 'uppercase' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
  steps: [
    {
      args: [],
      data: null,
      field: String__uppercase__resolver,
      kind: 'ConstructField',
      nested: null,
      selectedWithoutSelectionSet: true,
    },
  ],
});
