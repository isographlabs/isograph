import type {
  NestedPlan,
  ReadonlyCell,
  SelectionName,
  ValueIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { MountRushmorePage as Root__MountRushmorePage__resolver } from '../../application/pages/MountRushmorePage.tsx';
import { term as Root__term__resolver } from '../../data-layer/fields.ts';
import { log as every_type__log__resolver } from '../plugins/test/log';
import { silly as Root__silly__resolver } from '../plugins/test/silly';
import { sillyPet as Root__sillyPet__resolver } from '../plugins/test/sillyPet';
import record_plan__05c328571fd49a84 from './05c328571fd49a84';
import record_plan__33efc6a34a6ce80e from './33efc6a34a6ce80e';
import record_plan__37c570a3d74d3561 from './37c570a3d74d3561';
import record_plan__a45e5976390c2abe from './a45e5976390c2abe';
import record_plan__bef1236b169bfc17 from './bef1236b169bfc17';
import record_plan__f309d0acc1660ac4 from './f309d0acc1660ac4';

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
      nested: record_plan__37c570a3d74d3561,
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
      nested: record_plan__bef1236b169bfc17,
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
            value: 'Mount Rushmore',
          },
        ],
      ],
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
      nested: record_plan__05c328571fd49a84,
    },
    {
      kind: 'ConstructField',
      field: Root__silly__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__33efc6a34a6ce80e,
    },
    {
      kind: 'ConstructField',
      field: Root__sillyPet__resolver,
      selfKey: null,
      args: [],
      data: null,
      nested: record_plan__f309d0acc1660ac4,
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
      nested: record_plan__a45e5976390c2abe,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__MountRushmorePage__resolver,
      selfKey: null,
      args: [],
      data: [
        {
          alias: 'jefferson' as SelectionName,
          valueIndex: 1 as ValueIndex,
        },
        {
          alias: 'lincoln' as SelectionName,
          valueIndex: 2 as ValueIndex,
        },
        {
          alias: 'log' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
        {
          alias: 'roosevelt' as SelectionName,
          valueIndex: 4 as ValueIndex,
        },
        {
          alias: 'silly' as SelectionName,
          valueIndex: 5 as ValueIndex,
        },
        {
          alias: 'sillyPet' as SelectionName,
          valueIndex: 6 as ValueIndex,
        },
        {
          alias: 'washington' as SelectionName,
          valueIndex: 7 as ValueIndex,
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
          valueIndex: 8 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 8 as ValueIndex,
      },
    ]),
  ],
});
