import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';
import record_plan__d1524531be32f96b from './d1524531be32f96b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('date'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('reason'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__d1524531be32f96b,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('successorName'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
      additions: [],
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
