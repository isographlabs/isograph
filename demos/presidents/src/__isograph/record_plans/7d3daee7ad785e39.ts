import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { terms as Root__terms__resolver } from '../../data-layer/fields.ts';
import record_plan__e6f5152905997f69 from './e6f5152905997f69';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__terms__resolver,
      name: 'Root.terms',
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: null,
      nested: record_plan__e6f5152905997f69,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
      name: null,
      args: [],
      data: [
        {
          alias: 'terms' as SelectionName,
          valueIndex: 0,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 1,
      },
    ]),
  ],
});
