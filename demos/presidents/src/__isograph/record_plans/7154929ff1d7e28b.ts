import type { NestedPlan, SelectionName, ValueIndex } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { MountRushmorePage as Root__MountRushmorePage__resolver } from '../../application/pages/MountRushmorePage.tsx';
import { term as Root__term__resolver } from '../../data-layer/fields.ts';
import record_plan__40c9bc88a6073140 from './40c9bc88a6073140';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      name: 'Root.term',
      selfKey: null,
      args: [
        {
          kind: 'Literal',
          value: 3,
        },
      ],
      data: null,
      nested: record_plan__40c9bc88a6073140,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      name: 'Root.term',
      selfKey: null,
      args: [
        {
          kind: 'Literal',
          value: 16,
        },
      ],
      data: null,
      nested: record_plan__40c9bc88a6073140,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      name: 'Root.term',
      selfKey: null,
      args: [
        {
          kind: 'Literal',
          value: 26,
        },
      ],
      data: null,
      nested: record_plan__40c9bc88a6073140,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      name: 'Root.term',
      selfKey: null,
      args: [
        {
          kind: 'Literal',
          value: 1,
        },
      ],
      data: null,
      nested: record_plan__40c9bc88a6073140,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__MountRushmorePage__resolver,
      name: 'Root.MountRushmorePage',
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
          alias: 'washington' as SelectionName,
          valueIndex: 3 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 4 as ValueIndex,
      },
    ]),
  ],
});
