import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { name as President__name__resolver } from '../../../HomePage';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: President__name__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'name' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
});
