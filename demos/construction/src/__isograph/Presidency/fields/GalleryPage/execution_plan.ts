import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { GalleryPage as Presidency__GalleryPage__resolver } from '../../../../application/pages/GalleryPage';
import { president as Presidency__president__resolver } from '../../../../data-layer/fields';
import President__record_plan__5c3b712e12e8e079 from '../../../President/record_plans/5c3b712e12e8e079';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructDisposableField',
    field: Presidency__president__resolver,
    args: [],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: President__record_plan__5c3b712e12e8e079,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Presidency__GalleryPage__resolver,
    args: [],
    data: [
      {
        alias: 'president' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
