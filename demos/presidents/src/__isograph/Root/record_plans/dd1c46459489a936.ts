import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { loadable, readFields } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../../application/pages/TimelinePage.tsx';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../../data-layer/fields.ts';
import Connection__record_plan__ce71b9801ec7b29d from '../../Connection/record_plans/ce71b9801ec7b29d';
import Root__record_plan__8ba09f178b7662ed from './8ba09f178b7662ed';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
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
      nested: Connection__record_plan__ce71b9801ec7b29d,
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: loadable(Root__record_plan__8ba09f178b7662ed),
      args: [],
      data: null,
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
          valueIndex: 0,
        },
        {
          alias: 'loadMoreTerms' as SelectionName,
          valueIndex: 1,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 2,
      },
    ]),
  ],
});
