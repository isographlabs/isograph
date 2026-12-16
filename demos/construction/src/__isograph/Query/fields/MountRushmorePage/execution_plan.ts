import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { MountRushmorePage as Query__MountRushmorePage__resolver } from '../../../../application/pages/MountRushmorePage';
import { mountRushmore as Query__mountRushmore__resolver } from '../../../../data-layer/fields';
import President__record_plan__081a59fdf5f4cc9f from '../../../President/record_plans/081a59fdf5f4cc9f';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__mountRushmore__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__081a59fdf5f4cc9f,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Query__MountRushmorePage__resolver,
    args: [],
    data: [
      {
        alias: 'mountRushmore' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
