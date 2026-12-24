import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import Term__record_plan__0d654d664a994b95 from '../../Term/record_plans/0d654d664a994b95';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'SelectVariant',
      variant: 'Option.Some',
      nested: Term__record_plan__0d654d664a994b95,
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
