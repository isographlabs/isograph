import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { AllTermsPage as Root__AllTermsPage__resolver } from '../../../../application/pages/AllTermsPage';
import { allTerms as Root__allTerms__resolver } from '../../../../data-layer/fields';
import Term__record_plan__b9861bf7c4bdb32b from '../../../Term/record_plans/b9861bf7c4bdb32b';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'ConstructField',
    field: Root__allTerms__resolver,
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
    field: Root__AllTermsPage__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: [
      {
        alias: 'allTerms' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
