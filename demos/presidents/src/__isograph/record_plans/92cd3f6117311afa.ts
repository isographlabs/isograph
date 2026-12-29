import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { MountRushmorePage as Root__MountRushmorePage__resolver } from '../../application/pages/MountRushmorePage.tsx';
import { term as Root__term__resolver } from '../../data-layer/fields.ts';
import { silly as Root__silly__resolver } from '../plugins/test/75239bf999997718/silly';
import record_plan__4c7af8e9933121ad from './4c7af8e9933121ad';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Literal',
            value: 3,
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
      nested: record_plan__4c7af8e9933121ad,
      additions: [],
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Literal',
            value: 16,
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
      nested: record_plan__4c7af8e9933121ad,
      additions: [],
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Literal',
            value: 26,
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
      nested: record_plan__4c7af8e9933121ad,
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__silly__resolver,
      selfKey: null,
      args: [],
      data: null,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      selfKey: null,
      args: [
        [
          'termId',
          {
            kind: 'Literal',
            value: 1,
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
      nested: record_plan__4c7af8e9933121ad,
      additions: [],
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__MountRushmorePage__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'jefferson' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
        {
          alias: 'lincoln' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'roosevelt' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'silly' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'washington' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 5 as ValueIndex,
      },
    ]),
  ],
});
