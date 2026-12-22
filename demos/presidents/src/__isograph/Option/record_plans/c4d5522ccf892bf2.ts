import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { selectVariant } from '@isograph/runtime';
import President__record_plan__6b13eae8a3b9c6a0 from '../../President/record_plans/6b13eae8a3b9c6a0';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__6b13eae8a3b9c6a0,
    },
  ],
  selectionSets: [
    [
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0,
      },
    ],
  ],
});
