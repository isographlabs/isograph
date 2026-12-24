import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import Term__record_plan__111c191179c2cd12 from '../../Term/record_plans/111c191179c2cd12';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
      nested: Term__record_plan__111c191179c2cd12,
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
