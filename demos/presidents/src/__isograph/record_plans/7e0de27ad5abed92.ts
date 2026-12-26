import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields, wholeRecord } from '@isograph/runtime';
import { medicalReason as Medical__reason__resolver } from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructField',
      field: Medical__reason__resolver,
      args: [],
      data: null,
      nested: wholeRecord,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'reason' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
