import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { name as President__name__resolver } from '../../../HomePage';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  selectionSets: [
    [
      {
        alias: 'name' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
  steps: [
    {
      args: [],
      data: null,
      field: President__name__resolver,
      kind: 'ConstructField',
      nested: null,
      selectedWithoutSelectionSet: true,
    },
  ],
});
