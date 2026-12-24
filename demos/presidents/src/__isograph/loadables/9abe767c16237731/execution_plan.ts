import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../../application/pages/TimelinePage';
import { allTerms as Root__allTerms__resolver } from '../../../data-layer/fields';
import Connection__record_plan__ce71b9801ec7b29d from '../../Connection/record_plans/ce71b9801ec7b29d';
import Root__record_plan__b0d7caa7683d89ba from '../../Root/record_plans/b0d7caa7683d89ba';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'Loadable',
    plan: Root__record_plan__b0d7caa7683d89ba,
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
    nested: Connection__record_plan__ce71b9801ec7b29d,
  },
  {
    kind: 'ConstructOpaqueField',
    field: Root__TimelinePage__resolver,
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
        alias: 'loadMoreTerms' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
