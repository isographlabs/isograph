import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectListMember, selectMember } from '@isograph/runtime';
import record_plan__c3281e781c18343c from './c3281e781c18343c';
import record_plan__ebfe63faa1317ad2 from './ebfe63faa1317ad2';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('edges'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__c3281e781c18343c,
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      identity: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__ebfe63faa1317ad2,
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
