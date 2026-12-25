import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, readRecord } from '@isograph/runtime';
import { asString as Name__asString__resolver } from '../../data-layer/fields.ts';
import record_plan__8701d6c2b468596b from './8701d6c2b468596b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Name__asString__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__8701d6c2b468596b,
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
