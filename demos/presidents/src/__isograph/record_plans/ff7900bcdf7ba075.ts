import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectMember, wholeRecord } from '@isograph/runtime';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectMember('effectiveDate'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
    {
      kind: 'ConstructField',
      field: selectMember('letterUrl'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'effectiveDate' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'letterUrl' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
