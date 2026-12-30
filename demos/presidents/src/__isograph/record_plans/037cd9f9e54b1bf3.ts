import type {
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { TimelinePage as Root__TimelinePage__resolver } from '../../application/pages/TimelinePage.tsx';
import { presidentsConnection as Root__presidentsConnection__resolver } from '../../data-layer/fields.ts';
import { log as every_type__log__resolver } from '../plugins/test/0ec497607250a342/log';
import record_plan__10715c468e6552f6 from './10715c468e6552f6';
import record_plan__ad5f7b07d8bd6b93 from './ad5f7b07d8bd6b93';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableOpaqueField',
      field: every_type__log__resolver,
      selfKey: null,
      args: [
        [
          'text',
          {
            kind: 'Literal',
            value: 'fn',
          },
        ],
      ],
      data: null,
    },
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
      nested: record_plan__10715c468e6552f6,
    },
    {
      kind: 'Loadable',
      plan: record_plan__ad5f7b07d8bd6b93,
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
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'loadMoreTerms' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableOpaqueField',
      field: every_type__log__resolver,
      selfKey: null,
      args: [
        [
          'text',
          {
            kind: 'Literal',
            value: 'the last step of fn',
          },
        ],
      ],
      data: null,
    },
    {
      kind: 'ConstructOpaqueField',
      field: (input: {
        readonly data: ReadonlyCell<{
          readonly value: unknown;
        }>;
      }) => input.data.getUnsafe().value,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'value' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 3 as ValueIndex,
      },
    ]),
  ],
});
