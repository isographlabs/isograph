import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import record_plan__60eb8d7dd059bfa5 from './60eb8d7dd059bfa5';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('date'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('reason'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__60eb8d7dd059bfa5,
    },
    {
      kind: 'ConstructField',
      field: selectMember('successorName'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'date' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'reason' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
      {
        alias: 'successorName' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
