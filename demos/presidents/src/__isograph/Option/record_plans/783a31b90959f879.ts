import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import President__record_plan__cd4beeafbff6ca8f from '../../President/record_plans/cd4beeafbff6ca8f';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: President__record_plan__cd4beeafbff6ca8f,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0,
      },
    ]),
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 1,
      },
    ]),
  ],
});
