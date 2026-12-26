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
import record_plan__4ed98ebf3b601cbc from './4ed98ebf3b601cbc';
import record_plan__eb018b6f2cba9419 from './eb018b6f2cba9419';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__neighbor__resolver,
      name: 'Root.neighbor',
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
      data: null,
      nested: record_plan__eb018b6f2cba9419,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__neighbor__resolver,
      name: 'Root.neighbor',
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
      data: null,
      nested: record_plan__eb018b6f2cba9419,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__Stepper__resolver,
      name: 'Root.Stepper',
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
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
      name: 'Root.term',
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
      ],
      data: null,
      nested: record_plan__4ed98ebf3b601cbc,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__GalleryPage__resolver,
      name: 'Root.GalleryPage',
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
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
