import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { selectVariant } from '@isograph/runtime';
import President__record_plan__595016bef58dc292 from '../../President/record_plans/595016bef58dc292';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__595016bef58dc292,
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
