import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectListMember, selectMember } from '@isograph/runtime';
import record_plan__157b52db2832560d from './157b52db2832560d';
import record_plan__ebfe63faa1317ad2 from './ebfe63faa1317ad2';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('edges'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__157b52db2832560d,
      additions: [],
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__ebfe63faa1317ad2,
      additions: [],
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
