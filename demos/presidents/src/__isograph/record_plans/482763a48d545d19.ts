import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { facts as President__facts__resolver } from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__facts__resolver,
      args: [],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 0 as ValueIndex,
      },
    ]),
  ],
});
