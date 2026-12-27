import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, readRecord } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../data-layer/fields.ts';
import record_plan__360456207a954beb from './360456207a954beb';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Name__asString__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__360456207a954beb,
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
