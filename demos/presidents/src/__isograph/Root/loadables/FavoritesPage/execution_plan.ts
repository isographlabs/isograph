import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { FavoritesPage as Root__FavoritesPage__resolver } from '../../../../application/pages/FavoritesPage';
import { terms as Root__terms__resolver } from '../../../../data-layer/fields';
import Term__record_plan__b9861bf7c4bdb32b from '../../../Term/record_plans/b9861bf7c4bdb32b';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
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
    selectedWithoutSelectionSet: false,
    nested: Term__record_plan__b9861bf7c4bdb32b,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Root__FavoritesPage__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: [
      {
        alias: 'terms' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
