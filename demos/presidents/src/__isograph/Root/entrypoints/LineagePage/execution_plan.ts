import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { LineagePage as Root__LineagePage__resolver } from '../../../../application/pages/LineagePage';
import { president as Root__president__resolver } from '../../../../data-layer/fields';
import President__record_plan__033f0937453fa9ec from '../../../President/record_plans/033f0937453fa9ec';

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
    nested: President__record_plan__033f0937453fa9ec,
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
