import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectMember } from '@isograph/runtime';
import Term__record_plan__93c823c4f51d9bf6 from '../../Term/record_plans/93c823c4f51d9bf6';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('node'),
      args: [],
      data: null,
      nested: Term__record_plan__93c823c4f51d9bf6,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'node' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
