import type {
  NestedPlan,
  ReadonlyCell,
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
import { log as every_type__log__resolver } from '../plugins/test/0ec497607250a342/log';
import record_plan__57b811a01dcc1b0c from './57b811a01dcc1b0c';
import record_plan__d581e110912f8a17 from './d581e110912f8a17';
import record_plan__f403e0399cb763cf from './f403e0399cb763cf';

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
      nested: record_plan__f403e0399cb763cf,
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
      nested: record_plan__57b811a01dcc1b0c,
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
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'previous' as SelectionName,
          valueIndex: 4 as ValueIndex,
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
      nested: record_plan__d581e110912f8a17,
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
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'successor' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'term' as SelectionName,
          valueIndex: 6 as ValueIndex,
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
          valueIndex: 7 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 7 as ValueIndex,
      },
    ]),
  ],
});
