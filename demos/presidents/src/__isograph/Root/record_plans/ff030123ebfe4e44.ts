import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { LineagePage as Root__LineagePage__resolver } from '../../../application/pages/LineagePage.tsx';
import { term as Root__term__resolver } from '../../../data-layer/fields.ts';
import Option__record_plan__c2c652a2770b4f71 from '../../Option/record_plans/c2c652a2770b4f71';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: null,
      nested: Option__record_plan__c2c652a2770b4f71,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__LineagePage__resolver,
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: [
        {
          alias: 'term' as SelectionName,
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
