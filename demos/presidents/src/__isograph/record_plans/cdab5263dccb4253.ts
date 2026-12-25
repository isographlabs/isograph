import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../application/pages/TimelinePage.tsx';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../data-layer/fields.ts';
import record_plan__b98a459fdf7d97b8 from './b98a459fdf7d97b8';
import record_plan__fc334861ec866370 from './fc334861ec866370';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidentsConnection__resolver,
      name: 'Root.presidentsConnection',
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
        {
          kind: 'Literal',
          value: 0,
        },
      ],
      data: null,
      nested: record_plan__b98a459fdf7d97b8,
    },
    {
      kind: 'Loadable',
      plan: record_plan__fc334861ec866370,
      parameterCount: 3,
      capturedVariables: [],
      capturedValues: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__TimelinePage__resolver,
      name: 'Root.TimelinePage',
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
