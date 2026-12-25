import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { Stepper as Root__Stepper__resolver } from '../../application/components/Stepper.tsx';
import { GalleryPage as Root__GalleryPage__resolver } from '../../application/pages/GalleryPage.tsx';
import {
  neighbor as Root__neighbor__resolver,
  term as Root__term__resolver,
} from '../../data-layer/fields.ts';
import record_plan__12ab20a4631b34d9 from './12ab20a4631b34d9';
import record_plan__4ed98ebf3b601cbc from './4ed98ebf3b601cbc';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__neighbor__resolver,
      name: 'Root.neighbor',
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
      nested: record_plan__12ab20a4631b34d9,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__neighbor__resolver,
      name: 'Root.neighbor',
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
      nested: record_plan__12ab20a4631b34d9,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__Stepper__resolver,
      name: 'Root.Stepper',
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: [
        {
          alias: 'next' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'previous' as SelectionName,
          valueIndex: 3,
        },
      ],
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      name: 'Root.term',
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: null,
      nested: record_plan__4ed98ebf3b601cbc,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__GalleryPage__resolver,
      name: 'Root.GalleryPage',
      args: [
        {
          kind: 'Variable',
          index: 0,
        },
      ],
      data: [
        {
          alias: 'Stepper' as SelectionName,
          valueIndex: 4,
        },
        {
          alias: 'predecessor' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'successor' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'term' as SelectionName,
          valueIndex: 5,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 6,
      },
    ]),
  ],
});
