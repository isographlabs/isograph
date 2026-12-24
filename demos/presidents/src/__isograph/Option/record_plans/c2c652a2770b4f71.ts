import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import Term__record_plan__cd7d8e93c21f5b94 from '../../Term/record_plans/cd7d8e93c21f5b94';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'SelectVariant',
      variant: 'Option.Some',
      nested: Term__record_plan__cd7d8e93c21f5b94,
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
