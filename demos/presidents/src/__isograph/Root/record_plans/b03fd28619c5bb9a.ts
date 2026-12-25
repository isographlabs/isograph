import type { NestedPlan, SelectionName } from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { MountRushmorePage as Root__MountRushmorePage__resolver } from '../../../application/pages/MountRushmorePage.tsx';
import { term as Root__term__resolver } from '../../../data-layer/fields.ts';
import Option__record_plan__b5215b85a494aa70 from '../../Option/record_plans/b5215b85a494aa70';

let recordPlan: NestedPlan | null = null;
export default (): NestedPlan => (recordPlan ??= {
  steps: [
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      args: [
        {
          kind: 'Literal',
          value: 3,
        },
      ],
      data: null,
      nested: Option__record_plan__b5215b85a494aa70,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      args: [
        {
          kind: 'Literal',
          value: 16,
        },
      ],
      data: null,
      nested: Option__record_plan__b5215b85a494aa70,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      args: [
        {
          kind: 'Literal',
          value: 26,
        },
      ],
      data: null,
      nested: Option__record_plan__b5215b85a494aa70,
    },
    {
      kind: 'ConstructDisposableField',
      field: Root__term__resolver,
      args: [
        {
          kind: 'Literal',
          value: 1,
        },
      ],
      data: null,
      nested: Option__record_plan__b5215b85a494aa70,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__MountRushmorePage__resolver,
      args: [],
      data: [
        {
          alias: 'jefferson' as SelectionName,
          valueIndex: 0,
        },
        {
          alias: 'lincoln' as SelectionName,
          valueIndex: 1,
        },
        {
          alias: 'roosevelt' as SelectionName,
          valueIndex: 2,
        },
        {
          alias: 'washington' as SelectionName,
          valueIndex: 3,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 4,
      },
    ]),
  ],
});
