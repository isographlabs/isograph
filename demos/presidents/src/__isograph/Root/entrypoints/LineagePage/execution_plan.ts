import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { LineagePage as Root__LineagePage__resolver } from '../../../../application/pages/LineagePage';
import { president as Root__president__resolver } from '../../../../data-layer/fields';
import Option__record_plan__9ca3fb5c933ebf91 from '../../../Option/record_plans/9ca3fb5c933ebf91';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Root__president__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Option__record_plan__9ca3fb5c933ebf91,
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
        alias: 'president' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
