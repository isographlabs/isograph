import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { disposable, opaque, wholeRecord } from '@isograph/runtime';
import { LineagePage as Root__LineagePage__resolver } from '../../../application/pages/LineagePage';
import { term as Root__term__resolver } from '../../../data-layer/fields';
import Option__record_plan__c2c652a2770b4f71 from '../../Option/record_plans/c2c652a2770b4f71';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    field: disposable(Root__term__resolver),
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
    field: opaque(Root__LineagePage__resolver),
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
    nested: wholeRecord,
  },
]);
