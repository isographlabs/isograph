import type {
  NestedPlan,
  SelectionName,
  ValueIndex,
  VariableIndex,
} from '@isograph/runtime';
import { readFields } from '@isograph/runtime';
import { LineagePage as Root__LineagePage__resolver } from '../../application/pages/LineagePage.tsx';
import { term as Root__term__resolver } from '../../data-layer/fields.ts';
import record_plan__d31b5345d8bc3795 from './d31b5345d8bc3795';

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
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
      ],
      data: null,
      nested: record_plan__d31b5345d8bc3795,
    },
    {
      kind: 'ConstructOpaqueField',
      field: Root__LineagePage__resolver,
      name: 'Root.LineagePage',
      selfKey: null,
      args: [
        {
          kind: 'Variable',
          index: 0 as VariableIndex,
        },
      ],
      data: [
        {
          alias: 'term' as SelectionName,
          valueIndex: 0 as ValueIndex,
        },
      ],
    },
  ],
  selectionSets: [
    readFields([
      {
        alias: 'value' as SelectionName,
        valueIndex: 1 as ValueIndex,
      },
    ]),
  ],
});
