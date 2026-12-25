import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { facts as President__facts__resolver } from '../../data-layer/fields.ts';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: President__facts__resolver,
      name: 'President.facts',
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: null,
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 0,
      },
    ]),
  ],
});
