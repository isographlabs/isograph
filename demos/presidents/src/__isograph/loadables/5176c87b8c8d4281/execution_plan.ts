import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { AllTermsPage as Root__AllTermsPage__resolver } from '../../../application/pages/AllTermsPage';
import { allTerms as Root__allTerms__resolver } from '../../../data-layer/fields';
import Connection__record_plan__5adf512b495b1d4b from '../../Connection/record_plans/5adf512b495b1d4b';
import Root__record_plan__93c5a5d6b8dc81a0 from '../../Root/record_plans/93c5a5d6b8dc81a0';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'Loadable',
    plan: Root__record_plan__93c5a5d6b8dc81a0,
    captured: [],
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__allTerms__resolver,
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
      {
        kind: 'Object',
        value: [
          [
            'kind',
            {
              kind: 'Literal',
              value: 'Option.None',
            },
          ],
          [
            'value',
            {
              kind: 'Literal',
              value: null,
            },
          ],
        ],
      },
    ],
    data: null,
    selectedWithoutSelectionSet: false,
    nested: Connection__record_plan__5adf512b495b1d4b,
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
        alias: 'firstPage' as SelectionName,
        valueIndex: 1,
      },
      {
        alias: 'moreTerms' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
