import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import Term__record_plan__19ff139f3acc83ce from '../../Term/record_plans/19ff139f3acc83ce';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'SelectVariant',
      variant: 'Option.Some',
      nested: Term__record_plan__19ff139f3acc83ce,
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
