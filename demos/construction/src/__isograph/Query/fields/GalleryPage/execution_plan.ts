import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { GalleryPage as Query__GalleryPage__resolver } from '../../../../application/pages/GalleryPage';
import { president as Query__president__resolver } from '../../../../data-layer/fields';
import President__record_plan__5c3b712e12e8e079 from '../../../President/record_plans/5c3b712e12e8e079';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Query__president__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__5c3b712e12e8e079,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Query__GalleryPage__resolver,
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
