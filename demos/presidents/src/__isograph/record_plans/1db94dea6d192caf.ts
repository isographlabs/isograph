import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { Stepper as Root__Stepper__resolver } from '../../application/components/Stepper.tsx';
import { GalleryPage as Root__GalleryPage__resolver } from '../../application/pages/GalleryPage.tsx';
import {
  neighbor as Root__neighbor__resolver,
  term as Root__term__resolver,
} from '../../data-layer/fields.ts';
import record_plan__61e679d71e96fcf1 from './61e679d71e96fcf1';
import record_plan__b490f304aaa827f7 from './b490f304aaa827f7';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__neighbor__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
        [
          'side',
          {
            kind: 'Object',
            value: [
              [
                'kind',
                {
                  kind: 'Literal',
                  value: 'Neighbor.Successor',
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
      nested: record_plan__61e679d71e96fcf1,
      additions: [],
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__neighbor__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
        [
          'side',
          {
            kind: 'Object',
            value: [
              [
                'kind',
                {
                  kind: 'Literal',
                  value: 'Neighbor.Predecessor',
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
      nested: record_plan__61e679d71e96fcf1,
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__Stepper__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
      ],
      data: [
        {
          alias: 'next' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'previous' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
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
      nested: record_plan__b490f304aaa827f7,
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__GalleryPage__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Variable',
            index: 0 as VariableIndex,
          },
        ],
      ],
      data: [
        {
          alias: 'Stepper' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'successor' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'term' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 6 as ValueIndex,
      },
    ]),
  ],
});
