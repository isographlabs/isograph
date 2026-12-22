import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { yearsInOffice as Term__yearsInOffice__resolver } from '../../../data-layer/fields';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Term__yearsInOffice__resolver,
      args: [],
      data: null,
      selectedWithoutSelectionSet: true,
      nested: null,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'yearsInOffice' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
});
