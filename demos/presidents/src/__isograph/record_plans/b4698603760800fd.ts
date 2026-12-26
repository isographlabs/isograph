import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, readRecord } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../data-layer/fields.ts';
import record_plan__33efc6a34a6ce80e from './33efc6a34a6ce80e';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Name__asString__resolver,
      identity: {
        name: 'Name.asString',
        equal: [],
      },
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__33efc6a34a6ce80e,
    },
  ],
  selectionSets: [
    readRecord,
    readFields([
      {
        alias: 'asString' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
