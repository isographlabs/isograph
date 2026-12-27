import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectListMember, selectMember } from '@isograph/runtime';
import record_plan__36894a0843dfa82d from './36894a0843dfa82d';
import record_plan__947623525ee39e55 from './947623525ee39e55';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('edges'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__36894a0843dfa82d,
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__947623525ee39e55,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'edges' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
      {
        alias: 'pageInfo' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
