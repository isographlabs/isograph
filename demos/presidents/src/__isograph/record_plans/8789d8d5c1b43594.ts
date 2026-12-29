import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../application/pages/TimelinePage.tsx';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../data-layer/fields.ts';
import record_plan__e6389d1de7437b16 from './e6389d1de7437b16';
import record_plan__ef966744e17e095a from './ef966744e17e095a';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__presidentsConnection__resolver,
      selfKey: null,
      args: [
        [
          'first',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
        [
          'after',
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
        [
          'cache',
          {
            kind: 'Global',
            name: 'cache',
          },
        ],
      ],
      data: null,
      nested: record_plan__e6389d1de7437b16,
      additions: [],
    },
    {
      kind: 'Loadable',
      plan: record_plan__ef966744e17e095a,
      capturedVariables: [
        0 as VariableIndex,
      ],
      capturedValues: [],
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__TimelinePage__resolver,
      selfKey: null,
      args: [
        [
          'pageSize',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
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
