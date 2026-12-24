import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { disposable, returnData, wholeRecord } from '@isograph/runtime';
import { terms as Root__terms__resolver } from '../../../data-layer/fields';
import Term__record_plan__b9861bf7c4bdb32b from '../../Term/record_plans/b9861bf7c4bdb32b';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    field: disposable(Root__terms__resolver),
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
    field: returnData,
    args: [],
    data: [
      {
        alias: 'terms' as SelectionName,
        valueIndex: 0,
      },
    ],
    nested: wholeRecord,
  },
]);
