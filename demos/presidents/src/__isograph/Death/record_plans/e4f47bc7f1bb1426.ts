import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import DeathReason__record_plan__8f914dadc91f6b37 from '../../DeathReason/record_plans/8f914dadc91f6b37';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('date'),
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('reason'),
      args: [],
      data: null,
      nested: DeathReason__record_plan__8f914dadc91f6b37,
    },
    {
      kind: 'ConstructField',
      field: selectMember('successorName'),
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'date' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'reason' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'successorName' as SelectionName,
        valueIndex: 2,
      },
    ]),
  ],
});
