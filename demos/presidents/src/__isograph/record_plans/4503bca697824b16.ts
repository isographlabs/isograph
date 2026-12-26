import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, selectListMember, selectMember } from '@isograph/runtime';
import record_plan__6ae3272f94656d3f from './6ae3272f94656d3f';
import record_plan__f6a3fedd3295ae90 from './f6a3fedd3295ae90';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: selectListMember('edges'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__6ae3272f94656d3f,
    },
    {
      kind: 'ConstructField',
      field: selectMember('pageInfo'),
      name: null,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__f6a3fedd3295ae90,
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
