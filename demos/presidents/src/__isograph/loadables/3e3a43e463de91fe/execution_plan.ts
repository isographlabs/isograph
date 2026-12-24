import type { ExecutionPlan, SelectionName } from '@isograph/runtime';
import { disposable, loadable, opaque, wholeRecord } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../../application/pages/TimelinePage';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../../data-layer/fields';
import Connection__record_plan__ce71b9801ec7b29d from '../../Connection/record_plans/ce71b9801ec7b29d';
import Root__record_plan__8ba09f178b7662ed from '../../Root/record_plans/8ba09f178b7662ed';

let executionPlan: ExecutionPlan | null = null;
export default (): ExecutionPlan => (executionPlan ??= [
  {
    field: disposable(Root__presidentsConnection__resolver),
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
    nested: Connection__record_plan__ce71b9801ec7b29d,
  },
  {
    field: loadable(Root__record_plan__8ba09f178b7662ed),
    args: [],
    data: null,
    nested: wholeRecord,
  },
  {
    field: opaque(Root__TimelinePage__resolver),
    args: [
      {
        kind: 'Variable',
        index: 0,
      },
    ],
    data: [
      {
        alias: 'firstPage' as SelectionName,
        valueIndex: 0,
      },
      {
        alias: 'loadMoreTerms' as SelectionName,
        valueIndex: 1,
      },
    ],
    nested: wholeRecord,
  },
]);
