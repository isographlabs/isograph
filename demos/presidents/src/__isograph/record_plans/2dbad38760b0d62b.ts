import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../application/pages/TimelinePage.tsx';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../data-layer/fields.ts';
import record_plan__044ec8fc0ac616b3 from './044ec8fc0ac616b3';
import record_plan__36f5516e1f6d4088 from './36f5516e1f6d4088';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidentsConnection__resolver,
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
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
      nested: record_plan__044ec8fc0ac616b3,
    },
    {
      kind: 'Loadable',
      plan: record_plan__36f5516e1f6d4088,
      capturedVariables: [
        0 as VariableIndex,
      ],
      capturedValues: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__TimelinePage__resolver,
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
      ],
      data: [
        {
          alias: 'firstPage' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'loadMoreTerms' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 2 as ValueIndex,
      },
    ]),
  ],
});
