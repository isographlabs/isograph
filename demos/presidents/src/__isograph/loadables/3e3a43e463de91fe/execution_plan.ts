import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../../application/pages/TimelinePage';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../../data-layer/fields';
import Connection__record_plan__952f9c4e21c391af from '../../Connection/record_plans/952f9c4e21c391af';
import Root__record_plan__24dc6247282adbb2 from '../../Root/record_plans/24dc6247282adbb2';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    kind: 'Loadable',
    plan: Root__record_plan__24dc6247282adbb2,
    captured: [],
  },
  {
    kind: 'ConstructDisposableField',
    field: Root__presidentsConnection__resolver,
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
    nested: Connection__record_plan__952f9c4e21c391af,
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
        alias: 'loadMorePresidents' as SelectionName,
        valueIndex: 0,
      },
    ],
  },
]);
