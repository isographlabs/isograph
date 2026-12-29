import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('endCursor'),
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('hasNextPage'),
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
        alias: 'endCursor' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'hasNextPage' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
