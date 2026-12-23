import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import Term__record_plan__1d92e2fee1220965 from '../../Term/record_plans/1d92e2fee1220965';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__1d92e2fee1220965,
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
