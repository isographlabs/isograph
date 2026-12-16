import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { LineagePage as Presidency__LineagePage__resolver } from '../../../../application/pages/LineagePage';
import { president as Presidency__president__resolver } from '../../../../data-layer/fields';
import President__record_plan__f1553f92da3fd43c from '../../../President/record_plans/f1553f92da3fd43c';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Presidency__president__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__f1553f92da3fd43c,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Presidency__LineagePage__resolver,
    args: [],
    data: [
      {
        alias: 'president' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
