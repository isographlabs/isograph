import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import Term__record_plan__fe5ef12616ce674c from '../../Term/record_plans/fe5ef12616ce674c';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__fe5ef12616ce674c,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'Some' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
