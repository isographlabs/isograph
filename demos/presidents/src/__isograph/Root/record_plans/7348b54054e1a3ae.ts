import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields, returnData } from '@isograph/runtime';
import { terms as Root__terms__resolver } from '../../../data-layer/fields.ts';
import Term__record_plan__b9861bf7c4bdb32b from '../../Term/record_plans/b9861bf7c4bdb32b';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__terms__resolver,
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: null,
      nested: Term__record_plan__b9861bf7c4bdb32b,
    },
    {
      kind: 'ConstructOpaqueField',
      field: returnData,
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
