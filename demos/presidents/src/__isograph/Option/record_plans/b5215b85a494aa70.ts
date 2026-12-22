import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectVariant } from '@isograph/runtime';
import Term__record_plan__0d654d664a994b95 from '../../Term/record_plans/0d654d664a994b95';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectVariant('Option.Some'),
      args: [],
      data: null,
      selectedWithoutSelectionSet: false,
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
